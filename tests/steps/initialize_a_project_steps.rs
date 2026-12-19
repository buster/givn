//! Step definitions for the `initialize-a-project` capability.
//!
//! The scenarios drive the real `givn init` / `givn skills sync` interfaces and
//! read the generated `.maki/plugin.toml` as the filesystem contract.

use cucumber::{given, then, when};

use crate::common;
use crate::steps::GivnWorld;

/// The six permission keys an older Givn wrote: the fixture starts from this
/// manifest so synchronization must add the session read without flipping or
/// removing what the user already owns.
const LEGACY_MAKI_GRANTS: &str = "\
[permissions]
fs_read = true
fs_write = true
run = true
net = false
env = false
agent = false
";

#[given("a project with a Maki permission manifest that lacks the session read grant")]
fn project_with_legacy_maki_manifest(world: &mut GivnWorld) {
    let env = common::make_bare_root();
    let out = common::run_givn(&env, &["init", "--agents", "maki"]);
    assert!(
        out.status.success(),
        "givn init --agents maki failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::write(env.path(".maki/plugin.toml"), LEGACY_MAKI_GRANTS)
        .expect("write the legacy Maki manifest");
    world.env = Some(env);
}

#[given("a project with the previous generated Maki permission manifest")]
fn project_with_previous_generated_maki_manifest(world: &mut GivnWorld) {
    let env = common::make_bare_root();
    let out = common::run_givn(&env, &["init", "--agents", "maki"]);
    assert!(
        out.status.success(),
        "givn init --agents maki failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::write(
        env.path(".maki/plugin.toml"),
        include_str!("../../assets/agent-integrations/maki/plugin-before-attribution.toml"),
    )
    .expect("write the previous generated Maki manifest");
    std::fs::remove_file(env.path(".maki/lua/givn-attribution.lua"))
        .expect("remove the generated attribution integration");
    world.env = Some(env);
}

#[given("a project with an edited Maki permission manifest that revokes the attribution grant")]
fn project_with_edited_maki_manifest(world: &mut GivnWorld) {
    let env = common::make_bare_root();
    let out = common::run_givn(&env, &["init", "--agents", "maki"]);
    assert!(
        out.status.success(),
        "givn init --agents maki failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let edited = format!(
        "{}\n# user note\n",
        include_str!("../../assets/agent-integrations/maki/plugin-before-attribution.toml")
    );
    std::fs::write(env.path(".maki/plugin.toml"), edited).expect("write the edited Maki manifest");
    world.env = Some(env);
}

fn maki_manifest(world: &GivnWorld) -> String {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    std::fs::read_to_string(env.path(".maki/plugin.toml"))
        .expect("read the generated Maki manifest")
}

fn manifest_line(manifest: &str, key: &str) -> Option<String> {
    manifest
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with(&format!("{key} =")))
        .map(str::to_string)
}

#[then(
    regex = r#"^the project's "([^"]+)" grants "([^"]+)" and revokes "([^"]+)", "([^"]+)", and "([^"]+)"$"#
)]
fn manifest_grants_and_revokes(
    world: &mut GivnWorld,
    path: String,
    grant: String,
    revoke_one: String,
    revoke_two: String,
    revoke_three: String,
) {
    assert_eq!(
        path, ".maki/plugin.toml",
        "the scenario named an unexpected manifest: {path}"
    );
    let manifest = maki_manifest(world);
    assert_eq!(
        manifest_line(&manifest, &grant).as_deref(),
        Some(format!("{grant} = true").as_str()),
        "the generated manifest does not grant `{grant}`: {manifest:?}"
    );
    for key in [revoke_one, revoke_two, revoke_three] {
        assert_eq!(
            manifest_line(&manifest, &key).as_deref(),
            Some(format!("{key} = false").as_str()),
            "the generated manifest does not revoke `{key}`: {manifest:?}"
        );
    }
}

#[then(regex = r#"^the project's "([^"]+)" grants "([^"]+)"$"#)]
fn manifest_grants(world: &mut GivnWorld, path: String, grant: String) {
    assert_eq!(
        path, ".maki/plugin.toml",
        "the scenario named an unexpected manifest: {path}"
    );
    let manifest = maki_manifest(world);
    assert_eq!(
        manifest_line(&manifest, &grant).as_deref(),
        Some(format!("{grant} = true").as_str()),
        "the synchronized manifest does not grant `{grant}`: {manifest:?}"
    );
}

#[then(regex = r#"^the project's "([^"]+)" revokes "([^"]+)"$"#)]
fn manifest_revokes(world: &mut GivnWorld, path: String, key: String) {
    assert_eq!(
        path, ".maki/plugin.toml",
        "the scenario named an unexpected manifest: {path}"
    );
    let manifest = maki_manifest(world);
    assert_eq!(
        manifest_line(&manifest, &key).as_deref(),
        Some(format!("{key} = false").as_str()),
        "the project's manifest does not revoke `{key}`: {manifest:?}"
    );
}

#[then("the file \".maki/init.lua\" contains the attribution fence")]
fn maki_init_contains_attribution_fence(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let init = std::fs::read_to_string(env.path(".maki/init.lua")).expect("read .maki/init.lua");
    for line in [
        "-- givn:begin:attribution",
        "local attribution_ok, attribution = pcall(require, \"givn-attribution\")",
        "if attribution_ok and type(attribution) == \"table\" and attribution.setup then",
        "  attribution.setup()",
        "end",
        "-- givn:end:attribution",
    ] {
        assert!(
            init.contains(line),
            "the generated .maki/init.lua lacks the attribution fence line {line:?}: {init:?}"
        );
    }
}

