//! Gherkin step definitions for the `init-agent-target-selection` capability.
//!
//! Covers: the `givn init` agent-target prompt (interactive answer via
//! piped stdin), persisting the selection in `givn/config.yaml`, and the
//! `givn skills sync` target selection.

use crate::common;
use crate::steps::GivnWorld;
use cucumber::{given, then, when};

/// Split an expected `"a, b, c"` target list into canonical names.
fn expected_targets(list: &str) -> Vec<String> {
    list.split(',')
        .map(|s| s.trim().trim_start_matches('.').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Write or replace the `skills:` block in `givn/config.yaml` with the
/// given canonical target names (used by the Given-form of the target step).
fn write_skills_targets(world: &mut GivnWorld, targets: &[String]) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let path = env.path("givn/config.yaml");
    let content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    let list = targets
        .iter()
        .map(|t| format!("'{}'", t))
        .collect::<Vec<_>>()
        .join(", ");
    let block = format!("skills:\n  targets: [{list}]\n");

    let mut lines: Vec<String> = content.lines().map(str::to_string).collect();
    // Remove any existing skills: block (top-level key).
    let mut out: Vec<String> = Vec::new();
    let mut skipping = false;
    for line in lines.drain(..) {
        if skipping {
            if !line.is_empty() && !line.starts_with(' ') && !line.starts_with('#') {
                skipping = false;
            } else {
                continue;
            }
        }
        if line.trim() == "skills:" {
            skipping = true;
            continue;
        }
        out.push(line);
    }
    if !out.last().map(|l| l.is_empty()).unwrap_or(true) {
        out.push(String::new());
    }
    for line in block.lines() {
        out.push(line.to_string());
    }
    std::fs::write(&path, out.join("\n") + "\n").expect("write givn/config.yaml");
}

/// Parse the `targets:` list from the `skills:` block of givn/config.yaml.
fn read_skills_targets(world: &GivnWorld) -> Vec<String> {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content =
        std::fs::read_to_string(env.path("givn/config.yaml")).expect("read givn/config.yaml");
    let mut in_skills = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "skills:" {
            in_skills = true;
            continue;
        }
        if in_skills {
            if !line.is_empty() && !line.starts_with(' ') {
                break;
            }
            if let Some(rest) = trimmed.strip_prefix("targets:") {
                return rest
                    .trim()
                    .trim_start_matches('[')
                    .trim_end_matches(']')
                    .split(',')
                    .map(|s| s.trim().trim_matches('\'').trim_matches('"').to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
        }
    }
    vec![]
}

#[given(regex = r#"^givn skills targets in givn/config.yaml equal "([^"]+)"$"#)]
fn set_skills_targets(world: &mut GivnWorld, list: String) {
    write_skills_targets(world, &expected_targets(&list));
}

#[given(regex = r#"^a givn/config.yaml with skills targets "([^"]+)"$"#)]
fn scaffold_config_with_skills_targets(world: &mut GivnWorld, list: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let dir = env.path("givn");
    std::fs::create_dir_all(&dir).expect("create givn dir");
    let list = expected_targets(&list)
        .iter()
        .map(|t| format!("'{}'", t))
        .collect::<Vec<_>>()
        .join(", ");
    let content = format!(
        "givn_config_version: \"{}\"\nskills:\n  targets: [{list}]\n",
        env!("CARGO_PKG_VERSION")
    );
    std::fs::write(env.path("givn/config.yaml"), content).expect("write givn/config.yaml");
}

#[given(regex = r#"^a givn/config.yaml without a skills block$"#)]
fn scaffold_config_without_skills(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let dir = env.path("givn");
    std::fs::create_dir_all(&dir).expect("create givn dir");
    std::fs::write(
        env.path("givn/config.yaml"),
        format!("givn_config_version: \"{}\"\n", env!("CARGO_PKG_VERSION")),
    )
    .expect("write givn/config.yaml");
}

#[then(regex = r#"^givn skills targets in givn/config.yaml equal "([^"]+)"$"#)]
fn assert_skills_targets(world: &mut GivnWorld, list: String) {
    let actual = read_skills_targets(world);
    let expected = expected_targets(&list);
    assert_eq!(actual, expected, "givn/config.yaml skills targets mismatch");
}

#[when(regex = r#"^the user runs `givn init` and answers the agent prompt with "([^"]*)"$"#)]
fn init_with_answer(world: &mut GivnWorld, answer: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    // One newline-terminated answer line, then stdin closes. An empty answer
    // is the empty line, distinct from the EOF path of `the user runs
    // \`givn init\`` (null stdin).
    let out = crate::common::run_givn_with_stdin(env, &["init"], &format!("{answer}\n"));
    world.last_output = Some(out);
}

#[when(regex = r#"^the consumer runs `givn init` and answers the agent prompt with "([^"]*)"$"#)]
fn consumer_init_with_answer(world: &mut GivnWorld, answer: String) {
    init_with_answer(world, answer);
}

#[when("the consumer invokes `givn init` without answering a prompt")]
fn consumer_init_silent(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let out = crate::common::run_givn(env, &["init"]);
    world.last_output = Some(out);
}

/// Drive `givn init`'s interactive prompt through a real PTY.
///
/// `keys` is the raw byte sequence sent to the terminal. `script` gives the
/// child a terminal on stdin, so `dialoguer`'s checkbox list runs; the
/// transcript becomes the command output for the exit-code and stderr
/// assertions. `AgentTarget::ALL[0]` is `.opencode` and the only pre-marked
/// entry, so one space (`\x20`) toggles exactly that default off.
fn run_init_in_terminal(world: &mut GivnWorld, keys: &[u8]) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.last_output = Some(common::run_init_in_terminal(env, keys));
}

#[when("the user runs `givn init` in a terminal and confirms the prompt")]
fn init_in_terminal_default_confirmation(world: &mut GivnWorld) {
    run_init_in_terminal(world, b"\n");
}

#[when("the user runs `givn init` in a terminal, unmarks every target, and confirms twice")]
fn init_in_terminal_empty_confirmation(world: &mut GivnWorld) {
    run_init_in_terminal(world, b"\x20\n\n");
}

#[when(regex = r#"^the consumer runs `([^`]+)`$"#)]
fn consumer_runs(world: &mut GivnWorld, cmd: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let argv = crate::steps::parse_command(&cmd);
    let args: Vec<&str> = argv.iter().map(String::as_str).collect();
    let output = if argv.first().is_some_and(|arg| arg == "commit") {
        consumer_commit(env, world, &args)
    } else {
        crate::common::run_givn(env, &args)
    };
    world.last_output = Some(output);
}

/// `givn commit` inherits the harness attribution environment in real use.
/// Replay it from the scenario state and strip any ambient harness context
/// from the test process.
fn consumer_commit(
    env: &crate::common::TestEnv,
    world: &GivnWorld,
    args: &[&str],
) -> std::process::Output {
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_givn"));
    command
        .args(args)
        .current_dir(env.root())
        .env_remove("GIVN_ATTRIBUTION_ACTIVE")
        .env_remove("GIVN_ATTRIBUTION_LLM")
        .env_remove("GIVN_ATTRIBUTION_REASONING")
        .env_remove("GIVN_ATTRIBUTION_HARNESS")
        .env_remove("GIT_COMMITTER_NAME")
        .env("FOSSIL_USER", "fixture");
    if let Some(context) = world
        .git_attribution
        .as_ref()
        .and_then(|state| state.context.as_ref())
    {
        command.env("GIVN_ATTRIBUTION_ACTIVE", "1");
        if let Some(value) = &context.llm {
            command.env("GIVN_ATTRIBUTION_LLM", value);
        }
        if let Some(value) = &context.reasoning {
            command.env("GIVN_ATTRIBUTION_REASONING", value);
        }
        if let Some(value) = &context.harness {
            command.env("GIVN_ATTRIBUTION_HARNESS", value);
        }
        if let (Some(llm), Some(harness)) = (&context.llm, &context.harness) {
            command.env("GIT_COMMITTER_NAME", format!("LLM: {llm} via {harness}"));
        }
    }
    command.output().expect("spawn givn subprocess")
}

#[given("a Fossil checkout without a givn/ directory")]
fn given_fossil_checkout_without_givn(world: &mut GivnWorld) {
    world.env = Some(common::make_fossil_root_bare());
}

#[then("stdout names the givn commit attribution path")]
fn then_stdout_names_givn_commit_path(world: &mut GivnWorld) {
    assert!(
        crate::steps::stdout(world).contains("givn commit path only"),
        "stdout does not name the givn commit attribution path: {}",
        crate::steps::stdout(world)
    );
}

#[then("no .githooks directory exists")]
fn then_no_githooks_directory(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("project root");
    assert!(
        !env.root().join(".githooks").exists(),
        "the Fossil project received Git attribution plumbing"
    );
}

#[then("the generated guidance names the commit path of the active backend")]
fn then_guidance_names_commit_path(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("project root");
    let guidance = env.root().join("AGENTS.md");
    let text = std::fs::read_to_string(&guidance)
        .unwrap_or_else(|e| panic!("read generated guidance {}: {e}", guidance.display()));
    assert!(
        text.contains("givn commit"),
        "the generated guidance does not name `givn commit`"
    );
}

#[then("the generated guidance states that a raw fossil commit carries no attribution")]
fn then_guidance_states_fossil_limitation(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("project root");
    let guidance = env.root().join("AGENTS.md");
    let text = std::fs::read_to_string(&guidance)
        .unwrap_or_else(|e| panic!("read generated guidance {}: {e}", guidance.display()));
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        normalized.contains("raw Fossil check-in is not"),
        "the generated guidance does not state the Fossil limitation"
    );
}

