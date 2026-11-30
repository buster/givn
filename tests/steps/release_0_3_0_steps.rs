//! Regular step definitions for the 0.3.0 release and migration contract.

use crate::steps::GivnWorld;
use cucumber::{given, then, when};

#[given("the Givn release metadata")]
fn release_metadata(_world: &mut GivnWorld) {
    assert!(!env!("CARGO_PKG_VERSION").is_empty());
}

#[when("a consumer asks for the Givn version")]
fn asks_for_version(world: &mut GivnWorld) {
    let output = crate::common::run_givn(&crate::common::make_bare_root(), &["--version"]);
    world.last_output = Some(output);
}

#[then("the reported version matches the package version")]
fn reported_version(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(output.status.success(), "version command failed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(env!("CARGO_PKG_VERSION")),
        "expected package version {:?}, got {stdout:?}",
        env!("CARGO_PKG_VERSION")
    );
}

#[given("the Cargo feature metadata for the Givn release")]
fn cargo_feature_metadata(_world: &mut GivnWorld) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    assert!(path.exists(), "Cargo.toml is missing");
}

#[when("a maintainer inspects the default Cargo installation features")]
fn inspect_default_cargo_features(world: &mut GivnWorld) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = std::process::Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(root)
        .output()
        .expect("run cargo metadata");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    world.additional_output = Some(String::from_utf8(output.stdout).expect("metadata is UTF-8"));
}

#[then("the default feature set is empty")]
fn default_feature_set_is_empty(world: &mut GivnWorld) {
    let metadata = world.additional_output.as_deref().expect("Cargo metadata");
    let document: serde_json::Value = serde_json::from_str(metadata).expect("parse Cargo metadata");
    let package = document["packages"]
        .as_array()
        .and_then(|packages| packages.iter().find(|package| package["name"] == "givn"))
        .expect("givn package metadata");
    let default_features = package["features"]["default"]
        .as_array()
        .expect("default feature list");
    assert!(
        default_features.is_empty(),
        "default features must be empty, got {default_features:?}"
    );
}

#[then("no optional model features are declared")]
fn no_optional_model_features_declared(world: &mut GivnWorld) {
    let metadata = world.additional_output.as_deref().expect("Cargo metadata");
    let document: serde_json::Value = serde_json::from_str(metadata).expect("parse Cargo metadata");
    let package = document["packages"]
        .as_array()
        .and_then(|packages| packages.iter().find(|package| package["name"] == "givn"))
        .expect("givn package metadata");
    let features = package["features"]
        .as_object()
        .expect("feature declarations must exist");
    let optional: Vec<&String> = features
        .keys()
        .filter(|feature| feature.as_str() != "default")
        .collect();
    assert!(
        optional.is_empty(),
        "no optional features may be declared, got {optional:?}"
    );
}

#[given("the Givn 0.3.0 release files")]
fn release_files(_world: &mut GivnWorld) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(root.join("Cargo.toml").exists());
    assert!(root.join("README.md").exists());
}

#[when("a maintainer reads the changelog")]
fn reads_changelog(world: &mut GivnWorld) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("CHANGELOG.md");
    world.additional_output = Some(std::fs::read_to_string(path).expect("read CHANGELOG.md"));
}

#[then("it contains the user-visible changes from the stacked release")]
fn changelog_contains_stack_scope(world: &mut GivnWorld) {
    let changelog = world
        .additional_output
        .as_deref()
        .expect("changelog content");
    for marker in ["0.3.0", "semantic", "Arc42", "overlap"] {
        assert!(changelog.contains(marker), "changelog lacks {marker:?}");
    }
}

#[then("it contains the 0.2.0 to 0.3.0 migration entry point")]
fn changelog_contains_migration_entry(world: &mut GivnWorld) {
    let changelog = world
        .additional_output
        .as_deref()
        .expect("changelog content");
    assert!(changelog.contains("0.2.0-to-0.3.0"), "{changelog}");
}

#[given("the 0.7.0 to 0.8.0 migration guide")]
fn migration_guide(_world: &mut GivnWorld) {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/migrations/0.7.0-to-0.8.0.md");
    assert!(path.exists(), "migration guide is missing");
}

#[when("an LLM reads the guide from a project using Givn")]
fn llm_reads_guide(world: &mut GivnWorld) {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/migrations/0.7.0-to-0.8.0.md");
    world.additional_output = Some(std::fs::read_to_string(path).expect("read migration guide"));
}

