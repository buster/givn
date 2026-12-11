//! Step definitions for the `serve-extended-rules` capability.
//!
//! Step bindings are added scenario by scenario at RED; this module exists so
//! the capability owns exactly one step file (never one shared file). The
//! shared served-instruction content step and the `served_instruction` helper
//! live here.

use std::fs;
use std::process::Output;

use cucumber::{given, then, when};

use crate::common;
use crate::steps::GivnWorld;

/// Instruction ids that are manifest artifacts and therefore need a change
/// context when served. Policy and step ids resolve without one.
const MANIFEST_ARTIFACT_IDS: [&str; 6] = [
    "proposal",
    "specs",
    "design",
    "design-review",
    "tasks",
    "review",
];

/// The fixture's single active change id, when exactly one exists.
fn single_active_change(env: &common::TestEnv) -> Option<String> {
    let dir = env.path("givn/changes");
    let mut ids: Vec<String> = std::fs::read_dir(&dir)
        .ok()?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            if entry.path().is_dir() {
                Some(entry.file_name().to_string_lossy().into_owned())
            } else {
                None
            }
        })
        .collect();
    ids.sort();
    (ids.len() == 1).then(|| ids.remove(0))
}

/// The fixture's single active change id, requiring exactly one.
fn active_change_id(env: &common::TestEnv) -> String {
    single_active_change(env).unwrap_or_else(|| {
        panic!(
            "expected exactly one active change in the fixture under {}",
            env.path("givn/changes").display()
        )
    })
}

/// Run `givn instructions <id>` in the fixture and return its stdout. Manifest
/// artifact ids get a `--change` context: the fixture's single active change
/// when one exists, otherwise the requested id itself — artifact instructions
/// are not change-specific and the CLI validates the context by shape, which
/// the no-change sync fixtures (the all-targets fixture) rely on.
pub(crate) fn served_instruction(env: &common::TestEnv, id: &str) -> String {
    let mut args = vec!["instructions", id];
    let change;
    if MANIFEST_ARTIFACT_IDS.contains(&id) {
        change = single_active_change(env).unwrap_or_else(|| id.to_string());
        args.push("--change");
        args.push(change.as_str());
    }
    let output = common::run_givn(env, &args);
    assert!(
        output.status.success(),
        "givn instructions {id} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Run `givn instructions <id> --change <change>` against a fixture, creating
/// the `guidance-amendments` change when the synced fixture has none. Manifest
/// artifact instructions need a real change context.
pub(crate) fn request_change_guidance(env: &common::TestEnv, id: &str) -> Output {
    let change = match single_active_change(env) {
        Some(change) => change,
        None => {
            let output = common::run_givn(env, &["new", "guidance-amendments"]);
            assert!(
                output.status.success(),
                "create the guidance fixture change failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            "guidance-amendments".to_string()
        }
    };
    common::run_givn(env, &["instructions", id, "--change", &change])
}

/// The default fixture for the ideation guidance scenarios: a Givn project
/// with every addon enabled, so the addon-gated instruction fragments render.
#[given("a Givn project")]
fn givn_project(world: &mut GivnWorld) {
    world.env = Some(common::make_init_root());
}

#[then(regex = r#"^the served ([a-z-]+) instruction contains "([^"]+)"$"#)]
fn served_instruction_contains(world: &mut GivnWorld, id: String, text: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = served_instruction(env, &id);
    assert!(
        content.contains(&text),
        "the served {id} instruction is missing {text:?}: {content}"
    );
}

#[then(regex = r#"^the served ([a-z-]+) instruction does not contain "([^"]+)"$"#)]
fn served_instruction_does_not_contain(world: &mut GivnWorld, id: String, text: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = served_instruction(env, &id);
    assert!(
        !content.contains(&text),
        "the served {id} instruction must not contain {text:?}: {content}"
    );
}

// --- serve-extended-rules: extension recording and ordering assertions ------

/// Default rule the recording fixture writes for the proposal instruction.
pub(crate) const RECORDED_EXTENSION_RULE: &str = "Keep proposals under 500 words";

/// The built-in release-note rule of the proposal instruction: the marker the
/// contradiction scenario asserts beside the project's rule.
pub(crate) const BUILTIN_RELEASE_NOTE_RULE: &str =
    "carries the release note as its message subject";

/// Record the built-in served content of `id` before an extension exists, for
/// the ordering assertions.
pub(crate) fn record_builtin_content(env: &common::TestEnv, id: &str, content: &[u8]) {
    let dir = extension_fixture_dir(env).join("builtin");
    fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("create {}: {error}", dir.display()));
    fs::write(dir.join(id), content)
        .unwrap_or_else(|error| panic!("record the built-in content of {id}: {error}"));
}

/// The recorded built-in served content of `id`.
pub(crate) fn recorded_builtin_content(env: &common::TestEnv, id: &str) -> String {
    let path = extension_fixture_dir(env).join("builtin").join(id);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("no built-in content recorded for {id}: {error}"))
}

/// The `## Project extension` section of a served content, panicking when the
/// section is absent (the shared helper used by the serving assertions).
pub(crate) fn marked_extension_section<'a>(id: &str, content: &'a str) -> (&'a str, usize) {
    let at = content.find(EXTENSION_SECTION_MARKER).unwrap_or_else(|| {
        panic!("the served {id} content carries no marked extension section: {content}")
    });
    (&content[at..], at)
}

/// The exact bytes of the extension block a recording step wrote, for the
/// byte-for-byte preservation comparison across an upgrade.
pub(crate) fn record_extension_block(env: &common::TestEnv, block: &str) {
    let dir = extension_fixture_dir(env);
    fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("create {}: {error}", dir.display()));
    fs::write(dir.join("extension-block"), block).expect("record the extension block");
}

/// The recorded extension block bytes.
pub(crate) fn recorded_extension_block(env: &common::TestEnv) -> String {
    let path = extension_fixture_dir(env).join("extension-block");
    fs::read_to_string(&path).expect("the fixture recorded the extension block")
}

/// The active `extensions:` block of the project's config as text.
pub(crate) fn config_extension_block(env: &common::TestEnv) -> String {
    let config = fs::read_to_string(env.path("givn/config.yaml")).expect("read givn/config.yaml");
    let mut block: Vec<&str> = Vec::new();
    let mut inside = false;
    for line in config.lines() {
        if !inside {
            if line == "extensions:" {
                inside = true;
                block.push(line);
            }
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            block.push(line);
        } else {
            break;
        }
    }
    assert!(
        !block.is_empty(),
        "the project config carries no active extensions block:\n{config}"
    );
    format!("{}\n", block.join("\n"))
}

#[given("the project records an extension for the proposal instruction")]
fn project_records_proposal_extension(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    // Capture the built-in served content before the extension exists, so the
    // ordering assertions compare against the same request path. Only the
    // fixtures with a change context resolve an artifact instruction; the
    // upgrade fixtures carry no change and need no capture.
    let changes_dir = env.path("givn/changes");
    let single_change = fs::read_dir(&changes_dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.path().is_dir())
                .count()
        })
        .unwrap_or(0)
        == 1;
    if single_change {
        let builtin = request_instruction(env, "proposal");
        assert!(
            builtin.status.success(),
            "givn instructions proposal failed: {}",
            String::from_utf8_lossy(&builtin.stderr)
        );
        record_builtin_content(env, "proposal", &builtin.stdout);
    }
    let block = format!("extensions:\n  proposal:\n    - {RECORDED_EXTENSION_RULE}\n");
    crate::steps::instruction_extension_steps::write_extensions(
        env,
        &format!("  proposal:\n    - {RECORDED_EXTENSION_RULE}\n"),
    );
    record_extension_block(env, &block);
    record_expected_rule(env, "proposal", RECORDED_EXTENSION_RULE);
    // The upgrade scenarios need a clean checkout; the fixture's own state
    // directory travels with the fixture commit.
    common::commit_fixture(env);
}

#[given(regex = r#"^the extension carries the rule "([^"]+)"$"#)]
fn extension_carries_the_rule(world: &mut GivnWorld, rule: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    crate::steps::instruction_extension_steps::replace_extensions(
        env,
        &format!("  proposal:\n    - {rule}\n"),
    );
    record_expected_rule(env, "proposal", &rule);
}

/// The served text with the trailing skill-routing line removed: both the
/// built-in capture and the extended request carry it, and it is not rule
/// content.
pub(crate) fn without_skill_route(content: &str) -> String {
    let mut lines: Vec<&str> = content.lines().collect();
    if lines
        .last()
        .is_some_and(|line| line.starts_with("Skill to load now:"))
    {
        lines.pop();
    }
    lines.join("\n")
}

#[then("every built-in rule of the proposal instruction remains in the served content")]
fn every_builtin_rule_remains(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let builtin = without_skill_route(&recorded_builtin_content(env, "proposal"));
    let content = without_skill_route(&recorded_stdout(env, "proposal"));
    assert!(
        content.starts_with(&builtin),
        "the served proposal content no longer carries every built-in rule \
         (the built-in content is not the served prefix): {content}"
    );
}

#[then("the built-in guidance appears before the marked extension section")]
fn builtin_rules_appear_before_the_extension_section(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let builtin = without_skill_route(&recorded_builtin_content(env, "proposal"));
    let content = without_skill_route(&recorded_stdout(env, "proposal"));
    let (_, marker_at) = marked_extension_section("proposal", &content);
    let builtin_at = content.find(&builtin).unwrap_or_else(|| {
        panic!("the served proposal content does not carry the built-in guidance: {content}")
    });
    assert!(
        builtin_at < marker_at,
        "the built-in guidance appears after the marked extension section: {content}"
    );
}

#[then("the contradicting project rule appears beside the built-in release-note rule")]
fn contradicting_rule_appears_beside_the_builtin_release_note_rule(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let rule = expected_rule(env, "proposal");
    let content = recorded_stdout(env, "proposal");
    let (section, _) = marked_extension_section("proposal", &content);
    assert!(
        section.contains(&rule),
        "the served proposal extension section is missing {rule:?}: {content}"
    );
    assert!(
        content.contains(BUILTIN_RELEASE_NOTE_RULE),
        "the served proposal content is missing the built-in release-note rule \
         ({BUILTIN_RELEASE_NOTE_RULE:?}) beside {rule:?}: {content}"
    );
}

// --- serve-extended-rules: machine-readable serving --------------------------

