//! Step definitions for the run-scaffold backfill.
//!
//! The unit scenarios exercise `backfill_commands` directly against a
//! fixture commands file; the @e2e scenarios (in `run_execution_e2e_steps`)
//! drive the real `givn upgrade` subprocess.

use cucumber::{given, then, when};

use super::GivnWorld;
use crate::common;

/// The full-copy givn-propose skill an earlier version installed: rule text,
/// no direction to the served instruction.
const EARLIER_VERSION_FULL_COPY: &str = "---\nname: givn-propose\ndescription: Write the proposal for a givn change — earlier-version full copy.\n---\n\n# givn-propose\n\n## Rules (earlier version)\n\n- Write from the user's perspective, not the implementer's.\n- Every revision the change records carries the release note as its message subject.\n";

/// The direction a rewritten generated file carries.
const DIRECTION_TO_PROPOSAL: &str = "givn instructions proposal";

fn git_ok(env: &common::TestEnv, args: &[&str]) -> String {
    let output = common::git(env, args);
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Set the project's generated-rules policy to `versioned`: a project that
/// tracks generated rules. Under the default local-only policy the upgrade
/// removes a tracked rule from the revision instead of rewriting it.
fn set_rules_versioned(env: &common::TestEnv) {
    let path = env.path("givn/config.yaml");
    let content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    let mut replaced = false;
    let lines: Vec<String> = content
        .lines()
        .map(|line| {
            if !replaced
                && !line.trim_start().starts_with('#')
                && line.trim_start().starts_with("rules:")
            {
                replaced = true;
                "rules: versioned".to_string()
            } else {
                line.to_string()
            }
        })
        .collect();
    assert!(
        replaced,
        "the fixture config must declare the generated-rules policy"
    );
    std::fs::write(&path, format!("{}\n", lines.join("\n"))).expect("write givn/config.yaml");
}

#[given(regex = r#"^a tracked full-copy generated rule at "([^"]+)"$"#)]
fn tracked_full_copy_generated_rule(world: &mut GivnWorld, path: String) {
    let env = world
        .env
        .as_ref()
        .expect("a committed project root is required first");
    let full = env.path(&path);
    std::fs::create_dir_all(full.parent().expect("rule parent directory"))
        .expect("create the rule directory");
    std::fs::write(&full, EARLIER_VERSION_FULL_COPY).expect("write the earlier-version full copy");
    let content = std::fs::read_to_string(&full).expect("read the earlier-version full copy");
    assert!(
        content.contains("earlier version") && !content.contains(DIRECTION_TO_PROPOSAL),
        "the fixture must be a full copy with rule text and no direction: {content}"
    );
    set_rules_versioned(env);
    git_ok(env, &["add", "-f", "--", &path, "givn/config.yaml"]);
    git_ok(
        env,
        &[
            "commit",
            "-q",
            "-m",
            "fixture: track the generated full copy",
            "--allow-empty",
        ],
    );
}

#[then(regex = r#"^the revision shows "([^"]+)" rewritten to the direction$"#)]
fn revision_shows_rewritten_to_the_direction(world: &mut GivnWorld, path: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let changed = git_ok(env, &["show", "--name-only", "--format=", "HEAD"]);
    assert!(
        changed.lines().any(|line| line.trim() == path),
        "the upgrade revision does not touch {path}:\n{changed}"
    );
    let head = common::git(env, &["show", &format!("HEAD:{path}")]);
    assert!(
        head.status.success(),
        "the revision does not carry {path}: {}",
        String::from_utf8_lossy(&head.stderr)
    );
    let content = String::from_utf8_lossy(&head.stdout);
    assert!(
        content.contains(DIRECTION_TO_PROPOSAL),
        "{path} is not rewritten to the direction: {content}"
    );
    assert!(
        !content.contains("earlier-version"),
        "{path} still carries the earlier-version full copy: {content}"
    );
}

#[then("the upgrade revision carries no extension content")]
fn upgrade_revision_carries_no_extension_content(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let rule = crate::steps::serve_extended_rules_steps::expected_rule(env, "proposal");
    // The no-context diff carries exactly the added and removed lines; the
    // user-owned extension block is neither.
    let diff = git_ok(env, &["show", "-U0", "--format=", "HEAD"]);
    assert!(
        !diff.contains(&rule),
        "the upgrade revision carries the extension content {rule:?}:\n{diff}"
    );
}

#[then("the recorded extension is unchanged")]
fn recorded_extension_is_unchanged(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let recorded = crate::steps::serve_extended_rules_steps::recorded_extension_block(env);
    let current = crate::steps::serve_extended_rules_steps::config_extension_block(env);
    assert_eq!(
        recorded, current,
        "the recorded extension block changed across the upgrade"
    );
}

#[then("the project-owned replacement is byte-for-byte unchanged")]
fn project_owned_replacement_is_byte_for_byte_unchanged(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let recorded = crate::steps::serve_extended_rules_steps::recorded_replacement(env, "proposal");
    let path = env.path("givn/artifacts/proposal/instructions.md");
    let current = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    assert_eq!(
        recorded, current,
        "the project-owned replacement is not byte-for-byte unchanged"
    );
}

#[then("the upgrade revision carries no injected text for the replacement")]
fn upgrade_revision_carries_no_injected_text_for_the_replacement(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let changed = git_ok(env, &["show", "--name-only", "--format=", "HEAD"]);
    assert!(
        !changed
            .lines()
            .any(|line| line.trim() == "givn/artifacts/proposal/instructions.md"),
        "the upgrade revision touches the project-owned replacement:\n{changed}"
    );
    let diff = git_ok(env, &["show", "-U0", "--format=", "HEAD"]);
    assert!(
        !diff.contains(crate::steps::serve_extended_rules_steps::REPLACEMENT_MARKER),
        "the upgrade revision injected text for the replacement:\n{diff}"
    );
}

#[given(regex = r"^a commands file without a run declaration:$")]
fn commands_file_without_run_declaration(world: &mut GivnWorld, step: &cucumber::gherkin::Step) {
    let doc = step
        .docstring
        .as_deref()
        .expect("a commands file docstring is required");
    world.env.get_or_insert_with(common::make_init_root);
    let env = world.env.as_ref().expect("a project root is required");
    std::fs::write(env.path("givn/commands.yaml"), doc).expect("write commands.yaml");
}

#[given("a commands file that already has a run declaration")]
fn commands_file_with_run_declaration(world: &mut GivnWorld) {
    world.env.get_or_insert_with(common::make_init_root);
    let env = world.env.as_ref().expect("a project root is required");
    let content =
        std::fs::read_to_string(env.path("givn/commands.yaml")).expect("read commands.yaml");
    assert!(
        content.lines().any(|line| line.starts_with("run:")),
        "fixture commands file must already carry a run declaration:\n{content}"
    );
}

#[when("the backfill runs")]
fn the_backfill_runs(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("a project root is required");
    let path = env.path("givn/commands.yaml");
    let existing = std::fs::read_to_string(&path).expect("read commands.yaml");
    world.run_commands_before = Some(existing.clone());
    match givn::cli::upgrade::backfill_commands(&existing) {
        Some(backfilled) => {
            std::fs::write(&path, backfilled).expect("write commands.yaml");
            world.run_backfill_applied = Some(true);
        }
        None => world.run_backfill_applied = Some(false),
    }
}

#[then(regex = r#"^the backfilled commands file contains "(.*)"$"#)]
fn backfilled_contains(world: &mut GivnWorld, needle: String) {
    let env = world.env.as_ref().expect("a project root is required");
    let content =
        std::fs::read_to_string(env.path("givn/commands.yaml")).expect("read commands.yaml");
    assert!(
        content.contains(&needle),
        "backfilled commands file lacks {needle:?}:\n{content}"
    );
}

#[then("the backfilled commands file keeps the original content")]
fn backfilled_keeps_original(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("a project root is required");
    let content =
        std::fs::read_to_string(env.path("givn/commands.yaml")).expect("read commands.yaml");
    let original = world
        .run_commands_before
        .as_deref()
        .expect("the pre-backfill content is required");
    let original_trimmed = original.trim_end();
    assert!(
        content.starts_with(original_trimmed),
        "backfill dropped or reordered the original content.\noriginal:\n{original}\nbackfilled:\n{content}"
    );
}

#[then("the commands file is unchanged")]
fn commands_file_unchanged(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("a project root is required");
    let content =
        std::fs::read_to_string(env.path("givn/commands.yaml")).expect("read commands.yaml");
    assert_eq!(
        world.run_backfill_applied,
        Some(false),
        "the backfill must not rewrite a file that already declares run:"
    );
    assert_eq!(
        Some(&content),
        world.run_commands_before.as_ref(),
        "commands file changed although the backfill reported no diff"
    );
}

// --- Managed upgrade: supported format and migration baseline -------------

const LAST_0X_VERSION: &str = "0.9.9";
const SYNTHETIC_SOURCE: &str = "1.0.0";
const SYNTHETIC_TARGET: &str = "1.1.0";
const SYNTHETIC_ROUTE: &str = "synthetic-1-0-to-1-1";
const SYNTHETIC_CHANGE: &str = "migrate-1-0-0-to-1-1-0";

const USER_FILE_PATHS: [&str; 3] = [
    "givn/specs/example/example.feature",
    "givn/artifacts/proposal/proposal.md",
    "AGENTS.md",
];

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
struct UpgradeState {
    target: Option<String>,
    catalog: Option<String>,
    config_before: Option<String>,
    user_files: Vec<(String, String)>,
    head_before: Option<String>,
    commits_before: Option<usize>,
    plan_files: Vec<(String, String)>,
    opened_change: Vec<(String, String)>,
    migration_id: Option<String>,
    failure: Option<String>,
    #[serde(default)]
    recorded_docs_design: Vec<(String, Vec<u8>)>,
    #[serde(default)]
    recorded_directory: Vec<(String, Vec<u8>)>,
    #[serde(default)]
    recorded_files: Vec<(String, Option<Vec<u8>>)>,
    #[serde(default)]
    managed_revision: Option<String>,
    #[serde(default)]
    visual_change_id: Option<String>,
    #[serde(default)]
    visual_metadata_path: Option<String>,
}

fn load_upgrade_state(world: &GivnWorld) -> UpgradeState {
    world
        .changed_boundary
        .as_deref()
        .and_then(|encoded| serde_json::from_str(encoded).ok())
        .unwrap_or_default()
}

fn store_upgrade_state(world: &mut GivnWorld, state: &UpgradeState) {
    world.changed_boundary = Some(serde_json::to_string(state).expect("encode upgrade state"));
}

fn update_upgrade_state(world: &mut GivnWorld, update: impl FnOnce(&mut UpgradeState)) {
    let mut state = load_upgrade_state(world);
    update(&mut state);
    store_upgrade_state(world, &state);
}

fn effective_target(state: &UpgradeState) -> String {
    state
        .target
        .clone()
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string())
}

fn run_upgrade(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    world.last_output = Some(common::run_givn(env, &["upgrade"]));
}

fn mark_config_version(env: &common::TestEnv, version: &str) {
    let path = env.path("givn/config.yaml");
    let content = std::fs::read_to_string(&path).expect("read config");
    let rewritten: Vec<String> = content
        .lines()
        .map(|line| {
            if line.trim_start().starts_with("givn_config_version:") {
                format!("givn_config_version: \"{version}\"")
            } else {
                line.to_string()
            }
        })
        .collect();
    std::fs::write(path, format!("{}\n", rewritten.join("\n"))).expect("write config");
}

fn append_config(env: &common::TestEnv, extra: &str) {
    let path = env.path("givn/config.yaml");
    let mut content = std::fs::read_to_string(&path).expect("read config");
    content.push_str(extra);
    std::fs::write(path, content).expect("write config");
}

fn commit_fixture(env: &common::TestEnv, message: &str) {
    match env.backend() {
        common::BackendKind::Git => {
            let add = common::git(env, &["add", "--all"]);
            assert!(
                add.status.success(),
                "git add failed: {}",
                String::from_utf8_lossy(&add.stderr)
            );
            let commit = common::git(env, &["commit", "--allow-empty", "-q", "-m", message]);
            assert!(
                commit.status.success(),
                "git commit failed: {}",
                String::from_utf8_lossy(&commit.stderr)
            );
        }
        common::BackendKind::Fossil => common::fossil_commit_all(env, message),
    }
}

fn amend_fixture_commit(env: &common::TestEnv, message: &str) {
    match env.backend() {
        common::BackendKind::Git => {
            let add = common::git(env, &["add", "--all"]);
            assert!(add.status.success());
            let commit = common::git(
                env,
                &["commit", "--amend", "--allow-empty", "-q", "-m", message],
            );
            assert!(
                commit.status.success(),
                "git amend failed: {}",
                String::from_utf8_lossy(&commit.stderr)
            );
        }
        common::BackendKind::Fossil => common::fossil_commit_all(env, message),
    }
}

fn head_revision(env: &common::TestEnv) -> String {
    match env.backend() {
        common::BackendKind::Git => {
            String::from_utf8_lossy(&common::git(env, &["rev-parse", "HEAD"]).stdout)
                .trim()
                .to_string()
        }
        common::BackendKind::Fossil => givn::fossil::FossilCheckout::at(&env.root())
            .revision()
            .expect("read Fossil revision"),
    }
}

fn revision_count(env: &common::TestEnv) -> usize {
    match env.backend() {
        common::BackendKind::Git => {
            String::from_utf8_lossy(&common::git(env, &["rev-list", "--count", "HEAD"]).stdout)
                .trim()
                .parse()
                .expect("Git revision count")
        }
        common::BackendKind::Fossil => String::from_utf8_lossy(
            &common::fossil(env, &["sql", "select count(*) from event where type='ci'"]).stdout,
        )
        .trim()
        .trim_matches('\'')
        .parse()
        .expect("Fossil check-in count"),
    }
}

fn latest_revision_changes(env: &common::TestEnv) -> Vec<(String, String)> {
    match env.backend() {
        common::BackendKind::Git => String::from_utf8_lossy(
            &common::git(
                env,
                &[
                    "diff-tree",
                    "--root",
                    "--no-commit-id",
                    "--name-status",
                    "-r",
                    "HEAD",
                ],
            )
            .stdout,
        )
        .lines()
        .map(|line| {
            let mut fields = line.splitn(2, '\t');
            (
                fields.next().unwrap_or_default().to_string(),
                fields.next().unwrap_or_default().to_string(),
            )
        })
        .collect(),
        common::BackendKind::Fossil => {
            let checkout = givn::fossil::FossilCheckout::at(&env.root());
            let revision = checkout.revision().expect("read Fossil revision");
            let parent = checkout
                .parent_revision(&revision)
                .expect("read Fossil parent")
                .expect("Fossil parent");
            String::from_utf8_lossy(
                &common::fossil(
                    env,
                    &["diff", "--from", &parent, "--to", "current", "--brief"],
                )
                .stdout,
            )
            .lines()
            .filter_map(|line| {
                let (status, path) = line.split_once(char::is_whitespace)?;
                Some((status.to_string(), path.trim().to_string()))
            })
            .collect()
        }
    }
}

