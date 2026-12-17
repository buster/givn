//! Step definitions for the `ise-config` capability.
//!
//! Every step drives the built binary (`common::run_givn`) and reads the
//! fixture tree; none imports the Ise-configuration loader. The Ise configuration
//! fixture is one valid three-key file that each scenario breaks in exactly one
//! way, so a refusal is attributable to the mutation the scenario names.

use cucumber::{given, then, when};

use crate::common;
use crate::steps::{GivnWorld, output, stderr};

const ISE_CONFIG_PATH: &str = "givn/ise.yaml";

/// Per-scenario state for the `ise-config` scenarios.
#[derive(Debug, Default)]
pub(crate) struct IseConfigState {
    /// The Ise configuration bytes the Given recorded after preparing the fixture.
    pub(crate) recorded: Option<String>,
}

/// The Ise configuration every scenario starts from: the three required keys, one
/// project-relative path each.
const ISE_CONFIG_ENTRIES: [(&str, &str); 3] = [
    (
        "keep",
        r#"["givn/specs/**", "docs/glossary.md", "assets/templates/glossary.md", "docs/reference.md", "docs/arc42/02-architecture-constraints.md"]"#,
    ),
    ("e2e", r#"["tests/e2e"]"#),
    ("source", r#"["src/**"]"#),
];

/// The guidance scenarios declare no retained paths, so a schema refusal is
/// the only Ise finding their lint run can report.
const GUIDANCE_CONFIG_ENTRIES: [(&str, &str); 3] =
    [("keep", "[]"), ("e2e", "[]"), ("source", r#"["src/**"]"#)];

/// The guidance defaults a fixture starts from, in configuration order.
const GUIDANCE_DEFAULTS: [(&str, &str); 5] = [
    ("scope", "component"),
    ("access", "working-tree"),
    ("outcome", "adopt"),
    ("fresh_subagent", "false"),
    ("default_rebuild", "false"),
];

/// A `guidance:` block with `overrides` applied to the defaults, plus one
/// unknown key when the mutation names it.
fn guidance_block(overrides: &[(&str, &str)], unknown: Option<(&str, &str)>) -> String {
    guidance_block_omitting(overrides, &[], unknown)
}

/// A `guidance:` block that leaves out every key in `omitted`.
fn guidance_block_omitting(
    overrides: &[(&str, &str)],
    omitted: &[&str],
    unknown: Option<(&str, &str)>,
) -> String {
    let mut lines = vec!["guidance:".to_string()];
    for (key, default) in GUIDANCE_DEFAULTS {
        if omitted.contains(&key) {
            continue;
        }
        let value = overrides
            .iter()
            .find(|(candidate, _)| *candidate == key)
            .map(|(_, value)| *value)
            .unwrap_or(default);
        lines.push(format!("  {key}: {value}"));
    }
    if let Some((key, value)) = unknown {
        lines.push(format!("  {key}: {value}"));
    }
    lines.join("\n")
}

/// The configuration text: the three required keys, with the `guidance:`
/// section appended after one blank line when a fixture declares it.
fn config_text(entries: &[(&str, &str)], guidance: Option<String>) -> String {
    let mut config = entries
        .iter()
        .map(|(key, value)| format!("{key}: {value}"))
        .collect::<Vec<_>>()
        .join("\n");
    if let Some(guidance) = guidance {
        config.push_str("\n\n");
        config.push_str(&guidance);
    }
    config.push('\n');
    config
}

fn env(world: &GivnWorld) -> &common::TestEnv {
    world
        .env
        .as_ref()
        .expect("a project root is required first")
}

/// An initialized project selecting opencode with `ise` effective.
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

fn write_ise_config(world: &GivnWorld, config: &str) {
    std::fs::write(env(world).path(ISE_CONFIG_PATH), config)
        .expect("write the Ise configuration fixture");
}

fn entry_mut<'a>(
    entries: &'a mut Vec<(&'static str, &'static str)>,
    key: &str,
) -> &'a mut (&'static str, &'static str) {
    entries
        .iter_mut()
        .find(|(candidate, _)| *candidate == key)
        .expect("the Ise configuration fixture declares every key")
}

/// The Ise configuration fixture with `mutation` applied. Every phrase comes from the
/// scenario's Given or Examples row; an unmapped phrase fails the step instead
/// of silently writing a valid file.
fn ise_config_for(mutation: &str) -> String {
    let mut entries: Vec<(&'static str, &'static str)> = ISE_CONFIG_ENTRIES.to_vec();
    let mut guidance: Option<String> = None;
    match mutation {
        r#"adds the key "components""# => entries.push(("components", "[]")),
        r#"misspells the key "keep" as "keeep""# => {
            let (declared, _) = entry_mut(&mut entries, "keep");
            *declared = "keeep";
        }
        r#"repeats the key "e2e""# => entries.push(("e2e", r#"["tests/e2e"]"#)),
        r#"omits the key "keep""# => entries.retain(|(key, _)| *key != "keep"),
        "omits the source list" => entries.retain(|(key, _)| *key != "source"),
        r#"declares the source root "../other/crates/**""# => {
            let (_, value) = entry_mut(&mut entries, "source");
            *value = r#"["../other/crates/**"]"#;
        }
        r#"declares the retired key "behavior""# => {
            entries.insert(0, ("behavior", r#"["givn/specs/**"]"#));
        }
        r#"declares the keep path "/opt/specs/**""# => {
            let (_, value) = entry_mut(&mut entries, "keep");
            *value = r#"["/opt/specs/**"]"#;
        }
        "is not valid YAML" => {
            let (_, value) = entry_mut(&mut entries, "keep");
            *value = r#"["givn/specs/**"#;
        }
        r#"holds a scalar for the key "keep""# => {
            let (_, value) = entry_mut(&mut entries, "keep");
            *value = r#""givn/specs/**""#;
        }
        r#"sets guidance access to "clean-room""# => {
            guidance = Some(guidance_block(&[("access", r#""clean-room""#)], None));
        }
        r#"sets guidance outcome to "discard""# => {
            guidance = Some(guidance_block(&[("outcome", r#""discard""#)], None));
        }
        r#"sets guidance scope to "module""# => {
            guidance = Some(guidance_block(&[("scope", r#""module""#)], None));
        }
        r#"adds an unknown guidance key "mode""# => {
            guidance = Some(guidance_block(&[], Some(("mode", r#""explicit""#))));
        }
        r#"sets guidance fresh_subagent to "yes""# => {
            guidance = Some(guidance_block(&[("fresh_subagent", r#""yes""#)], None));
        }
        r#"sets guidance default_rebuild to "yes""# => {
            guidance = Some(guidance_block(&[("default_rebuild", r#""yes""#)], None));
        }
        other => panic!("unhandled Ise configuration mutation '{other}'"),
    }
    config_text(&entries, guidance)
}

/// The guidance fixture without a `guidance:` section: the absent section
/// resolves to the defaults.
fn ise_config_without_guidance() -> String {
    config_text(&GUIDANCE_CONFIG_ENTRIES, None)
}

/// The guidance fixture that omits the default rebuild setting, so the
/// loader's default value applies.
fn ise_config_omitting_default_rebuild() -> String {
    config_text(
        &GUIDANCE_CONFIG_ENTRIES,
        Some(guidance_block_omitting(&[], &["default_rebuild"], None)),
    )
}

/// The guidance fixture that enables default rebuild explicitly, so the
/// accepted value differs from the default.
fn ise_config_with_default_rebuild() -> String {
    config_text(
        &GUIDANCE_CONFIG_ENTRIES,
        Some(guidance_block(&[("default_rebuild", "true")], None)),
    )
}

/// The guidance fixture with a `guidance:` section that declares every axis
/// explicitly, so the accepted value is distinguishable from the default.
fn ise_config_with_valid_guidance() -> String {
    config_text(
        &GUIDANCE_CONFIG_ENTRIES,
        Some(guidance_block(
            &[
                ("scope", "system"),
                ("access", "working-tree"),
                ("outcome", "adopt"),
                ("fresh_subagent", "true"),
            ],
            None,
        )),
    )
}

// --- Given -----------------------------------------------------------------

#[given(
    regex = r"^an ise-enabled project selecting opencode whose Ise configuration (.+) and whose bytes are recorded$"
)]
fn ise_project_with_recorded_config(world: &mut GivnWorld, mutation: String) {
    let config = ise_config_for(&mutation);
    ise_enabled_project(world);
    write_ise_config(world, &config);
    world.ise_config.recorded = Some(config);
}

#[given(
    "an ise-enabled project selecting opencode whose Ise configuration omits the guidance section"
)]
fn ise_project_without_guidance(world: &mut GivnWorld) {
    ise_enabled_project(world);
    write_ise_config(world, &ise_config_without_guidance());
}

#[given(
    "an ise-enabled project selecting opencode whose Ise configuration omits the default rebuild setting"
)]
fn ise_project_without_default_rebuild(world: &mut GivnWorld) {
    ise_enabled_project(world);
    write_ise_config(world, &ise_config_omitting_default_rebuild());
}

#[given(
    "an ise-enabled project selecting opencode whose Ise configuration sets guidance default_rebuild to true"
)]
fn ise_project_with_default_rebuild_enabled(world: &mut GivnWorld) {
    ise_enabled_project(world);
    write_ise_config(world, &ise_config_with_default_rebuild());
}

#[given(
    "an ise-enabled project selecting opencode whose Ise configuration sets guidance scope \"system\", access \"working-tree\", outcome \"adopt\", and fresh_subagent true"
)]
fn ise_project_with_valid_guidance(world: &mut GivnWorld) {
    ise_enabled_project(world);
    write_ise_config(world, &ise_config_with_valid_guidance());
}

#[given(
    "an ise-enabled project selecting opencode whose Ise configuration declares the retired key \"behavior\""
)]
fn ise_project_with_the_retired_behavior_key(world: &mut GivnWorld) {
    ise_enabled_project(world);
    write_ise_config(
        world,
        &ise_config_for("declares the retired key \"behavior\""),
    );
}

#[given(
    "an ise-enabled project selecting opencode whose Ise configuration places rebuild files under keep"
)]
fn ise_project_with_build_input_config(world: &mut GivnWorld) {
    ise_enabled_project(world);
    write_ise_config(
        world,
        &crate::steps::ise_worktree_support::build_input_ise_config("\"tests/e2e\""),
    );
    crate::steps::ise_worktree_support::write_build_inputs(env(world));
    let manifest = env(world).path("tests/e2e/Cargo.toml");
    std::fs::create_dir_all(manifest.parent().expect("the manifest has a parent"))
        .expect("create the End-to-end package directory");
    std::fs::write(&manifest, "[package]\nname = \"e2e\"\n")
        .expect("write the End-to-end package manifest");
}

#[given("an ise-enabled project selecting opencode whose Ise configuration is not valid YAML")]
fn ise_project_with_unparsable_config(world: &mut GivnWorld) {
    ise_enabled_project(world);
    write_ise_config(world, &ise_config_for("is not valid YAML"));
}

#[given(
    "an ise-enabled project selecting opencode whose Ise configuration holds a scalar for the key \"keep\""
)]
fn ise_project_with_scalar_key(world: &mut GivnWorld) {
    ise_enabled_project(world);
    write_ise_config(
        world,
        &ise_config_for(r#"holds a scalar for the key "keep""#),
    );
}

#[given("an ise-enabled project selecting opencode whose Ise configuration path is a directory")]
fn ise_project_with_directory_config(world: &mut GivnWorld) {
    ise_enabled_project(world);
    // Enabling `ise` scaffolds the Ise configuration, so the path is occupied
    // by a file before the directory replaces it.
    let path = env(world).path(ISE_CONFIG_PATH);
    if path.is_file() {
        std::fs::remove_file(&path).expect("remove the scaffolded Ise configuration");
    }
    std::fs::create_dir(&path).expect("create the directory occupying the Ise-configuration path");
}

#[given(
    "an ise-enabled project selecting opencode whose Ise configuration misspells the key \"keep\" as \"keeep\""
)]
fn ise_project_with_misspelled_key(world: &mut GivnWorld) {
    ise_enabled_project(world);
    write_ise_config(
        world,
        &ise_config_for(r#"misspells the key "keep" as "keeep""#),
    );
}

#[given(
    "an initialized project selecting opencode with ise disabled and a malformed Ise configuration"
)]
fn ise_disabled_project_with_malformed_config(world: &mut GivnWorld) {
    world.env = Some(common::make_init_root());
    let output = common::run_givn(env(world), &["addons", "disable", "ise"]);
    assert!(
        output.status.success(),
        "givn addons disable ise failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    write_ise_config(world, &ise_config_for(r#"adds the key "components""#));
}

// --- Then ------------------------------------------------------------------

#[then("the Ise configuration bytes equal the recorded bytes")]
fn ise_config_bytes_equal_recorded(world: &mut GivnWorld) {
    let recorded = world
        .ise_config
        .recorded
        .clone()
        .expect("the Given records the Ise configuration bytes first");
    let after = std::fs::read_to_string(env(world).path(ISE_CONFIG_PATH))
        .expect("read the Ise configuration after the lint run");
    assert_eq!(
        after, recorded,
        "the Ise configuration was written by the lint run"
    );
}

#[then(regex = r#"^stderr does not report the omitted key "(.*)"$"#)]
fn stderr_does_not_report_the_omitted_key(world: &mut GivnWorld, key: String) {
    let observed = stderr(world);
    let missing_key = format!("missing key '{key}'");
    assert!(
        !observed.contains(&missing_key),
        "stderr reports the omitted key '{key}' besides the unknown key:\n{observed}"
    );
}

#[then(regex = r#"^the command exits 1 and names "([^"]+)"$"#)]
fn exits_one_and_names(world: &mut GivnWorld, name: String) {
    let out = output(world);
    assert_eq!(out.status.code(), Some(1), "stderr={}", stderr(world));
    let observed = stderr(world);
    assert!(
        observed.contains(&name),
        "stderr does not name {name:?}:\n{observed}"
    );
}

/// An Ise-configuration schema refusal is the blocking `[ISE  ]` finding: the
/// configuration is absent, unreadable, or not valid YAML.
#[then("stderr contains no Ise-configuration error")]
fn stderr_contains_no_ise_config_error(world: &mut GivnWorld) {
    let observed = stderr(world);
    assert!(
        !observed.contains("[ISE  ]"),
        "stderr carries an Ise-configuration refusal:\n{observed}"
    );
}

/// The fixture declares every build input the whole-product rebuild reads, so
/// no advisory may report a declared path as missing or inside the End-to-end
/// boundary.
#[then("stderr contains no declared-path advisory for the rebuild files")]
fn stderr_contains_no_declared_path_advisory_for_the_build_inputs(world: &mut GivnWorld) {
    const BUILD_INPUT_SUBJECTS: [&str; 5] = [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "assets/",
        "e2e",
    ];
    let observed = stderr(world);
    for line in observed
        .lines()
        .filter(|line| line.starts_with("[SPEC ] advisory"))
    {
        for subject in BUILD_INPUT_SUBJECTS {
            assert!(
                !line.contains(subject),
                "the declared-path advisory names the build input {subject:?}:\n{line}"
            );
        }
    }
}

#[then("stderr contains no Ise-configuration finding")]
fn stderr_contains_no_ise_config_finding(world: &mut GivnWorld) {
    let observed = stderr(world);
    assert!(
        !observed.contains(ISE_CONFIG_PATH),
        "stderr reports the Ise configuration although ise is off:\n{observed}"
    );
    assert!(
        !observed.contains("ISE  "),
        "stderr carries an Ise-configuration finding although ise is off:\n{observed}"
    );
}

/// Write an `ise`-effective configuration retaining exactly `keep`.
pub(crate) fn write_visual_ise_config(world: &GivnWorld, keep: &[&str]) {
    let entries = keep
        .iter()
        .map(|path| format!("\"{path}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let config = format!("keep: [{entries}]\ne2e: []\nsource: [\"src/**\"]\n");
    write_ise_config(world, &config);
}

#[given("the Ise configuration omits `docs/design/**` from `keep:`")]
fn ise_config_omits_docs_design(world: &mut GivnWorld) {
    write_visual_ise_config(world, &["givn/specs/**"]);
}

#[given("the Ise configuration file is absent")]
fn ise_config_file_is_absent(world: &mut GivnWorld) {
    let path = env(world).path(ISE_CONFIG_PATH);
    if path.exists() {
        std::fs::remove_file(path).expect("remove givn/ise.yaml");
    }
}

#[given("the Ise configuration is not valid YAML")]
fn ise_config_is_not_valid_yaml(world: &mut GivnWorld) {
    write_ise_config(world, "keep: [\n");
}

#[given("a project with `ise` disabled and a file at `docs/design/design-system.md`")]
fn project_with_ise_disabled_and_design_system(world: &mut GivnWorld) {
    let env = common::make_init_root();
    let output = common::run_givn(&env, &["addons", "disable", "ise"]);
    assert!(
        output.status.success(),
        "givn addons disable ise failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let path = env.path("docs/design/design-system.md");
    std::fs::create_dir_all(path.parent().expect("design system parent"))
        .expect("create docs/design");
    std::fs::write(path, "# Design system\n\nGlobal design rules.\n")
        .expect("write docs/design/design-system.md");
    world.env = Some(env);
}

#[when("the user enables the `ise` addon")]
fn user_enables_ise_addon(world: &mut GivnWorld) {
    crate::steps::user_runs(world, "givn addons enable ise".to_string());
}

#[then("stderr contains no visual keep finding")]
fn stderr_contains_no_visual_keep_finding(world: &mut GivnWorld) {
    let observed = stderr(world);
    assert!(
        !observed.contains("docs/design/")
            && !observed.contains("ise_config_docs_design_unretained"),
        "stderr carries a visual keep finding:\n{observed}"
    );
}