/// The parsed JSON response of the last `givn instructions --json` request.
fn json_response(world: &GivnWorld) -> serde_json::Value {
    let output = world
        .last_output
        .as_ref()
        .expect("the JSON instructions request was not made");
    assert!(
        output.status.success(),
        "givn instructions --json failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "the instruction response is not JSON ({error}): {}",
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

#[when("the agent requests the proposal instructions as JSON through the Givn CLI")]
fn agent_requests_proposal_as_json(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let change = active_change_id(env);
    let output = common::run_givn(
        env,
        &[
            "instructions",
            "proposal",
            "--change",
            change.as_str(),
            "--json",
        ],
    );
    world.last_output = Some(output);
}

#[then("the response identifies the artifact and its generated paths and prerequisites")]
fn response_identifies_the_artifact(world: &mut GivnWorld) {
    let value = json_response(world);
    assert_eq!(
        value["id"], "proposal",
        "the response does not identify the proposal artifact: {value}"
    );
    let generates = value["generates"]
        .as_array()
        .unwrap_or_else(|| panic!("the response carries no generated paths array: {value}"));
    assert!(
        generates.iter().any(|path| path
            .as_str()
            .is_some_and(|path| path.ends_with("proposal.md"))),
        "the response does not name the proposal path it generates: {value}"
    );
    assert!(
        value["requires"].is_array(),
        "the response carries no prerequisites array: {value}"
    );
}

#[then("the response carries the same instruction content as the text path")]
fn response_carries_the_same_instruction_content(world: &mut GivnWorld) {
    let instruction = json_response(world)["instruction"]
        .as_str()
        .unwrap_or_else(|| panic!("the response carries no instruction text"))
        .to_string();
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let text = without_skill_route(&served_instruction(env, "proposal"));
    assert_eq!(
        text, instruction,
        "the machine-readable instruction differs from the text path"
    );
}

#[then("the response carries the project's rule in the marked extension section")]
fn response_carries_the_project_rule_in_the_extension_section(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let value = json_response(world);
    let instruction = value["instruction"]
        .as_str()
        .unwrap_or_else(|| panic!("the response carries no instruction text"));
    let (section, _) = marked_extension_section("proposal", instruction);
    let rule = expected_rule(env, "proposal");
    assert!(
        section.contains(&rule),
        "the response's extension section is missing {rule:?}: {instruction}"
    );
}

// --- serve-extended-rules: project-owned replacement ------------------------

/// The distinctive marker of the project-owned replacement text.
pub(crate) const REPLACEMENT_MARKER: &str = "REPLACEMENT-MARKER";

/// The project-owned replacement of the proposal instruction facet.
pub(crate) const PROJECT_REPLACEMENT_TEXT: &str = "\
# Instruction: proposal (project-owned replacement)

REPLACEMENT-MARKER: follow the house proposal template.
";

/// Record the exact bytes of the project-owned replacement of `id`.
pub(crate) fn record_replacement(env: &common::TestEnv, id: &str, bytes: &[u8]) {
    let dir = extension_fixture_dir(env).join("replacement");
    fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("create {}: {error}", dir.display()));
    fs::write(dir.join(id), bytes)
        .unwrap_or_else(|error| panic!("record the replacement of {id}: {error}"));
}

/// The recorded bytes of the project-owned replacement of `id`.
pub(crate) fn recorded_replacement(env: &common::TestEnv, id: &str) -> String {
    let path = extension_fixture_dir(env).join("replacement").join(id);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("no replacement recorded for {id}: {error}"))
}

#[given("a project-owned replacement for the proposal instruction")]
fn project_owned_replacement_for_proposal(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let path = env.path("givn/artifacts/proposal/instructions.md");
    fs::create_dir_all(path.parent().expect("replacement parent directory"))
        .expect("create the replacement directory");
    fs::write(&path, PROJECT_REPLACEMENT_TEXT).expect("write the project-owned replacement");
    record_replacement(env, "proposal", PROJECT_REPLACEMENT_TEXT.as_bytes());
    // The upgrade scenario needs the replacement committed to keep the
    // checkout clean; a plain request fixture is unaffected by the commit.
    common::commit_fixture(env);
}

#[then("the served content carries the replacement text")]
fn served_content_carries_the_replacement_text(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let replacement = recorded_replacement(env, "proposal");
    let content = recorded_stdout(env, "proposal");
    assert!(
        content.contains(replacement.trim_end()),
        "the served proposal content does not carry the project-owned replacement: {content}"
    );
}

// --- serve-extended-rules: the request path never mutates --------------------

/// Every project file as (relative path, bytes), excluding the version-control
/// store and the fixture's own state directory. Sorted by path.
pub(crate) fn project_files(env: &common::TestEnv) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    collect_project_files(&env.root(), &env.root(), &mut files);
    files.sort_by(|a, b| a.0.cmp(&b.0));
    files
}

fn collect_project_files(
    root: &std::path::Path,
    dir: &std::path::Path,
    out: &mut Vec<(String, Vec<u8>)>,
) {
    let mut entries: Vec<std::path::PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("read {}: {error}", dir.display()))
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            if name == ".git"
                || path == root.join(EXTENSION_FIXTURE_DIR)
                || crate::steps::development_record_steps::is_record_dir(root, &path)
            {
                continue;
            }
            collect_project_files(root, &path, out);
        } else {
            let relative = path
                .strip_prefix(root)
                .expect("project file under the project root");
            out.push((
                relative.to_string_lossy().into_owned(),
                fs::read(&path).unwrap_or_default(),
            ));
        }
    }
}

#[when("the agent requests the instructions for every served step")]
fn agent_requests_every_served_step(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    // The no-mutation witness is taken before the first request; the fixture's
    // own state directory is excluded so the witness itself never counts.
    let snapshot = serde_json::to_vec(&project_files(env)).expect("serialize the project snapshot");
    fs::write(
        extension_fixture_dir(env).join("project-snapshot"),
        snapshot,
    )
    .expect("record the pre-request project snapshot");

    // Every instruction asset the binary serves in this Givn version, so the
    // request path is exercised across the whole served corpus.
    let assets_dir = common::repo_path("assets/instructions");
    let mut ids: Vec<String> = fs::read_dir(&assets_dir)
        .unwrap_or_else(|error| panic!("read {}: {error}", assets_dir.display()))
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let name = entry.file_name().to_string_lossy().into_owned();
            name.strip_suffix(".md").map(str::to_string)
        })
        .collect();
    ids.sort();
    assert!(!ids.is_empty(), "no served instruction assets found");

    // An addon-bound instruction is refused by name while its addon is off, so
    // the corpus-wide request covers only the ids this fixture can serve.
    let listing = common::run_givn(env, &["addons", "list"]);
    let listing = String::from_utf8_lossy(&listing.stdout).into_owned();

    for id in &ids {
        if listing.contains(&format!("[disabled]  {id}")) {
            continue;
        }
        let mut args = vec!["instructions", id.as_str()];
        let change;
        if MANIFEST_ARTIFACT_IDS.contains(&id.as_str()) {
            change = active_change_id(env);
            args.push("--change");
            args.push(change.as_str());
        }
        let output = common::run_givn(env, &args);
        assert!(
            output.status.success(),
            "givn instructions {id} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[then("no project file changed")]
fn no_project_file_changed(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let raw = fs::read(extension_fixture_dir(env).join("project-snapshot"))
        .expect("the request step records the pre-request snapshot");
    let before: Vec<(String, Vec<u8>)> =
        serde_json::from_slice(&raw).expect("the recorded snapshot is valid");
    let after = project_files(env);
    let mut changed: Vec<String> = Vec::new();
    for (path, bytes) in &before {
        match after.iter().find(|(other, _)| other == path) {
            Some((_, other_bytes)) if other_bytes == bytes => {}
            _ => changed.push(path.clone()),
        }
    }
    for (path, _) in &after {
        if !before.iter().any(|(other, _)| other == path) {
            changed.push(path.clone());
        }
    }
    assert!(
        changed.is_empty(),
        "the request path changed project files: {changed:?}"
    );
}

// --- instruction-extension serving fixtures ---------------------------------

/// Fixture directory the instruction-extension steps use to record the
/// expected rules and the raw guidance outputs.
pub(crate) const EXTENSION_FIXTURE_DIR: &str = ".givn-extension-fixture";

/// The marked section the served extension appends.
pub(crate) const EXTENSION_SECTION_MARKER: &str = "## Project extension";

pub(crate) fn extension_fixture_dir(env: &common::TestEnv) -> std::path::PathBuf {
    env.path(EXTENSION_FIXTURE_DIR)
}

/// Record the rule the extension scenarios expect the served content of `id`
/// to carry in the marked extension section.
pub(crate) fn record_expected_rule(env: &common::TestEnv, id: &str, rule: &str) {
    let dir = extension_fixture_dir(env).join("rules");
    fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("create {}: {error}", dir.display()));
    fs::write(dir.join(id), format!("{rule}\n"))
        .unwrap_or_else(|error| panic!("record the expected rule for {id}: {error}"));
}

/// Record the rule the extension scenarios expect the served content of `id`
/// NOT to carry (the earlier of two entries for one instruction key).
pub(crate) fn record_excluded_rule(env: &common::TestEnv, id: &str, rule: &str) {
    let dir = extension_fixture_dir(env).join("excluded");
    fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("create {}: {error}", dir.display()));
    fs::write(dir.join(id), format!("{rule}\n"))
        .unwrap_or_else(|error| panic!("record the excluded rule for {id}: {error}"));
}

/// The rule recorded for `id` by a fixture step.
pub(crate) fn expected_rule(env: &common::TestEnv, id: &str) -> String {
    let path = extension_fixture_dir(env).join("rules").join(id);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("no expected rule recorded for {id}: {error}"))
        .trim()
        .to_string()
}

/// The rule a fixture step recorded as excluded for `id`.
pub(crate) fn excluded_rule(env: &common::TestEnv, id: &str) -> String {
    let path = extension_fixture_dir(env).join("excluded").join(id);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("no excluded rule recorded for {id}: {error}"))
        .trim()
        .to_string()
}

/// Run `givn instructions <id>` — with `--change <active>` for manifest
/// artifact ids — and record stdout, stderr, and the exit code for the
/// instruction-extension assertions.
pub(crate) fn request_instruction(env: &common::TestEnv, id: &str) -> Output {
    let mut args = vec!["instructions", id];
    let change;
    if MANIFEST_ARTIFACT_IDS.contains(&id) {
        change = active_change_id(env);
        args.push("--change");
        args.push(change.as_str());
    }
    let output = common::run_givn(env, &args);
    let dir = extension_fixture_dir(env).join("served");
    fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("create {}: {error}", dir.display()));
    fs::write(dir.join(format!("{id}.stdout")), &output.stdout).expect("record served stdout");
    fs::write(dir.join(format!("{id}.stderr")), &output.stderr).expect("record served stderr");
    fs::write(
        dir.join(format!("{id}.status")),
        output.status.code().unwrap_or(-1).to_string(),
    )
    .expect("record served status");
    output
}

/// The recorded served stdout of `id`.
pub(crate) fn recorded_stdout(env: &common::TestEnv, id: &str) -> String {
    let path = extension_fixture_dir(env)
        .join("served")
        .join(format!("{id}.stdout"));
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("no served output recorded for {id}: {error}"))
}