#[then("the project's \".maki/plugin.toml\" keeps the permission keys the user wrote")]
fn manifest_keeps_user_keys(world: &mut GivnWorld) {
    let manifest = maki_manifest(world);
    for line in LEGACY_MAKI_GRANTS
        .lines()
        .filter(|line| !line.starts_with('['))
    {
        let line = line.trim();
        assert!(
            manifest.lines().map(str::trim).any(|actual| actual == line),
            "the synchronized manifest dropped the user's `{line}`: {manifest:?}"
        );
    }
}

#[then("the project's \".maki/plugin.toml\" adds no revocation")]
fn manifest_adds_no_revocation(world: &mut GivnWorld) {
    let manifest = maki_manifest(world);
    let added_false: Vec<&str> = manifest
        .lines()
        .map(str::trim)
        .filter(|line| line.ends_with("= false"))
        .filter(|line| {
            !LEGACY_MAKI_GRANTS
                .lines()
                .map(str::trim)
                .any(|legacy| legacy == *line)
        })
        .collect();
    assert!(
        added_false.is_empty(),
        "synchronization added revocations the user did not write: {added_false:?}\n{manifest:?}"
    );
}

fn fixture(world: &GivnWorld) -> &common::TestEnv {
    world
        .env
        .as_ref()
        .expect("initialization fixture is missing")
}

pub(crate) const LEGACY_GENERATED_COMMAND: &str = "---\ndescription: legacy givn command\n---\n\n**Dialog policy:** for every user-facing question, follow the effective policy from `givn instructions dialog`; load it before this context's first question.\n";

fn write_legacy_commands(env: &common::TestEnv, target: &str, names: &[&str]) {
    let dir = env.path(&format!("{target}/commands"));
    std::fs::create_dir_all(&dir).expect("create commands dir");
    for name in names {
        std::fs::write(dir.join(format!("{name}.md")), LEGACY_GENERATED_COMMAND)
            .expect("write legacy command");
    }
}

fn write_custom_command(env: &common::TestEnv, target: &str, name: &str) {
    let dir = env.path(&format!("{target}/commands"));
    std::fs::create_dir_all(&dir).expect("create commands dir");
    std::fs::write(
        dir.join(format!("{name}.md")),
        "---\ndescription: custom project command\n---\n\nKeep this custom command.\n",
    )
    .expect("write custom command");
}

#[given("an initialized project with a customized legacy givn-propose command")]
fn initialized_project_with_custom_legacy_command(world: &mut GivnWorld) {
    let env = common::make_init_root();
    write_custom_command(&env, ".opencode", "givn-propose");
    world.env = Some(env);
}

#[then("the omp givn-propose skill and attribution integration exist")]
fn omp_skill_and_attribution_exist(world: &mut GivnWorld) {
    let env = fixture(world);
    assert!(
        env.path(".omp/skills/givn-propose/SKILL.md").is_file(),
        "the omp givn-propose skill is missing"
    );
    assert!(
        env.path(".omp/hooks/pre/givn-attribution.js").is_file(),
        "the omp attribution integration is missing"
    );
}