#[then("stdout warns that archive and managed upgrade are unavailable")]
fn then_stdout_warns_no_scm(world: &mut GivnWorld) {
    assert!(
        crate::steps::stdout(world).contains("archive and managed upgrade are unavailable"),
        "stdout does not warn about the missing backend: {}",
        crate::steps::stdout(world)
    );
}

#[then("a later archive is refused by name")]
fn then_later_archive_refused(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("project root");
    let out = common::run_givn(env, &["archive", "--change", "demo"]);
    assert!(
        !out.status.success(),
        "archive unexpectedly succeeded without a backend"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("version-controlled project"),
        "the refusal does not name the missing version-controlled project: {stderr}"
    );
}

// --- initialize-a-project: earlier-version full-copy reconciliation ----------

/// The full-copy givn-propose skill an earlier version installed: rule text,
/// no direction to the served instruction.
const EARLIER_VERSION_PROPOSE_SKILL: &str = "---\nname: givn-propose\ndescription: Write the proposal for a givn change — earlier-version full copy.\n---\n\n# givn-propose\n\n## Rules (earlier version)\n\n- Write from the user's perspective, not the implementer's.\n- Every revision the change records carries the release note as its message subject.\n";

#[given("a full-copy givn-propose skill installed by an earlier version")]
fn full_copy_propose_skill_installed(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let path = env.path(".opencode/skills/givn-propose/SKILL.md");
    std::fs::create_dir_all(path.parent().expect("skill parent directory"))
        .expect("create the skill directory");
    std::fs::write(&path, EARLIER_VERSION_PROPOSE_SKILL).expect("write the earlier-version skill");
    let content = std::fs::read_to_string(&path).expect("read the earlier-version skill");
    assert!(
        content.contains("earlier version") && !content.contains("givn instructions proposal"),
        "the fixture must be a full copy with rule text and no direction: {content}"
    );
}