fn is_managed_allowlist_path(path: &str) -> bool {
    if matches!(path, |"givn/config.yaml"| "givn/commands.yaml"
        | "givn/ise.yaml"
        | ".gitignore"
        | ".fossil-settings/ignore-glob"
        | ".githooks/commit-msg"
        | ".claude/settings.json"
        | ".claude/settings.local.json"
        | ".maki/lua/givn-timeline.lua")
    {
        return true;
    }
    [
        ".opencode/skills/givn-",
        ".agents/skills/givn-",
        ".claude/skills/givn-",
        ".omp/skills/givn-",
        ".maki/skills/givn-",
        ".opencode/plugins/",
        ".claude/hooks/",
        ".omp/hooks/pre/",
    ]
    .iter()
    .any(|prefix| path.starts_with(prefix))
}

fn migration_changes(env: &common::TestEnv) -> Vec<String> {
    let mut found = Vec::new();
    for root in ["givn/changes", "givn/archive"] {
        let Ok(entries) = std::fs::read_dir(env.path(root)) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("migrate-") {
                found.push(name);
            }
        }
    }
    found.sort();
    found
}

fn snapshot_user_files(env: &common::TestEnv) -> Vec<(String, String)> {
    USER_FILE_PATHS
        .iter()
        .map(|path| {
            let content =
                std::fs::read_to_string(env.path(path)).unwrap_or_else(|_| "<missing>".to_string());
            (path.to_string(), content)
        })
        .collect()
}

fn seed_user_files(env: &common::TestEnv) {
    std::fs::create_dir_all(env.path("givn/specs/example")).expect("create fixture specs");
    std::fs::write(
        env.path("givn/specs/example/example.feature"),
        "Feature: fixture\n\n  Scenario: fixture stays\n    Given a fixture\n",
    )
    .expect("write fixture feature");
    let document = givn::gherkin::usecase_md::usecase_md_template()
        .replace("<usecase-id>", "example")
        .replace("<capability-id>", "example")
        .replace("<actor role>", "Fixture operator")
        .replace("<the domain goal>", "Exercise the fixture behavior.")
        .replace("<consumer action>", "exercise the capability")
        .replace("<scenario title>", "fixture stays")
        .replace(
            "| Capability | Consumer action | E2E scenario |\n|---|---|---|\n| example | exercise the capability | fixture stays |\n",
            "- none\n",
        );
    std::fs::write(env.path("givn/specs/example/usecase.md"), document)
        .expect("write fixture usecase");
    common::write_override(env, "proposal", "proposal.md", "# Custom proposal\n");
}

fn clean_git_project_with_stale_integration() -> common::TestEnv {
    let env = common::make_init_root_without_git();
    let skill = env.path(".opencode/skills/givn-spec/SKILL.md");
    let mut content = std::fs::read_to_string(&skill).expect("read generated skill");
    content.push_str("\nstale generated marker\n");
    std::fs::write(&skill, content).expect("mark skill stale");
    seed_user_files(&env);
    append_config(
        &env,
        "\nextensions:\n  specs:\n    - Keep fixture specs stable.\n",
    );
    common::git_init(&env);
    env
}

fn current_fossil_project_with_stale_integration() -> common::TestEnv {
    let env = common::make_fossil_root();
    let skill = env.path(".opencode/skills/givn-spec/SKILL.md");
    let mut content = std::fs::read_to_string(&skill).expect("read generated skill");
    content.push_str("\nstale generated marker\n");
    std::fs::write(&skill, content).expect("mark skill stale");
    seed_user_files(&env);
    append_config(
        &env,
        "\nextensions:\n  specs:\n    - Keep fixture specs stable.\n",
    );
    common::fossil_commit_all(&env, "fixture: stale generated integration");
    env
}

#[given("a clean Git project with stale generated integration and a committed checkpoint")]
fn given_clean_git_project(world: &mut GivnWorld) {
    let env = clean_git_project_with_stale_integration();
    let mut state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        user_files: snapshot_user_files(&env),
        ..UpgradeState::default()
    };
    state.config_before =
        Some(std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config"));
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given("a clean Fossil project with stale generated integration and a committed checkpoint")]
fn given_clean_fossil_project(world: &mut GivnWorld) {
    let env = current_fossil_project_with_stale_integration();
    let mut state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        user_files: snapshot_user_files(&env),
        ..UpgradeState::default()
    };
    state.config_before =
        Some(std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config"));
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given("its current-format configuration was prepared manually with the last 0.x version marker")]
fn given_manual_last_0x_marker(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    mark_config_version(env, LAST_0X_VERSION);
    let config_path = env.path("givn/config.yaml");
    let config = std::fs::read_to_string(&config_path).expect("read config");
    std::fs::write(
        &config_path,
        config.replace(
            &format!("givn_config_version: \"{LAST_0X_VERSION}\""),
            &format!("givn_config_version: {LAST_0X_VERSION}"),
        ),
    )
    .expect("write manually prepared config");
    commit_fixture(
        env,
        "fixture: manually prepared current-format configuration",
    );
    let head = head_revision(env);
    let commits = revision_count(env);
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    update_upgrade_state(world, |state| {
        state.head_before = Some(head);
        state.commits_before = Some(commits);
        state.config_before = Some(config);
    });
}

#[given("the installed Givn version is 0.9.10")]
fn given_installed_version(world: &mut GivnWorld) {
    // The preparation release is 0.9.10 without a version bump: the fixture
    // exercises the installed binary's own version, which is the current
    // release the upgrade writes into the project configuration.
    let _ = world;
}

#[then("the command exits successfully and reports the managed upgrade revision")]
fn then_upgrade_reports_revision(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(
        output.status.success(),
        "upgrade failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let target = effective_target(&load_upgrade_state(world));
    assert!(stdout.contains("Refreshed"), "{stdout}");
    assert!(stdout.contains(&target), "{stdout}");
    assert!(stdout.contains("commit"), "{stdout}");
}

#[then("exactly one allowlist-only managed revision exists and no migration change is created")]
fn then_one_allowlist_revision(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let state = load_upgrade_state(world);
    assert_eq!(
        revision_count(env),
        state.commits_before.expect("commit count before") + 1,
        "expected exactly one managed revision"
    );
    for (status, path) in latest_revision_changes(env) {
        assert!(
            is_managed_allowlist_path(&path),
            "managed revision staged an unmanaged path: {status} {path}"
        );
        assert_ne!(path, "AGENTS.md", "AGENTS.md must never be staged");
    }
    assert!(
        migration_changes(env).is_empty(),
        "a migration change was created"
    );
}

#[then("no automatic configuration migration or embedded 0.x migration route is applied")]
fn then_no_automatic_migration(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    assert!(migration_changes(env).is_empty());
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    for retired in ["absolute_mode", "grill_me", "grill_with_docs"] {
        assert!(
            !config.contains(retired),
            "an automatic compatibility alias introduced {retired}"
        );
    }
    let stdout = crate::steps::stdout(world);
    assert!(
        stdout.contains("no migration change was required"),
        "{stdout}"
    );
}

#[then("project specifications, extensions, and custom replacements are unchanged")]
fn then_user_files_unchanged(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let state = load_upgrade_state(world);
    assert_eq!(snapshot_user_files(env), state.user_files);
}

#[then("the command exits successfully and reports one allowlist-only managed check-in")]
fn then_fossil_managed_checkin(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(
        output.status.success(),
        "upgrade failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let target = effective_target(&load_upgrade_state(world));
    assert!(stdout.contains("Refreshed"), "{stdout}");
    assert!(stdout.contains(&target), "{stdout}");
    let env = world.env.as_ref().expect("upgrade fixture");
    let state = load_upgrade_state(world);
    assert_eq!(
        revision_count(env),
        state.commits_before.expect("check-in count before") + 1
    );
    for (status, path) in latest_revision_changes(env) {
        assert!(
            is_managed_allowlist_path(&path),
            "managed check-in carried an unmanaged path: {status} {path}"
        );
        assert_ne!(path, "AGENTS.md");
    }
}

#[then("no migration change is created")]
fn then_no_migration_change(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    assert!(migration_changes(env).is_empty());
}

#[given("a Git project with uncommitted user changes")]
fn given_git_dirty_project(world: &mut GivnWorld) {
    let env = common::make_init_root();
    std::fs::write(env.path("user-work.txt"), "uncommitted user change\n")
        .expect("write user change");
    append_config(&env, "\n# uncommitted user edit\n");
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        config_before: Some(config),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given("a Fossil project with uncommitted user changes")]
fn given_fossil_dirty_project(world: &mut GivnWorld) {
    let env = common::make_fossil_root();
    std::fs::write(env.path("user-work.txt"), "uncommitted user change\n")
        .expect("write user change");
    append_config(&env, "\n# uncommitted user edit\n");
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        config_before: Some(config),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[then("the command fails before changing project files and names the dirty paths")]
fn then_fails_naming_dirty_paths(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(!output.status.success(), "upgrade unexpectedly succeeded");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("clean checkout"), "{stderr}");
    assert!(stderr.contains("user-work.txt"), "{stderr}");
    assert!(stderr.contains("givn/config.yaml"), "{stderr}");
    let env = world.env.as_ref().expect("upgrade fixture");
    let before = load_upgrade_state(world)
        .config_before
        .expect("config snapshot");
    assert_eq!(
        std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config"),
        before
    );
}

#[then("no revision is created and user changes remain byte-for-byte unchanged")]
fn then_no_revision_and_user_changes_unchanged(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let state = load_upgrade_state(world);
    assert_eq!(head_revision(env), state.head_before.expect("head before"));
    assert_eq!(
        revision_count(env),
        state.commits_before.expect("commit count before")
    );
    assert_eq!(
        std::fs::read_to_string(env.path("user-work.txt")).expect("read user change"),
        "uncommitted user change\n"
    );
}

#[given("a project without either a Git worktree or a Fossil checkout")]
fn given_project_without_scm(world: &mut GivnWorld) {
    let env = common::make_init_root_without_git();
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    let state = UpgradeState {
        config_before: Some(config.clone()),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.additional_output = Some(config);
    world.env = Some(env);
}

#[then("the diagnostic explains that a version-controlled checkpoint is required")]
fn then_checkpoint_required(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    assert!(stderr.contains("version-controlled checkpoint"), "{stderr}");
}

#[given(
    "a clean checkpointed project using local-only rules and manually prepared current-format configuration"
)]
fn given_local_only_checkpointed_project(world: &mut GivnWorld) {
    let env = common::make_init_root_without_git();
    mark_config_version(&env, LAST_0X_VERSION);
    seed_user_files(&env);
    common::git_init(&env);
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        config_before: Some(config),
        user_files: snapshot_user_files(&env),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given("a tracked generated skill and a committed human-authored AGENTS.md")]
fn given_tracked_rule_and_agents(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let skill = env.path(".opencode/skills/givn-spec/SKILL.md");
    let mut content = std::fs::read_to_string(&skill).expect("read generated skill");
    content.push_str("\nstale generated marker\n");
    std::fs::write(&skill, content).expect("mark tracked skill");
    assert!(
        common::git(
            env,
            &["add", "-f", "--", ".opencode/skills/givn-spec/SKILL.md"]
        )
        .status
        .success(),
        "track the generated skill"
    );
    let agents = env.path("AGENTS.md");
    let mut agents_content = std::fs::read_to_string(&agents).expect("read AGENTS.md");
    agents_content.push_str("\nHuman-authored project instructions.\n");
    std::fs::write(&agents, agents_content).expect("write AGENTS.md");
    amend_fixture_commit(env, "fixture: tracked rule and human AGENTS.md");
    let head = head_revision(env);
    let commits = revision_count(env);
    let user_files = snapshot_user_files(env);
    update_upgrade_state(world, |state| {
        state.head_before = Some(head);
        state.commits_before = Some(commits);
        state.user_files = user_files;
    });
}

#[then(
    "the managed revision removes the generated skill from tracking while leaving its refreshed skill on disk"
)]
fn then_rule_untracked_but_present(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let skill = ".opencode/skills/givn-spec/SKILL.md";
    let tracked = common::git(env, &["ls-files", "--error-unmatch", "--", skill]);
    assert!(
        !tracked.status.success(),
        "the generated skill is still tracked after the managed revision"
    );
    let content = std::fs::read_to_string(env.path(skill)).expect("refreshed skill on disk");
    assert!(
        !content.contains("stale generated marker"),
        "the on-disk skill was not refreshed"
    );
    let mut saw_removal = false;
    for (status, path) in latest_revision_changes(env) {
        if path == skill {
            assert!(
                status.starts_with('D'),
                "expected a tracked removal: {status}"
            );
            saw_removal = true;
        }
    }
    assert!(saw_removal, "the managed revision did not remove {skill}");
}

#[then("the revision does not modify AGENTS.md or human-authored instructions")]
fn then_agents_unchanged(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    for (status, path) in latest_revision_changes(env) {
        assert_ne!(
            path, "AGENTS.md",
            "managed revision modified AGENTS.md: {status}"
        );
    }
    let agents = std::fs::read_to_string(env.path("AGENTS.md")).expect("read AGENTS.md");
    assert!(agents.contains("Human-authored project instructions."));
    let expected = load_upgrade_state(world)
        .user_files
        .into_iter()
        .find(|(path, _)| path == "AGENTS.md")
        .expect("AGENTS.md snapshot")
        .1;
    assert_eq!(agents, expected);
}

#[given("a clean disposable project fixture with a synthetic 1.0 version marker")]
fn given_git_synthetic_project(world: &mut GivnWorld) {
    let env = common::make_init_root_without_git();
    mark_config_version(&env, SYNTHETIC_SOURCE);
    seed_user_files(&env);
    common::git_init(&env);
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        user_files: snapshot_user_files(&env),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

fn supply_synthetic_route(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("synthetic fixture");
    let catalog_relative = "givn/test-migration-catalog.yaml";
    let catalog_path = env.path(catalog_relative);
    std::fs::write(
        &catalog_path,
        format!(
            "schema_version: 1\nmigrations:\n  - id: {SYNTHETIC_ROUTE}\n    source_version: \"{SYNTHETIC_SOURCE}\"\n    target_version: \"{SYNTHETIC_TARGET}\"\n    order: 10\n    proposal_asset: migrations/fixtures/synthetic/proposal.md\n    design_asset: migrations/fixtures/synthetic/design.md\n"
        ),
    )
    .expect("write synthetic catalog");
    let seam_path = env.path(".givn-test/upgrade.yaml");
    std::fs::create_dir_all(seam_path.parent().unwrap()).expect("create seam directory");
    std::fs::write(
        &seam_path,
        format!("target_version: \"{SYNTHETIC_TARGET}\"\ncatalog: \"{catalog_relative}\"\n"),
    )
    .expect("write upgrade seam");
    commit_fixture(env, "fixture: synthetic migration route seam");
    let catalog = catalog_path.to_string_lossy().into_owned();
    let head = head_revision(env);
    let commits = revision_count(env);
    update_upgrade_state(world, |state| {
        state.catalog = Some(catalog);
        state.target = Some(SYNTHETIC_TARGET.to_string());
        state.head_before = Some(head);
        state.commits_before = Some(commits);
    });
}

#[given(
    "a synthetic migration route to the simulated later target 1.1 is supplied through the test-only seam"
)]
fn given_synthetic_route(world: &mut GivnWorld) {
    supply_synthetic_route(world);
}