#[given(regex = r#"^an initialized project selecting only "?([a-z]+)"?$"#)]
fn initialized_project_selecting_only(world: &mut GivnWorld, target: String) {
    let env = common::make_bare_root();
    let out = common::run_givn(&env, &["init", "--agents", &target]);
    assert!(
        out.status.success(),
        "init for {target} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    world.env = Some(env);
}

#[given("an initialized project selecting maki")]
fn initialized_project_selecting_maki(world: &mut GivnWorld) {
    initialized_project_selecting_only(world, "maki".to_string());
}

#[given(
    "an initialized project with outline and readme explicitly disabled and other addon settings preserved"
)]
fn initialized_project_with_outline_and_readme_disabled(world: &mut GivnWorld) {
    let env = common::make_init_root();
    let path = env.path("givn/config.yaml");
    let mut config = std::fs::read_to_string(&path).expect("read config");
    if !config.contains("\naddons:") {
        config.push_str("\naddons:\n");
    }
    for addon in ["outline", "readme"] {
        if config.contains(&format!("  {addon}:")) {
            config = config
                .lines()
                .map(|line| {
                    if line.trim_start().starts_with(&format!("{addon}:")) {
                        format!("  {addon}: false")
                    } else {
                        line.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
        } else {
            config.push_str(&format!("  {addon}: false\n"));
        }
    }
    std::fs::write(&path, config).expect("write config");
    world.env = Some(env);
}

#[given("a writable new project whose required opencode skill destination cannot be written")]
fn unwritable_opencode_skill_destination(world: &mut GivnWorld) {
    let env = common::make_bare_root();
    let skills = env.path(".opencode/skills");
    std::fs::create_dir_all(skills.parent().expect("skills path has a parent"))
        .expect("create opencode dir");
    // A regular file where the destination directory belongs fails every
    // write through it with `ENOTDIR` for any user, root included. A
    // read-only directory does not fail for root.
    std::fs::write(&skills, "not a directory\n").expect("obstruct skills destination");
    world.env = Some(env);
}

#[given("a partially initialized project after required skill synchronization failed")]
fn partially_initialized_project(world: &mut GivnWorld) {
    unwritable_opencode_skill_destination(world);
    let out = common::run_givn(fixture(world), &["init", "--agents", "opencode"]);
    assert!(
        !out.status.success(),
        "the partial initialization unexpectedly succeeded"
    );
}

#[given("a project root without a givn/ directory or test scripts")]
fn bare_root_without_scripts(world: &mut GivnWorld) {
    let env = common::make_bare_root();
    assert!(!env.path("run-tests.sh").exists());
    world.env = Some(env);
}

#[given(
    "a committed omp project with tracked recognizable generated legacy command files and generated skills"
)]
fn committed_omp_project_with_tracked_legacy(world: &mut GivnWorld) {
    let env = common::make_bare_root();
    let init = common::run_givn(&env, &["init", "--agents", "omp"]);
    assert!(
        init.status.success(),
        "omp init failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );
    write_legacy_commands(&env, ".omp", &["givn-propose", "givn-review"]);
    for args in [vec!["init"], vec!["add", "-A"]] {
        let out = std::process::Command::new("git")
            .args(&args)
            .current_dir(env.root())
            .output()
            .expect("git command");
        assert!(
            out.status.success(),
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let commit = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.com",
            "commit",
            "-m",
            "fixture",
        ])
        .current_dir(env.root())
        .output()
        .expect("git commit");
    assert!(
        commit.status.success(),
        "git commit failed: {}",
        String::from_utf8_lossy(&commit.stderr)
    );
    world.env = Some(env);
}

#[given(regex = r#"^an initialized project with "([^"]+)" configuration and unrelated settings$"#)]
fn initialized_project_with_configuration_presentation(
    world: &mut GivnWorld,
    presentation: String,
) {
    let env = common::make_init_root();
    let path = env.path("givn/config.yaml");
    let config = std::fs::read_to_string(&path).expect("read config");
    let mut lines: Vec<String> = Vec::new();
    let mut in_skills = false;
    for line in config.lines() {
        if in_skills {
            if !line.starts_with(' ') && !line.trim().is_empty() {
                in_skills = false;
            } else {
                continue;
            }
        }
        if line.trim() == "skills:" {
            in_skills = true;
            match presentation.as_str() {
                "flow mapping" => lines.push("skills: {targets: [opencode]}".to_string()),
                "anchors and aliases" => {
                    lines.push("skills: &defaults".to_string());
                    lines.push("  targets: [opencode]".to_string());
                }
                _ => {
                    lines.push("skills:".to_string());
                    lines.push("  targets: [opencode] # keep project comment".to_string());
                }
            }
            continue;
        }
        lines.push(line.to_string());
    }
    lines.push("custom_setting: keep-me".to_string());
    std::fs::write(&path, lines.join("\n") + "\n").expect("write config");
    world.additional_output = Some(presentation);
    world.env = Some(env);
}

#[given("a project initialized with unconfigured verification runners")]
fn runner_fixture_project(world: &mut GivnWorld) {
    let env = common::make_init_root();
    let commands = std::fs::read_to_string(env.path("givn/commands.yaml")).expect("read commands");
    assert!(
        commands.contains("givn missing-testrunner"),
        "verification runners are not unconfigured: {commands}"
    );
    world.env = Some(env);
}

fn report(world: &GivnWorld) -> String {
    assert_command_succeeded(world);
    crate::steps::stdout(world)
}

pub(crate) fn assert_command_succeeded(world: &GivnWorld) {
    let output = world
        .last_output
        .as_ref()
        .expect("no CLI output was captured");
    assert!(
        output.status.success(),
        "CLI command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[then("only claude receives generated Givn skills")]
fn only_claude_receives_skills(world: &mut GivnWorld) {
    let env = fixture(world);
    assert!(
        env.path(".claude/skills/givn-propose/SKILL.md").is_file(),
        "claude did not receive the givn-propose skill"
    );
    for target in [".opencode", ".agents", ".omp", ".maki"] {
        assert!(
            !env.path(&format!("{target}/skills/givn-propose/SKILL.md"))
                .exists(),
            "unselected target {target} received a skill"
        );
    }
}

#[then("the custom command remains byte-for-byte unchanged")]
fn custom_legacy_command_unchanged(world: &mut GivnWorld) {
    let env = fixture(world);
    let content = std::fs::read_to_string(env.path(".opencode/commands/givn-propose.md"))
        .expect("custom legacy command missing");
    assert_eq!(
        content, "---\ndescription: custom project command\n---\n\nKeep this custom command.\n",
        "the custom command was altered"
    );
}

#[then("no omp Givn command file exists")]
fn no_omp_command_file(world: &mut GivnWorld) {
    let env = fixture(world);
    let commands = env.path(".omp/commands");
    let files: Vec<_> = std::fs::read_dir(&commands)
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    assert!(files.is_empty(), "omp command files exist: {files:?}");
}

#[then(
    regex = r#"^"([^"]+)" can discover the givn-propose skill and its change argument through "([^"]+)"$"#
)]
fn target_discovers_skill(world: &mut GivnWorld, target: String, invocation: String) {
    assert!(
        !invocation.trim().is_empty(),
        "no invocation was documented"
    );
    let env = fixture(world);
    let path = env.path(&format!(".{target}/skills/givn-propose/SKILL.md"));
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    assert!(
        content.contains("<change-id>"),
        "{target} cannot pass the change argument to givn-propose: {content}"
    );
}

#[then("the guidance explains explicit requests and agent-selected skills")]
fn guidance_explains_maki_skills(world: &mut GivnWorld) {
    let env = fixture(world);
    let agents = std::fs::read_to_string(env.path("AGENTS.md")).expect("AGENTS.md missing");
    let normalized = agents.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        normalized.contains("Maki uses an explicit request or an agent-selected skill"),
        "the guidance does not explain Maki skill selection: {agents}"
    );
}

#[then(
    "outline and readme remain disabled in configuration, installed guidance, and the initialization report"
)]
fn disabled_addons_remain_disabled(world: &mut GivnWorld) {
    let env = fixture(world);
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    for addon in ["outline", "readme"] {
        assert!(
            config
                .lines()
                .any(|line| line.trim() == format!("{addon}: false")),
            "{addon} was re-enabled: {config}"
        );
    }
    let out = report(world);
    assert!(
        out.contains("outline") && out.contains("disabled"),
        "the report does not name the disabled addon: {out}"
    );
}