#[then("it finds ordered prompts that begin with inventory and end with validation and archive")]
fn guide_has_ordered_prompts(world: &mut GivnWorld) {
    let guide = world.additional_output.as_deref().expect("guide content");
    let headings = [
        "### Prompt 1 — Inventory the use-case model",
        "### Prompt 2 — Inventory personas",
        "### Prompt 3 — Re-qualify ADRs",
        "### Prompt 4 — Inventory the smaller adoptions",
        "### Prompt 5 — Inventory ejected overrides",
        "### Prompt 6 — Validate and archive",
    ];
    let mut previous = 0;
    for heading in headings {
        let position = guide
            .find(heading)
            .unwrap_or_else(|| panic!("missing {heading}"));
        assert!(position >= previous, "prompt order changed at {heading}");
        previous = position;
    }
    assert!(
        !guide.contains("### Prompt 7"),
        "prompts must end at 6, {guide}"
    );
}

#[then("the guide requires the LLM to inspect the project before editing it")]
fn guide_requires_inspection_before_editing(world: &mut GivnWorld) {
    let guide = world.additional_output.as_deref().expect("guide content");
    assert!(
        guide.contains("The LLM must inspect the project before editing it"),
        "{guide}"
    );
}

#[then("the guide keeps corpus repairs out of the maintenance change")]
fn guide_keeps_corpus_repairs_out(world: &mut GivnWorld) {
    let guide = world.additional_output.as_deref().expect("guide content");
    assert!(
        guide
            .contains("The maintenance change is the **inventory and plan**, not the repair site."),
        "{guide}"
    );
    // Prompt-level sentences are wrapped across blockquote continuation
    // lines; join them before matching.
    let joined = guide.replace("\n> ", " ");
    assert!(
        joined.contains("Do not edit the corpus in this change."),
        "{guide}"
    );
    assert!(
        joined.contains(
            "Confirm this change edited no corpus artifact except the term collision-check cells"
        ),
        "{guide}"
    );
}

#[given("the embedded Givn migration catalog")]
fn embedded_migration_catalog(_world: &mut GivnWorld) {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/migrations/catalog.yaml");
    assert!(path.exists(), "migration catalog is missing");
}

#[when("a maintainer inspects the migration catalog")]
fn inspect_migration_catalog(world: &mut GivnWorld) {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/migrations/catalog.yaml");
    world.additional_output = Some(std::fs::read_to_string(path).expect("read migration catalog"));
}

#[then("it declares a catalog schema and migration bundle entries")]
fn catalog_declares_schema_and_bundles(world: &mut GivnWorld) {
    let catalog = world.additional_output.as_deref().expect("catalog content");
    let parsed: serde_yaml_ng::Value = serde_yaml_ng::from_str(catalog).expect("valid catalog");
    assert!(parsed.get("schema_version").is_some(), "{catalog}");
    assert!(parsed["migrations"].as_sequence().is_some(), "{catalog}");
    assert!(
        !parsed["migrations"].as_sequence().unwrap().is_empty(),
        "{catalog}"
    );
}

#[then("every migration bundle has a source, target, order, proposal asset, and design asset")]
fn catalog_bundles_are_complete(world: &mut GivnWorld) {
    let catalog = world.additional_output.as_deref().expect("catalog content");
    let parsed: serde_yaml_ng::Value = serde_yaml_ng::from_str(catalog).expect("valid catalog");
    for bundle in parsed["migrations"]
        .as_sequence()
        .expect("migration bundles")
    {
        for field in [
            "source_version",
            "target_version",
            "order",
            "proposal_asset",
            "design_asset",
        ] {
            assert!(
                bundle.get(field).is_some(),
                "bundle lacks {field}: {bundle:?}"
            );
        }
    }
}