#[given("an existing migration proposal and design for that synthetic route")]
fn given_existing_plan(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("synthetic fixture");
    let dir = env.path(&format!("givn/changes/{SYNTHETIC_CHANGE}"));
    std::fs::create_dir_all(&dir).expect("create existing migration change");
    std::fs::write(dir.join("proposal.md"), "# Proposal: existing route\n")
        .expect("write existing proposal");
    std::fs::write(dir.join("design.md"), "# Design: existing route\n")
        .expect("write existing design");
    commit_fixture(env, "fixture: existing migration plan");
    let plan_files = vec![
        (
            "proposal.md".to_string(),
            std::fs::read_to_string(dir.join("proposal.md")).expect("read proposal"),
        ),
        (
            "design.md".to_string(),
            std::fs::read_to_string(dir.join("design.md")).expect("read design"),
        ),
    ];
    let head = head_revision(env);
    let commits = revision_count(env);
    update_upgrade_state(world, |state| {
        state.plan_files = plan_files;
        state.migration_id = Some(SYNTHETIC_CHANGE.to_string());
        state.commits_before = Some(commits);
        state.head_before = Some(head);
    });
}

#[then("the existing proposal and design remain byte-for-byte unchanged")]
fn then_existing_plan_unchanged(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("synthetic fixture");
    let state = load_upgrade_state(world);
    for (name, before) in &state.plan_files {
        let actual =
            std::fs::read_to_string(env.path(&format!("givn/changes/{SYNTHETIC_CHANGE}/{name}")))
                .expect("read plan file");
        assert_eq!(&actual, before);
    }
}

#[then("the report identifies the existing migration change")]
fn then_report_identifies_existing_change(world: &mut GivnWorld) {
    let stdout = crate::steps::stdout(world);
    let id = load_upgrade_state(world)
        .migration_id
        .unwrap_or_else(|| SYNTHETIC_CHANGE.to_string());
    assert!(stdout.contains(&id), "{stdout}");
    assert!(stdout.contains("already exists"), "{stdout}");
}

#[given(regex = r#"^a clean "?(Git|Fossil)"? project created with Givn "([^"]+)"$"#)]
fn given_clean_project_with_version(world: &mut GivnWorld, backend: String, version: String) {
    let env = if backend == "Git" {
        common::make_init_root()
    } else {
        common::make_fossil_root()
    };
    mark_config_version(&env, &version);
    seed_user_files(&env);
    commit_fixture(&env, "fixture: project at the declared version");
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        config_before: Some(config),
        user_files: snapshot_user_files(&env),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given("the project retains recognized retired configuration keys requiring manual transition")]
fn given_retired_keys(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("legacy fixture");
    append_config(
        env,
        "\nabsolute_mode: true\ngrill_me: true\ngrill_with_docs: true\n",
    );
    commit_fixture(env, "fixture: retired configuration keys");
    let head = head_revision(env);
    let commits = revision_count(env);
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    update_upgrade_state(world, |state| {
        state.head_before = Some(head);
        state.commits_before = Some(commits);
        state.config_before = Some(config);
    });
}

#[then("the report names 1.0 as the supported migration baseline and explains manual transition")]
fn then_report_names_baseline(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("supported migration baseline is 1.0"),
        "{stderr}"
    );
    assert!(stderr.contains("manual"), "{stderr}");
    assert!(stderr.contains("communication_policy"), "{stderr}");
    assert!(stderr.contains("challenge"), "{stderr}");
    assert!(stderr.contains("skills-only"), "{stderr}");
}

#[then(
    "the report does not treat the 0.x version marker alone as an unsupported configuration format"
)]
fn then_report_accepts_marker(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("unsupported configuration"), "{stderr}");
    assert!(!stderr.contains("unsupported version"), "{stderr}");
    assert!(
        stderr.contains("accepts current-format") || stderr.contains("not the version marker"),
        "{stderr}"
    );
}

#[then("no embedded pre-1.0 migration route or aggregate plan is applied")]
fn then_no_embedded_route(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("legacy fixture");
    assert!(migration_changes(env).is_empty());
    let state = load_upgrade_state(world);
    assert_eq!(head_revision(env), state.head_before.expect("head before"));
    assert_eq!(
        revision_count(env),
        state.commits_before.expect("commit count before")
    );
}

#[then("no automatic compatibility aliases convert absolute_mode, grill_me, or grill_with_docs")]
fn then_no_aliases(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("legacy fixture");
    let state = load_upgrade_state(world);
    let actual = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    assert_eq!(Some(actual.clone()), state.config_before);
    for retired in ["absolute_mode", "grill_me", "grill_with_docs"] {
        assert!(actual.contains(retired));
    }
}

#[then("project specifications and user-owned files are not destroyed")]
fn then_project_files_intact(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("legacy fixture");
    assert_eq!(
        snapshot_user_files(env),
        load_upgrade_state(world).user_files
    );
}

#[given(regex = r#"^a clean checkpointed project with a 0.x version marker and "([^"]+)"$"#)]
fn given_checkpointed_config_defect(world: &mut GivnWorld, defect: String) {
    let env = common::make_init_root_without_git();
    mark_config_version(&env, LAST_0X_VERSION);
    match defect.as_str() {
        "malformed configuration" => append_config(&env, "\nbroken: [unclosed\n"),
        "the recognized retired absolute_mode key" => {
            append_config(&env, "\nabsolute_mode: true\n")
        }
        "the recognized retired grill_me key" => append_config(&env, "\ngrill_me: true\n"),
        "the recognized retired grill_with_docs key" => {
            append_config(&env, "\ngrill_with_docs: true\n")
        }
        other => panic!("unknown configuration defect '{other}'"),
    }
    common::git_init(&env);
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        config_before: Some(config),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[then(
    regex = r#"^the command refuses before changing project files because of "([^"]+)", not the version marker$"#
)]
fn then_refuses_for_defect(world: &mut GivnWorld, defect: String) {
    let output = crate::steps::output(world);
    assert!(!output.status.success(), "upgrade unexpectedly succeeded");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("not the version marker")
            || stderr.contains("not caused by the 0.x version marker"),
        "{stderr}"
    );
    let env = world.env.as_ref().expect("config fixture");
    let before = load_upgrade_state(world)
        .config_before
        .expect("config snapshot");
    assert_eq!(
        std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config"),
        before
    );
    assert!(
        !stderr.contains("unsupported configuration format"),
        "{stderr}"
    );
    if defect == "malformed configuration" {
        assert!(stderr.contains("malformed"), "{stderr}");
    } else {
        let key = defect
            .strip_prefix("the recognized retired ")
            .and_then(|value| value.strip_suffix(" key"))
            .expect("retired key name");
        assert!(stderr.contains(key), "{stderr}");
    }
}

#[then("the diagnostic identifies the malformed configuration or recognized retired keys")]
fn then_diagnostic_identifies_defect(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    assert!(
        stderr.contains("malformed")
            || stderr.contains("absolute_mode")
            || stderr.contains("grill_me")
            || stderr.contains("grill_with_docs"),
        "{stderr}"
    );
}

#[then(
    "the diagnostic explains manual communication_policy, challenge, and skills-only transitions where applicable"
)]
fn then_diagnostic_manual_transitions(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    if stderr.contains("malformed") {
        assert!(stderr.contains("Repair"), "{stderr}");
    } else {
        assert!(stderr.contains("communication_policy"), "{stderr}");
        assert!(stderr.contains("challenge"), "{stderr}");
        assert!(stderr.contains("skills-only"), "{stderr}");
    }
}

#[then("no automatic configuration migration or compatibility alias is applied")]
fn then_no_config_migration(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("config fixture");
    let state = load_upgrade_state(world);
    assert_eq!(
        Some(std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config")),
        state.config_before
    );
    assert!(migration_changes(env).is_empty());
}

#[given(regex = r#"^a clean checkpointed "?(Git|Fossil)"? project ready for a managed upgrade$"#)]
fn given_checkpointed_upgrade_project(world: &mut GivnWorld, backend: String) {
    let env = if backend == "Git" {
        common::make_init_root()
    } else {
        common::make_fossil_root()
    };
    mark_config_version(&env, LAST_0X_VERSION);
    let config_path = env.path("givn/config.yaml");
    let config = std::fs::read_to_string(&config_path).expect("read config");
    std::fs::write(
        &config_path,
        config.replace(
            &format!("givn_config_version: \"{LAST_0X_VERSION}\""),
            &format!("givn_config_version: {LAST_0X_VERSION}"),
        ),
    )
    .expect("write manually prepared config");
    commit_fixture(&env, "fixture: checkpointed project");
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        config_before: Some(config),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given(regex = r#"^the upgrade will fail "(.*)"$"#)]
fn given_upgrade_failure(world: &mut GivnWorld, failure: String) {
    let mut checkpoint = None;
    {
        let env = world.env.as_ref().expect("upgrade fixture");
        match failure.as_str() {
            "after some managed files are written" => {
                let skills = env.path(".opencode/skills");
                // A regular file where the managed skill directory belongs
                // fails every skill write with `ENOTDIR` for any user, root
                // included. A read-only file does not fail for root.
                std::fs::remove_dir_all(&skills).expect("remove skill destination");
                std::fs::write(&skills, "not a directory\n").expect("obstruct skill destination");
                // The Git fixture tracks the generated skills because init
                // ran before `git init`, so the obstruction joins the
                // checkpoint. Fossil ignores dot paths, so its checkout is
                // clean without a new check-in.
                if env.backend() == common::BackendKind::Git {
                    commit_fixture(env, "fixture: obstruct the managed skill destination");
                    checkpoint = Some((head_revision(env), revision_count(env)));
                }
            }
            "while publishing the managed revision" => match env.backend() {
                common::BackendKind::Git => {
                    let hook = env.path(".git/hooks/pre-commit");
                    std::fs::create_dir_all(hook.parent().unwrap()).expect("create hooks dir");
                    std::fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("write rejecting hook");
                    use std::os::unix::fs::PermissionsExt;
                    let mut permissions = std::fs::metadata(&hook)
                        .expect("hook metadata")
                        .permissions();
                    permissions.set_mode(0o755);
                    std::fs::set_permissions(&hook, permissions).expect("make hook executable");
                }
                common::BackendKind::Fossil => {
                    let hook = common::fossil(
                        env,
                        &[
                            "hook",
                            "add",
                            "--type",
                            "before-commit",
                            "--command",
                            "exit 1",
                        ],
                    );
                    assert!(
                        hook.status.success(),
                        "fossil hook failed: {}",
                        String::from_utf8_lossy(&hook.stderr)
                    );
                }
            },
            other => panic!("unknown upgrade failure '{other}'"),
        }
    }
    update_upgrade_state(world, |state| {
        if let Some((head, commits)) = checkpoint {
            state.head_before = Some(head);
            state.commits_before = Some(commits);
        }
        state.failure = Some(failure);
    });
}

#[then("the command exits nonzero and names the failed operation")]
fn then_exits_nonzero_names_operation(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(!output.status.success(), "upgrade unexpectedly succeeded");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Managed upgrade failed:"), "{stderr}");
    assert!(
        stderr.contains("commit")
            || stderr.contains("revision")
            || stderr.contains("synchronize")
            || stderr.contains("write"),
        "{stderr}"
    );
}

#[then("the report identifies the checkpoint, completed writes, and revisions actually published")]
fn then_report_checkpoint_and_writes(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    let state = load_upgrade_state(world);
    assert!(stderr.contains("checkpoint:"), "{stderr}");
    assert!(
        stderr.contains(&state.head_before.expect("checkpoint")),
        "{stderr}"
    );
    assert!(stderr.contains("completed writes:"), "{stderr}");
    assert!(stderr.contains("revisions actually published:"), "{stderr}");
    if state.failure.as_deref() == Some("after some managed files are written") {
        assert!(
            stderr.contains("- givn/config.yaml"),
            "completed writes omit the refreshed config: {stderr}"
        );
    }
}

#[then(
    "the report accurately describes any best-effort restoration and the remaining partial state"
)]
fn then_report_restoration(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    assert!(stderr.contains("best-effort restoration:"), "{stderr}");
    assert!(stderr.contains("remaining partial state"), "{stderr}");
}

#[then("the report distinguishes pending work from completed upgrade work")]
fn then_report_pending_vs_completed(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    assert!(stderr.contains("pending work:"), "{stderr}");
}

#[then(
    "recovery guidance offers operator-controlled restoration or fix-forward from that checkpoint"
)]
fn then_report_recovery(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    assert!(stderr.contains("recovery:"), "{stderr}");
    assert!(
        stderr.contains("fix forward") || stderr.contains("restore from checkpoint"),
        "{stderr}"
    );
}

#[then("no automatic version-control reset, clean, or history rewrite is performed")]
fn then_no_history_rewrite(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let state = load_upgrade_state(world);
    assert_eq!(head_revision(env), state.head_before.expect("head before"));
    let stderr = crate::steps::stderr(world);
    assert!(stderr.contains("no automatic"), "{stderr}");
    assert!(stderr.contains("reset"), "{stderr}");
}

#[then("no complete rollback is promised")]
fn then_no_complete_rollback(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    assert!(stderr.contains("no complete rollback"), "{stderr}");
}