#[then(regex = r#"^the file "([^"]+)" directs the author to the proposal instruction$"#)]
fn installed_file_directs_to_proposal_instruction(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let path = env.path(&rel);
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    assert!(
        content.contains("givn instructions proposal"),
        "{rel} does not direct the author to the proposal instruction: {content}"
    );
}

#[then(regex = r#"^the file "([^"]+)" carries no built-in rule text$"#)]
fn installed_file_carries_no_builtin_rule_text(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let path = env.path(&rel);
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    assert!(
        !content.contains("earlier version"),
        "{rel} still carries the earlier-version rule copy: {content}"
    );
    for marker in [
        "Artifact-specific rules",
        "carries the release note as its message subject",
        "Overlap dispositions",
        "Black-Box-First",
        "the user's verified name",
        "VISUAL-REVIEW: PASS",
        "one question at a time",
    ] {
        assert!(
            !content.contains(marker),
            "{rel} still carries the built-in rule marker {marker:?}: {content}"
        );
    }
}

#[given(regex = r"^a (Git|Fossil) project$")]
fn given_backend_project(world: &mut GivnWorld, backend: String) {
    world.env = Some(match backend.as_str() {
        "Git" => common::make_init_root(),
        "Fossil" => common::make_fossil_root(),
        other => panic!("unknown backend '{other}'"),
    });
}

#[then(regex = r"^stdout reports the active backend as (\w+)$")]
fn then_stdout_reports_scm(world: &mut GivnWorld, scm: String) {
    assert!(
        crate::steps::stdout(world).contains(&format!("SCM: {scm}")),
        "stdout does not report SCM: {scm} — {}",
        crate::steps::stdout(world)
    );
}

#[then("stdout names archive and managed upgrade as unavailable")]
fn then_stdout_names_unavailable(world: &mut GivnWorld) {
    assert!(
        crate::steps::stdout(world).contains("archive and managed upgrade are unavailable"),
        "stdout does not name the unavailable commands: {}",
        crate::steps::stdout(world)
    );
}
