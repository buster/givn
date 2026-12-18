//! Step definitions for the `visual-approval` capability.

use cucumber::{given, then, when};

use crate::common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

fn project(world: &GivnWorld) -> &common::TestEnv {
    support::env(world)
}

#[given(regex = r##"^the project sets `visual-approval: ([^`]+)` in `givn/config\.yaml`$"##)]
fn project_sets_visual_approval_policy(world: &mut GivnWorld, value: String) {
    support::set_visual_approval_policy(project(world), &value);
}

#[when(regex = r##"^the user changes the visual approval policy to `([^`]+)`$"##)]
fn user_changes_visual_approval_policy(world: &mut GivnWorld, value: String) {
    support::set_visual_approval_policy(project(world), &value);
}

#[given("the project disables the `ise` addon")]
fn project_disables_ise_addon(world: &mut GivnWorld) {
    crate::steps::template_conditional_rendering_support::set_addon(world, "ise", false);
}

#[given(regex = r##"^the project adds `([^`]+)` to `givn/ise\.yaml`$"##)]
fn project_adds_to_ise_yaml(world: &mut GivnWorld, declaration: String) {
    let path = project(world).path("givn/ise.yaml");
    let mut content =
        std::fs::read_to_string(&path).expect("read givn/ise.yaml for the fixture declaration");
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(&declaration);
    content.push('\n');
    std::fs::write(&path, content).expect("write givn/ise.yaml");
}

#[then(regex = r##"^the change lock for "([^"]+)" records `visual-approval: ([^`]+)`$"##)]
fn change_lock_records_visual_approval(world: &mut GivnWorld, id: String, expected: String) {
    let recorded = support::lock_visual_approval(project(world), &id);
    assert_eq!(
        recorded.as_deref(),
        Some(expected.as_str()),
        "change lock for '{id}' did not record the frozen visual-approval policy"
    );
}

#[given(
    regex = r##"^the change "([^"]+)" declares a complete visual change with passing review$"##
)]
fn change_declares_complete_visual_change(world: &mut GivnWorld, id: String) {
    let env = support::env(world);
    let change = support::change_dir(env, &id);
    assert!(
        change.is_dir(),
        "change '{id}' must exist before declaring its visual change"
    );
    support::write_design(
        &change,
        &support::design_with_contract("web", "reader (default)"),
    );
    let steps = "    Then record visual reference \"docs/design/screens/reader/360x780--default.png\"\n    Then record visual reference \"docs/design/screens/reader/1920x1080--default.png\"\n";
    let feature = format!(
        "@givn.delta @visual-fixture\nFeature: Visual fixture\n\n  @givn.added @e2e\n  Scenario: Consumer records the reader default visual reference\n    Given a fixture screen state\n{steps}"
    );
    support::write_delta_feature(&change, "visual-fixture", &feature);
    for relative in [
        "reader/360x780--default.png",
        "reader/1920x1080--default.png",
    ] {
        support::write_evidence_for_size(&change, relative);
    }
    support::ensure_fixture_persona(&env.root());
    std::fs::write(
        change.join("review.md"),
        "# Review: fixture\n\nREADME-IMPACT: none\n\nPERSONAS: fixture-persona\n\nREVIEW: PASS\n\nVISUAL-REVIEW: PASS\n",
    )
    .expect("write review.md");
    common::clear_no_behavior_fixture(env, &id);
    common::declare_fixture_routing(env, &id);
    crate::steps::run_declaration_fixtures_support::declare_run(world, "cli");
    world.last_change_id = Some(id.clone());
    world.visual_contract.last_change_id = Some(id);
}
