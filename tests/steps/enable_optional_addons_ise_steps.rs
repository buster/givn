//! Step definitions for the opt-in `ise` addon under `enable-optional-addons`.
//!
//! The registry default, the addon-independence assertions, and the config-line
//! assertions live here; the shared CLI and manifest steps stay in
//! `default_all_addons_steps` and `steps`. Step bindings are added scenario by
//! scenario at RED.

use cucumber::{given, then};

use givn::config::ise::IseConfig;

use crate::common;
use crate::steps::{GivnWorld, stdout};

fn env(world: &GivnWorld) -> &common::TestEnv {
    world
        .env
        .as_ref()
        .expect("a project root is required first")
}

#[given("an initialized project selecting opencode with outline disabled")]
fn initialized_project_with_outline_disabled(world: &mut GivnWorld) {
    world.env = Some(common::make_init_root());
    let output = common::run_givn(env(world), &["addons", "disable", "outline"]);
    assert!(
        output.status.success(),
        "givn addons disable outline failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[then(regex = r#"^givn/config\.yaml contains the line "(.*)"$"#)]
fn config_contains_line(world: &mut GivnWorld, line: String) {
    let content = std::fs::read_to_string(env(world).path("givn/config.yaml"))
        .expect("read givn/config.yaml");
    assert!(
        content.lines().any(|candidate| candidate == line),
        "givn/config.yaml has no line {:?}:\n{content}",
        line
    );
}

#[then(regex = r#"^givn/config\.yaml does not contain the line "(.*)"$"#)]
fn config_does_not_contain_line(world: &mut GivnWorld, line: String) {
    let content = std::fs::read_to_string(env(world).path("givn/config.yaml"))
        .expect("read givn/config.yaml");
    assert!(
        !content.lines().any(|candidate| candidate == line),
        "givn/config.yaml has the line {:?}:\n{content}",
        line
    );
}

#[then("the listing reports ise as disabled")]
fn listing_reports_ise_disabled(world: &mut GivnWorld) {
    let listing = stdout(world);
    assert!(
        listing.contains("[disabled]  ise"),
        "the addon listing does not report ise disabled:\n{listing}"
    );
}

#[then(
    "omitted default-on addons including arc42 and communication_policy use the same enabled defaults everywhere"
)]
fn omitted_default_on_addons_use_declared_defaults(world: &mut GivnWorld) {
    let manifest = common::effective_manifest(env(world));
    let listing = stdout(world);
    for addon in ["arc42", "communication_policy"] {
        assert_eq!(
            manifest.addons.get(addon),
            Some(true),
            "omitted addon '{addon}' did not resolve to its enabled declared default"
        );
        assert!(
            listing.contains(&format!("[enabled ]  {addon}")),
            "the listing does not report '{addon}' enabled:\n{listing}"
        );
    }
    assert!(
        env(world)
            .path(".opencode/skills/givn-domain-modeling/SKILL.md")
            .exists(),
        "the synchronized guidance omits the enabled domain-modeling skill"
    );
}

#[then(regex = r#"^the active addon settings keep "([^"]+)" (enabled|disabled)$"#)]
fn active_addon_settings_keep(world: &mut GivnWorld, addon: String, state: String) {
    let expected = state == "enabled";
    let manifest = common::effective_manifest(env(world));
    assert_eq!(
        manifest.addons.get(&addon),
        Some(expected),
        "addon '{addon}' did not stay {state}"
    );
}

/// Assert the project's explicit addon lines and its effective resolution
/// both disable exactly the named registry set, `ise` included.
#[then(regex = r#"^the active addon settings disable exactly "([^"]+)"$"#)]
fn active_addon_settings_disable_exactly(world: &mut GivnWorld, expected: String) {
    let names: Vec<&str> = expected.split(", ").collect();
    assert_eq!(
        names,
        givn::config::manifest::Addons::NAMES,
        "the scenario names a different addon set than the registry"
    );
    let content = std::fs::read_to_string(env(world).path("givn/config.yaml"))
        .expect("read givn/config.yaml");
    for name in &names {
        assert!(
            content
                .lines()
                .any(|line| line == format!("  {name}: false")),
            "givn/config.yaml has no explicit line \"  {name}: false\":\n{content}"
        );
    }
    let manifest = common::effective_manifest(env(world));
    for name in &names {
        assert_eq!(
            manifest.addons.get(name),
            Some(false),
            "addon '{name}' does not resolve to disabled"
        );
    }
}

