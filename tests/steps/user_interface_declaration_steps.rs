//! Step definitions for the `declare-user-interfaces` capability.
//!
//! Covers the project-level `user-interfaces` declaration, its validation and
//! report through `givn status`, its freeze in the change lock through
//! `givn new`, the legacy advisory from `givn lint`, and the declaration
//! dispatch of `givn check design`.

use cucumber::{given, then, when};

use crate::common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

fn project(world: &mut GivnWorld) -> &common::TestEnv {
    support::project_root(world)
}

#[given(regex = r#"^a givn project declaring `([^`]+)` in `givn/config\.yaml`$"#)]
fn project_declaring(world: &mut GivnWorld, declaration: String) {
    let env = common::make_init_root();
    support::replace_config_declaration(&env, &declaration);
    world.env = Some(env);
}

#[given(
    regex = r#"^a givn project with a change "([^"]+)" whose design omits the Visual Design Contract$"#
)]
fn project_with_change_omitting_contract(world: &mut GivnWorld, id: String) {
    let env = common::make_init_root();
    let change = support::start_change(&env, &id);
    support::write_design_without_contract(&change);
    world.env = Some(env);
}

#[given(regex = r#"^a change "([^"]+)" whose design omits the Visual Design Contract$"#)]
fn change_omitting_contract(world: &mut GivnWorld, id: String) {
    let env = project(world);
    let change = support::start_change(env, &id);
    support::write_design_without_contract(&change);
    crate::steps::workflow_enforcement_steps::declare_fixture_review_baseline(world, &id);
    world.last_change_id = Some(id.clone());
    world.visual_contract.last_change_id = Some(id);
}

#[when(regex = r#"^the user starts a change "([^"]+)"$"#)]
fn user_starts_change(world: &mut GivnWorld, id: String) {
    let env = project(world);
    support::start_change(env, &id);
}

#[given(regex = r#"^the user starts a change "([^"]+)"$"#)]
fn user_starts_change_given(world: &mut GivnWorld, id: String) {
    let env = project(world);
    support::start_change(env, &id);
}

#[given(regex = r#"^a change "([^"]+)" started from that declaration$"#)]
fn change_started_from_declaration(world: &mut GivnWorld, id: String) {
    let env = project(world);
    support::start_change(env, &id);
}

#[when(regex = r#"^the user edits `givn/config\.yaml` to `([^`]+)`$"#)]
fn user_edits_config(world: &mut GivnWorld, declaration: String) {
    let env = project(world);
    support::replace_config_declaration(env, &declaration);
}

#[when(regex = r#"^the user removes the `user-interfaces` key from `givn/config\.yaml`$"#)]
fn user_removes_user_interfaces_key(world: &mut GivnWorld) {
    let env = project(world);
    support::replace_config_declaration(env, "# legacy visual path");
    assert!(
        support::declared_interfaces(env).is_none(),
        "the removed user-interfaces key still parses as declared"
    );
}

#[then(regex = r#"^the change lock for "([^"]+)" records `user-interfaces: \[([^\]]+)\]`$"#)]
fn change_lock_records_declaration(world: &mut GivnWorld, id: String, expected: String) {
    let env = support::env(world);
    let expected: Vec<String> = expected
        .split(',')
        .map(|value| value.trim().to_string())
        .collect();
    let recorded = support::lock_interfaces(env, &id);
    assert_eq!(
        recorded.as_deref(),
        Some(expected.as_slice()),
        "change lock for '{id}' did not record the canonical user-interfaces list",
    );
}

#[given(
    regex = r#"^a givn project whose `givn/config\.yaml` declaration is "([^"]*)" and whose bytes are recorded$"#
)]
fn project_with_recorded_declaration(world: &mut GivnWorld, declaration: String) {
    let env = common::make_init_root();
    support::replace_config_declaration(&env, &declaration);
    world.visual_contract.recorded_config_bytes =
        Some(std::fs::read(env.path("givn/config.yaml")).expect("read recorded givn/config.yaml"));
    world.env = Some(env);
}

#[given(regex = r#"^the `givn/config\.yaml` bytes are recorded$"#)]
fn config_bytes_are_recorded(world: &mut GivnWorld) {
    let env = support::env(world);
    world.visual_contract.recorded_config_bytes =
        Some(std::fs::read(env.path("givn/config.yaml")).expect("read recorded givn/config.yaml"));
}

#[then(regex = r#"^the `givn/config\.yaml` bytes equal the recorded bytes$"#)]
fn config_bytes_equal_recorded(world: &mut GivnWorld) {
    let env = support::env(world);
    let recorded = world
        .visual_contract
        .recorded_config_bytes
        .clone()
        .expect("no recorded givn/config.yaml bytes");
    let actual = std::fs::read(env.path("givn/config.yaml")).expect("read givn/config.yaml");
    assert_eq!(
        actual,
        recorded,
        "the refused declaration rewrote givn/config.yaml:\n{}",
        String::from_utf8_lossy(&actual)
    );
}

#[given("a givn project with a givn directory but no configuration file")]
fn project_without_configuration_file(world: &mut GivnWorld) {
    let env = common::make_init_root();
    std::fs::remove_file(env.path("givn/config.yaml")).expect("remove configuration file");
    common::git_commit_all(&env, "fixture: remove configuration file");
    world.env = Some(env);
}

#[given(regex = r#"^a givn project without a `user-interfaces` key in `givn/config\.yaml`$"#)]
fn project_without_declaration(world: &mut GivnWorld) {
    let env = common::make_init_root();
    support::replace_config_declaration(&env, "# no user interface declaration");
    assert!(
        support::declared_interfaces(&env).is_none(),
        "the legacy fixture unexpectedly declares user interfaces"
    );
    world.env = Some(env);
}

#[given(
    regex = r"^a givn project without a `user-interfaces` key(?: in `givn/config\.yaml`)? and a clean feature$"
)]
fn project_without_declaration_and_clean_feature(world: &mut GivnWorld) {
    let env = common::make_init_root();
    support::replace_config_declaration(&env, "# no user interface declaration");
    assert!(
        support::declared_interfaces(&env).is_none(),
        "the legacy fixture unexpectedly declares user interfaces"
    );
    support::write_clean_corpus(&env);
    world.env = Some(env);
}
