//! Step definitions for the `ise-config` capability.
//!
//! Every step drives the built binary (`common::run_givn`) and reads the
//! fixture tree; none imports the Ise-configuration loader. The Ise configuration
//! fixture is one valid three-key file that each scenario breaks in exactly one
//! way, so a refusal is attributable to the mutation the scenario names.

use cucumber::{given, then};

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
        other => panic!("unhandled Ise configuration mutation '{other}'"),
    }
    let mut config = entries
        .iter()
        .map(|(key, value)| format!("{key}: {value}"))
        .collect::<Vec<_>>()
        .join("\n");
    config.push('\n');
    config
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
