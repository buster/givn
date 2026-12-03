//! Step definitions for the `check-specification-health` capability.
//!
//! Every step drives the built binary through `common::run_givn` and reads the
//! fixture tree; none imports `lint` or the Ise-configuration loader. Each
//! scenario starts from an `ise`-enabled project and rewrites the Ise
//! configuration so only the list the scenario names is populated.

use cucumber::{given, then};
use serde_json::Value;

use crate::common;
use crate::steps::{GivnWorld, stderr, stdout};

const ISE_CONFIG_PATH: &str = "givn/ise.yaml";

fn env(world: &GivnWorld) -> &common::TestEnv {
    world
        .env
        .as_ref()
        .expect("a project root is required first")
}

/// An initialized project selecting opencode with `ise` effective. Enabling
/// the addon scaffolds `givn/ise.yaml`, which each Given rewrites.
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

fn yaml_list(values: &[&str]) -> String {
    let entries = values
        .iter()
        .map(|value| format!("\"{value}\""))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{entries}]")
}

fn config(keep: &[&str], e2e: &[&str], source: &[&str]) -> String {
    format!(
        "keep: {}\ne2e: {}\nsource: {}\n",
        yaml_list(keep),
        yaml_list(e2e),
        yaml_list(source),
    )
}

fn write_ise_config(world: &GivnWorld, content: &str) {
    std::fs::write(env(world).path(ISE_CONFIG_PATH), content)
        .expect("write the Ise configuration fixture");
}

fn write_file(world: &GivnWorld, relative: &str, content: &str) {
    let path = env(world).path(relative);
    std::fs::create_dir_all(path.parent().expect("a fixture file has a parent"))
        .expect("create the fixture directory");
    std::fs::write(path, content).expect("write the fixture file");
}

// --- Given -----------------------------------------------------------------

#[given("an ise-enabled project selecting opencode with no Ise configuration file")]
fn project_without_config(world: &mut GivnWorld) {
    ise_enabled_project(world);
    let path = env(world).path(ISE_CONFIG_PATH);
    std::fs::remove_file(&path).expect("remove the scaffolded Ise configuration");
    assert!(
        !path.exists(),
        "the Ise configuration still exists after removal"
    );
}

#[given(
    regex = r#"^an ise-enabled project selecting opencode whose keep entry declares "([^"]+)"$"#
)]
fn project_with_keep_entry(world: &mut GivnWorld, path: String) {
    ise_enabled_project(world);
    write_ise_config(world, &config(&[path.as_str()], &[], &[]));
}

#[given(
    regex = r#"^an ise-enabled project selecting opencode whose keep entry declares only "([^"]+)"$"#
)]
fn project_with_only_keep_entry(world: &mut GivnWorld, path: String) {
    ise_enabled_project(world);
    write_ise_config(world, &config(&[path.as_str()], &[], &[]));
}

#[given(
    regex = r#"^an ise-enabled project selecting opencode whose e2e entry declares "([^"]+)"$"#
)]
fn project_with_e2e_entry(world: &mut GivnWorld, path: String) {
    ise_enabled_project(world);
    write_ise_config(world, &config(&[], &[path.as_str()], &[]));
}

#[given(
    "an ise-enabled Python project selecting opencode whose Ise configuration names only existing paths"
)]
fn project_with_python_config(world: &mut GivnWorld) {
    ise_enabled_project(world);
    feature_file_at(world, "givn/specs/orders/orders.feature".to_string());
    write_file(world, "src/app.py", "print('app')\n");
    write_file(world, "tests/e2e/run.py", "print('ok')\n");
    assert!(
        !env(world).path("Cargo.toml").exists(),
        "the non-Rust fixture must not carry a Cargo manifest"
    );
    write_ise_config(
        world,
        &config(&["givn/specs/**"], &["tests/e2e"], &["src/**"]),
    );
}

#[given(
    regex = r#"^an ise-enabled project selecting opencode whose e2e entry "([^"]+)" overlaps source "([^"]+)"$"#
)]
fn project_with_e2e_source_overlap(world: &mut GivnWorld, e2e: String, source: String) {
    ise_enabled_project(world);
    write_file(world, &format!("{e2e}/run.py"), "print('ok')\n");
    write_file(world, "tests/unit/check.py", "print('ok')\n");
    write_ise_config(world, &config(&[], &[e2e.as_str()], &[source.as_str()]));
}

#[given("an ise-enabled project selecting opencode with a malformed Ise configuration")]
fn project_with_malformed_config(world: &mut GivnWorld) {
    ise_enabled_project(world);
    write_ise_config(world, "keep: [\"givn/specs/**\"\n");
}