#[given("an automatically created current-version migration change")]
fn automatic_migration_change(world: &mut GivnWorld) {
    // The fixture records 0.7.0, the oldest declared migration source: a
    // project below the route floor receives no migration plan at all.
    let env = git_project_at_0_7_0();
    let output = crate::common::run_givn(&env, &["upgrade"]);
    assert!(
        output.status.success(),
        "upgrade failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    world.env = Some(env);
}

#[given(regex = r#"^a Givn 0.7.0 project with an existing "([^"]+)" change$"#)]
fn existing_migration_project_at_0_7_0(world: &mut GivnWorld, id: String) {
    // The pre-created migrate-* change is respected whatever its version suffix.
    assert!(id.starts_with("migrate-"), "{id}");
    let env = git_project_at_0_7_0();
    let migration = env.path(&format!("givn/changes/{id}"));
    std::fs::create_dir_all(&migration).expect("create existing migration plan");
    // The upgrade dedup detection keys on migration.yaml — the fixture's
    // pre-existing plan carries one so it is recognised as pending.
    std::fs::write(
        migration.join("migration.yaml"),
        "schema_version: 1\nsource_version: \"0.7.0\"\ntarget_version: \"0.8.0\"\n",
    )
    .expect("write existing migration metadata");
    let proposal = "# Existing migration proposal\nkeep this proposal\n";
    let design = "# Existing migration design\nkeep this design\n";
    std::fs::write(migration.join("proposal.md"), proposal).expect("write existing proposal");
    std::fs::write(migration.join("design.md"), design).expect("write existing design");
    world.additional_output = Some(format!("{proposal}---\n{design}"));
    world.env = Some(env);
}

#[when("an LLM opens the migration change")]
fn llm_opens_migration_change(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("migration project fixture");
    let id = find_migration_change_id(env);
    let design = std::fs::read_to_string(env.path(&format!("givn/changes/{id}/design.md")))
        .expect("read migration design");
    world.additional_output = Some(design);
}

#[then("the change asks for project-specific task derivation")]
fn change_asks_for_tasks(world: &mut GivnWorld) {
    let design = world
        .additional_output
        .as_deref()
        .expect("migration design");
    assert!(design.contains("project-specific"), "{design}");
    assert!(design.contains("derive tasks"), "{design}");
}

#[then("it does not contain a fabricated design-review pass")]
fn no_fabricated_design_review(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("migration project fixture");
    let design = world
        .additional_output
        .as_deref()
        .expect("migration design");
    assert!(
        !design
            .lines()
            .any(|line| line.trim() == "DESIGN-REVIEW: PASS")
    );
    assert!(
        !env.path(&format!(
            "givn/changes/{}/design-review.md",
            find_migration_change_id(env)
        ))
        .exists()
    );
}

#[then("it does not contain a fabricated implementation commit")]
fn no_fabricated_implementation_commit(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("migration project fixture");
    let design = world
        .additional_output
        .as_deref()
        .expect("migration design");
    assert!(!design.contains("IMPLEMENTATION COMMIT:"));
    assert!(
        !env.path(&format!(
            "givn/changes/{}/tasks.md",
            find_migration_change_id(env)
        ))
        .exists()
    );
}

#[then("the normal Givn review and archive gates remain required")]
fn normal_gates_remain_required(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("migration project fixture");
    let output =
        crate::common::run_givn(env, &["status", "--change", &find_migration_change_id(env)]);
    assert!(output.status.success());
    let status = String::from_utf8_lossy(&output.stdout);
    assert!(status.contains("design-review"), "{status}");
    assert!(status.contains("tasks"), "{status}");
    assert!(status.contains("review"), "{status}");
}

// --- Retired engine command surface -----------------------------------------

#[given("an installed Givn binary")]
fn installed_givn_binary(_world: &mut GivnWorld) {
    let bin = std::path::Path::new(env!("CARGO_BIN_EXE_givn"));
    assert!(bin.exists(), "the compiled Givn binary is missing");
}

#[when("the consumer invokes the retired `givn spec index` command")]
fn consumer_runs_spec_index(world: &mut GivnWorld) {
    let root = crate::common::make_init_root();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_givn"))
        .args(["spec", "index"])
        .current_dir(root.root())
        .output()
        .expect("spawn givn spec index");
    world.last_output = Some(output);
}

#[then(expr = "the error reports \"spec index\" is not an available command")]
fn retired_command_error_names_it(world: &mut GivnWorld) {
    let output = world.last_output.as_ref().expect("a command was not run");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unrecognized subcommand"), "{stderr}");
    assert!(stderr.contains("'index'"), "{stderr}");
}

#[then("the error output stays free of \"embedding\" and \"download\" wording")]
fn retired_command_error_is_engine_free(world: &mut GivnWorld) {
    let output = world.last_output.as_ref().expect("a command was not run");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("embedding"), "{stderr}");
    assert!(!stderr.contains("download"), "{stderr}");
}

#[when("the consumer invokes the retired `givn rewrite-history` command")]
fn consumer_runs_rewrite_history(world: &mut GivnWorld) {
    let root = crate::common::make_init_root();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_givn"))
        .args(["rewrite-history"])
        .current_dir(root.root())
        .output()
        .expect("spawn givn rewrite-history");
    world.last_output = Some(output);
}

#[then(expr = "the error reports \"rewrite-history\" is not an available command")]
fn rewrite_history_error_names_it(world: &mut GivnWorld) {
    let output = world.last_output.as_ref().expect("a command was not run");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unrecognized subcommand"), "{stderr}");
    assert!(stderr.contains("'rewrite-history'"), "{stderr}");
}

/// The tier's own 0.7.0 project fixture; the @e2e copy lives in the package.
pub(crate) fn git_project_at_0_7_0() -> crate::common::TestEnv {
    git_project_with_version("0.7.0")
}