#[then("the command exits nonzero")]
fn command_exits_nonzero(world: &mut GivnWorld) {
    let output = world.last_output.as_ref().expect("no CLI output");
    assert!(
        !output.status.success(),
        "the command succeeded unexpectedly: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[given("the destination has been made writable")]
fn destination_made_writable(world: &mut GivnWorld) {
    let env = fixture(world);
    let skills = env.path(".opencode/skills");
    // Clear the structural obstruction (a file where the directory belongs)
    // and create the destination an operator reaches after correcting it.
    if skills.exists() && !skills.is_dir() {
        std::fs::remove_file(&skills).expect("remove the destination obstruction");
    }
    std::fs::create_dir_all(&skills).expect("create the writable skills dir");
}

#[then("both test levels declare an explicit unconfigured runner sentinel")]
fn verification_scopes_are_unconfigured_sentinels(world: &mut GivnWorld) {
    let env = fixture(world);
    let commands = std::fs::read_to_string(env.path("givn/commands.yaml")).expect("read commands");
    assert!(
        commands.contains("command: \"givn missing-testrunner\"")
            && commands.contains("e2e_command: \"givn missing-e2e-runner\""),
        "test levels do not declare unconfigured sentinels: {commands}"
    );
}

#[then("recognizable generated legacy commands are removed")]
fn recognizable_legacy_commands_removed(world: &mut GivnWorld) {
    let env = fixture(world);
    assert!(
        !env.path(".omp/commands/givn-propose.md").exists()
            && !env.path(".omp/commands/givn-review.md").exists(),
        "recognizable omp legacy commands remain"
    );
}

#[then(
    "the target choice alone is updated or unsupported YAML is clearly refused before any write"
)]
fn target_choice_updated_or_refused(world: &mut GivnWorld) {
    let env = fixture(world);
    let presentation = world
        .additional_output
        .clone()
        .expect("configuration presentation missing");
    let output = world.last_output.as_ref().expect("no CLI output");
    let before = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    if presentation == "block mapping with comments" {
        assert!(
            output.status.success(),
            "supported block YAML was refused: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            before.contains("targets: [opencode, claude]"),
            "the target choice was not updated: {before}"
        );
    } else {
        assert!(
            !output.status.success(),
            "unsupported YAML was updated instead of refused"
        );
        assert!(
            before.contains(if presentation == "flow mapping" {
                "skills: {targets: [opencode]}"
            } else {
                "skills: &defaults"
            }),
            "unsupported YAML changed before the refusal: {before}"
        );
    }
}

#[when("the user invokes the unconfigured test-runner sentinel")]
fn invoke_unconfigured_test_runner(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("runner fixture is missing");
    world.last_output = Some(common::run_givn(env, &["missing-testrunner"]));
}

fn no_generated_commands(env: &common::TestEnv) {
    for target in [".opencode", ".agents", ".claude", ".omp", ".maki"] {
        let dir = env.path(&format!("{target}/commands"));
        let generated: Vec<_> = std::fs::read_dir(&dir)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
                    .filter(|path| {
                        std::fs::read_to_string(path)
                            .map(|content| {
                                content.contains(
                                    "**Dialog policy:** for every user-facing question, follow the effective policy from `givn instructions dialog`",
                                )
                            })
                            .unwrap_or(false)
                    })
                    .collect()
            })
            .unwrap_or_default();
        assert!(
            generated.is_empty(),
            "recognizable generated Givn command files remain under {target}: {generated:?}"
        );
    }
}

#[then("the report names the custom command requiring manual transition")]
fn report_names_manual_transition(world: &mut GivnWorld) {
    let out = report(world);
    assert!(
        out.contains("manual transition") && out.contains(".opencode/commands/givn-propose.md"),
        "the report does not name the custom command needing manual transition: {out}"
    );
}

#[then("a matching filename alone is not treated as evidence of Givn ownership")]
fn filename_is_not_ownership(world: &mut GivnWorld) {
    custom_legacy_command_unchanged(world);
}

#[then("no target receives generated Givn commands")]
fn no_target_receives_generated_commands(world: &mut GivnWorld) {
    no_generated_commands(fixture(world));
}