#[given(
    regex = r#"^a clean checkpointed disposable "?(Git|Fossil)"? project fixture with a synthetic 1.0 version marker$"#
)]
fn given_synthetic_future_project(world: &mut GivnWorld, backend: String) {
    let env = if backend == "Git" {
        common::make_init_root_without_git()
    } else {
        common::make_fossil_root_uncommitted()
    };
    mark_config_version(&env, SYNTHETIC_SOURCE);
    seed_user_files(&env);
    match env.backend() {
        common::BackendKind::Git => common::git_init(&env),
        common::BackendKind::Fossil => common::fossil_commit_all(&env, "fixture: synthetic 1.0"),
    }
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        user_files: snapshot_user_files(&env),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[when("the consumer requests the managed upgrade to the simulated target")]
fn when_upgrade_to_simulated_target(world: &mut GivnWorld) {
    run_upgrade(world);
}

#[then("version detection selects the synthetic route from 1.0 to 1.1")]
fn then_synthetic_route_selected(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(
        output.status.success(),
        "upgrade failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(&format!(
            "Prepared Givn {SYNTHETIC_TARGET} migration from {SYNTHETIC_SOURCE}"
        )),
        "{stdout}"
    );
    assert!(stdout.contains(SYNTHETIC_ROUTE), "{stdout}");
}

#[then("the migration plan records the actual managed upgrade revision")]
fn then_plan_records_revision(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("synthetic fixture");
    let metadata = std::fs::read_to_string(
        env.path(&format!("givn/changes/{SYNTHETIC_CHANGE}/migration.yaml")),
    )
    .expect("read migration metadata");
    let parsed: serde_json::Value = serde_yaml_ng::from_str(&metadata).expect("parse metadata");
    let commit = parsed
        .get("upgrade_commit")
        .and_then(|value| value.as_str())
        .expect("upgrade_commit");
    let log = match env.backend() {
        common::BackendKind::Git => {
            String::from_utf8_lossy(&common::git(env, &["log", "--format=%H"]).stdout).to_string()
        }
        common::BackendKind::Fossil => String::from_utf8_lossy(
            &common::fossil(
                env,
                &["timeline", "-n", "0", "-F", "%H", "ancestors", "current"],
            )
            .stdout,
        )
        .to_string(),
    };
    assert!(
        log.contains(commit),
        "managed revision {commit} is not in history"
    );
}

#[then("no removed pre-1.0 route is needed to produce the plan")]
fn then_no_pre_1_0_route(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("synthetic fixture");
    let ids = migration_changes(env);
    assert!(ids.iter().any(|id| id == SYNTHETIC_CHANGE), "{ids:?}");
    assert!(
        ids.iter().all(|id| !id.starts_with("migrate-0-")),
        "{ids:?}"
    );
}

#[given(
    "a disposable project fixture already prepared by the synthetic migration route from 1.0 to the simulated target 1.1"
)]
fn given_prepared_synthetic_project(world: &mut GivnWorld) {
    let env = common::make_init_root_without_git();
    mark_config_version(&env, SYNTHETIC_SOURCE);
    seed_user_files(&env);
    common::git_init(&env);
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        user_files: snapshot_user_files(&env),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    let dir = env.path(&format!("givn/changes/{SYNTHETIC_CHANGE}"));
    world.env = Some(env);
    supply_synthetic_route(world);
    run_upgrade(world);
    let output = crate::steps::output(world);
    assert!(
        output.status.success(),
        "fixture upgrade failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let plan_files = ["proposal.md", "design.md"]
        .iter()
        .map(|name| {
            (
                name.to_string(),
                std::fs::read_to_string(dir.join(name)).expect("read plan file"),
            )
        })
        .collect();
    let env = world.env.as_ref().expect("synthetic fixture");
    let commits = revision_count(env);
    let head = head_revision(env);
    let design = std::fs::read_to_string(dir.join("design.md")).expect("read design");
    update_upgrade_state(world, |state| {
        state.plan_files = plan_files;
        state.commits_before = Some(commits);
        state.head_before = Some(head);
        state.migration_id = Some(SYNTHETIC_CHANGE.to_string());
    });
    world.additional_output = Some(format!("{commits}\n---DESIGN---\n{design}"));
}

#[given("the same synthetic route and target remain supplied through the test-only seam")]
fn given_same_synthetic_seam(world: &mut GivnWorld) {
    let state = load_upgrade_state(world);
    assert_eq!(state.target.as_deref(), Some(SYNTHETIC_TARGET));
    assert!(state.catalog.is_some());
}

#[given(
    "a disposable project fixture with an automatically created migration change for the synthetic route from 1.0 to the simulated target 1.1"
)]
fn given_honest_migration_change(world: &mut GivnWorld) {
    given_prepared_synthetic_project(world);
    // The seam simulates a historical target below the installed binary; the
    // synthetic fixture needs a current marker for the following status check.
    let env = world.env.as_ref().expect("synthetic fixture");
    mark_config_version(env, env!("CARGO_PKG_VERSION"));
    commit_fixture(
        env,
        "fixture: align configuration version with the installed binary",
    );
}

#[given("that route and target were supplied through the test-only seam")]
fn given_route_was_supplied(world: &mut GivnWorld) {
    given_same_synthetic_seam(world);
}

#[given(
    "a completed no-behavior-change maintenance migration change prepared manually in a disposable project"
)]
fn given_completed_maintenance_migration(world: &mut GivnWorld) {
    let env = common::make_init_root_without_git();
    mark_config_version(&env, SYNTHETIC_SOURCE);
    append_config(&env, "user-interfaces: [none]\n");
    seed_user_files(&env);
    common::git_init(&env);
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        user_files: snapshot_user_files(&env),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    let dir = env.path(&format!("givn/changes/{SYNTHETIC_CHANGE}"));
    world.env = Some(env);
    supply_synthetic_route(world);
    run_upgrade(world);
    let output = crate::steps::output(world);
    assert!(
        output.status.success(),
        "fixture upgrade failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // The seam simulates a historical target below the installed binary; the
    // fixture needs a current marker before the archive gates run.
    let env = world.env.as_ref().expect("migration fixture");
    mark_config_version(env, env!("CARGO_PKG_VERSION"));
    std::fs::write(
        dir.join("design-review.md"),
        "# Design Review\n\nDESIGN-REVIEW: PASS\n",
    )
    .expect("write design review");
    let revision = head_revision(world.env.as_ref().expect("migration fixture"));
    std::fs::write(
        dir.join("tasks.md"),
        format!("# Tasks\n\n- [x] COMMIT: {revision} -- complete the migration\n"),
    )
    .expect("write tasks");
    std::fs::write(
        dir.join("review.md"),
        "# Review\n\nREADME-IMPACT: none\n\nREVIEW: PASS\n",
    )
    .expect("write review");
    std::fs::write(dir.join("arc42.md"), "## Status\n\nSTATUS: DONE\n")
        .expect("write arc42 impact assessment");
    crate::steps::run_declaration_fixtures_support::declare_run(world, "cli");
    update_upgrade_state(world, |state| {
        state.migration_id = Some(SYNTHETIC_CHANGE.to_string());
    });
}

#[given("its review and archive gates are satisfied without a product specification")]
fn given_gates_satisfied_without_spec(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("migration fixture");
    crate::steps::archive_proof_support::write_result_runner(env, "pass");
    crate::steps::archive_proof_support::configure_commands(env);
    crate::steps::archive_proof_support::disable_coverage(env);
    common::commit_fixture(env);
    let id = load_upgrade_state(world)
        .migration_id
        .expect("migration change id");
    crate::steps::archive_proof_support::refresh_change_receipt(world, &id);
    assert!(env.path(&format!("givn/changes/{id}/.givn-skip")).is_file());
}

#[then("the command reports that the maintenance migration was archived successfully")]
fn then_maintenance_archived(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(
        output.status.success(),
        "archive failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let env = world.env.as_ref().expect("migration fixture");
    let archived = env.path(&format!("givn/archive/{SYNTHETIC_CHANGE}"));
    assert!(archived.is_dir(), "the migration change was not archived");
}

#[given(
    "a clean checkpointed project with recognizable generated legacy commands beside customized command replacements"
)]
fn given_legacy_commands(world: &mut GivnWorld) {
    let env = common::make_init_root_without_git();
    mark_config_version(&env, LAST_0X_VERSION);
    let commands = env.path(".opencode/commands");
    std::fs::create_dir_all(&commands).expect("create commands dir");
    std::fs::write(
        commands.join("givn-implement.md"),
        "---\ndescription: generated legacy command\n---\n\n<!-- givn:generated -->\n\nRun the implementation step.\n",
    )
    .expect("write generated legacy command");
    let custom = "---\ndescription: project-owned replacement\n---\n\nCustom project workflow.\n";
    std::fs::write(commands.join("givn-review.md"), custom)
        .expect("write custom command replacement");
    common::git_init(&env);
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        user_files: vec![(
            ".opencode/commands/givn-review.md".to_string(),
            custom.to_string(),
        )],
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[then("recognizable generated legacy commands are removed without generating new command files")]
fn then_generated_commands_removed(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("legacy commands fixture");
    assert!(
        !env.path(".opencode/commands/givn-implement.md").exists(),
        "the recognizable generated command was not removed"
    );
    assert!(
        !env.path(".opencode/commands/givn-spec.md").exists(),
        "upgrade generated a new command file"
    );
}

#[then("selected targets receive thin skills directing authors to served instructions")]
fn then_thin_skills(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("legacy commands fixture");
    let skill = env.path(".opencode/skills/givn-implement/SKILL.md");
    let content = std::fs::read_to_string(skill).expect("read generated skill");
    assert!(content.contains("givn instructions"), "{content}");
}

#[then("customized commands remain byte-for-byte unchanged and are reported for manual transition")]
fn then_custom_commands_preserved(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("legacy commands fixture");
    let expected = load_upgrade_state(world)
        .user_files
        .into_iter()
        .find(|(path, _)| path == ".opencode/commands/givn-review.md")
        .expect("custom command snapshot")
        .1;
    let actual = std::fs::read_to_string(env.path(".opencode/commands/givn-review.md"))
        .expect("read custom command");
    assert_eq!(actual, expected);
    let stdout = crate::steps::stdout(world);
    assert!(stdout.contains("manual transition"), "{stdout}");
    assert!(stdout.contains("givn-review.md"), "{stdout}");
}

// --- Declaration scaffold in the managed upgrade --------------------------

const ISE_CONFIG_PATH: &str = "givn/ise.yaml";

/// Project-owned Ise configuration bytes without a guidance section, as an
/// older project wrote them; the upgrade backfills the default block once.
const EDITED_ISE_CONFIG_WITHOUT_GUIDANCE: &str = "# Project-owned Ise configuration fixture.\n\
keep: [\"givn/specs/**\", \"docs/reference.md\"]\n\
e2e: []\n\
source: [\"src/**\"]\n";

/// Project-owned Ise configuration bytes that already declare non-default
/// guidance and the default rebuild setting; a rewrite or backfill would be
/// visible because the bytes differ from the scaffold.
const EDITED_ISE_CONFIG_DECLARING_GUIDANCE: &str = concat!(
    "# Project-owned Ise configuration fixture declaring guidance.\n",
    "keep: [\"givn/specs/**\", \"docs/reference.md\"]\n",
    "e2e: [\"tests/e2e\"]\n",
    "source: [\"src/**\"]\n",
    "guidance:\n",
    "  scope: system\n",
    "  access: working-tree\n",
    "  outcome: adopt\n",
    "  fresh_subagent: true\n",
    "  default_rebuild: true\n",
);

/// Project-owned Ise configuration bytes whose `keep:` retains the durable
/// visual contract under `docs/design/**`; upgrade reports no retention
/// advisory and rewrites nothing.
const EDITED_ISE_CONFIG_RETAINING_DESIGN: &str = concat!(
    "# Project-owned Ise configuration fixture retaining the durable visual contract.\n",
    "keep: [\"givn/specs/**\", \"docs/design/**\", \"docs/reference.md\"]\n",
    "e2e: [\"tests/e2e\"]\n",
    "source: [\"src/**\"]\n",
    "guidance:\n",
    "  scope: system\n",
    "  access: working-tree\n",
    "  outcome: adopt\n",
    "  fresh_subagent: true\n",
    "  default_rebuild: true\n",
);

/// Project-owned Ise configuration bytes the strict loader refuses (an unknown
/// top-level key) while the guidance backfill leaves the bytes untouched.
const UNREADABLE_ISE_CONFIG: &str = concat!(
    "# Project-owned Ise configuration fixture with an unknown key.\n",
    "keep: [\"givn/specs/**\", \"docs/reference.md\"]\n",
    "e2e: [\"tests/e2e\"]\n",
    "source: [\"src/**\"]\n",
    "guidance:\n",
    "  scope: system\n",
    "  access: working-tree\n",
    "  outcome: adopt\n",
    "  fresh_subagent: true\n",
    "  default_rebuild: true\n",
    "unexpected: true\n",
);

/// Project-owned Ise configuration bytes whose guidance block omits the
/// default rebuild setting; the upgrade inserts the setting once.
const EDITED_ISE_CONFIG_DECLARING_GUIDANCE_WITHOUT_DEFAULT_REBUILD: &str = concat!(
    "# Project-owned Ise configuration fixture declaring guidance without the default rebuild setting.\n",
    "keep: [\"givn/specs/**\", \"docs/reference.md\"]\n",
    "e2e: [\"tests/e2e\"]\n",
    "source: [\"src/**\"]\n",
    "guidance:\n",
    "  scope: system\n",
    "  access: working-tree\n",
    "  outcome: adopt\n",
    "  fresh_subagent: true\n",
);

fn ise_config_env(world: &GivnWorld) -> &common::TestEnv {
    world.env.as_ref().expect("upgrade fixture")
}

/// Write an explicit addon setting without running the addon command, so a
/// fixture can present `ise` effective while the Ise configuration is absent.
fn set_addon_flag(env: &common::TestEnv, addon: &str, enabled: bool) {
    let path = env.path("givn/config.yaml");
    let content = std::fs::read_to_string(&path).expect("read config");
    let mut lines: Vec<String> = content.lines().map(str::to_string).collect();
    let start = lines
        .iter()
        .position(|line| line == "addons:")
        .expect("the fixture config declares the addons block");
    lines.insert(start + 1, format!("  {addon}: {enabled}"));
    std::fs::write(&path, format!("{}\n", lines.join("\n"))).expect("write config");
}

fn write_ise_config(env: &common::TestEnv, content: &str) {
    std::fs::write(env.path(ISE_CONFIG_PATH), content)
        .expect("write the Ise configuration fixture");
}

fn record_checkpoint(world: &mut GivnWorld, env: common::TestEnv) {
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        config_before: Some(config),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

fn commit_checkpoint(env: &common::TestEnv) {
    commit_fixture(env, "fixture: Ise configuration checkpoint");
}

#[given(
    "a clean Git project with a committed checkpoint and ise effective and no Ise configuration"
)]
fn given_ise_effective_without_config(world: &mut GivnWorld) {
    let env = common::make_init_root();
    set_addon_flag(&env, "ise", true);
    assert!(
        !env.path(ISE_CONFIG_PATH).exists(),
        "the fixture must not carry an Ise configuration"
    );
    commit_checkpoint(&env);
    record_checkpoint(world, env);
}