/// The instruction ids with a recorded served output, in id order.
pub(crate) fn recorded_served_ids(env: &common::TestEnv) -> Vec<String> {
    let dir = extension_fixture_dir(env).join("served");
    let mut ids: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|error| {
            panic!(
                "no guidance request was recorded ({}): {error}",
                dir.display()
            )
        })
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let name = entry.file_name().to_string_lossy().into_owned();
            name.strip_suffix(".stdout").map(str::to_string)
        })
        .collect();
    ids.sort();
    assert!(!ids.is_empty(), "no guidance request was recorded");
    ids
}

/// The recorded served stderr of `id`.
pub(crate) fn recorded_stderr(env: &common::TestEnv, id: &str) -> String {
    let path = extension_fixture_dir(env)
        .join("served")
        .join(format!("{id}.stderr"));
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("no served stderr recorded for {id}: {error}"))
}

/// The marked extension section of a served content, panicking when the
/// section is absent.
pub(crate) fn extension_section<'a>(id: &str, content: &'a str) -> &'a str {
    content
        .split_once(EXTENSION_SECTION_MARKER)
        .unwrap_or_else(|| {
            panic!("the served {id} content carries no marked extension section: {content}")
        })
        .1
}

// The alternation lists exactly the ids this delta's generic serving step is
// asked for. Two pre-existing literal bindings own the `specs`
// (`fix_domain_modeling_skill_trigger_steps.rs`) and `design`
// (`fix_domain_modeling_skill_trigger_e2e_steps.rs`) sentences; a broad
// `([a-z-]+)` pattern would make every `specs` request an ambiguous step match,
// and Rust's regex crate has no negative lookahead.
#[when(
    regex = r"^the agent requests the (proposal|dialog|ideation|explore) (?:instructions|policy) through the Givn CLI$"
)]
fn agent_requests_instruction(world: &mut GivnWorld, id: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let output = request_instruction(env, &id);
    world.last_output = Some(output);
}

#[then("the served content carries the project's rule in the marked extension section")]
fn served_content_carries_the_project_rule_in_the_extension_section(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let rule = expected_rule(env, "proposal");
    let content = recorded_stdout(env, "proposal");
    let (section, _) = marked_extension_section("proposal", &content);
    assert!(
        section.contains(&rule),
        "the served proposal extension section is missing {rule:?}: {content}"
    );
}

#[then("the served content carries the changed rule")]
fn served_content_carries_the_changed_rule(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let rule = expected_rule(env, "proposal");
    let content = recorded_stdout(env, "proposal");
    let section = extension_section("proposal", &content);
    assert!(
        section.contains(&rule),
        "the served proposal extension section is missing {rule:?}: {content}"
    );
}

#[then("the served content is the built-in guidance alone")]
fn served_content_is_the_builtin_rules_alone(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = recorded_stdout(env, "proposal");
    assert!(
        !content.contains(EXTENSION_SECTION_MARKER),
        "the served proposal content carries an extension section: {content}"
    );
    assert!(
        content.contains("proposed by"),
        "the served proposal content is missing the built-in proposal rules: {content}"
    );
}

#[then("the served content carries the built-in proposal rules")]
fn served_content_carries_the_builtin_proposal_rules(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = recorded_stdout(env, "proposal");
    assert!(
        content.contains("proposed by"),
        "the served proposal content is missing the built-in proposal rules: {content}"
    );
}

/// Built-in rule marker of the specs instruction: the canonical policy line
/// the served specs content carries.
const BUILTIN_SPECS_RULE: &str = "Primary assertion rule";

#[then("the served content carries the built-in specs rules")]
fn served_content_carries_the_builtin_specs_rules(world: &mut GivnWorld) {
    // The specs request is bound by the pre-existing specific step
    // (`fix_domain_modeling_skill_trigger_steps.rs`), which captures the
    // output in `last_output`; the fixture recordings are not written for it.
    let output = world
        .last_output
        .as_ref()
        .expect("the specs instructions were not requested first");
    assert!(
        output.status.success(),
        "the specs instructions request failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let content = String::from_utf8_lossy(&output.stdout);
    assert!(
        content.contains(BUILTIN_SPECS_RULE),
        "the served specs content is missing the built-in specs rules \
         ({BUILTIN_SPECS_RULE:?}): {content}"
    );
}

#[then("the served content carries no extension section")]
fn served_content_carries_no_extension_section(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let mut checked = false;
    if let Some(output) = world.last_output.as_ref() {
        let content = String::from_utf8_lossy(&output.stdout);
        assert!(
            !content.contains(EXTENSION_SECTION_MARKER),
            "the served content carries an extension section: {content}"
        );
        checked = true;
    }
    if extension_fixture_dir(env).join("served").exists() {
        for id in recorded_served_ids(env) {
            let content = recorded_stdout(env, &id);
            assert!(
                !content.contains(EXTENSION_SECTION_MARKER),
                "the served {id} content carries an extension section: {content}"
            );
            checked = true;
        }
    }
    assert!(
        checked,
        "no served content was requested for this assertion"
    );
}

#[then("the served content carries the rule from the last entry")]
fn served_content_carries_the_last_entry_rule(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let rule = expected_rule(env, "proposal");
    let content = recorded_stdout(env, "proposal");
    let section = extension_section("proposal", &content);
    assert!(
        section.contains(&rule),
        "the served proposal extension section is missing the last entry's rule {rule:?}: {content}"
    );
}

#[then("the served content does not carry the rule from the earlier entry")]
fn served_content_does_not_carry_the_earlier_entry_rule(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let rule = excluded_rule(env, "proposal");
    let content = recorded_stdout(env, "proposal");
    assert!(
        !content.contains(&rule),
        "the served proposal content carries the earlier entry's rule {rule:?}: {content}"
    );
}

#[then("each served content carries its project's rule in the marked extension section")]
fn each_served_content_carries_its_project_rule(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let ids = recorded_served_ids(env);
    assert!(
        ids.len() > 1,
        "expected more than one served content, got {ids:?}"
    );
    for id in ids {
        let rule = expected_rule(env, &id);
        let content = recorded_stdout(env, &id);
        let section = extension_section(&id, &content);
        assert!(
            section.contains(&rule),
            "the served {id} extension section is missing {rule:?}: {content}"
        );
    }
}

// --- prepare-0-9-10: behavior-batch, RED, REFACTOR and cleanup guidance ----

fn normalized_guidance(world: &GivnWorld) -> String {
    world
        .additional_output
        .as_deref()
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn batch_guidance(world: &mut GivnWorld) {
    let env = world.env.get_or_insert_with(common::make_init_root);
    let output = common::run_givn(env, &["new", "serve-extended-rules"]);
    assert!(
        output.status.success(),
        "create the served guidance fixture change: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let design = served_instruction(env, "design");
    let steps = served_instruction(env, "steps");
    world.additional_output = Some(format!("{design}\n{steps}"));
}

#[given(
    "a coherent named behavior batch is planned in tasks with scenarios validation and an intended commit boundary"
)]
fn coherent_behavior_batch_planned(world: &mut GivnWorld) {
    batch_guidance(world);
}

#[when("the author requests the implementation and steps guidance")]
fn author_requests_implementation_and_steps(world: &mut GivnWorld) {
    assert!(
        !normalized_guidance(world).is_empty(),
        "implementation and steps guidance is empty"
    );
}

#[then("tests and bindings must run before production edits for new behavior")]
fn tests_run_before_production_edits(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world)
            .contains("Tests and bindings must run before production edits for new behavior"),
        "guidance does not require tests and bindings before production edits"
    );
}

#[then(
    "the observed RED must be a meaningful behavioral failure rather than missing bindings syntax registration fixtures or environment failure"
)]
fn observed_red_is_behavioral(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "observed RED is a meaningful behavioral failure rather than missing bindings, syntax, registration, fixtures, or environment failure"
        ),
        "guidance accepts a non-behavioral RED"
    );
}

#[then(
    "the actual command and short observed failure are recorded compactly as batch implementation evidence"
)]
fn red_evidence_recorded_compactly(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "Record the actual command and a short observed failure compactly as batch implementation evidence"
        ),
        "guidance does not require contemporaneous compact RED evidence"
    );
}

#[then("minimum implementation is followed by actual GREEN and REFACTOR checks recorded briefly")]
fn green_and_refactor_recorded(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "minimum implementation is followed by actual GREEN and REFACTOR checks recorded briefly"
        ),
        "guidance does not require actual GREEN and REFACTOR checks"
    );
}

#[given("a distinct requirement already holds before its regression test is written")]
fn distinct_requirement_already_holds(world: &mut GivnWorld) {
    batch_guidance(world);
}

#[when("the author reads the implementation guidance for an immediately passing test")]
fn author_reads_immediately_passing_guidance(world: &mut GivnWorld) {
    assert!(!normalized_guidance(world).is_empty());
}

#[then("the requirement is explicitly recorded as existing behavior protected")]
fn requirement_recorded_as_existing_behavior(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains("existing behavior protected"),
        "guidance does not name an immediately passing requirement as protected existing behavior"
    );
}

#[then("no production edit is made for that requirement")]
fn no_production_edit_for_passing_requirement(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains("make no production edit for that requirement"),
        "guidance still requires a production edit for a passing requirement"
    );
}

#[then(
    "another requirement in the same coherent batch may still require behavioral RED and production edits"
)]
fn other_requirement_may_still_require_red(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "Another requirement in the same coherent batch may still require behavioral RED and production edits"
        ),
        "guidance lets one passing test exempt the whole batch"
    );
}

#[given("production behavior was edited before the requirement's behavioral test was run")]
fn production_edited_before_test(world: &mut GivnWorld) {
    batch_guidance(world);
}

#[when("the author reads the test-first evidence guidance")]
fn author_reads_test_first_evidence_guidance(world: &mut GivnWorld) {
    assert!(!normalized_guidance(world).is_empty());
}

#[then("the skipped RED must be admitted")]
fn skipped_red_is_admitted(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains("admit the skipped RED"),
        "guidance does not admit a skipped RED"
    );
}

#[then(
    "backdated evidence history rewriting and deliberately breaking finished behavior are forbidden"
)]
fn backdating_and_rewriting_forbidden(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "Never backdate evidence, rewrite history, or deliberately break finished behavior"
        ),
        "guidance permits backdating or history rewriting"
    );
}

#[then("mutation or discrimination tests cannot be claimed as historical RED")]
fn mutation_tests_not_historical_red(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world)
            .contains("Mutation or discrimination tests are not claimed as historical RED"),
        "guidance claims mutation tests as historical RED"
    );
}

#[then(
    "separate RED GREEN and REFACTOR commits or retrospective phase-shaped history gates are not required"
)]
fn phase_commits_not_required(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "Separate RED, GREEN, and REFACTOR commits and retrospective phase-shaped history gates are not required"
        ),
        "guidance requires phase-shaped commits"
    );
}

#[given("a behavior batch has completed its actual GREEN and REFACTOR checks")]
fn batch_completed_green_and_refactor(world: &mut GivnWorld) {
    batch_guidance(world);
}