#[then("the guidance explains invocation as `/skill:givn-propose`")]
fn guidance_explains_omp_invocation(world: &mut GivnWorld) {
    let env = fixture(world);
    let agents = std::fs::read_to_string(env.path("AGENTS.md")).expect("AGENTS.md missing");
    let out = common::run_givn(env, &["instructions"]);
    let overview = String::from_utf8_lossy(&out.stdout);
    assert!(
        agents.contains("/skill:givn-<step>") && overview.contains("/skill:givn-<step>"),
        "the guidance does not explain the OMP skill invocation"
    );
}

#[then("no unselected target receives skills")]
fn no_unselected_target_receives_skills(world: &mut GivnWorld) {
    let env = fixture(world);
    for target in [".opencode", ".agents", ".claude", ".maki"] {
        assert!(
            !env.path(&format!("{target}/skills/givn-propose/SKILL.md"))
                .exists(),
            "unselected target {target} received a skill"
        );
    }
}

#[then("the skill contains trigger metadata and the direction to `givn instructions proposal`")]
fn skill_has_metadata_and_direction(world: &mut GivnWorld) {
    let env = fixture(world);
    let content = [".opencode", ".agents", ".claude", ".omp", ".maki"]
        .iter()
        .map(|target| env.path(&format!("{target}/skills/givn-propose/SKILL.md")))
        .find(|path| path.is_file())
        .map(|path| std::fs::read_to_string(&path).expect("read givn-propose skill"))
        .expect("no selected target received the givn-propose skill");
    assert!(
        content.starts_with("---\nname: givn-propose\ndescription:")
            && content.contains("givn instructions proposal"),
        "the skill lacks trigger metadata or its instruction direction: {content}"
    );
}

#[then(
    "the skill contains no duplicated rules, orchestration, delegation, or repeated dialog-policy block"
)]
fn skill_is_thin(world: &mut GivnWorld) {
    let env = fixture(world);
    for target in [".opencode", ".agents", ".claude", ".omp", ".maki"] {
        let path = env.path(&format!("{target}/skills/givn-propose/SKILL.md"));
        if !path.exists() {
            continue;
        }
        let content = std::fs::read_to_string(&path).expect("read givn-propose skill");
        for forbidden in [
            "givn instructions dialog",
            "When work is handed to another context",
            "**Dialog policy:**",
            "## Rule ",
            "commit each finished scenario",
        ] {
            assert!(
                !content.contains(forbidden),
                "{target} givn-propose skill repeats {forbidden:?}:\n{content}"
            );
        }
        assert!(
            content.matches("givn instructions ").count() == 1,
            "{target} givn-propose skill has more than one instruction direction: {content}"
        );
    }
}

#[then("the guidance does not promise a generated `/givn-propose` command")]
fn guidance_does_not_promise_command(world: &mut GivnWorld) {
    let env = fixture(world);
    let agents = std::fs::read_to_string(env.path("AGENTS.md")).expect("AGENTS.md missing");
    let out = common::run_givn(env, &["instructions"]);
    let overview = String::from_utf8_lossy(&out.stdout);
    for guidance in [agents.as_str(), overview.as_ref()] {
        assert!(
            !guidance.contains("`/givn-propose`")
                && !guidance.contains("generated /givn-propose")
                && !guidance.contains("synced command"),
            "the guidance promises a generated `/givn-propose` command: {guidance}"
        );
    }
}

#[then("unrelated addon choices remain unchanged")]
fn unrelated_addon_choices_unchanged(world: &mut GivnWorld) {
    let env = fixture(world);
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    assert!(
        config.contains("arc42: true") && config.contains("domain_modeling: true"),
        "unrelated addon choices changed: {config}"
    );
}

#[then("the report identifies initialization as partial and names the failed destination")]
fn report_identifies_partial(world: &mut GivnWorld) {
    let output = world.last_output.as_ref().expect("no CLI output");
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        text.to_lowercase().contains("partial") && text.contains(".opencode"),
        "the report does not identify a partial initialization and the failed destination: {text}"
    );
}

#[then("the report names `givn skills sync` as the retry after correcting that destination")]
fn report_names_retry(world: &mut GivnWorld) {
    let output = world.last_output.as_ref().expect("no CLI output");
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        text.contains("givn skills sync"),
        "the report does not name the retry: {text}"
    );
}

#[then("the report does not declare the project Ready or claim rollback")]
fn report_does_not_claim_ready_or_rollback(world: &mut GivnWorld) {
    let output = world.last_output.as_ref().expect("no CLI output");
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !text.contains("Ready.") && !text.to_lowercase().contains("rolled back"),
        "the report claims readiness or rollback: {text}"
    );
}

#[then("successfully written scaffold files remain available for retry")]
fn scaffold_remains_for_retry(world: &mut GivnWorld) {
    let env = fixture(world);
    assert!(
        env.path("givn/config.yaml").is_file() && env.path("givn/specs").is_dir(),
        "the scaffold files were not preserved for retry"
    );
}

#[then("the command exits 0 and reports installed skills")]
fn exits_zero_reports_installed_skills(world: &mut GivnWorld) {
    let out = report(world);
    assert!(
        out.contains("synced skill: givn-propose"),
        "the retry did not report installed skills: {out}"
    );
}