#[given("an active change with one clean delta feature")]
fn active_change_with_clean_delta_feature(world: &mut GivnWorld) {
    common::write_fixture_delta(
        env(world),
        "add-ise-config-check",
        "ise-config-check",
        "A clean delta feature is checked",
    );
}

#[given("an ise-enabled project selecting opencode with the scaffolded Ise configuration")]
fn project_with_scaffolded_config(world: &mut GivnWorld) {
    ise_enabled_project(world);
    assert!(
        env(world).path(ISE_CONFIG_PATH).is_file(),
        "enabling ise scaffolded no Ise configuration"
    );
}

#[given(regex = r#"^the path "([^"]+)" does not exist$"#)]
fn path_does_not_exist(world: &mut GivnWorld, path: String) {
    assert!(
        !env(world).path(&path).exists(),
        "expected {path:?} to be absent"
    );
}

#[given(regex = r#"^a \.feature file at "([^"]+)"$"#)]
fn feature_file_at(world: &mut GivnWorld, path: String) {
    let full = env(world).path(&path);
    let directory = full.parent().expect("a feature file has a parent");
    std::fs::create_dir_all(directory).expect("create the feature directory");
    std::fs::write(
        &full,
        "Feature: Billing\n\n  Scenario: An invoice is issued\n    Given a customer exists\n    Then an invoice is issued\n",
    )
    .expect("write the feature file");
    let usecase = directory
        .file_name()
        .and_then(|name| name.to_str())
        .expect("the feature directory names its use case");
    let capability = full
        .file_stem()
        .and_then(|name| name.to_str())
        .expect("the feature file names its capability");
    std::fs::write(
        directory.join("usecase.md"),
        format!(
            "# Use case: {usecase}\n\n## Level\n\n!\n\n## Actors\n\n- Operator\n\n## Goal\n\nInspect behavior.\n\n## Trigger\n\nThe operator asks.\n\n## Preconditions\n\n- The project exists.\n\n## Main flow\n\n1. Inspect.\n\n## Extensions\n\n- none\n\n## Rules\n\n- The project remains valid.\n\n## Examples\n\n- A project.\n\n## Minimal guarantee\n\nThe project remains inspectable.\n\n## Success guarantee\n\nThe result is visible.\n\n## Personas\n\n- none\n\n## Capabilities\n\n- {capability}\n\n## Interactions\n\n- none\n\n## Includes\n\n- none\n\n## Extends\n\n- none\n\n## Out of scope\n\nNothing.\n\n## Diagram\n\n```mermaid\nflowchart LR\n  A --> B\n```\n"
        ),
    )
    .expect("write the use-case document");
}

// --- Then ------------------------------------------------------------------

#[then("stderr reports the missing e2e package once")]
fn missing_e2e_package_reported_once(world: &mut GivnWorld) {
    let observed = stderr(world);
    let count = observed
        .lines()
        .filter(|line| line.contains("'e2e' entry") && line.contains("matches no path"))
        .count();
    assert_eq!(
        count, 1,
        "expected exactly one missing e2e path finding:\n{observed}"
    );
}

#[then("stderr contains no Ise-configuration advisory")]
fn stderr_contains_no_ise_config_advisory(world: &mut GivnWorld) {
    let observed = stderr(world);
    assert!(
        !observed.contains("[ISE  ]"),
        "stderr carries an Ise-configuration advisory:\n{observed}"
    );
}

#[then(regex = r#"^stdout reports a finding with severity "([^"]+)" naming "([^"]+)"$"#)]
fn stdout_reports_finding(world: &mut GivnWorld, severity: String, needle: String) {
    let observed = stdout(world);
    let findings: Vec<Value> =
        serde_json::from_str(&observed).expect("stdout is a JSON finding array");
    let matching = findings.iter().find(|finding| {
        finding["severity"].as_str() == Some(severity.as_str())
            && (finding["files"].as_array().is_some_and(|files| {
                files
                    .iter()
                    .any(|file| file.as_str() == Some(needle.as_str()))
            }) || finding["titles"].as_array().is_some_and(|titles| {
                titles.iter().any(|title| {
                    title
                        .as_str()
                        .is_some_and(|title| title.contains(needle.as_str()))
                })
            }))
    });
    let finding =
        matching.unwrap_or_else(|| panic!("no {severity} finding names {needle:?}:\n{observed}"));
    assert!(
        finding["kind"]
            .as_str()
            .is_some_and(|kind| !kind.is_empty()),
        "the finding carries no kind: {finding}"
    );
}