#[given(
    "a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration whose bytes are recorded"
)]
fn given_ise_effective_with_edited_config(world: &mut GivnWorld) {
    let env = common::make_init_root();
    set_addon_flag(&env, "ise", true);
    write_ise_config(&env, EDITED_ISE_CONFIG_DECLARING_GUIDANCE);
    commit_checkpoint(&env);
    world.ise_config.recorded = Some(EDITED_ISE_CONFIG_DECLARING_GUIDANCE.to_string());
    record_checkpoint(world, env);
}

#[given(
    "a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration declaring guidance whose bytes are recorded"
)]
fn given_ise_effective_with_edited_guidance_config(world: &mut GivnWorld) {
    let env = common::make_init_root();
    set_addon_flag(&env, "ise", true);
    write_ise_config(&env, EDITED_ISE_CONFIG_DECLARING_GUIDANCE);
    commit_checkpoint(&env);
    world.ise_config.recorded = Some(EDITED_ISE_CONFIG_DECLARING_GUIDANCE.to_string());
    record_checkpoint(world, env);
}

#[given(
    "a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration declaring guidance and default rebuild whose bytes are recorded"
)]
fn given_ise_effective_with_guidance_and_default_rebuild(world: &mut GivnWorld) {
    let env = common::make_init_root();
    set_addon_flag(&env, "ise", true);
    write_ise_config(&env, EDITED_ISE_CONFIG_DECLARING_GUIDANCE);
    assert!(
        EDITED_ISE_CONFIG_DECLARING_GUIDANCE.contains("guidance:")
            && EDITED_ISE_CONFIG_DECLARING_GUIDANCE.contains("  default_rebuild: true"),
        "the fixture must declare guidance and the default rebuild setting"
    );
    commit_checkpoint(&env);
    world.ise_config.recorded = Some(EDITED_ISE_CONFIG_DECLARING_GUIDANCE.to_string());
    record_checkpoint(world, env);
}

#[given(
    "a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration declaring guidance without default rebuild"
)]
fn given_ise_effective_with_guidance_without_default_rebuild(world: &mut GivnWorld) {
    let env = common::make_init_root();
    set_addon_flag(&env, "ise", true);
    write_ise_config(
        &env,
        EDITED_ISE_CONFIG_DECLARING_GUIDANCE_WITHOUT_DEFAULT_REBUILD,
    );
    assert!(
        EDITED_ISE_CONFIG_DECLARING_GUIDANCE_WITHOUT_DEFAULT_REBUILD.contains("guidance:")
            && !EDITED_ISE_CONFIG_DECLARING_GUIDANCE_WITHOUT_DEFAULT_REBUILD
                .contains("default_rebuild:"),
        "the fixture must declare guidance without the default rebuild setting"
    );
    commit_checkpoint(&env);
    record_checkpoint(world, env);
}

#[given(
    "a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration without guidance"
)]
fn given_ise_effective_with_edited_config_without_guidance(world: &mut GivnWorld) {
    let env = common::make_init_root();
    set_addon_flag(&env, "ise", true);
    write_ise_config(&env, EDITED_ISE_CONFIG_WITHOUT_GUIDANCE);
    commit_checkpoint(&env);
    record_checkpoint(world, env);
}

#[given(
    "a clean Git project with a committed checkpoint and ise disabled and a leftover Ise configuration whose bytes are recorded"
)]
fn given_ise_disabled_with_leftover_config(world: &mut GivnWorld) {
    let env = common::make_init_root();
    write_ise_config(&env, EDITED_ISE_CONFIG_WITHOUT_GUIDANCE);
    commit_checkpoint(&env);
    world.ise_config.recorded = Some(EDITED_ISE_CONFIG_WITHOUT_GUIDANCE.to_string());
    record_checkpoint(world, env);
}

/// Seed a project whose present state is the one the first upgrade wrote, so a
/// repeated upgrade can assert it changes nothing. Returns the bytes the first
/// upgrade wrote.
fn seed_upgrade_written_ise_config(world: &mut GivnWorld) -> String {
    let env = common::make_init_root();
    set_addon_flag(&env, "ise", true);
    commit_checkpoint(&env);
    let first = common::run_givn(&env, &["upgrade"]);
    assert!(
        first.status.success(),
        "the first upgrade failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    let written = std::fs::read_to_string(env.path(ISE_CONFIG_PATH))
        .expect("the first upgrade writes the Ise configuration");
    world.ise_config.recorded = Some(written.clone());
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
    written
}

#[given(
    "a clean Git project with a committed checkpoint and ise effective and an upgrade-written Ise configuration"
)]
fn given_ise_effective_with_upgrade_written_config(world: &mut GivnWorld) {
    seed_upgrade_written_ise_config(world);
}

#[given(
    "a clean Git project with a committed checkpoint and ise effective and an upgrade-written Ise configuration with default guidance"
)]
fn given_ise_effective_with_upgrade_written_config_with_guidance(world: &mut GivnWorld) {
    let written = seed_upgrade_written_ise_config(world);
    assert!(
        written.contains("guidance:"),
        "the upgrade-written Ise configuration does not declare guidance:\n{written}"
    );
}

#[given(
    "a clean Git project with a committed checkpoint and ise effective and the path \"givn/ise.yaml\" is a directory"
)]
fn given_ise_effective_with_config_directory(world: &mut GivnWorld) {
    let env = common::make_init_root();
    set_addon_flag(&env, "ise", true);
    std::fs::create_dir(env.path(ISE_CONFIG_PATH))
        .expect("create the directory occupying the Ise-configuration path");
    commit_checkpoint(&env);
    record_checkpoint(world, env);
}

#[then(regex = r#"^the revision contains the path "([^"]+)"$"#)]
fn then_revision_contains_path(world: &mut GivnWorld, path: String) {
    let env = ise_config_env(world);
    let changes = latest_revision_changes(env);
    assert!(
        changes
            .iter()
            .any(|(status, changed)| changed == &path && status != "D"),
        "the managed revision does not contain {path}: {changes:?}"
    );
}

#[then(regex = r#"^the revision contains no path "([^"]+)"$"#)]
fn then_revision_contains_no_path(world: &mut GivnWorld, path: String) {
    let env = ise_config_env(world);
    let changes = latest_revision_changes(env);
    assert!(
        !changes.iter().any(|(_, changed)| changed == &path),
        "the managed revision contains {path}: {changes:?}"
    );
}

#[then(regex = r#"^the revision carries no diff for the path "([^"]+)"$"#)]
fn then_revision_carries_no_diff(world: &mut GivnWorld, path: String) {
    let env = ise_config_env(world);
    let changes = latest_revision_changes(env);
    assert!(
        !changes.iter().any(|(_, changed)| changed == &path),
        "the managed revision carries a diff for {path}: {changes:?}"
    );
}

#[then("the report names the Ise configuration as written")]
fn then_report_names_ise_config_written(world: &mut GivnWorld) {
    let observed = crate::steps::stdout(world);
    assert!(
        observed.contains(ISE_CONFIG_PATH),
        "the report does not name {ISE_CONFIG_PATH}:\n{observed}"
    );
    assert!(
        observed.contains("Ise configuration"),
        "the report does not name the Ise configuration as written:\n{observed}"
    );
}

#[then("the report names the Ise configuration as updated with default guidance")]
fn then_report_names_ise_config_updated(world: &mut GivnWorld) {
    let observed = crate::steps::stdout(world);
    assert!(
        observed.contains(ISE_CONFIG_PATH),
        "the report does not name {ISE_CONFIG_PATH}:\n{observed}"
    );
    assert!(
        observed.contains("updated"),
        "the report does not name the Ise configuration as updated:\n{observed}"
    );
    assert!(
        observed.contains("default guidance"),
        "the report does not name the default guidance backfill:\n{observed}"
    );
    assert!(
        !observed.contains("project-owned"),
        "the report still classifies the backfilled Ise configuration as project-owned:\n{observed}"
    );
}

#[then(
    "the Ise configuration preserves the edited keep, e2e, and source entries and adds default guidance with comments"
)]
fn then_ise_config_preserves_entries_and_backfills_guidance(world: &mut GivnWorld) {
    let content = std::fs::read_to_string(ise_config_env(world).path(ISE_CONFIG_PATH))
        .expect("read the backfilled Ise configuration");
    let preserved = EDITED_ISE_CONFIG_WITHOUT_GUIDANCE.trim_end_matches('\n');
    assert!(
        content.starts_with(preserved),
        "the backfill did not preserve the edited keep, e2e, and source bytes:\n{content}"
    );
    let expected = format!("{preserved}\n\n{}", givn::config::ise::GUIDANCE_SCAFFOLD);
    assert_eq!(
        content, expected,
        "the backfill did not append exactly the default guidance block"
    );
    assert!(
        content.contains("# guidance: the project's rebuild guidance served with"),
        "the appended guidance block carries no explanatory comments:\n{content}"
    );
}

#[then(
    "the Ise configuration preserves the declared guidance values and adds the default rebuild setting with false"
)]
fn then_ise_config_preserves_guidance_and_adds_default_rebuild(world: &mut GivnWorld) {
    let content = std::fs::read_to_string(ise_config_env(world).path(ISE_CONFIG_PATH))
        .expect("read the backfilled Ise configuration");
    let preserved = EDITED_ISE_CONFIG_DECLARING_GUIDANCE_WITHOUT_DEFAULT_REBUILD;
    assert!(
        content.starts_with(preserved),
        "the backfill did not preserve the declared guidance values:\n{content}"
    );
    let inserted = &content[preserved.len()..];
    assert!(
        inserted.contains("# default_rebuild: a project setting, not a per-change skip switch."),
        "the inserted comment does not name the project setting:\n{inserted}"
    );
    assert!(
        inserted.contains("# sets no project-wide rebuild expectation; `true` adds the enforced"),
        "the inserted comment does not state the false and true directions:\n{inserted}"
    );
    assert!(
        inserted.contains("# `Rebuild decision` check. Never edit it to avoid a decision."),
        "the inserted comment does not name the enforced decision:\n{inserted}"
    );
    assert_eq!(
        inserted.matches("  default_rebuild: false").count(),
        1,
        "the inserted block does not add exactly one default rebuild setting:\n{inserted}"
    );
    assert!(
        inserted.trim_end().ends_with("  default_rebuild: false"),
        "the default rebuild setting is not the last inserted line:\n{inserted}"
    );
}

#[then("the report names the Ise configuration as project-owned")]
fn then_report_names_ise_config_project_owned(world: &mut GivnWorld) {
    let observed = crate::steps::stdout(world);
    assert!(
        observed.contains(ISE_CONFIG_PATH),
        "the report does not name {ISE_CONFIG_PATH}:\n{observed}"
    );
    assert!(
        observed.contains("project-owned"),
        "the report does not name the Ise configuration as project-owned:\n{observed}"
    );
}