#[then("the persisted target selection and explicit addon opt-outs remain unchanged")]
fn selection_and_opt_outs_unchanged(world: &mut GivnWorld) {
    let env = fixture(world);
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    assert!(
        config.contains("targets: [opencode]"),
        "the persisted target selection changed: {config}"
    );
    assert_eq!(
        config.matches("\naddons:").count(),
        1,
        "skill sync duplicated the addons section: {config}"
    );
}

#[then(
    "verification configuration does not assume `./run-tests.sh` or `./run-tests.sh --e2e` exists"
)]
fn verification_does_not_assume_script(world: &mut GivnWorld) {
    let env = fixture(world);
    let commands = std::fs::read_to_string(env.path("givn/commands.yaml")).expect("read commands");
    let active: String = commands
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !active.contains("command: \"./run-tests.sh\"")
            && !active.contains("e2e_command: \"./run-tests.sh --e2e\""),
        "verification configuration assumes a project script: {active}"
    );
}

#[then("installed generated skills and attribution integration are ignored and not tracked")]
fn generated_omp_rules_ignored_and_untracked(world: &mut GivnWorld) {
    let env = fixture(world);
    let listing = std::process::Command::new("git")
        .args(["ls-files", ".omp/skills", ".omp/hooks"])
        .current_dir(env.root())
        .output()
        .expect("git ls-files");
    assert!(listing.status.success(), "git ls-files failed");
    assert!(
        String::from_utf8_lossy(&listing.stdout).trim().is_empty(),
        "generated omp rules remain tracked: {}",
        String::from_utf8_lossy(&listing.stdout)
    );
    let ignore = std::fs::read_to_string(env.path(".gitignore")).expect("read .gitignore");
    assert!(
        ignore.contains(".omp/skills/givn-*/") && ignore.contains(".omp/hooks/pre/givn-"),
        "the omp generated rules are not ignored: {ignore}"
    );
}

#[then("no replacement command files are generated")]
fn no_replacement_command_files(world: &mut GivnWorld) {
    no_generated_commands(fixture(world));
}

#[then("unrelated settings and custom guidance are unchanged")]
fn unrelated_settings_and_guidance_unchanged(world: &mut GivnWorld) {
    let env = fixture(world);
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    assert!(
        config.contains("custom_setting: keep-me"),
        "an unrelated setting changed: {config}"
    );
}

#[then("no duplicate skills section is introduced")]
fn no_duplicate_skills_section(world: &mut GivnWorld) {
    let env = fixture(world);
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config");
    let sections = config
        .lines()
        .filter(|line| line.trim_start().starts_with("skills:"))
        .count();
    assert_eq!(sections, 1, "duplicate skills section: {config}");
}

#[then("the commands template requires selected GIVN_FEATURES and two tiered runners")]
fn template_requires_features_and_tiers(_world: &mut GivnWorld) {
    let template = std::fs::read_to_string(common::repo_path("assets/commands.yaml.tmpl"))
        .expect("read commands template");
    for required in [
        "execute GIVN_FEATURES",
        "verify.command runs the `non_e2e` test level",
        "verify.e2e_command runs only @e2e scenarios",
        "same GIVN_FEATURES path",
        "own tag filter",
    ] {
        assert!(
            template.contains(required),
            "commands template is missing {required:?}: {template}"
        );
    }
}

#[then("the commands template requires fresh actual counts and fail-closed outcomes")]
fn template_requires_counts_and_failure_handling(_world: &mut GivnWorld) {
    let template = std::fs::read_to_string(common::repo_path("assets/commands.yaml.tmpl"))
        .expect("read commands template");
    for required in [
        "fresh GIVN_RESULT_FILE",
        "actual total, passed, failed, and skipped",
        "failed, undefined, pending, ambiguous, or skipped scenario",
        "must fail the",
    ] {
        assert!(
            template.contains(required),
            "commands template is missing {required:?}: {template}"
        );
    }
}

#[then("the commands template points to the runner contract instead of a generic script")]
fn template_points_to_contract(_world: &mut GivnWorld) {
    let template = std::fs::read_to_string(common::repo_path("assets/commands.yaml.tmpl"))
        .expect("read commands template");
    assert!(
        template.contains("givn instructions testrunner")
            && !template.contains("#!/bin/sh")
            && !template.contains("regular) tags='not @e2e'"),
        "commands template still ships a generic runner script: {template}"
    );
}

#[then("the sentinel names runner choices and the adapter contract")]
fn sentinel_names_choices_and_contract(world: &mut GivnWorld) {
    let output = world
        .last_output
        .as_ref()
        .expect("sentinel output is missing");
    let stderr = String::from_utf8_lossy(&output.stderr);
    for required in [
        "cargo llvm-cov",
        "Cucumber.js",
        "Behave",
        "pytest-bdd",
        "GIVN_FEATURES",
        "GIVN_RESULT_FILE",
        "runs the `non_e2e` test level",
        "only `@e2e` scenarios",
        "same GIVN_FEATURES path",
        "own tag filter",
    ] {
        assert!(
            stderr.contains(required),
            "sentinel guidance is missing {required:?}: {stderr}"
        );
    }
}

#[then("the sentinel exits non-zero")]
fn sentinel_exits_nonzero(world: &mut GivnWorld) {
    let output = world
        .last_output
        .as_ref()
        .expect("sentinel output is missing");
    assert!(
        !output.status.success(),
        "the unconfigured sentinel unexpectedly succeeded"
    );
}