#[when("the author reads the batch completion guidance")]
fn author_reads_batch_completion_guidance(world: &mut GivnWorld) {
    assert!(!normalized_guidance(world).is_empty());
}

#[then("the intended explicit-path diff is inspected before a coherent completed batch commit")]
fn explicit_path_diff_inspected(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "Inspect the intended explicit-path diff before a coherent completed batch commit"
        ),
        "guidance does not inspect the explicit-path diff before committing"
    );
}

#[then("the actual revision is recorded before scenario tasks are completed")]
fn revision_recorded_before_tasks_complete(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world)
            .contains("Record the actual reachable revision before scenario tasks are completed"),
        "guidance checks tasks before recording the revision"
    );
}

#[then("commit selections name the batch files explicitly rather than implicitly staging all work")]
fn commit_selections_are_explicit(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "Commit selections name the batch files explicitly rather than implicitly staging all work"
        ),
        "guidance permits implicit staging of all work"
    );
}

#[then("no production diff is required for each scenario that protects existing behavior")]
fn no_per_scenario_production_diff(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "No production diff is required for each scenario that protects existing behavior"
        ),
        "guidance still requires a production diff per scenario"
    );
}

#[given("a behavior batch changes supported and unsupported components")]
fn supported_and_unsupported_batch(world: &mut GivnWorld) {
    batch_guidance(world);
}

#[when("the author reads the REFACTOR guidance")]
fn author_reads_refactor_guidance(world: &mut GivnWorld) {
    assert!(!normalized_guidance(world).is_empty());
}

#[then("supported changed components receive one advisory outline inspection per batch")]
fn supported_components_receive_outline_inspection(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "inspect its advisory report once per batch for supported changed components and relevant neighbors"
        ),
        "guidance does not define one advisory outline inspection per batch"
    );
}

#[then(
    "the assessment discloses which languages and components the outline covers and which it omits"
)]
fn assessment_discloses_outline_coverage(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "Disclose which languages and components the outline covers and which it omits"
        ),
        "guidance does not disclose outline coverage"
    );
}

#[then("unsupported components receive direct source assessment without forced outline analysis")]
fn unsupported_components_receive_direct_assessment(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "Unsupported components receive direct source assessment using the same responsibility, interface, dependency-direction, and decomposition questions, without forced outline analysis"
        ),
        "guidance forces unsupported components through the outline"
    );
}

#[then(
    "the assessment asks whether responsibilities are cohesive public interfaces narrow dependencies correctly directed and decomposition understandable"
)]
fn assessment_asks_architecture_questions(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "Ask whether responsibilities are cohesive, public interfaces narrow, dependencies correctly directed, and decomposition understandable"
        ),
        "REFACTOR guidance does not ask the architecture questions"
    );
}

#[then("suspected problems are confirmed against source before conclusions or edits")]
fn suspected_problems_confirmed_against_source(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world)
            .contains("Confirm suspected problems against source before conclusions or edits"),
        "REFACTOR guidance accepts outline-only conclusions"
    );
}

#[then("structural call order is not represented as a complete runtime trace")]
fn call_order_is_not_runtime_trace(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world)
            .contains("Structural call order is not a complete runtime trace"),
        "guidance overstates the outline as a runtime trace"
    );
}

#[then("uncertain or omitted edges limit the conclusions")]
fn uncertain_edges_limit_conclusions(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains("uncertain or omitted edges limit the conclusions"),
        "guidance does not bound conclusions from uncertain edges"
    );
}

#[then(
    "a later structural edit is the reason to regenerate a stale outline rather than every small edit"
)]
fn structural_edit_regenerates_outline(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "a later structural edit is the reason to regenerate it, not every small edit"
        ),
        "guidance regenerates the outline for every edit"
    );
}

#[then("the report is reused until structural changes make its relevant evidence stale")]
fn report_reused_until_stale(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world)
            .contains("Reuse the report until structural changes make its relevant evidence stale"),
        "guidance does not reuse the outline report"
    );
}

#[then("nonstructural edits alone do not require rerunning the outline")]
fn nonstructural_edits_do_not_rerun_outline(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world)
            .contains("nonstructural edits alone do not require rerunning the outline"),
        "guidance reruns the outline for nonstructural edits"
    );
}

#[given("a behavior batch changes unsupported components")]
fn unsupported_components_only_batch(world: &mut GivnWorld) {
    batch_guidance(world);
}

#[given("a behavior batch changes a unit whose outline cannot carry its story")]
fn unreadable_unit_batch(world: &mut GivnWorld) {
    batch_guidance(world);
}

#[then(
    "the same responsibility interface dependency and decomposition questions are assessed directly against source"
)]
fn unsupported_same_questions_directly(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "Unsupported components receive direct source assessment using the same responsibility, interface, dependency-direction, and decomposition questions"
        ),
        "unsupported components do not get the same questions from source"
    );
}

#[then("unavailable outline support is not failure or a reason for a waiver")]
fn unavailable_outline_not_failure(world: &mut GivnWorld) {
    let content = normalized_guidance(world);
    assert!(
        content.contains(
            "Unavailable outline support is not a failure and is not a reason for a waiver"
        ) || content
            .contains("Unavailable outline support is not failure or a reason for a waiver"),
        "guidance treats unavailable outline support as failure or waiver"
    );
}

#[then("no outline verdict metric waiver or forced reviewer context is required")]
fn no_outline_verdict_or_context(world: &mut GivnWorld) {
    let content = normalized_guidance(world);
    for marker in [
        "no blocking verdict",
        "metric waiver",
        "forced reviewer context",
    ] {
        assert!(
            content.contains(marker),
            "REFACTOR guidance still requires {marker:?}"
        );
    }
    assert!(
        !content.contains("OUTLINE: PASS"),
        "REFACTOR guidance still requires an outline verdict"
    );
}

#[then(
    "the outline must state the unit's responsibility and ordered call flow without bodies or comments"
)]
fn outline_states_responsibility_and_call_flow(world: &mut GivnWorld) {
    let content = normalized_guidance(world);
    assert!(
        content
            .contains("State the unit's responsibility in one sentence and its ordered call flow")
            && content.contains("without bodies or comments"),
        "REFACTOR guidance does not require responsibility and call flow from the outline"
    );
}

#[then("unit type method parameter return and called-type names must state the domain operation")]
fn names_state_the_domain_operation(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "The unit and type names, method names, parameter names and types, return types, and called type names must state the domain operation in the project's vocabulary"
        ),
        "REFACTOR guidance does not require domain names on the outline"
    );
}

#[then("generic machinery names are readability findings")]
fn generic_machinery_names_are_findings(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world)
            .contains("A generic or machinery name where a domain noun exists"),
        "REFACTOR guidance accepts generic machinery names"
    );
    assert!(
        normalized_guidance(world).contains("is a readability finding"),
        "REFACTOR guidance does not classify generic names as findings"
    );
}

#[then("metrics and classifications never overrule an unreadable outline")]
fn metrics_never_overrule_readability(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "a clean metric never excuses an unreadable outline, and no metric waives it"
        ),
        "REFACTOR guidance lets metrics overrule an unreadable outline"
    );
}

#[then("source confirms a suspected problem rather than substituting for the outline story")]
fn source_confirms_without_substituting(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "Source confirms a suspected problem; it never substitutes for the outline story"
        ),
        "REFACTOR guidance substitutes source reading for the outline story"
    );
}

#[then(
    "an unreadable changed unit is fixed in REFACTOR or recorded as a substantive review finding"
)]
fn unreadable_unit_is_fixed_or_recorded(world: &mut GivnWorld) {
    let content = normalized_guidance(world);
    assert!(
        content.contains("fix it in REFACTOR")
            && content.contains("record a substantive review finding"),
        "REFACTOR guidance neither fixes nor records an unreadable unit"
    );
}

#[when("the author requests the tasks instruction")]
fn author_requests_tasks_instruction(world: &mut GivnWorld) {
    let env = world.env.get_or_insert_with(common::make_init_root);
    world.additional_output = Some(served_instruction(env, "tasks"));
}

#[then("the served guidance names givn instructions steps as the step mechanics")]
fn tasks_guidance_names_step_mechanics(world: &mut GivnWorld) {
    let content = normalized_guidance(world);
    assert!(
        content.contains("Step mechanics: `givn instructions steps`")
            && content.contains("Read that instruction before writing or running any step"),
        "the tasks instruction does not route to the shared step mechanics"
    );
}

#[given("the author encounters a concrete cleanup opportunity while implementing agreed behavior")]
fn cleanup_opportunity_encountered(world: &mut GivnWorld) {
    batch_guidance(world);
}

#[when("the author reads the cleanup guidance")]
fn author_reads_cleanup_guidance(world: &mut GivnWorld) {
    assert!(!normalized_guidance(world).is_empty());
}

#[then(
    "the cleanup is made in a separate behavior-preserving refactoring commit with explicit paths and actual GREEN checks"
)]
fn cleanup_is_separate_green_commit(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world).contains(
            "separate behavior-preserving refactoring commit with explicit paths and actual GREEN checks"
        ),
        "cleanup guidance does not require a separate behavior-preserving commit"
    );
}

#[then("the cleanup does not authorize speculative features or a broad abstraction rewrite")]
fn cleanup_does_not_authorize_scope(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world)
            .contains("does not authorize speculative features or a broad abstraction rewrite"),
        "cleanup guidance permits speculative scope"
    );
}

#[given("a project is about to make its first production implementation")]
fn first_production_implementation(world: &mut GivnWorld) {
    let env = world.env.get_or_insert_with(common::make_init_root);
    world.additional_output = Some(served_instruction(env, "architecture-principles"));
}

#[when("the author requests the architecture-principles guidance")]
fn author_requests_architecture_principles(world: &mut GivnWorld) {
    assert!(
        !normalized_guidance(world).is_empty(),
        "architecture-principles guidance is empty"
    );
}

#[when("the author requests the architecture-principles instruction through the Givn CLI")]
fn author_requests_architecture_principles_cli(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.last_output = Some(common::run_givn(
        env,
        &["instructions", "architecture-principles"],
    ));
}

#[then(
    "the guidance requires cohesive responsibility modules narrow Component interfaces external adapters separate composition and explicit dependency direction"
)]
fn development_guidance_requires_modular_boundaries(world: &mut GivnWorld) {
    let content = normalized_guidance(world);
    for marker in [
        "cohesive responsibility modules",
        "narrow Component interfaces",
        "external adapters separate",
        "compose them in one explicit root",
        "dependency direction",
    ] {
        assert!(
            content.contains(marker),
            "development principles are missing {marker:?}"
        );
    }
}

#[then(
    "a narrow module API is acceptable unless isolation or substitution needs an explicit interface"
)]
fn narrow_module_api_is_acceptable(world: &mut GivnWorld) {
    assert!(
        normalized_guidance(world)
            .contains("narrow module API is acceptable unless isolation or substitution needs an explicit interface"),
        "development principles demand an explicit interface everywhere"
    );
}