#[then("the command reports the project is current")]
fn then_project_is_current(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(
        output.status.success(),
        "upgrade failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let observed = crate::steps::stdout(world);
    assert!(
        observed.contains("already up to date"),
        "the command does not report the project is current:\n{observed}"
    );
}

#[then("no second managed revision is created")]
fn then_no_second_managed_revision(world: &mut GivnWorld) {
    let env = ise_config_env(world);
    let state = load_upgrade_state(world);
    assert_eq!(
        revision_count(env),
        state
            .commits_before
            .expect("revision count before the second upgrade"),
        "the second upgrade created a managed revision"
    );
}

#[then("the Ise configuration bytes are unchanged")]
fn then_ise_config_bytes_unchanged(world: &mut GivnWorld) {
    let recorded = world
        .ise_config
        .recorded
        .clone()
        .expect("the Given records the Ise configuration bytes first");
    let current = std::fs::read_to_string(ise_config_env(world).path(ISE_CONFIG_PATH))
        .expect("read the Ise configuration after the second upgrade");
    assert_eq!(current, recorded, "the Ise configuration bytes changed");
}

#[then(regex = r#"^the command exits nonzero and names "([^"]+)"$"#)]
fn then_exits_nonzero_names_path(world: &mut GivnWorld, path: String) {
    let output = crate::steps::output(world);
    assert!(!output.status.success(), "upgrade unexpectedly succeeded");
    let observed = crate::steps::stderr(world);
    assert!(
        observed.contains(&path),
        "stderr does not name {path}:\n{observed}"
    );
}

#[then("the report identifies the completed writes and the checkpoint")]
fn then_report_completed_writes_and_checkpoint(world: &mut GivnWorld) {
    let observed = crate::steps::stderr(world);
    let state = load_upgrade_state(world);
    assert!(observed.contains("checkpoint:"), "{observed}");
    assert!(
        observed.contains(&state.head_before.expect("checkpoint revision")),
        "{observed}"
    );
    assert!(observed.contains("completed writes:"), "{observed}");
    assert!(
        observed.contains("- givn/config.yaml"),
        "the completed writes omit the refreshed config:\n{observed}"
    );
}

// --- unfinished 1.0 transition reporting -------------------------------------

/// Every built-in-core addon key the loader accepts and ignores.
const BUILT_IN_KEYS: [&str; 3] = ["architecture_principles", "dev_principles", "challenge"];

/// Add stale built-in-core keys under the fixture's real `addons:` block.
fn add_builtin_keys(env: &common::TestEnv) {
    let path = env.path("givn/config.yaml");
    let content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    let mut lines: Vec<String> = content.lines().map(str::to_string).collect();
    let index = lines
        .iter()
        .position(|line| line.trim() == "addons:")
        .expect("fixture config must declare an addons block");
    for (offset, key) in BUILT_IN_KEYS.iter().enumerate() {
        lines.insert(index + 1 + offset, format!("  {key}: true"));
    }
    std::fs::write(&path, format!("{}\n", lines.join("\n"))).expect("write givn/config.yaml");
}

/// A committed project with stale managed integration, so `givn upgrade`
/// publishes the refreshed revision instead of reporting already-current.
fn transition_fixture() -> common::TestEnv {
    let env = clean_git_project_with_stale_integration();
    add_builtin_keys(&env);
    commit_fixture(&env, "fixture: built-in-core keys");
    env
}

#[given("a clean project whose configuration declares built-in-core addon keys")]
fn given_project_with_builtin_keys(world: &mut GivnWorld) {
    world.env = Some(transition_fixture());
}

#[given("a project whose configuration declares built-in-core addon keys")]
fn given_instructions_project_with_builtin_keys(world: &mut GivnWorld) {
    let env = common::make_init_root();
    add_builtin_keys(&env);
    commit_fixture(&env, "fixture: built-in-core keys");
    world.env = Some(env);
}

#[given("a clean project whose configuration declares no built-in-core addon keys")]
fn given_project_without_builtin_keys(world: &mut GivnWorld) {
    let env = clean_git_project_with_stale_integration();
    commit_fixture(&env, "fixture: no built-in-core keys");
    world.env = Some(env);
}

#[given("a project whose configuration declares no built-in-core addon keys")]
fn given_instructions_project_without_builtin_keys(world: &mut GivnWorld) {
    let env = common::make_init_root();
    commit_fixture(&env, "fixture: no built-in-core keys");
    world.env = Some(env);
}

#[given(regex = r#"^the configuration version marker is "([^"]+)"$"#)]
fn given_configuration_version_marker(world: &mut GivnWorld, marker: String) {
    let env = world.env.as_ref().expect("upgrade fixture");
    mark_config_version(env, &marker);
    commit_fixture(env, "fixture: version marker");
}

#[given("the managed files are already current")]
fn given_managed_files_already_current(world: &mut GivnWorld) {
    let output = {
        let env = world.env.as_ref().expect("upgrade fixture");
        common::run_givn(env, &["upgrade"])
    };
    assert!(
        output.status.success(),
        "the preparation upgrade failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[when("the user invokes `givn instructions` as machine-readable output")]
fn when_user_invokes_instructions_json(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("instructions fixture");
    world.last_output = Some(common::run_givn(env, &["instructions", "--json"]));
}

#[then("the report names each built-in-core key as built-in core and removable")]
fn then_report_names_builtin_keys(world: &mut GivnWorld) {
    let stdout = crate::steps::stdout(world);
    assert!(
        stdout.contains("Manual 1.0 transition remains:"),
        "the report carries no manual transition section:\n{stdout}"
    );
    for key in BUILT_IN_KEYS {
        let line = format!("addons.{key}: built-in core; remove the key from givn/config.yaml.");
        assert!(
            stdout.contains(&line),
            "the report omits the built-in-core key {key}:\n{stdout}"
        );
    }
}

#[then("the report names the two-level runner contract and `givn instructions testrunner`")]
fn then_report_names_runner_contract(world: &mut GivnWorld) {
    let stdout = crate::steps::stdout(world);
    for needle in [
        "Runner contract:",
        "verify.command",
        "verify.e2e_command",
        "GIVN_RESULT_SCOPE",
        "`givn instructions testrunner`",
        "docs/migrations/README.md",
    ] {
        assert!(
            stdout.contains(needle),
            "the report omits {needle:?}:\n{stdout}"
        );
    }
}

#[then("the report carries no manual 1.0 transition section")]
fn then_report_has_no_transition_section(world: &mut GivnWorld) {
    let stdout = crate::steps::stdout(world);
    assert!(
        !stdout.contains("Manual 1.0 transition remains:"),
        "the report carries a transition section:\n{stdout}"
    );
}

#[then("the command reports that the managed files are already up to date")]
fn then_command_reports_already_current(world: &mut GivnWorld) {
    let stdout = crate::steps::stdout(world);
    assert!(
        stdout.contains("already up to date"),
        "the command does not report already-current files:\n{stdout}"
    );
}

#[then("the report still names each built-in-core key as built-in core and removable")]
fn then_report_still_names_builtin_keys(world: &mut GivnWorld) {
    then_report_names_builtin_keys(world);
}

#[then("the instructions name the built-in-core keys and the removal action")]
fn then_instructions_name_keys(world: &mut GivnWorld) {
    let stdout = crate::steps::stdout(world);
    assert!(
        stdout.contains("1.0 transition:"),
        "the instructions carry no transition advisory:\n{stdout}"
    );
    for key in BUILT_IN_KEYS {
        assert!(
            stdout.contains(&format!("addons.{key}")),
            "the advisory omits {key}:\n{stdout}"
        );
    }
    assert!(
        stdout.contains("Remove them"),
        "the advisory names no removal action:\n{stdout}"
    );
}

#[then("the instructions carry no manual 1.0 transition advisory")]
fn then_instructions_have_no_advice(world: &mut GivnWorld) {
    let stdout = crate::steps::stdout(world);
    assert!(
        !stdout.contains("1.0 transition:"),
        "the instructions carry a transition advisory:\n{stdout}"
    );
}

#[then("the machine-readable report carries no manual 1.0 transition advisory")]
fn then_json_has_no_advice(world: &mut GivnWorld) {
    let stdout = crate::steps::stdout(world);
    let value: serde_json::Value =
        serde_json::from_str(&stdout).expect("the instructions JSON report must be valid");
    assert!(
        value.get("overview").is_some(),
        "the JSON report lost its overview:\n{stdout}"
    );
    assert!(
        !stdout.contains("1.0 transition"),
        "the JSON report carries a transition advisory:\n{stdout}"
    );
}

// --- Visual migration preparation -----------------------------------------

fn visual_snapshot_directory(env: &common::TestEnv, relative: &str) -> Vec<(String, Vec<u8>)> {
    fn walk(root: &std::path::Path, directory: &std::path::Path, out: &mut Vec<(String, Vec<u8>)>) {
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                walk(root, &path, out);
            } else if path.is_file() {
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, std::fs::read(&path).expect("read snapshot file")));
            }
        }
    }
    let root = env.root();
    let mut out = Vec::new();
    walk(&root, &root.join(relative), &mut out);
    out
}

fn visual_file_state(env: &common::TestEnv, relative: &str) -> Option<Vec<u8>> {
    std::fs::read(env.path(relative)).ok()
}

fn visual_revision_changes(env: &common::TestEnv, revision: &str) -> Vec<(String, String)> {
    match env.backend() {
        common::BackendKind::Git => String::from_utf8_lossy(
            &common::git(
                env,
                &[
                    "diff-tree",
                    "--root",
                    "--no-commit-id",
                    "--name-status",
                    "-r",
                    revision,
                ],
            )
            .stdout,
        )
        .lines()
        .map(|line| {
            let mut fields = line.splitn(2, '\t');
            (
                fields.next().unwrap_or_default().to_string(),
                fields.next().unwrap_or_default().to_string(),
            )
        })
        .collect(),
        common::BackendKind::Fossil => {
            let checkout = givn::fossil::FossilCheckout::at(&env.root());
            let Some(parent) = checkout
                .parent_revision(revision)
                .expect("read Fossil parent")
            else {
                return Vec::new();
            };
            String::from_utf8_lossy(
                &common::fossil(
                    env,
                    &["diff", "--from", &parent, "--to", revision, "--brief"],
                )
                .stdout,
            )
            .lines()
            .filter_map(|line| {
                let (status, path) = line.split_once(char::is_whitespace)?;
                Some((status.to_string(), path.trim().to_string()))
            })
            .collect()
        }
    }
}

fn visual_parent_revision(env: &common::TestEnv, revision: &str) -> Option<String> {
    match env.backend() {
        common::BackendKind::Git => {
            let output = common::git(env, &["rev-parse", &format!("{revision}^")]);
            output
                .status
                .success()
                .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
        }
        common::BackendKind::Fossil => givn::fossil::FossilCheckout::at(&env.root())
            .parent_revision(revision)
            .ok()
            .flatten(),
    }
}

fn visual_legacy_project(version: Option<&str>) -> common::TestEnv {
    let env = visual_declared_project_root();
    if let Some(version) = version {
        mark_config_version(&env, version);
    }
    common::git_init(&env);
    env
}

fn visual_legacy_state(env: &common::TestEnv) -> UpgradeState {
    UpgradeState {
        head_before: Some(head_revision(env)),
        commits_before: Some(revision_count(env)),
        user_files: snapshot_user_files(env),
        config_before: Some(
            std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config"),
        ),
        recorded_docs_design: visual_snapshot_directory(env, "docs/design"),
        ..UpgradeState::default()
    }
}

/// Settle the managed scaffold with one upgrade so a repeated-upgrade fixture
/// starts from a clean checkpointed current-managed state.
fn settle_managed_upgrade(env: &common::TestEnv) {
    let output = common::run_givn(env, &["upgrade"]);
    assert!(
        output.status.success(),
        "fixture upgrade failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let status = common::git(env, &["status", "--porcelain"]);
    assert!(
        status.status.success(),
        "fixture git status failed: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    assert!(
        String::from_utf8_lossy(&status.stdout).trim().is_empty(),
        "settled fixture is not clean: {}",
        String::from_utf8_lossy(&status.stdout)
    );
}

fn visual_metadata_files(env: &common::TestEnv) -> Vec<String> {
    fn walk(directory: &std::path::Path, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                walk(&path, out);
            } else if path.file_name().and_then(|name| name.to_str())
                == Some("visual-migration.yaml")
            {
                out.push(path.to_string_lossy().into_owned());
            }
        }
    }
    let mut out = Vec::new();
    for root in ["givn/changes", "givn/archive"] {
        walk(&env.path(root), &mut out);
    }
    out
}

fn visual_change_directory(env: &common::TestEnv, id: &str) -> std::path::PathBuf {
    env.path(&format!("givn/changes/{id}"))
}

#[given(regex = r#"^a clean checkpointed legacy project with configuration version "([^"]+)"$"#)]
fn given_clean_checkpointed_legacy_project(world: &mut GivnWorld, version: String) {
    let env = visual_legacy_project(Some(&version));
    store_upgrade_state(world, &visual_legacy_state(&env));
    world.env = Some(env);
}

#[given(
    regex = r#"^a clean checkpointed legacy project with configuration version marker "([^"]+)"$"#
)]
fn given_clean_checkpointed_legacy_project_with_marker(world: &mut GivnWorld, marker: String) {
    let env = visual_declared_project_root();
    if marker == "(absent)" {
        let path = env.path("givn/config.yaml");
        let content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
        let filtered: Vec<&str> = content
            .lines()
            .filter(|line| !line.trim_start().starts_with("givn_config_version:"))
            .collect();
        std::fs::write(&path, format!("{}\n", filtered.join("\n")))
            .expect("write givn/config.yaml without a version marker");
    } else {
        mark_config_version(&env, &marker);
    }
    common::git_init(&env);
    store_upgrade_state(world, &visual_legacy_state(&env));
    world.env = Some(env);
}

#[given(
    regex = r#"^a clean checkpointed legacy project with visual migration metadata in another active change "([^"]+)"$"#
)]
fn given_legacy_project_with_metadata_in_another_active_change(world: &mut GivnWorld, id: String) {
    let env = common::make_init_root_without_git();
    seed_user_files(&env);
    append_config(
        &env,
        "\nextensions:\n  specs:\n    - Keep fixture specs stable.\n",
    );
    crate::steps::visual_contract_support::write_prepared_visual_migration_change(
        &env,
        &id,
        "1.0.0",
        env!("CARGO_PKG_VERSION"),
        "fixture-upgrade-commit",
    );
    common::git_init(&env);
    settle_managed_upgrade(&env);
    let mut state = visual_legacy_state(&env);
    state.visual_change_id = Some(id);
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given(
    regex = r#"^a clean checkpointed legacy project already prepared with visual migration change "([^"]+)"$"#
)]
fn given_legacy_project_already_prepared(world: &mut GivnWorld, id: String) {
    let env = common::make_init_root_without_git();
    seed_user_files(&env);
    append_config(
        &env,
        "\nextensions:\n  specs:\n    - Keep fixture specs stable.\n",
    );
    crate::steps::visual_contract_support::write_prepared_visual_migration_change(
        &env,
        &id,
        "1.0.0",
        env!("CARGO_PKG_VERSION"),
        "0000000000000000000000000000000000000000",
    );
    common::git_init(&env);
    settle_managed_upgrade(&env);
    let mut state = visual_legacy_state(&env);
    state.recorded_directory = visual_snapshot_directory(&env, &format!("givn/changes/{id}"));
    state.visual_change_id = Some(id.clone());
    let commits = state.commits_before.expect("commit count before");
    world.additional_output = Some(format!("{commits}\n"));
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given(
    regex = r#"^a clean checkpointed legacy project with an existing visual migration change "([^"]+)"$"#
)]
fn given_legacy_project_with_existing_visual_change(world: &mut GivnWorld, id: String) {
    let env = common::make_init_root_without_git();
    seed_user_files(&env);
    append_config(
        &env,
        "\nextensions:\n  specs:\n    - Keep fixture specs stable.\n",
    );
    let dir = visual_change_directory(&env, &id);
    std::fs::create_dir_all(&dir).expect("create existing visual migration change");
    std::fs::write(
        dir.join("proposal.md"),
        "# Proposal: existing visual migration\n\nAuthored by the project.\n",
    )
    .expect("write existing visual migration proposal");
    common::git_init(&env);
    settle_managed_upgrade(&env);
    let mut state = visual_legacy_state(&env);
    state.visual_change_id = Some(id);
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given("its proposal and metadata files are recorded")]
fn given_proposal_and_metadata_files_recorded(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("legacy project fixture");
    let mut state = load_upgrade_state(world);
    let id = state.visual_change_id.clone().unwrap_or_else(|| {
        crate::steps::visual_contract_support::VISUAL_MIGRATION_CHANGE_ID.to_string()
    });
    let base = format!("givn/changes/{id}");
    state.recorded_files = vec![
        (
            format!("{base}/proposal.md"),
            visual_file_state(env, &format!("{base}/proposal.md")),
        ),
        (
            format!("{base}/visual-migration.yaml"),
            visual_file_state(env, &format!("{base}/visual-migration.yaml")),
        ),
    ];
    store_upgrade_state(world, &state);
}

#[given(
    "a clean checkpointed legacy project with an automatically prepared visual migration change"
)]
fn given_automatically_prepared_visual_migration(world: &mut GivnWorld) {
    let env = visual_legacy_project(Some("1.0.0"));
    store_upgrade_state(world, &visual_legacy_state(&env));
    world.env = Some(env);
    let output = common::run_givn(world.env.as_ref().expect("legacy fixture"), &["upgrade"]);
    assert!(
        output.status.success(),
        "fixture upgrade failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[when("an LLM opens the visual migration change")]
fn llm_opens_visual_migration_change(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("visual migration fixture");
    let id = crate::steps::visual_contract_support::VISUAL_MIGRATION_CHANGE_ID;
    let proposal = std::fs::read_to_string(env.path(&format!("givn/changes/{id}/proposal.md")))
        .expect("read visual migration proposal");
    world.additional_output = Some(proposal);
}

#[given(
    "a clean checkpointed project with a synthetic release migration route to the simulated target 1.1"
)]
fn given_clean_project_with_synthetic_release_route(world: &mut GivnWorld) {
    let env = visual_legacy_project(Some(SYNTHETIC_SOURCE));
    store_upgrade_state(world, &visual_legacy_state(&env));
    world.env = Some(env);
    supply_synthetic_route(world);
}