// --- Managed startup block placement ---------------------------------------

/// Project-authored notes that must survive every managed-block write.
const PROJECT_NOTES: &str = "- Keep the project notes.\n- The startup block must not swallow them.";

/// A hand-written section placed above an existing managed block.
const ARCHITECTURE_NOTE: &str =
    "## Architecture\n\nThe CLI keeps one placement path for managed blocks.";

/// A hand-written section placed below an existing managed block.
const REVIEW_NOTE: &str = "## Review\n\nCheck the block placement before merging.";

const STARTUP_BEGIN: &str = "<!-- givn:begin:givn-project -->";
const STARTUP_END: &str = "<!-- givn:end:givn-project -->";

fn agents(world: &GivnWorld) -> String {
    std::fs::read_to_string(fixture(world).path("AGENTS.md")).expect("read AGENTS.md")
}

fn startup_block_body(world: &GivnWorld) -> String {
    let content = agents(world);
    let start = content
        .find(STARTUP_BEGIN)
        .expect("AGENTS.md carries the startup begin marker")
        + STARTUP_BEGIN.len();
    let stop = content[start..]
        .find(STARTUP_END)
        .expect("AGENTS.md carries the startup end marker")
        + start;
    content[start..stop].to_string()
}

#[given(
    regex = r#"^a project root without a givn/ directory whose AGENTS\.md opens with the heading "([^"]+)" followed by project notes$"#
)]
fn project_root_with_notes_under_heading(world: &mut GivnWorld, heading: String) {
    let env = common::make_bare_root();
    std::fs::write(
        env.path("AGENTS.md"),
        format!("{heading}\n\n{PROJECT_NOTES}\n"),
    )
    .expect("write the fixture AGENTS.md");
    world.env = Some(env);
}

#[given(
    "a project root without a givn/ directory whose AGENTS.md holds project notes without a level-one heading"
)]
fn project_root_with_notes_without_heading(world: &mut GivnWorld) {
    let env = common::make_bare_root();
    std::fs::write(env.path("AGENTS.md"), format!("{PROJECT_NOTES}\n"))
        .expect("write the fixture AGENTS.md");
    world.env = Some(env);
}

#[then("the managed project startup block appears directly below the leading heading")]
fn startup_block_directly_below_heading(world: &mut GivnWorld) {
    report(world);
    let content = agents(world);
    let heading_end = content
        .find('\n')
        .expect("AGENTS.md opens with a heading line")
        + 1;
    let block_start = content
        .find(STARTUP_BEGIN)
        .expect("AGENTS.md carries the startup begin marker");
    assert!(
        block_start >= heading_end,
        "the startup block precedes the leading heading: {content:?}"
    );
    assert!(
        content[heading_end..block_start].trim().is_empty(),
        "content separates the leading heading from the startup block: {content:?}"
    );
}

#[then("the project notes follow the startup block")]
fn project_notes_follow_startup_block(world: &mut GivnWorld) {
    let content = agents(world);
    let end = content
        .find(STARTUP_END)
        .expect("AGENTS.md carries the startup end marker")
        + STARTUP_END.len();
    assert!(
        content[end..].contains(PROJECT_NOTES),
        "the project notes do not follow the startup block: {content:?}"
    );
}

#[then("the managed project startup block appears at the top of AGENTS.md")]
fn startup_block_at_top(world: &mut GivnWorld) {
    let content = agents(world);
    assert!(
        content.starts_with(STARTUP_BEGIN),
        "the startup block does not start the file: {content:?}"
    );
}

#[given(
    "an initialized project whose AGENTS.md carries an outdated managed startup block after a hand-written architecture note"
)]
fn initialized_project_with_outdated_startup_block(world: &mut GivnWorld) {
    let env = common::make_init_root();
    let content = format!(
        "# Sample Project\n\n{ARCHITECTURE_NOTE}\n\n{STARTUP_BEGIN}\nOUTDATED STARTUP BLOCK\n{STARTUP_END}\n"
    );
    std::fs::write(env.path("AGENTS.md"), content).expect("write the outdated AGENTS.md");
    world.env = Some(env);
}

#[given("a hand-written review note follows the managed startup block")]
fn review_note_follows_startup_block(world: &mut GivnWorld) {
    let path = fixture(world).path("AGENTS.md");
    let content = std::fs::read_to_string(&path).expect("read AGENTS.md");
    std::fs::write(&path, format!("{content}\n{REVIEW_NOTE}\n")).expect("append the review note");
}

#[then("the managed startup block content is refreshed")]
fn startup_block_content_refreshed(world: &mut GivnWorld) {
    report(world);
    let content = agents(world);
    assert!(
        !content.contains("OUTDATED STARTUP BLOCK"),
        "the startup block keeps its outdated body: {content:?}"
    );
    let body = startup_block_body(world);
    assert!(
        body.contains("This project uses **givn** for spec-driven development."),
        "the startup block was not rewritten with the current hint: {body:?}"
    );
}

#[then("the architecture note remains above the managed startup block")]
fn architecture_note_above_startup_block(world: &mut GivnWorld) {
    let content = agents(world);
    let note = content
        .find(ARCHITECTURE_NOTE)
        .expect("the architecture note is missing");
    let block = content
        .find(STARTUP_BEGIN)
        .expect("AGENTS.md carries the startup begin marker");
    assert!(
        note < block,
        "the architecture note no longer precedes the block: {content:?}"
    );
}