#[then("the served guidance forbids rejecting a sound solution because the refactor costs effort")]
fn served_guidance_weighs_refactor_effort(world: &mut GivnWorld) {
    assert!(
        served_normalized_text(world)
            .contains("Do not reject a sound solution because the refactor costs effort"),
        "architecture-principles guidance rejects sound solutions on effort: {}",
        served_text(world)
    );
}

#[then(
    "the served guidance requires cutting unnecessary layers and interfaces after the full analysis"
)]
fn served_guidance_cuts_unnecessary_layers(world: &mut GivnWorld) {
    assert!(
        served_normalized_text(world)
            .contains("After the full analysis, cut unnecessary layers and interfaces"),
        "architecture-principles guidance skips cutting unnecessary layers: {}",
        served_text(world)
    );
}

#[then("the served steps instruction requires thinking thoroughly before cutting")]
fn steps_instruction_requires_thoroughness(world: &mut GivnWorld) {
    assert!(
        served_normalized_text(world).contains("Think thoroughly before cutting"),
        "steps instruction omits thinking thoroughly before cutting: {}",
        served_text(world)
    );
}

#[then("the served steps instruction requires taking no shortcuts on effort")]
fn steps_instruction_requires_effort(world: &mut GivnWorld) {
    assert!(
        served_normalized_text(world).contains("Take no shortcuts on effort"),
        "steps instruction omits taking no shortcuts on effort: {}",
        served_text(world)
    );
}

#[then("the served steps instruction requires keeping only the essential")]
fn steps_instruction_requires_only_the_essential(world: &mut GivnWorld) {
    assert!(
        served_normalized_text(world).contains("Keep only the essential"),
        "steps instruction omits keeping only the essential: {}",
        served_text(world)
    );
}

#[then("the served steps instruction rejects hypothetical providers and registries")]
fn steps_instruction_rejects_hypothetical_providers(world: &mut GivnWorld) {
    assert!(
        served_normalized_text(world).contains("No hypothetical providers or plugin registries"),
        "steps instruction permits hypothetical providers: {}",
        served_text(world)
    );
}

#[then(
    "the served steps instruction forbids leftover aliases, re-exports, and commented-out scaffolding"
)]
fn steps_instruction_forbids_leftover_code(world: &mut GivnWorld) {
    assert!(
        served_normalized_text(world)
            .contains("no leftover aliases, re-exports, or commented-out scaffolding"),
        "steps instruction permits leftover code: {}",
        served_text(world)
    );
}

#[then(
    "the served steps instruction forbids warning suppression or special-casing instead of fixing the cause"
)]
fn steps_instruction_forbids_warning_suppression(world: &mut GivnWorld) {
    assert!(
        served_normalized_text(world).contains(
            "Never suppress a warning or special-case an input instead of fixing the cause"
        ),
        "steps instruction permits warning suppression: {}",
        served_text(world)
    );
}

#[then("the served steps instruction treats code ownership as collaborative")]
fn steps_instruction_treats_ownership_as_collaborative(world: &mut GivnWorld) {
    assert!(
        served_normalized_text(world).contains("Code ownership is collaborative"),
        "steps instruction does not treat code ownership as collaborative: {}",
        served_text(world)
    );
}

#[then("the served review instruction requires checking for effort shortcuts")]
fn review_instruction_checks_effort_shortcuts(world: &mut GivnWorld) {
    assert!(
        served_normalized_text(world).contains("Check for effort shortcuts"),
        "review instruction omits the effort-shortcut check: {}",
        served_text(world)
    );
}

#[then(
    "the served review instruction requires checking for code or documentation that can be removed"
)]
fn review_instruction_checks_removable_output(world: &mut GivnWorld) {
    assert!(
        served_normalized_text(world)
            .contains("code, tests, and documentation that can be removed"),
        "review instruction omits the removable-output check: {}",
        served_text(world)
    );
}

// --- ise instruction --------------------------------------------------------

/// An initialized project with `ise` effective. Enabling the addon scaffolds
/// `givn/ise.yaml`; the serving scenarios do not read it.
#[given("an ise-enabled project")]
fn ise_enabled_project(world: &mut GivnWorld) {
    let env = common::make_init_root();
    let output = common::run_givn(&env, &["addons", "enable", "ise"]);
    assert!(
        output.status.success(),
        "givn addons enable ise failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    world.env = Some(env);
}

#[given("an initialized project with ise disabled")]
fn initialized_project_with_ise_disabled(world: &mut GivnWorld) {
    world.env = Some(common::make_init_root());
}

#[when("the user requests the `ise` instruction")]
fn user_requests_ise(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.last_output = Some(common::run_givn(env, &["instructions", "ise"]));
}

#[when("the user requests the `ise` instruction as machine-readable output")]
fn user_requests_ise_as_json(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.previous_output = Some(common::run_givn(env, &["instructions", "ise"]));
    world.last_output = Some(common::run_givn(env, &["instructions", "ise", "--json"]));
}

#[then("the served instruction names the six rebuild obligations")]
fn served_instruction_names_five_obligations(world: &mut GivnWorld) {
    let content = crate::steps::stdout(world);
    for label in [
        "Specification completeness",
        "Two-layer test boundary",
        "Persisted-state continuity",
        "Ise rebuild decision",
        "Implementation freedom",
        "Rebuild finding",
    ] {
        assert!(
            content.contains(label),
            "the served ise instruction is missing {label:?}: {content}"
        );
    }
}

/// The served `ise` text with wrapped lines joined.
fn served_ise_text(world: &GivnWorld) -> String {
    let content = world
        .additional_output
        .clone()
        .unwrap_or_else(|| crate::steps::stdout(world));
    content.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn assert_served_ise_contains(world: &GivnWorld, needles: &[&str]) {
    let content = served_ise_text(world);
    for needle in needles {
        assert!(
            content.contains(needle),
            "the served ise guidance is missing {needle:?}: {content}"
        );
    }
}

#[then("the guidance names \"givn ise clean\" as the command that removes the replaceable source")]
fn guidance_names_ise_clean(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["`givn ise clean`"]);
}

#[then("the guidance names \"givn ise check --since\" as the read-only frozen-Specification check")]
fn guidance_names_ise_check(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &[
            "`givn ise check --since <base-revision>`",
            "It is read-only",
        ],
    );
}

#[then("the guidance carries no rebuild-directory command")]
fn guidance_carries_no_rebuild_directory_command(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    for retired in [
        "givn ise rebuild-all",
        "givn ise rebuild-component",
        "givn ise compare",
        "givn ise verify-rebuild",
    ] {
        assert!(
            !content.contains(retired),
            "the served ise guidance still names {retired:?}: {content}"
        );
    }
}

#[then(
    "the guidance requires the component command \"verify.command\" and the End-to-end command \"verify.e2e_command\""
)]
fn guidance_requires_both_commands(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &[
            "component command (`verify.command`)",
            "End-to-end command (`verify.e2e_command`)",
        ],
    );
}

#[then(
    "the guidance states that a green End-to-end suite or a coverage number never substitutes for the component corpus"
)]
fn guidance_coverage_never_substitutes(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &[
            "A green End-to-end suite or a coverage number never substitutes for the component corpus",
        ],
    );
}

#[then("the guidance names \"git archive\" and \"fossil tarball\" as the manual export")]
fn guidance_names_manual_export(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["`git archive", "`fossil tarball"]);
}

#[then("the guidance states that the export is an optional manual audit outside Givn's commands")]
fn guidance_export_is_optional(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["optional manual audit outside Givn's commands"]);
}

#[then("the guidance states that Givn writes no record for the export")]
fn guidance_export_writes_no_record(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["Givn writes no record and enforces nothing"]);
}

#[then("the guidance names \"Rebuild scope\", \"Rebuild access\", and \"Rebuild outcome\"")]
fn guidance_names_the_three_axes(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &["`Rebuild scope`", "`Rebuild access`", "`Rebuild outcome`"],
    );
}

#[then(
    "the guidance records \"component\" or \"system\", \"working-tree\" or \"clean-room\", and \"adopt\" or \"discard\""
)]
fn guidance_records_axis_values(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &[
            "`component`",
            "`system`",
            "`working-tree`",
            "`clean-room`",
            "`adopt`",
            "`discard`",
        ],
    );
}

#[then("the guidance states that a change that does not rebuild records no Ise rebuild decision")]
fn guidance_non_rebuild_records_no_decision(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &["A change that does not rebuild records no Ise rebuild decision"],
    );
}

#[then("the guidance requires the base revision to be committed before the rebuild")]
fn guidance_requires_committed_base(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &[
            "Commit the base",
            "The resulting revision is the `<base-revision>`",
        ],
    );
}

#[then(
    "the guidance requires the replacement to be rebuilt without consulting version-control history"
)]
fn guidance_requires_no_history(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["without consulting version-control history"]);
}

#[then("the guidance requires \"givn ise check --since <base-revision>\" before adopt or discard")]
fn guidance_requires_check_before_outcome(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        content.contains("Run `givn ise check --since <base-revision>`")
            && content
                .find("givn ise check --since <base-revision>")
                .unwrap()
                < content.find("Adopt or discard").unwrap(),
        "the served ise guidance does not place the check before adopt or discard: {content}"
    );
}

#[then("the guidance names \"git clean -fd\" as the Git discard cleanup")]
fn guidance_names_git_clean(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["git clean -fd"]);
}

#[then("the guidance names \"fossil clean\" as the Fossil discard cleanup")]
fn guidance_names_fossil_clean(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["fossil clean"]);
}

#[then("the guidance states that untracked files block the next clean")]
fn guidance_states_untracked_files_block_clean(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["untracked files block the next `givn ise clean`"]);
}

#[then(
    "the guidance names \"givn check tasks --change <id>\" as the delta and component execution"
)]
fn guidance_names_check_tasks(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &["`givn check tasks --change <id>` executes the delta"],
    );
}

#[then("the guidance names \"givn check review --change <id>\" as the evidence check")]
fn guidance_names_check_review(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &["`givn check review --change <id>` checks the receipt"],
    );
}

#[then("the guidance states that \"givn ise check --since\" compares the base Specification")]
fn guidance_states_ise_check_compares_base(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["`givn ise check --since <base-revision>`"]);
}

#[then("the guidance names \"givn ise clean src/parser tests/parser\" as several paths")]
fn guidance_names_multi_path_clean(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["`givn ise clean src/parser tests/parser`"]);
}

#[then("the guidance states that the named paths may include coupled unit tests")]
fn guidance_states_paths_include_coupled_tests(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["including coupled unit tests"]);
}

#[then("the guidance names the design's Decisions ledger as the home of the Ise rebuild decision")]
fn guidance_names_design_ledger(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["the design's `## Decisions` ledger"]);
}