fn git_project_with_version(version: &str) -> crate::common::TestEnv {
    let env = crate::common::make_bare_root();
    let init = crate::common::run_givn_with_stdin(
        &env,
        &["init", "--no-addons", "--agents", "opencode"],
        "",
    );
    assert!(
        init.status.success(),
        "fixture init failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );

    let config_path = env.path("givn/config.yaml");
    let config = std::fs::read_to_string(&config_path).expect("read fixture config");
    std::fs::write(
        &config_path,
        config.replace(
            &format!("givn_config_version: \"{}\"", env!("CARGO_PKG_VERSION")),
            &format!("givn_config_version: \"{version}\""),
        ),
    )
    .expect("write legacy fixture config");

    let generated_skill = env.path(".opencode/skills/givn-spec/SKILL.md");
    let mut skill = std::fs::read_to_string(&generated_skill).expect("read generated skill");
    skill.push_str("\nlegacy generated marker\n");
    std::fs::write(generated_skill, skill).expect("mark generated skill as legacy");

    crate::common::write_commands_yaml(
        &env.path("givn/commands.yaml"),
        "verify:\n  command: \"./emit-result.sh regular\"\n  e2e_command: \"\"\n",
    );
    std::fs::write(
        env.path(".gitignore"),
        ".opencode/\nAGENTS.md\ngivn/history/\n",
    )
    .expect("ignore generated agent files and the development record");

    crate::common::git(&env, &["init"]);
    crate::common::git(&env, &["config", "user.name", "Givn Migration Test"]);
    crate::common::git(
        &env,
        &["config", "user.email", "givn-migration@example.test"],
    );
    crate::common::git(&env, &["add", "--all"]);
    let commit = crate::common::git(
        &env,
        &["commit", "-m", &format!("fixture: Givn {version} project")],
    );
    assert!(
        commit.status.success(),
        "fixture commit failed: {}",
        String::from_utf8_lossy(&commit.stderr)
    );

    env
}

/// The migration change the upgrade created in the fixture.
fn find_migration_change_id(env: &crate::common::TestEnv) -> String {
    let changes = env.path("givn/changes");
    let mut ids: Vec<String> = std::fs::read_dir(&changes)
        .expect("read fixture changes")
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
        .filter(|name| name.starts_with("migrate-"))
        .collect();
    ids.sort();
    ids.pop().expect("the upgrade created a migration change")
}

#[when("the consumer invokes `givn upgrade` for migration")]
fn consumer_runs_upgrade(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("legacy project fixture");
    world.last_output = Some(crate::common::run_givn(env, &["upgrade"]));
}

#[when("the consumer runs `givn upgrade` again")]
fn consumer_runs_upgrade_again(world: &mut GivnWorld) {
    consumer_runs_upgrade(world);
}

fn git(env: &crate::common::TestEnv, args: &[&str]) -> std::process::Output {
    std::process::Command::new("git")
        .args(args)
        .current_dir(env.root())
        .output()
        .expect("run git fixture command")
}

fn git_stdout(env: &crate::common::TestEnv, args: &[&str]) -> String {
    let output = git(env, args);
    assert!(
        output.status.success(),
        "git command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[then("the command fails before changing project files")]
fn command_fails_before_file_changes(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(!output.status.success(), "upgrade unexpectedly succeeded");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("clean checkout")
            || stderr.contains("requires a Git repository")
            || stderr.contains("version-controlled project"),
        "{stderr}"
    );
    let env = world.env.as_ref().expect("dirty project fixture");
    let expected = world.additional_output.as_deref().expect("config snapshot");
    let actual = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    assert_eq!(
        actual, expected,
        "config changed before dirty-worktree rejection"
    );
}

#[then("the command does not overwrite the migration change")]
fn migration_not_overwritten(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("prepared project fixture");
    let actual = {
        let id = find_migration_change_id(env);
        std::fs::read_to_string(env.path(&format!("givn/changes/{id}")).join("design.md"))
    }
    .expect("read migration design");
    let expected = world
        .additional_output
        .as_deref()
        .expect("prepared migration snapshot")
        .split_once("\n---DESIGN---\n")
        .expect("design snapshot separator")
        .1;
    assert_eq!(actual, expected);
}

#[then("no second migration commit is created")]
fn no_second_migration_commit(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("prepared project fixture");
    let before = world
        .additional_output
        .as_deref()
        .expect("prepared migration snapshot")
        .split_once('\n')
        .expect("commit count snapshot")
        .0;
    let after = git_stdout(env, &["rev-list", "--count", "HEAD"]);
    assert_eq!(after.trim(), before.trim());
}

#[then("the command reports that the project is already prepared for migration")]
fn already_prepared_report(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("already prepared for migration"));
}