#[then("the review note remains below the managed startup block")]
fn review_note_below_startup_block(world: &mut GivnWorld) {
    let content = agents(world);
    let block_end = content
        .find(STARTUP_END)
        .expect("AGENTS.md carries the startup end marker")
        + STARTUP_END.len();
    let note = content
        .find(REVIEW_NOTE)
        .expect("the review note is missing");
    assert!(
        note >= block_end,
        "the review note no longer follows the block: {content:?}"
    );
}

#[then("both notes remain byte-for-byte unchanged")]
fn both_notes_byte_for_byte_unchanged(world: &mut GivnWorld) {
    let content = agents(world);
    let begin = content
        .find(STARTUP_BEGIN)
        .expect("AGENTS.md carries the startup begin marker");
    let end = content
        .find(STARTUP_END)
        .expect("AGENTS.md carries the startup end marker")
        + STARTUP_END.len();
    assert_eq!(
        &content[..begin],
        format!("# Sample Project\n\n{ARCHITECTURE_NOTE}\n\n"),
        "the architecture note bytes changed"
    );
    assert!(
        content[end..].starts_with(&format!("\n\n{REVIEW_NOTE}\n")),
        "the review note bytes changed: {:?}",
        &content[end..]
    );
}

#[then(regex = r"^the managed startup block states directly after its introduction (.+)$")]
fn startup_block_states_after_introduction(world: &mut GivnWorld, statement: String) {
    report(world);
    assert!(
        statement.starts_with('"') && statement.ends_with('"'),
        "the statement is not a quoted sentence: {statement:?}"
    );
    let body = startup_block_body(world);
    let intro = "auto-maintained by `givn init` / `givn skills sync`; do not edit it by hand.";
    let intro_end = body
        .find(intro)
        .expect("the startup block carries its two-line introduction")
        + intro.len();
    let statement_at = body
        .find(&statement)
        .unwrap_or_else(|| panic!("the startup block lacks {statement:?}: {body:?}"));
    assert_eq!(
        &body[intro_end..statement_at],
        "\n\n",
        "the statement does not follow the introduction directly: {body:?}"
    );
}

#[then(regex = r#"^the managed startup block states the rule "([^"]+)"$"#)]
fn startup_block_states_rule(world: &mut GivnWorld, rule: String) {
    let body = startup_block_body(world);
    assert!(
        body.to_lowercase().contains(&rule.to_lowercase()),
        "the startup block lacks the rule {rule:?}: {body:?}"
    );
}

#[when(
    regex = r#"^the user runs `givn init` and answers the agent prompt with "([^"]*)" and the interface prompt with "([^"]*)"$"#
)]
fn init_answers_agent_and_interface_prompts(
    world: &mut GivnWorld,
    agent: String,
    interfaces: String,
) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let input = format!("{agent}\n{interfaces}\n");
    let out = common::run_givn_with_stdin(env, &["init"], &input);
    world.last_output = Some(out);
}

#[then(regex = r#"^givn config declares the user interfaces `([^`]+)`$"#)]
fn config_declares_user_interfaces(world: &mut GivnWorld, expected: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let yaml =
        std::fs::read_to_string(env.path("givn/config.yaml")).expect("read givn/config.yaml");
    let document: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&yaml).expect("parse givn/config.yaml");
    let value = document
        .as_mapping()
        .and_then(|root| root.get("user-interfaces"))
        .unwrap_or_else(|| {
            panic!("givn/config.yaml does not declare user-interfaces:\n{yaml}");
        });
    let actual: Vec<String> = match value {
        serde_yaml_ng::Value::String(text) => vec![text.clone()],
        serde_yaml_ng::Value::Sequence(items) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .unwrap_or_else(|| panic!("user-interfaces entry is not a scalar: {item:?}"))
                    .to_string()
            })
            .collect(),
        other => panic!("unexpected user-interfaces value: {other:?}"),
    };
    let expected: Vec<String> = expected
        .split(',')
        .map(|value| value.trim().to_string())
        .collect();
    assert_eq!(
        actual, expected,
        "givn/config.yaml user-interfaces mismatch:\n{yaml}"
    );
}

#[then(regex = r#"^the file "([^"]+)" has no `user-interfaces` key$"#)]
fn file_has_no_user_interfaces_key(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = std::fs::read_to_string(env.path(&rel)).unwrap_or_else(|error| {
        panic!("read {rel}: {error}");
    });
    let document: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&content).unwrap_or_else(|error| {
            panic!("parse {rel}: {error}");
        });
    let has_key = document
        .as_mapping()
        .is_some_and(|root| root.contains_key("user-interfaces"));
    assert!(
        !has_key,
        "{rel} unexpectedly carries a user-interfaces key:\n{content}"
    );
}

#[then(regex = r#"^no file "([^"]+)" exists$"#)]
fn no_file_exists(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    assert!(
        !env.path(&rel).exists(),
        "expected file {rel:?} not to exist"
    );
}

#[then(regex = r#"^no directory "([^"]+)" exists$"#)]
fn no_directory_exists(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    assert!(
        !env.path(&rel).exists(),
        "expected directory {rel:?} not to exist"
    );
}