#[then("the guidance names the corrective change's proposal as the home of the Rebuild finding")]
fn guidance_names_proposal_as_rebuild_finding_home(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["the corrective change's proposal"]);
}

#[then("the guidance states that \"git restore\" restores discarded code under Git")]
fn guidance_names_git_restore(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &["`git restore --staged --worktree -- . && git clean -fd`"],
    );
}

#[then("the guidance states that \"fossil revert\" restores discarded code under Fossil")]
fn guidance_names_fossil_revert(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["`fossil revert . && fossil clean`"]);
}

#[then(
    "the guidance requires every finding from a discard to be classified as a \"Rebuild finding\""
)]
fn guidance_requires_rebuild_finding_on_discard(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &["classify every finding as a `Rebuild finding` before the next attempt"],
    );
}

#[then("the guidance names \"Ise rebuild decision\" and \"Rebuild finding\"")]
fn guidance_names_two_records(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["`Ise rebuild decision`", "`Rebuild finding`"]);
}

#[then("the guidance keeps one home for each record")]
fn guidance_records_have_homes(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &[
            "the design's `## Decisions` ledger",
            "the corrective change's proposal",
        ],
    );
}

#[then("the guidance names \"keep\", \"e2e\", and \"source\"")]
fn guidance_names_three_keys(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["`keep:`", "`e2e:`", "`source:`"]);
}

#[then("the guidance defines \"Component\", \"Component interface\", and \"Source code\"")]
fn guidance_defines_the_ise_terms(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &[
            "**Component**",
            "**Component interface**",
            "**Source code**",
        ],
    );
}

#[then("the guidance states that \"source:\" names the replaceable roots")]
fn guidance_names_source_roots(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["`source:` names the replaceable roots"]);
}

#[then("the guidance states that the Ise configuration is an implicit Specification entry")]
fn guidance_ise_config_is_implicit(world: &mut GivnWorld) {
    assert_served_ise_contains(world, &["implicit Specification entry"]);
}

#[then("the guidance states that a passing worktree verification proves tested behaviour")]
fn guidance_worktree_proves_behaviour(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &["A passing working-tree verification proves the replacement's tested behaviour"],
    );
}

#[then("the guidance states that the previous implementation stays accessible in history")]
fn guidance_history_stays_accessible(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &["the previous implementation stays accessible in history"],
    );
}

#[then("the guidance states that the worktree rebuild makes no clean-room claim")]
fn guidance_worktree_makes_no_claim(world: &mut GivnWorld) {
    assert_served_ise_contains(
        world,
        &["The working-tree rebuild makes no clean-room claim"],
    );
}

#[then("no served instruction content is printed")]
fn no_served_instruction_content_printed(world: &mut GivnWorld) {
    let out = crate::steps::stdout(world);
    assert!(
        out.trim().is_empty(),
        "the refusal printed instruction content: {out}"
    );
}

#[then("the unknown-instruction error does not list \"ise\" as a known id")]
fn unknown_instruction_error_omits_ise(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    let known = stderr
        .split("Known artifacts:")
        .nth(1)
        .expect("the unknown-instruction error names the known artifacts");
    assert!(
        !known.split(',').any(|id| id.trim() == "ise"),
        "the known-id list still names ise: {stderr}"
    );
}

#[then("the machine-readable instruction field equals the served text")]
fn machine_readable_instruction_equals_served_text(world: &mut GivnWorld) {
    let text = world
        .previous_output
        .as_ref()
        .expect("the text path was not requested")
        .stdout
        .clone();
    let text = String::from_utf8_lossy(&text);
    // The text path appends the optional skill route after one newline.
    let text = text
        .find("\nSkill to load now: ")
        .map_or(text.as_ref(), |index| &text[..index]);
    let json: serde_json::Value = serde_json::from_str(&crate::steps::stdout(world))
        .expect("the machine-readable path did not emit JSON");
    assert_eq!(
        json["instruction"].as_str(),
        Some(text),
        "the machine-readable instruction differs from the served text"
    );
}

// --- configured Ise rebuild guidance ---------------------------------------

/// The heading the configured guidance section carries.
pub(crate) const CONFIGURED_GUIDANCE_HEADING: &str = "## Configured Ise guidance";

/// The advisory sentence that marks the configured axes as guidance rather than
/// an enforced gate.
pub(crate) const CONFIGURED_GUIDANCE_ADVISORY: &str = "This is the project's advisory guidance for the `Ise rebuild decision` of a new change. It is not a runtime guarantee: `givn check` and `givn archive` do not enforce it.";

/// The fresh-subagent sentence served when `fresh_subagent` is false.
pub(crate) const FRESH_SUBAGENT_FALSE_GUIDANCE: &str = "Rebuild in the current context by default. Start a fresh subagent only when the human explicitly requests one; an explicit request overrides the default and never changes `givn/ise.yaml`.";

/// The fresh-subagent sentence served when `fresh_subagent` is true.
pub(crate) const FRESH_SUBAGENT_TRUE_GUIDANCE: &str = "Run every rebuild in a fresh subagent that holds no prior implementation detail by default. A human request for a same-context rebuild overrides the default; an explicit request never changes `givn/ise.yaml`.";

/// The handover rule served with either default.
pub(crate) const FRESH_CONTEXT_HANDOVER: &str = "When a fresh subagent runs, pass only the change id, the Specification paths, the test commands, and the reference to `givn instructions ise`; pass neither the deleted code, nor design notes about the previous implementation, nor the producing conversation. A harness that cannot start a requested fresh context records `Rebuild execution: same context` with the reason and continues.";

/// The fresh-subagent bullet served when `fresh_subagent` is true.
pub(crate) const FRESH_SUBAGENT_TRUE_BULLET: &str = "- Fresh subagent default: `true`";

/// The fresh-subagent bullet served when `fresh_subagent` is false.
pub(crate) const FRESH_SUBAGENT_FALSE_BULLET: &str = "- Fresh subagent default: `false`";

/// Write an Ise configuration with a complete `guidance:` section. The three
/// required keys carry no retained entries, so the served guidance section is
/// the only content these scenarios read.
pub(crate) fn write_guidance_config(
    env: &common::TestEnv,
    scope: &str,
    access: &str,
    outcome: &str,
    fresh_subagent: bool,
) {
    let config = format!(
        "keep: []\ne2e: []\nsource: [\"src/**\"]\n\nguidance:\n  scope: {scope}\n  access: {access}\n  outcome: {outcome}\n  fresh_subagent: {fresh_subagent}\n"
    );
    fs::write(env.path("givn/ise.yaml"), config)
        .expect("write the Ise configuration guidance fixture");
}

/// Write an Ise configuration whose `guidance:` section states the default
/// rebuild setting, so a configured `true` is distinguishable from the default
/// `false`.
pub(crate) fn write_default_rebuild_config(env: &common::TestEnv, default_rebuild: bool) {
    let config = format!(
        "keep: []\ne2e: []\nsource: [\"src/**\"]\n\nguidance:\n  scope: component\n  access: working-tree\n  outcome: adopt\n  fresh_subagent: false\n  default_rebuild: {default_rebuild}\n"
    );
    fs::write(env.path("givn/ise.yaml"), config)
        .expect("write the Ise configuration default-rebuild fixture");
}

/// The sentence served when `default_rebuild` is false.
pub(crate) const DEFAULT_REBUILD_FALSE_GUIDANCE: &str =
    "A new change rebuilds only when it explicitly records a rebuild decision.";

/// The sentence served when `default_rebuild` is true.
pub(crate) const DEFAULT_REBUILD_TRUE_GUIDANCE: &str =
    "A new change is expected to rebuild by default.";

/// Assert the configured rebuild-axis bullets of a whitespace-normalized
/// served text.
pub(crate) fn assert_configured_rebuild_guidance(
    content: &str,
    scope: &str,
    access: &str,
    outcome: &str,
) {
    assert!(
        content.contains(CONFIGURED_GUIDANCE_HEADING),
        "the served content carries no configured guidance section: {content}"
    );
    for (label, value) in [
        ("Rebuild scope", scope),
        ("Rebuild access", access),
        ("Rebuild outcome", outcome),
    ] {
        let bullet = format!("- {label}: `{value}`");
        assert!(
            content.contains(&bullet),
            "the served content does not state {bullet:?}: {content}"
        );
    }
}

/// Assert the true-default bullet, sentence, and handover of a
/// whitespace-normalized served text.
pub(crate) fn assert_fresh_subagent_guidance(content: &str) {
    assert!(
        content.contains(FRESH_SUBAGENT_TRUE_BULLET),
        "the served content is missing the true fresh-subagent bullet: {content}"
    );
    assert!(
        content.contains(FRESH_SUBAGENT_TRUE_GUIDANCE),
        "the served content is missing the true fresh-subagent sentence: {content}"
    );
    assert!(
        content.contains(FRESH_CONTEXT_HANDOVER),
        "the served content is missing the fresh-context handover: {content}"
    );
}

/// Assert the false-default bullet, sentence, and handover of a
/// whitespace-normalized served text.
pub(crate) fn assert_fresh_subagent_false_guidance(content: &str) {
    assert!(
        content.contains(FRESH_SUBAGENT_FALSE_BULLET),
        "the served content is missing the false fresh-subagent bullet: {content}"
    );
    assert!(
        content.contains(FRESH_SUBAGENT_FALSE_GUIDANCE),
        "the served content is missing the false fresh-subagent sentence: {content}"
    );
    assert!(
        content.contains(FRESH_CONTEXT_HANDOVER),
        "the served content is missing the fresh-context handover: {content}"
    );
}

#[given(
    regex = r#"^an ise-enabled project whose Ise configuration sets guidance scope "([^"]+)", access "([^"]+)", outcome "([^"]+)", and fresh_subagent (true|false)$"#
)]
fn ise_enabled_project_with_configured_guidance(
    world: &mut GivnWorld,
    scope: String,
    access: String,
    outcome: String,
    fresh_subagent: String,
) {
    ise_enabled_project(world);
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    write_guidance_config(env, &scope, &access, &outcome, fresh_subagent == "true");
}

#[given(
    regex = r"^an ise-enabled project whose Ise configuration sets guidance default_rebuild (true|false)$"
)]
fn ise_enabled_project_with_default_rebuild(world: &mut GivnWorld, default_rebuild: String) {
    ise_enabled_project(world);
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    write_default_rebuild_config(env, default_rebuild == "true");
}