#[given("an existing or pending release migration plan owns the upgrade")]
fn given_pending_release_migration_plan(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("synthetic release fixture");
    let id = "migrate-1-0-0-to-1-1-0";
    let dir = env.path(&format!("givn/changes/{id}"));
    std::fs::create_dir_all(&dir).expect("create pending release migration plan");
    let metadata = "schema_version: 1\nsource_version: \"1.0.0\"\ntarget_version: \"1.1.0\"\ntool_version: \"1.1.0\"\nupgrade_commit: \"fixture\"\nbundles: []\n";
    let proposal = "# Proposal: release migration\n\nExisting release plan.\n";
    std::fs::write(dir.join("migration.yaml"), metadata).expect("write release metadata");
    std::fs::write(dir.join("proposal.md"), proposal).expect("write release proposal");
    let plan_files = vec![
        ("migration.yaml".to_string(), metadata.to_string()),
        ("proposal.md".to_string(), proposal.to_string()),
    ];
    commit_fixture(env, "fixture: pending release migration plan");
    let head = head_revision(env);
    let commits = revision_count(env);
    update_upgrade_state(world, |state| {
        state.plan_files = plan_files;
        state.migration_id = Some(id.to_string());
        state.head_before = Some(head);
        state.commits_before = Some(commits);
    });
}

fn seed_malformed_metadata_fixture(world: &mut GivnWorld, bytes: &[u8]) {
    let env = common::make_init_root_without_git();
    mark_config_version(&env, "1.0.0");
    seed_user_files(&env);
    append_config(
        &env,
        "\nextensions:\n  specs:\n    - Keep fixture specs stable.\n",
    );
    let (path, _) = crate::steps::visual_contract_support::write_visual_migration_metadata_bytes(
        &env,
        "existing-change",
        bytes,
    );
    common::git_init(&env);
    let mut state = visual_legacy_state(&env);
    state.visual_metadata_path = Some(
        path.strip_prefix(env.root())
            .expect("metadata inside fixture root")
            .to_string_lossy()
            .replace('\\', "/"),
    );
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given("a clean checkpointed legacy project with malformed visual migration metadata")]
fn given_legacy_project_with_malformed_metadata(world: &mut GivnWorld) {
    seed_malformed_metadata_fixture(world, b"schema_version: [unclosed\n");
}

#[given(
    regex = r#"^a clean checkpointed legacy project with malformed visual migration metadata "([^"]+)"$"#
)]
fn given_legacy_project_with_malformed_metadata_variant(world: &mut GivnWorld, variant: String) {
    let bytes = match variant.as_str() {
        "unsupported schema_version" => {
            "schema_version: 2\nkind: visual-contract\nsource_version: \"1.0.0\"\ntarget_version: \"1.1.0\"\ntool_version: \"1.1.0\"\nupgrade_commit: \"fixture\"\n"
        }
        "wrong kind" => {
            "schema_version: 1\nkind: release\nsource_version: \"1.0.0\"\ntarget_version: \"1.1.0\"\ntool_version: \"1.1.0\"\nupgrade_commit: \"fixture\"\n"
        }
        "empty source_version" => {
            "schema_version: 1\nkind: visual-contract\nsource_version: \"\"\ntarget_version: \"1.1.0\"\ntool_version: \"1.1.0\"\nupgrade_commit: \"fixture\"\n"
        }
        other => panic!("unknown malformed metadata variant '{other}'"),
    };
    seed_malformed_metadata_fixture(world, bytes.as_bytes());
}

#[given("the malformed metadata bytes are recorded")]
fn given_malformed_metadata_bytes_recorded(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("malformed metadata fixture");
    let mut state = load_upgrade_state(world);
    let relative = state
        .visual_metadata_path
        .clone()
        .expect("malformed metadata path");
    state.recorded_files = vec![(relative.clone(), visual_file_state(env, &relative))];
    store_upgrade_state(world, &state);
}

#[given("preparing the visual migration change will fail while publishing the prepared change")]
fn given_visual_migration_publication_failure(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("legacy project fixture");
    crate::steps::visual_contract_support::fail_visual_migration_publication(env);
    update_upgrade_state(world, |state| {
        state.failure = Some("while publishing the prepared visual migration change".to_string());
    });
}

#[then("the project config identifies the current Givn version")]
fn then_config_identifies_current_version(world: &mut GivnWorld) {
    then_config_identifies_version(world, env!("CARGO_PKG_VERSION").to_string());
}

#[then(regex = r#"^the project config identifies Givn version "([^"]+)"$"#)]
fn then_config_identifies_version(world: &mut GivnWorld, version: String) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let yaml = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    let document: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&yaml).expect("parse givn/config.yaml");
    let actual = document
        .as_mapping()
        .and_then(|mapping| mapping.get("givn_config_version"))
        .and_then(|value| value.as_str());
    assert_eq!(
        actual,
        Some(version.as_str()),
        "config version mismatch: {yaml}"
    );
}

#[then("a separate prepared visual migration commit exists after the managed upgrade revision")]
fn then_separate_prepared_commit_exists(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let id = crate::steps::visual_contract_support::VISUAL_MIGRATION_CHANGE_ID;
    let prepared = head_revision(env);
    let managed = visual_parent_revision(env, &prepared).expect("prepared commit parent");
    let state = load_upgrade_state(world);
    assert_ne!(
        Some(&prepared),
        state.head_before.as_ref(),
        "the upgrade produced no prepared commit"
    );
    assert_ne!(prepared, managed, "prepared commit has no parent revision");
    let prepared_changes = visual_revision_changes(env, &prepared);
    let prepared_paths: Vec<&str> = prepared_changes
        .iter()
        .map(|(_, path)| path.as_str())
        .collect();
    assert!(
        prepared_paths
            .iter()
            .any(|path| *path == format!("givn/changes/{id}/visual-migration.yaml")),
        "prepared commit {prepared} does not carry visual-migration.yaml: {prepared_changes:?}"
    );
    assert!(
        prepared_paths
            .iter()
            .any(|path| *path == format!("givn/changes/{id}/proposal.md")),
        "prepared commit {prepared} does not carry proposal.md: {prepared_changes:?}"
    );
    assert!(
        prepared_paths
            .iter()
            .any(|path| *path == format!("givn/changes/{id}/config-lock.yaml")),
        "prepared commit {prepared} does not carry config-lock.yaml: {prepared_changes:?}"
    );
    let managed_changes = visual_revision_changes(env, &managed);
    let managed_paths: Vec<&str> = managed_changes
        .iter()
        .map(|(_, path)| path.as_str())
        .collect();
    assert!(
        managed_paths.contains(&"givn/config.yaml"),
        "managed upgrade revision {managed} does not refresh givn/config.yaml: {managed_changes:?}"
    );
    assert!(
        managed_paths
            .iter()
            .all(|path| !path.starts_with(&format!("givn/changes/{id}/"))),
        "managed upgrade revision {managed} carries the prepared change: {managed_changes:?}"
    );
    update_upgrade_state(world, |state| {
        state.managed_revision = Some(managed);
        state.visual_change_id = Some(id.to_string());
    });
}

#[then(regex = r#"^the visual migration change "([^"]+)" exists$"#)]
fn then_visual_migration_change_exists(world: &mut GivnWorld, id: String) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let dir = visual_change_directory(env, &id);
    assert!(
        dir.is_dir(),
        "visual migration change {id} does not exist at {}",
        dir.display()
    );
}

#[then(
    regex = r#"^the visual migration metadata records source version "([^"]+)", target version "([^"]+)", tool version "([^"]+)", and the managed upgrade revision$"#
)]
fn then_visual_migration_metadata_records(
    world: &mut GivnWorld,
    source: String,
    target: String,
    tool: String,
) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let id = crate::steps::visual_contract_support::VISUAL_MIGRATION_CHANGE_ID;
    let path = env.path(&format!("givn/changes/{id}/visual-migration.yaml"));
    let yaml = std::fs::read_to_string(&path).expect("read visual-migration.yaml");
    let document: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&yaml).expect("parse visual-migration.yaml");
    let get = |key: &str| {
        document
            .as_mapping()
            .and_then(|mapping| mapping.get(key))
            .expect("metadata field")
    };
    assert_eq!(get("schema_version").as_u64(), Some(1));
    assert_eq!(get("kind").as_str(), Some("visual-contract"));
    assert_eq!(get("source_version").as_str(), Some(source.as_str()));
    assert_eq!(get("target_version").as_str(), Some(target.as_str()));
    assert_eq!(get("tool_version").as_str(), Some(tool.as_str()));
    let recorded_commit = get("upgrade_commit")
        .as_str()
        .expect("upgrade_commit is a string");
    let state = load_upgrade_state(world);
    let prepared = head_revision(env);
    let managed = state
        .managed_revision
        .or_else(|| visual_parent_revision(env, &prepared))
        .expect("managed upgrade revision");
    assert_eq!(recorded_commit, managed, "{yaml}");
    assert!(
        visual_revision_changes(env, &prepared)
            .iter()
            .any(|(_, path)| path.starts_with(&format!("givn/changes/{id}/"))),
        "prepared commit does not carry the migration change"
    );
}

#[then("the prepared visual migration change has a proposal and a config lock")]
fn then_prepared_change_has_proposal_and_lock(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let id = crate::steps::visual_contract_support::VISUAL_MIGRATION_CHANGE_ID;
    let dir = visual_change_directory(env, id);
    let proposal = std::fs::read_to_string(dir.join("proposal.md")).expect("read proposal.md");
    assert!(!proposal.trim().is_empty(), "proposal.md is empty");
    assert!(
        !proposal.contains("{{"),
        "proposal.md has an unrendered placeholder:\n{proposal}"
    );
    let lock_yaml =
        std::fs::read_to_string(dir.join("config-lock.yaml")).expect("read config-lock.yaml");
    let lock: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&lock_yaml).expect("parse config-lock.yaml");
    let mapping = lock.as_mapping().expect("config lock mapping");
    assert_eq!(mapping.get("version").and_then(|v| v.as_u64()), Some(1));
    assert!(
        mapping.contains_key("addons"),
        "config lock omits addons:\n{lock_yaml}"
    );
    assert!(
        mapping.contains_key("visual-approval"),
        "config lock omits visual-approval:\n{lock_yaml}"
    );
    assert!(
        !mapping.contains_key("user-interfaces"),
        "legacy absence must omit user-interfaces from the prepared lock:\n{lock_yaml}"
    );
}

#[then(regex = r#"^no file under "([^"]+)" is created or changed$"#)]
fn then_no_file_under_is_created_or_changed(world: &mut GivnWorld, relative: String) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let state = load_upgrade_state(world);
    let current = visual_snapshot_directory(env, &relative);
    assert_eq!(
        current, state.recorded_docs_design,
        "files under {relative} were created or changed"
    );
}

#[then("no project specification, extension, or custom replacement is changed")]
fn then_no_project_spec_or_extension_changed(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("upgrade fixture");
    let state = load_upgrade_state(world);
    assert_eq!(
        snapshot_user_files(env),
        state.user_files,
        "project specifications, extensions, or custom replacements changed"
    );
}

#[then("the command does not overwrite the visual migration change or its metadata")]
fn then_visual_migration_change_not_overwritten(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("prepared project fixture");
    let id = crate::steps::visual_contract_support::VISUAL_MIGRATION_CHANGE_ID;
    let state = load_upgrade_state(world);
    let current = visual_snapshot_directory(env, &format!("givn/changes/{id}"));
    assert_eq!(
        current, state.recorded_directory,
        "the prepared visual migration change was overwritten"
    );
}

#[then("the existing proposal and metadata remain byte-for-byte unchanged")]
fn then_existing_proposal_and_metadata_unchanged(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("existing change fixture");
    let state = load_upgrade_state(world);
    assert!(
        !state.recorded_files.is_empty(),
        "no proposal or metadata bytes were recorded"
    );
    for (relative, before) in &state.recorded_files {
        let current = visual_file_state(env, relative);
        assert_eq!(
            &current, before,
            "{relative} is not byte-for-byte unchanged"
        );
    }
}

#[then("the report identifies the existing visual migration change")]
fn then_report_identifies_existing_visual_change(world: &mut GivnWorld) {
    let stdout = crate::steps::stdout(world);
    let state = load_upgrade_state(world);
    let id = state.visual_change_id.unwrap_or_else(|| {
        crate::steps::visual_contract_support::VISUAL_MIGRATION_CHANGE_ID.to_string()
    });
    assert!(stdout.contains(&id), "stdout omits {id}:\n{stdout}");
    assert!(
        stdout.contains("already exists") || stdout.contains("already prepared for migration"),
        "stdout does not identify the existing change:\n{stdout}"
    );
}

#[then("no new visual migration commit is created")]
fn then_no_new_visual_migration_commit(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("existing change fixture");
    let state = load_upgrade_state(world);
    assert_eq!(
        revision_count(env),
        state.commits_before.expect("commit count before"),
        "a new commit was created for the existing visual migration change"
    );
}

#[then(
    "it creates no tokens, screen descriptions, canonical references, or visual reference steps"
)]
fn then_prepared_change_creates_no_design_content(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("visual migration fixture");
    let id = crate::steps::visual_contract_support::VISUAL_MIGRATION_CHANGE_ID;
    for path in [
        "docs/design/tokens.json",
        "docs/design/design-system.md",
        "docs/design/screens",
    ] {
        assert!(
            !env.path(path).exists(),
            "preparation created design content at {path}"
        );
    }
    let change = visual_change_directory(env, id);
    assert!(
        !change.join("specs").exists(),
        "preparation created a project specification"
    );
    let mut files = visual_snapshot_directory(env, &format!("givn/changes/{id}"));
    files.retain(|(path, _)| path.ends_with(".feature"));
    for (path, bytes) in files {
        let content = String::from_utf8_lossy(&bytes);
        assert!(
            !content.contains("record visual reference"),
            "preparation created a visual reference step in {path}"
        );
    }
}

#[then("the release migration route and plan remain authoritative")]
fn then_release_route_and_plan_authoritative(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("synthetic release fixture");
    let state = load_upgrade_state(world);
    let id = state
        .migration_id
        .clone()
        .expect("release migration plan id");
    let stdout = crate::steps::stdout(world);
    assert!(stdout.contains(&id), "stdout omits {id}:\n{stdout}");
    assert!(
        stdout.contains("already exists") || stdout.contains("already prepared for migration"),
        "stdout does not keep the release plan authoritative:\n{stdout}"
    );
    for (name, before) in &state.plan_files {
        let actual = std::fs::read_to_string(env.path(&format!("givn/changes/{id}/{name}")))
            .expect("read release plan file");
        assert_eq!(&actual, before, "release plan file {name} changed");
    }
    let catalog = std::fs::read_to_string(env.path("givn/test-migration-catalog.yaml"))
        .expect("read catalog");
    assert!(
        catalog.contains(SYNTHETIC_ROUTE),
        "synthetic release route was not preserved:\n{catalog}"
    );
    assert!(
        env.path(".givn-test/upgrade.yaml").is_file(),
        "synthetic release route seam was removed"
    );
}