const ISE_CONFIG_PATH: &str = "givn/ise.yaml";

/// Project bytes the preservation scenarios record: valid three-key content
/// that differs from the scaffold, so a rewrite would be visible.
const PROJECT_ISE_CONFIG: &str = "# Project-owned Ise configuration fixture.\n\
keep: [\"givn/specs/**\", \"docs/reference.md\"]\n\
e2e: []\n\
source: [\"src/**\"]\n";

fn enable_ise(env: &common::TestEnv) {
    let output = common::run_givn(env, &["addons", "enable", "ise"]);
    assert!(
        output.status.success(),
        "givn addons enable ise failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A Git-backed initialized fixture whose `ise` addon is enabled.
fn ise_enabled_project() -> common::TestEnv {
    let env = common::make_init_root();
    enable_ise(&env);
    env
}

#[given("an initialized project selecting opencode")]
fn initialized_project_selecting_opencode(world: &mut GivnWorld) {
    world.env = Some(common::make_init_root());
}

fn write_fixture(env: &common::TestEnv, path: &str) {
    let path = env.path(path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create the fixture parent");
    }
    std::fs::write(path, "fixture\n").expect("write the fixture file");
}

#[given(
    "an initialized project selecting opencode holding behavior specifications, personas, reference documentation, and a design system"
)]
fn initialized_project_with_durable_paths(world: &mut GivnWorld) {
    let env = common::make_init_root();
    for path in [
        "givn/specs/demo/demo.feature",
        "givn/personas/developer--primary-user.md",
        "docs/reference.md",
        "docs/design/design-system.md",
    ] {
        write_fixture(&env, path);
    }
    world.env = Some(env);
}

#[given(
    "an initialized project selecting opencode holding generated integrations, change artifacts, archived changes, trials, ideation records, and documentation screenshots"
)]
fn initialized_project_with_generated_paths(world: &mut GivnWorld) {
    let env = common::make_init_root();
    for path in [
        ".claude/skills/givn-propose/SKILL.md",
        "givn/changes/active-change/tasks.md",
        "givn/archive/old-change/proposal.md",
        "givn/trials/2026-12-03/report.md",
        "givn/ideation/topic/frame.md",
        "docs/screenshots/home.png",
    ] {
        write_fixture(&env, path);
    }
    world.env = Some(env);
}

#[given("an ise-enabled project selecting opencode")]
fn ise_enabled_project_selecting_opencode(world: &mut GivnWorld) {
    world.env = Some(ise_enabled_project());
}

const LOCK_FIXTURE_CHANGE: &str = "add-ise-config-check";

/// The lock a change created before `ise` existed recorded: the six
/// default-on addons, no `ise` key.
const PRE_ISE_LOCK: &str = r"version: 1
addons:
  arc42: true
  communication_policy: true
  readme: true
  coverage: true
  domain_modeling: true
  outline: true
overrides: []
";

#[given("an active change whose addon lock lists the six default-on addons and omits \"ise\"")]
fn active_change_with_pre_ise_lock(world: &mut GivnWorld) {
    let env = env(world);
    common::write_fixture_delta(
        env,
        LOCK_FIXTURE_CHANGE,
        "addon-lock",
        "Lock acceptance fixture behavior",
    );
    std::fs::write(
        env.path(&format!(
            "givn/changes/{LOCK_FIXTURE_CHANGE}/config-lock.yaml"
        )),
        PRE_ISE_LOCK,
    )
    .expect("write the pre-ise add-on lock");
}

#[given(regex = r#"^an Ise configuration at "([^"]+)" whose bytes are recorded$"#)]
fn ise_config_at_path_with_recorded_bytes(world: &mut GivnWorld, path: String) {
    std::fs::write(env(world).path(&path), PROJECT_ISE_CONFIG)
        .expect("write the project-owned Ise configuration");
    world.ise_config.recorded = Some(PROJECT_ISE_CONFIG.to_string());
}

#[given("an ise-enabled project selecting opencode whose Ise configuration bytes are recorded")]
fn ise_enabled_project_with_recorded_config(world: &mut GivnWorld) {
    let env = ise_enabled_project();
    std::fs::write(env.path(ISE_CONFIG_PATH), PROJECT_ISE_CONFIG)
        .expect("write the project-owned Ise configuration");
    world.ise_config.recorded = Some(PROJECT_ISE_CONFIG.to_string());
    world.env = Some(env);
}