#[given(
    "an ise-enabled project with an active change whose Ise configuration sets fresh_subagent true"
)]
fn ise_enabled_project_with_active_change_and_fresh_subagent(world: &mut GivnWorld) {
    ise_enabled_project(world);
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    write_guidance_config(env, "component", "working-tree", "adopt", true);
    let output = common::run_givn(env, &["new", "guidance-rendering"]);
    assert!(
        output.status.success(),
        "givn new guidance-rendering failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[given(
    "an ise-enabled project with an active change whose Ise configuration sets fresh_subagent false"
)]
fn ise_enabled_project_with_active_change_and_fresh_subagent_false(world: &mut GivnWorld) {
    ise_enabled_project(world);
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    write_guidance_config(env, "component", "working-tree", "adopt", false);
    let output = common::run_givn(env, &["new", "guidance-rendering"]);
    assert!(
        output.status.success(),
        "givn new guidance-rendering failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[given("an ise-enabled project whose Ise configuration sets guidance fresh_subagent true")]
fn ise_enabled_project_with_fresh_subagent(world: &mut GivnWorld) {
    ise_enabled_project(world);
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    write_guidance_config(env, "component", "working-tree", "adopt", true);
}

#[given("an ise-enabled project with a malformed Ise configuration")]
fn ise_enabled_project_with_malformed_configuration(world: &mut GivnWorld) {
    ise_enabled_project(world);
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let config = "keep: []\ne2e: []\nsource: [\"src/**\"]\n\nguidance:\n  access: clean-room\n";
    fs::write(env.path("givn/ise.yaml"), config)
        .expect("write the malformed Ise configuration fixture");
}

#[then(
    regex = r#"^the served instruction states the configured rebuild guidance with scope "([^"]+)", access "([^"]+)", and outcome "([^"]+)"$"#
)]
fn served_instruction_states_configured_rebuild_guidance(
    world: &mut GivnWorld,
    scope: String,
    access: String,
    outcome: String,
) {
    assert_configured_rebuild_guidance(&served_ise_text(world), &scope, &access, &outcome);
}

#[then(
    "the served instruction clarifies that the configured rebuild settings are guidance and not a runtime guarantee"
)]
fn served_instruction_clarifies_configured_guidance(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        content.contains(CONFIGURED_GUIDANCE_ADVISORY),
        "the served content does not clarify that the configured settings are advisory: {content}"
    );
}

#[then("the served instruction includes fresh subagent rebuild guidance")]
fn served_instruction_includes_fresh_subagent_guidance(world: &mut GivnWorld) {
    assert_fresh_subagent_guidance(&served_ise_text(world));
}

#[then(
    "the served instruction states that the fresh context receives the change id, the Specification paths, the test commands, and the instruction reference"
)]
fn served_instruction_states_fresh_context_inputs(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        content.contains(
            "pass only the change id, the Specification paths, the test commands, and the reference to `givn instructions ise`"
        ),
        "the served instruction does not hand the change id, the Specification paths, the test commands, and the instruction reference to the fresh context: {content}"
    );
}

#[then(
    "the served instruction states that the fresh context receives neither the deleted code, design notes about the previous implementation, nor the producing conversation"
)]
fn served_instruction_states_fresh_context_exclusions(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        content.contains(
            "pass neither the deleted code, nor design notes about the previous implementation, nor the producing conversation"
        ),
        "the served instruction does not exclude the deleted code, previous-implementation design notes, and the producing conversation: {content}"
    );
}

#[then(
    "the served instruction names `same context` with a reason when the harness cannot start a fresh context"
)]
fn served_instruction_names_same_context_fallback(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        content.contains(
            "cannot start a requested fresh context records `Rebuild execution: same context` with the reason"
        ),
        "the served instruction names no `same context` fallback with a reason: {content}"
    );
}

#[then(
    "the served instruction states that a new change rebuilds only when it explicitly records a rebuild decision"
)]
fn served_instruction_states_the_explicit_rebuild_decision(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        content.contains(DEFAULT_REBUILD_FALSE_GUIDANCE),
        "the served instruction does not state that a new change rebuilds only when it explicitly records a rebuild decision: {content}"
    );
}

#[then("the served instruction does not state that new changes rebuild by default")]
fn served_instruction_omits_the_default_rebuild_statement(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        !content.contains(DEFAULT_REBUILD_TRUE_GUIDANCE),
        "the served instruction states that new changes rebuild by default: {content}"
    );
}

#[then("the served instruction states that a new change is expected to rebuild by default")]
fn served_instruction_states_the_default_rebuild(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        content.contains(DEFAULT_REBUILD_TRUE_GUIDANCE),
        "the served instruction does not state that a new change is expected to rebuild by default: {content}"
    );
}

#[then("the served instruction states that fresh subagents are the default rebuild context")]
fn served_instruction_states_fresh_subagent_default(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert_fresh_subagent_guidance(&content);
}

#[then("the served instruction states that the current context is the default rebuild context")]
fn served_instruction_states_current_context_default(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert_fresh_subagent_false_guidance(&content);
}

#[then("the served instruction states that a fresh subagent runs only on explicit human request")]
fn served_instruction_states_fresh_subagent_request(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        content.contains("Start a fresh subagent only when the human explicitly requests one"),
        "the served instruction does not limit a fresh subagent to an explicit human request: {content}"
    );
}

#[then("the served instruction states that the explicit request never changes the configuration")]
fn served_instruction_states_request_keeps_configuration(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        content.contains("never changes `givn/ise.yaml`"),
        "the served instruction does not state that an explicit request never changes the configuration: {content}"
    );
}

#[then(
    "the served instruction states that a human request for a same-context rebuild overrides the fresh-subagent default"
)]
fn served_instruction_states_same_context_override(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        content.contains("A human request for a same-context rebuild overrides the default"),
        "the served instruction does not let a human request override the fresh-subagent default: {content}"
    );
}

#[then("the served instruction states that the override never changes the configuration")]
fn served_instruction_states_override_keeps_configuration(world: &mut GivnWorld) {
    let content = served_ise_text(world);
    assert!(
        content.contains("never changes `givn/ise.yaml`"),
        "the served instruction does not state that the override never changes the configuration: {content}"
    );
}

#[then("the served text states that the current context is the default rebuild context")]
fn served_steps_text_states_current_context_default(world: &mut GivnWorld) {
    let content = served_text(world);
    let normalized = content.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_fresh_subagent_false_guidance(&normalized);
}

#[then("the served text states that a fresh subagent runs only on explicit human request")]
fn served_steps_text_states_fresh_subagent_request(world: &mut GivnWorld) {
    let content = served_text(world);
    let normalized = content.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        normalized.contains("Start a fresh subagent only when the human explicitly requests one"),
        "the served steps text does not limit a fresh subagent to an explicit human request: {content}"
    );
}

#[then("the served text includes fresh subagent rebuild guidance")]
fn served_steps_text_includes_fresh_subagent_guidance(world: &mut GivnWorld) {
    let content = served_text(world);
    let normalized = content.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_fresh_subagent_guidance(&normalized);
    let section = normalized
        .split(CONFIGURED_GUIDANCE_HEADING)
        .nth(1)
        .unwrap_or_else(|| {
            panic!("the served steps text carries no configured guidance section: {content}")
        });
    for axis in [
        "- Rebuild scope:",
        "- Rebuild access:",
        "- Rebuild outcome:",
    ] {
        assert!(
            !section.contains(axis),
            "the served steps section carries the design-only axis {axis:?}: {content}"
        );
    }
}

#[then("stderr warns about the malformed Ise configuration")]
fn stderr_warns_about_malformed_ise_configuration(world: &mut GivnWorld) {
    let output = world
        .last_output
        .as_ref()
        .expect("the ise instruction was not requested");
    let warning = String::from_utf8_lossy(&output.stderr);
    for needle in [
        "warning: givn/ise.yaml:",
        "'guidance.access' value 'clean-room' is not supported",
        "serving the built-in Ise guidance with defaults",
    ] {
        assert!(
            warning.contains(needle),
            "the stderr warning does not name {needle:?}: {warning}"
        );
    }
}

// --- start entry point ------------------------------------------------------

#[given("a Givn project with a project-owned explore instruction override")]
fn project_with_explore_override(world: &mut GivnWorld) {
    let env = common::make_init_root();
    let dir = env.path("givn/artifacts/explore");
    std::fs::create_dir_all(&dir).expect("create explore override dir");
    std::fs::write(dir.join("instructions.md"), "# Project explore override\n")
        .expect("write explore override");
    world.env = Some(env);
}

// --- stack-instruction load conditions --------------------------------------

/// The stack instruction ids the core instructions name.
pub(crate) const STACK_IDS: [&str; 6] = [
    "steps-rust",
    "steps-python",
    "steps-node",
    "steps-java",
    "steps-go",
    "steps-ruby",
];

/// The runners the stack instructions serve, in `STACK_IDS` order.
pub(crate) const RUNNERS: [&str; 6] = [
    "cucumber-rs",
    "behave",
    "cucumber-js",
    "cucumber-jvm",
    "godog",
    "cucumber-ruby",
];

/// Per-runner strict-mode mechanisms: a stack body, never core text.
pub(crate) const STRICT_MECHANISMS: [&str; 5] = [
    ".fail_on_skipped()",
    "--strict",
    "godog.ErrPending",
    "fail on pending",
    "PendingException",
];

/// Per-stack single-scenario run commands: a stack body, never core text.
pub(crate) const RUN_COMMANDS: [&str; 6] = [
    "cargo test --test features_runner -- --name",
    "behave -n",
    "cucumber-js --name",
    "mvn test -Dcucumber.filter.name",
    "go test ./... -run TestFeatures",
    "cucumber --name",
];

/// The served text of the last request, asserting it succeeded.
fn served_text(world: &GivnWorld) -> String {
    let output = world
        .last_output
        .as_ref()
        .expect("no instruction was requested");
    assert!(
        output.status.success(),
        "the instruction request failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// The whitespace-normalized served text of the last request, asserting it
/// succeeded.
fn served_normalized_text(world: &GivnWorld) -> String {
    served_text(world)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[when("the author requests the steps instructions through the Givn CLI")]
fn author_requests_steps_instructions(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.last_output = Some(common::run_givn(env, &["instructions", "steps"]));
}

#[then(
    "the served text names `givn instructions steps-<stack>` for rust, python, node, java, go, and ruby"
)]
fn served_text_names_stack_instruction_pattern(world: &mut GivnWorld) {
    let content = served_text(world);
    let normalized = content.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        normalized.contains("`givn instructions steps-<stack>`"),
        "the served text does not name the stack instruction pattern: {content}"
    );
    for stack in ["`rust`", "`python`", "`node`", "`java`", "`go`", "`ruby`"] {
        assert!(
            normalized.contains(stack),
            "the served text does not name the stack {stack}: {content}"
        );
    }
}

#[then("the served text carries no per-runner strict-mode mechanism")]
fn served_text_carries_no_strict_mechanism(world: &mut GivnWorld) {
    let content = served_text(world);
    for mechanism in STRICT_MECHANISMS {
        assert!(
            !content.contains(mechanism),
            "the served text carries the per-runner strict-mode mechanism {mechanism:?}: {content}"
        );
    }
}

#[then("the served text carries no per-stack single-scenario run command")]
fn served_text_carries_no_run_command(world: &mut GivnWorld) {
    let content = served_text(world);
    for command in RUN_COMMANDS {
        assert!(
            !content.contains(command),
            "the served text carries the per-stack run command {command:?}: {content}"
        );
    }
}