#[then("no visual migration metadata file is created")]
fn then_no_visual_migration_metadata_created(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("synthetic release fixture");
    assert_eq!(
        visual_metadata_files(env),
        Vec::<String>::new(),
        "a visual migration metadata file was created"
    );
}

#[then("no visual migration change is prepared")]
fn then_no_visual_migration_change_prepared(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("fixture");
    for root in ["givn/changes", "givn/archive"] {
        let directory = env.path(root);
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            assert!(
                !name.starts_with("migrate-visual-contract-"),
                "a visual migration change was prepared: {root}/{name}"
            );
        }
    }
}

#[then("the command exits non-zero naming the malformed visual migration metadata")]
fn then_exits_nonzero_naming_malformed_metadata(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(!output.status.success(), "upgrade unexpectedly succeeded");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("malformed visual migration metadata"),
        "stderr does not name malformed visual migration metadata:\n{stderr}"
    );
}

#[then("the malformed metadata bytes equal the recorded bytes")]
fn then_malformed_metadata_bytes_equal(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("malformed metadata fixture");
    let state = load_upgrade_state(world);
    let (relative, before) = state
        .recorded_files
        .iter()
        .find(|(path, _)| path.ends_with("visual-migration.yaml"))
        .expect("recorded malformed metadata");
    let recorded = before.as_deref().expect("malformed metadata bytes");
    let current = std::fs::read(env.path(relative)).expect("read malformed metadata");
    assert_eq!(current, recorded, "{relative} bytes changed");
}

#[then("no new visual migration change is prepared")]
fn then_no_new_visual_migration_change_prepared(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("malformed metadata fixture");
    let id = crate::steps::visual_contract_support::VISUAL_MIGRATION_CHANGE_ID;
    assert!(
        !visual_change_directory(env, id).exists(),
        "a new visual migration change was prepared"
    );
}

#[then("the command exits nonzero and names the failed visual migration preparation operation")]
fn then_exits_nonzero_naming_failed_visual_preparation(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(!output.status.success(), "upgrade unexpectedly succeeded");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Visual migration preparation failed"),
        "stderr does not name the failed visual migration preparation:\n{stderr}"
    );
    assert!(
        stderr.contains("publish the prepared visual migration change")
            || stderr.contains("commit the prepared visual migration change"),
        "stderr does not name the failed preparation operation:\n{stderr}"
    );
}

#[then("the report identifies the managed upgrade revision already published")]
fn then_report_identifies_managed_revision(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("failure fixture");
    let state = load_upgrade_state(world);
    let head = head_revision(env);
    assert_ne!(
        Some(&head),
        state.head_before.as_ref(),
        "the managed upgrade revision was not published before the failure"
    );
    let stderr = crate::steps::stderr(world);
    assert!(
        stderr.contains("managed upgrade revision:"),
        "report omits the managed upgrade revision label:\n{stderr}"
    );
    assert!(
        stderr.contains(&head),
        "report omits published managed revision {head}:\n{stderr}"
    );
}

#[then("the report identifies any partial change files and pending work")]
fn then_report_identifies_partial_files_and_pending_work(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("failure fixture");
    let id = crate::steps::visual_contract_support::VISUAL_MIGRATION_CHANGE_ID;
    let stderr = crate::steps::stderr(world);
    assert!(
        stderr.contains("partial change files:"),
        "report omits partial change files:\n{stderr}"
    );
    assert!(
        stderr.contains("pending work:"),
        "report omits pending work:\n{stderr}"
    );
    for file in ["visual-migration.yaml", "proposal.md", "config-lock.yaml"] {
        assert!(
            visual_change_directory(env, id).join(file).is_file(),
            "partial change file {file} is missing"
        );
        assert!(
            stderr.contains(file),
            "report omits partial change file {file}:\n{stderr}"
        );
    }
    assert!(
        stderr.contains(id),
        "report omits pending change id {id}:\n{stderr}"
    );
}

#[then("recovery offers operator restoration or fix-forward from the checkpoint")]
fn then_recovery_offers_restoration_or_fix_forward(world: &mut GivnWorld) {
    let state = load_upgrade_state(world);
    let checkpoint = state.head_before.expect("checkpoint revision");
    let stderr = crate::steps::stderr(world);
    assert!(
        stderr.contains("checkpoint:"),
        "report omits checkpoint:\n{stderr}"
    );
    assert!(
        stderr.contains(&checkpoint),
        "report omits checkpoint revision {checkpoint}:\n{stderr}"
    );
    assert!(
        stderr.contains("restore from checkpoint") || stderr.contains("fix forward"),
        "report omits operator recovery:\n{stderr}"
    );
}

#[then("no automatic reset, clean, or complete rollback is performed")]
fn then_no_automatic_reset_or_complete_rollback(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("failure fixture");
    let state = load_upgrade_state(world);
    let head = head_revision(env);
    assert_ne!(
        Some(&head),
        state.head_before.as_ref(),
        "the managed upgrade revision was reset"
    );
    let id = crate::steps::visual_contract_support::VISUAL_MIGRATION_CHANGE_ID;
    assert!(
        visual_change_directory(env, id).is_dir(),
        "the partial prepared change was cleaned"
    );
    let stderr = crate::steps::stderr(world);
    assert!(
        stderr.contains("no automatic reset"),
        "report does not disclaim automatic reset:\n{stderr}"
    );
    assert!(
        stderr.contains("no complete rollback"),
        "report does not disclaim complete rollback:\n{stderr}"
    );
}

// --- Declared-project upgrade preservation and advisories ------------------

/// A declared-project fixture root with the shared user-owned files and a
/// project extension, not yet committed to version control.
fn visual_declared_project_root() -> common::TestEnv {
    let env = common::make_init_root_without_git();
    seed_user_files(&env);
    append_config(
        &env,
        "\nextensions:\n  specs:\n    - Keep fixture specs stable.\n",
    );
    env
}

#[given("a clean checkpointed declared web project with project-authored visual contract files")]
fn given_declared_web_project_with_visual_contract_files(world: &mut GivnWorld) {
    let env = visual_declared_project_root();
    let recorded =
        crate::steps::visual_contract_support::write_declared_web_visual_contract_files(&env);
    common::git_init(&env);
    let mut state = visual_legacy_state(&env);
    state.recorded_files = recorded
        .into_iter()
        .map(|(path, bytes)| (path, Some(bytes)))
        .collect();
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given(
    "a clean checkpointed declared web project with ise effective and a project-edited Ise configuration lacking \"docs/design/**\" in keep"
)]
fn given_declared_web_project_with_unretained_design(world: &mut GivnWorld) {
    let env = visual_declared_project_root();
    crate::steps::visual_contract_support::write_declared_web_visual_contract_files(&env);
    set_addon_flag(&env, "ise", true);
    write_ise_config(&env, EDITED_ISE_CONFIG_DECLARING_GUIDANCE);
    common::git_init(&env);
    let state = visual_legacy_state(&env);
    world.ise_config.recorded = Some(EDITED_ISE_CONFIG_DECLARING_GUIDANCE.to_string());
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given(
    "a clean checkpointed declared web project with ise effective and a project-edited Ise configuration retaining \"docs/design/**\""
)]
fn given_declared_web_project_with_retained_design(world: &mut GivnWorld) {
    let env = visual_declared_project_root();
    crate::steps::visual_contract_support::write_declared_web_visual_contract_files(&env);
    set_addon_flag(&env, "ise", true);
    write_ise_config(&env, EDITED_ISE_CONFIG_RETAINING_DESIGN);
    common::git_init(&env);
    let state = visual_legacy_state(&env);
    world.ise_config.recorded = Some(EDITED_ISE_CONFIG_RETAINING_DESIGN.to_string());
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given(
    "a clean checkpointed declared web project with ise effective, no durable visual files, and an Ise configuration lacking \"docs/design/**\" in keep"
)]
fn given_declared_web_project_with_no_visual_files_unretained(world: &mut GivnWorld) {
    let env = visual_declared_project_root();
    crate::steps::visual_contract_support::replace_config_declaration(
        &env,
        "user-interfaces: [web]",
    );
    set_addon_flag(&env, "ise", true);
    write_ise_config(&env, EDITED_ISE_CONFIG_DECLARING_GUIDANCE);
    common::git_init(&env);
    let state = visual_legacy_state(&env);
    world.ise_config.recorded = Some(EDITED_ISE_CONFIG_DECLARING_GUIDANCE.to_string());
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given(
    "a clean checkpointed declared web project with ise effective and an unreadable Ise configuration"
)]
fn given_declared_web_project_with_unreadable_ise(world: &mut GivnWorld) {
    let env = visual_declared_project_root();
    crate::steps::visual_contract_support::write_declared_web_visual_contract_files(&env);
    set_addon_flag(&env, "ise", true);
    write_ise_config(&env, UNREADABLE_ISE_CONFIG);
    common::git_init(&env);
    let state = visual_legacy_state(&env);
    world.ise_config.recorded = Some(UNREADABLE_ISE_CONFIG.to_string());
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given("a clean checkpointed declared web project without \"docs/design/tokens.json\"")]
fn given_declared_web_project_without_tokens(world: &mut GivnWorld) {
    let env = visual_declared_project_root();
    crate::steps::visual_contract_support::replace_config_declaration(
        &env,
        "user-interfaces: [web]",
    );
    assert!(
        !env.path("docs/design/tokens.json").exists(),
        "the fixture must not carry docs/design/tokens.json"
    );
    common::git_init(&env);
    let state = visual_legacy_state(&env);
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given(
    regex = r#"^a clean checkpointed project declaring `user-interfaces: \[([^\]]+)\]` with configuration version "([^"]+)"$"#
)]
fn given_clean_checkpointed_project_declaring_user_interfaces(
    world: &mut GivnWorld,
    interface: String,
    version: String,
) {
    let env = visual_declared_project_root();
    crate::steps::visual_contract_support::replace_config_declaration(
        &env,
        &format!("user-interfaces: [{interface}]"),
    );
    mark_config_version(&env, &version);
    common::git_init(&env);
    let state = visual_legacy_state(&env);
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[given("the Ise configuration bytes are recorded")]
fn given_ise_configuration_bytes_recorded(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("declared web fixture");
    let content = std::fs::read_to_string(env.path(ISE_CONFIG_PATH))
        .expect("read the Ise configuration bytes");
    world.ise_config.recorded = Some(content);
}

#[given("the project-owned files are recorded")]
fn given_project_owned_files_recorded(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("declared project fixture");
    let mut state = load_upgrade_state(world);
    state.recorded_files = USER_FILE_PATHS
        .iter()
        .map(|path| {
            (
                path.to_string(),
                Some(std::fs::read(env.path(path)).expect("read project-owned file")),
            )
        })
        .collect();
    state.recorded_directory = visual_snapshot_directory(env, "docs/design");
    store_upgrade_state(world, &state);
}

#[then(
    "every project-authored token, design-system, screen-description, and canonical-reference file is byte-for-byte unchanged"
)]
fn then_project_authored_visual_files_unchanged(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("declared web fixture");
    let state = load_upgrade_state(world);
    assert!(
        !state.recorded_files.is_empty(),
        "no project-authored visual contract bytes were recorded"
    );
    for (relative, before) in &state.recorded_files {
        let current = visual_file_state(env, relative);
        assert_eq!(
            &current, before,
            "{relative} is not byte-for-byte unchanged"
        );
    }
}

#[then(regex = r#"^the upgrade revision carries no diff for any file under "([^"]+)"$"#)]
fn then_upgrade_revision_carries_no_diff_under(world: &mut GivnWorld, prefix: String) {
    let env = world.env.as_ref().expect("declared web fixture");
    let state = load_upgrade_state(world);
    let head = head_revision(env);
    assert_ne!(
        Some(&head),
        state.head_before.as_ref(),
        "the upgrade produced no managed revision"
    );
    let prefix_with_slash = format!("{prefix}/");
    let offending: Vec<(String, String)> = latest_revision_changes(env)
        .into_iter()
        .filter(|(_, path)| path == &prefix || path.starts_with(&prefix_with_slash))
        .collect();
    assert!(
        offending.is_empty(),
        "the upgrade revision carries a diff under {prefix}: {offending:?}"
    );
}

#[then("no screen description is created")]
fn then_no_screen_description_created(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("declared web fixture");
    let screens = env.path("docs/design/screens");
    let mut descriptions = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&screens) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && path.extension().and_then(|extension| extension.to_str()) == Some("md")
            {
                descriptions.push(path);
            }
        }
    }
    assert!(
        descriptions.is_empty(),
        "screen descriptions were created: {descriptions:?}"
    );
}

#[then(regex = r#"^no file under "([^"]+)" is created$"#)]
fn then_no_file_under_is_created(world: &mut GivnWorld, relative: String) {
    let env = world.env.as_ref().expect("declared project fixture");
    let state = load_upgrade_state(world);
    let current = visual_snapshot_directory(env, &relative);
    assert_eq!(
        current, state.recorded_directory,
        "files under {relative} were created"
    );
}

#[then("the project-owned files are byte-for-byte unchanged")]
fn then_project_owned_files_unchanged(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("declared project fixture");
    let state = load_upgrade_state(world);
    assert!(
        !state.recorded_files.is_empty(),
        "no project-owned files were recorded"
    );
    for (relative, before) in &state.recorded_files {
        let current = visual_file_state(env, relative);
        assert_eq!(
            &current, before,
            "{relative} is not byte-for-byte unchanged"
        );
    }
}

#[given("a clean checkpointed project using local-only rules and a current-version configuration")]
fn given_local_only_checkpointed_current_project(world: &mut GivnWorld) {
    let env = common::make_init_root_without_git();
    seed_user_files(&env);
    common::git_init(&env);
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    let state = UpgradeState {
        head_before: Some(head_revision(&env)),
        commits_before: Some(revision_count(&env)),
        config_before: Some(config),
        user_files: snapshot_user_files(&env),
        ..UpgradeState::default()
    };
    store_upgrade_state(world, &state);
    world.env = Some(env);
}

#[then(regex = r#"^the upgrade revision carries no diff for the path "([^"]+)"$"#)]
fn then_upgrade_revision_carries_no_diff_for_path(world: &mut GivnWorld, path: String) {
    let env = world.env.as_ref().expect("declared web fixture");
    let state = load_upgrade_state(world);
    let head = head_revision(env);
    assert_ne!(
        Some(&head),
        state.head_before.as_ref(),
        "the upgrade produced no managed revision"
    );
    let changes = latest_revision_changes(env);
    assert!(
        !changes.iter().any(|(_, changed)| changed == &path),
        "the upgrade revision carries a diff for {path}: {changes:?}"
    );
}