#[given(regex = r#"^the path "([^"]+)" is a directory$"#)]
fn path_is_a_directory(world: &mut GivnWorld, path: String) {
    std::fs::create_dir(env(world).path(&path)).expect("create the directory occupying the path");
}

#[then(regex = r#"^stdout names "([^"]+)"$"#)]
fn stdout_names(world: &mut GivnWorld, needle: String) {
    let observed = stdout(world);
    assert!(
        observed.contains(&needle),
        "stdout does not name {needle:?}:\n{observed}"
    );
}

/// The four top-level keys and the guidance defaults of a scaffolded Ise
/// configuration. The production loader is the single reader, so a block-style
/// `keep:` list and empty `e2e:`/`source:` lists are asserted without a second
/// parser.
fn assert_scaffolded_ise_config(world: &GivnWorld) {
    let config = loaded_ise_config(world);
    assert!(
        !config.keep_entries().is_empty(),
        "the scaffolded Ise configuration carries an empty keep seed"
    );
    assert!(
        config.e2e_entries().is_empty(),
        "the scaffolded Ise configuration declares an e2e entry: {:?}",
        config.e2e_entries()
    );
    assert!(
        config.source_roots().is_empty(),
        "the scaffolded Ise configuration declares a source entry: {:?}",
        config.source_roots()
    );
    let guidance = config.guidance();
    assert_eq!(guidance.scope().as_str(), "component");
    assert_eq!(guidance.access().as_str(), "working-tree");
    assert_eq!(guidance.outcome().as_str(), "adopt");
    assert!(!guidance.fresh_subagent());
    assert!(!guidance.default_rebuild());
}

fn loaded_ise_config(world: &GivnWorld) -> IseConfig {
    IseConfig::load(&env(world).root())
        .expect("the scaffolded Ise configuration loads")
        .expect("the scaffolded Ise configuration exists")
}

#[then(regex = r"^the Ise configuration keeps exactly (\d+) paths$")]
fn ise_config_keeps_exactly(world: &mut GivnWorld, count: usize) {
    let config = loaded_ise_config(world);
    assert_eq!(
        config.keep_entries().len(),
        count,
        "unexpected keep seed: {:?}",
        config.keep_entries()
    );
}

#[then(regex = r#"^the Ise configuration keeps "(.*)"$"#)]
fn ise_config_keeps(world: &mut GivnWorld, entry: String) {
    let config = loaded_ise_config(world);
    assert!(
        config
            .keep_entries()
            .iter()
            .any(|candidate| candidate == &entry),
        "the keep seed does not name {entry:?}: {:?}",
        config.keep_entries()
    );
}

#[then(regex = r#"^the Ise configuration does not keep "(.*)"$"#)]
fn ise_config_does_not_keep(world: &mut GivnWorld, entry: String) {
    let config = loaded_ise_config(world);
    assert!(
        !config
            .keep_entries()
            .iter()
            .any(|candidate| candidate == &entry),
        "the keep seed unexpectedly names {entry:?}: {:?}",
        config.keep_entries()
    );
}

#[then("the Ise configuration declares no e2e entry")]
fn ise_config_has_no_e2e(world: &mut GivnWorld) {
    let config = loaded_ise_config(world);
    assert!(
        config.e2e_entries().is_empty(),
        "the Ise configuration declares an e2e entry: {:?}",
        config.e2e_entries()
    );
}

#[then("the Ise configuration declares no source entry")]
fn ise_config_has_no_source(world: &mut GivnWorld) {
    let config = loaded_ise_config(world);
    assert!(
        config.source_roots().is_empty(),
        "the Ise configuration declares a source entry: {:?}",
        config.source_roots()
    );
}

#[then("the Ise configuration names exactly keep, e2e, and source")]
fn ise_config_names_three_keys(world: &mut GivnWorld) {
    assert_scaffolded_ise_config(world);
}

#[then("the Ise configuration names keep, e2e, source, and default guidance")]
fn ise_config_names_default_guidance(world: &mut GivnWorld) {
    assert_scaffolded_ise_config(world);
}

#[then("the Ise configuration names the default rebuild setting with false")]
fn ise_config_names_default_rebuild_false(world: &mut GivnWorld) {
    let content = std::fs::read_to_string(env(world).path(ISE_CONFIG_PATH))
        .expect("read the scaffolded Ise configuration");
    assert!(
        content
            .lines()
            .any(|line| line == "  default_rebuild: false"),
        "the Ise configuration does not name default_rebuild false:\n{content}"
    );
}