#[then("the served text still requires the runner's strict-mode proof")]
fn served_text_requires_strict_proof(world: &mut GivnWorld) {
    let content = served_text(world);
    assert!(
        content.contains("strict-mode config must be proven"),
        "the served text dropped the requirement to prove the runner's strict-mode config: {content}"
    );
}

// --- stack-instruction bodies -----------------------------------------------

/// Per-runner not-implemented stub forms: a stack body, never core text.
pub(crate) const STUB_FORMS: [&str; 7] = [
    "unimplemented!()",
    "todo!()",
    "NotImplementedError",
    "return \"pending\";",
    "godog.ErrPending",
    "pending(\"TODO\")",
    "PendingException",
];

/// The stack-file bullet labels that carry a runner's binding mechanics.
pub(crate) const BINDING_BULLETS: [&str; 3] = [
    "Step definition file:",
    "Binding form:",
    "Unimplemented body:",
];

#[given("the author has requested the steps instructions")]
fn author_has_requested_steps_instructions(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.previous_output = Some(common::run_givn(env, &["instructions", "steps"]));
}

#[when(regex = r#"^the author requests "(.+)"$"#)]
fn author_requests_id(world: &mut GivnWorld, id: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.last_output = Some(common::run_givn(env, &["instructions", &id]));
}

#[then(regex = r#"^the served text carries "(.+)"$"#)]
fn served_text_carries(world: &mut GivnWorld, text: String) {
    let content = served_text(world);
    assert!(
        content.contains(&text),
        "the served text does not carry {text:?}: {content}"
    );
}

#[then("the served text carries the source maintenance rule")]
fn served_text_carries_source_maintenance(world: &mut GivnWorld) {
    let content = served_normalized_text(world);
    for required in [
        "empty or stale `source:` is not a `skip` reason",
        "not a per-change `skip` switch",
        "Givn never infers",
    ] {
        assert!(
            content.contains(required),
            "the served text misses the source maintenance rule {required:?}: {content}"
        );
    }
}

#[then(
    "the previously served steps text carries none of the stub, strict mechanism, or run command"
)]
fn previous_steps_carries_no_stack_body(world: &mut GivnWorld) {
    let content = previous_served_text(world);
    for text in STUB_FORMS
        .iter()
        .chain(STRICT_MECHANISMS.iter())
        .chain(RUN_COMMANDS.iter())
    {
        assert!(
            !content.contains(text),
            "the served steps text carries the per-runner body token {text:?}: {content}"
        );
    }
}

#[then("the previously served steps text carries no per-runner binding instruction")]
fn previous_steps_carries_no_binding_instruction(world: &mut GivnWorld) {
    let content = previous_served_text(world);
    for bullet in BINDING_BULLETS {
        assert!(
            !content.contains(bullet),
            "the served steps text carries the per-runner binding bullet {bullet:?}: {content}"
        );
    }
}

/// The served text of the request recorded before the last one.
fn previous_served_text(world: &GivnWorld) -> String {
    let output = world
        .previous_output
        .as_ref()
        .expect("the steps instructions were not requested first");
    assert!(
        output.status.success(),
        "the preceding steps request failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

// --- core-instruction absence -----------------------------------------------

/// Per-runner step-definition paths: a stack body, never core text.
pub(crate) const STEP_PATHS: [&str; 3] = ["tests/steps/", "features/steps/", "src/test/java"];

/// The archive binding tokens `steps` keeps for every runner.
const ARCHIVE_BINDING_TOKENS: [&str; 23] = [
    "#[given(", "#[when(", "#[then(", "@given(", "@when(", "@then(", "@step(", "@Given(", "@When(",
    "@Then(", "@And(", "@But(", "@Step(", "Given(", "When(", "Then(", "And(", "But(", "Step(",
    ".Given(", ".When(", ".Then(", ".Step(",
];

/// The served texts of a request pair: the first is recorded in
/// `additional_output`, the second is the last request.
fn served_pair(
    world: &GivnWorld,
    first: &'static str,
    second: &'static str,
) -> [(&'static str, String); 2] {
    let first_text = world
        .additional_output
        .as_deref()
        .unwrap_or_else(|| panic!("the {first} guidance was not requested"));
    let second_output = world
        .last_output
        .as_ref()
        .unwrap_or_else(|| panic!("the {second} guidance was not requested"));
    assert!(
        second_output.status.success(),
        "the {second} request failed: {}",
        String::from_utf8_lossy(&second_output.stderr)
    );
    [
        (first, first_text.to_string()),
        (
            second,
            String::from_utf8_lossy(&second_output.stdout).into_owned(),
        ),
    ]
}

#[then("the served text carries no per-runner step-definition path")]
fn served_text_carries_no_step_path(world: &mut GivnWorld) {
    let content = served_text(world);
    for path in STEP_PATHS {
        assert!(
            !content.contains(path),
            "the served text carries the per-runner step-definition path {path:?}: {content}"
        );
    }
}

#[then("the served text carries no empty-body stub form")]
fn served_text_carries_no_stub_form(world: &mut GivnWorld) {
    let content = served_text(world);
    for stub in STUB_FORMS {
        assert!(
            !content.contains(stub),
            "the served text carries the per-runner stub form {stub:?}: {content}"
        );
    }
}

#[then("the served text carries no per-runner binding instruction")]
fn served_text_carries_no_binding_instruction(world: &mut GivnWorld) {
    let content = served_text(world);
    for bullet in BINDING_BULLETS {
        assert!(
            !content.contains(bullet),
            "the served text carries the per-runner binding bullet {bullet:?}: {content}"
        );
    }
}

#[then("the served text still requires one step definition file per capability")]
fn served_text_requires_one_file_per_capability(world: &mut GivnWorld) {
    let content = served_text(world);
    assert!(
        content.contains("One file per capability"),
        "the served text dropped the one-file-per-capability rule: {content}"
    );
}

#[then("the served text keeps the archive binding-token list for every runner")]
fn served_text_keeps_archive_tokens(world: &mut GivnWorld) {
    let content = served_text(world);
    assert!(
        content.contains("Archive reads these") && content.contains("binding tokens:"),
        "the served text dropped the archive binding-token paragraph: {content}"
    );
    for token in ARCHIVE_BINDING_TOKENS {
        assert!(
            content.contains(token),
            "the served text dropped the archive binding token {token:?}: {content}"
        );
    }
}

#[when("the author requests the specs and review instructions through the Givn CLI")]
fn author_requests_specs_and_review(world: &mut GivnWorld) {
    let specs = request_change_guidance(
        world
            .env
            .as_ref()
            .expect("a project root is required first"),
        "specs",
    );
    assert!(
        specs.status.success(),
        "the specs request failed: {}",
        String::from_utf8_lossy(&specs.stderr)
    );
    world.additional_output = Some(String::from_utf8_lossy(&specs.stdout).into_owned());
    let review = request_change_guidance(
        world
            .env
            .as_ref()
            .expect("a project root is required first"),
        "review",
    );
    world.last_output = Some(review);
}

#[then("neither served text names a stack instruction")]
fn neither_text_names_stack_instruction(world: &mut GivnWorld) {
    for (label, content) in served_pair(world, "specs", "review") {
        for id in STACK_IDS {
            assert!(
                !content.contains(id),
                "the served {label} text names the stack instruction {id:?}: {content}"
            );
        }
    }
}

#[then("neither served text carries a per-runner mechanism")]
fn neither_text_carries_per_runner_mechanism(world: &mut GivnWorld) {
    for (label, content) in served_pair(world, "specs", "review") {
        for token in RUNNERS
            .iter()
            .chain(STUB_FORMS.iter())
            .chain(STRICT_MECHANISMS.iter())
            .chain(RUN_COMMANDS.iter())
            .chain(BINDING_BULLETS.iter())
        {
            assert!(
                !content.contains(token),
                "the served {label} text carries the per-runner mechanism {token:?}: {content}"
            );
        }
    }
}

// --- tasks guidance ---------------------------------------------------------

#[when(
    "the author requests the tasks and reverse-engineering tasks instructions through the Givn CLI"
)]
fn author_requests_tasks_and_reverse_tasks(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let tasks = request_change_guidance(env, "tasks");
    assert!(
        tasks.status.success(),
        "the tasks request failed: {}",
        String::from_utf8_lossy(&tasks.stderr)
    );
    world.additional_output = Some(String::from_utf8_lossy(&tasks.stdout).into_owned());
    world.last_output = Some(request_change_guidance(env, "tasks-reverse"));
}

#[then("the tasks text names \"steps\" as the stack mapping")]
fn tasks_text_names_steps_mapping(world: &mut GivnWorld) {
    let mapping = "`givn instructions steps` maps the project's runner to the stack instruction";
    for (label, content) in served_pair(world, "tasks", "tasks-reverse") {
        assert!(
            content.contains(mapping),
            "the served {label} text does not name `steps` as the stack mapping ({mapping:?}): {content}"
        );
    }
}

#[then("neither served text carries a per-runner step path, stub, or strict mechanism")]
fn neither_text_carries_per_runner_body(world: &mut GivnWorld) {
    for (label, content) in served_pair(world, "tasks", "tasks-reverse") {
        for token in STEP_PATHS
            .iter()
            .chain(STUB_FORMS.iter())
            .chain(STRICT_MECHANISMS.iter())
            .chain(RUN_COMMANDS.iter())
            .chain(BINDING_BULLETS.iter())
        {
            assert!(
                !content.contains(token),
                "the served {label} text carries the per-runner token {token:?}: {content}"
            );
        }
    }
}

#[then("both served texts still require the strict-mode proof")]
fn both_texts_require_strict_proof(world: &mut GivnWorld) {
    for (label, content) in served_pair(world, "tasks", "tasks-reverse") {
        assert!(
            content.contains("proof-of-strictness"),
            "the served {label} text dropped the proof-of-strictness requirement: {content}"
        );
    }
}

// --- stack instruction id registration --------------------------------------

#[then(regex = r#"^stderr lists the known instruction ids including "(.+)"$"#)]
fn stderr_lists_known_ids_including(world: &mut GivnWorld, id: String) {
    let stderr = crate::steps::stderr(world);
    let list = stderr
        .split_once("Known artifacts: ")
        .map(|(_, list)| list)
        .unwrap_or_else(|| panic!("the refusal carries no known-id list: {stderr}"));
    let known: Vec<&str> = list.split(", ").map(str::trim).collect();
    assert!(
        known.contains(&id.as_str()),
        "the known-id list does not carry `{id}`: {known:?}"
    );
}

#[when(regex = r#"^the author requests "(.+)" as machine-readable output$"#)]
fn author_requests_machine_readable(world: &mut GivnWorld, id: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.previous_output = Some(common::run_givn(env, &["instructions", &id]));
    world.last_output = Some(common::run_givn(env, &["instructions", &id, "--json"]));
}
