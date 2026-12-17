//! Step definitions for the `visual-reference-step` capability.

use cucumber::{given, then};

use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

#[then(regex = r"^the user runs `([^`]+)`$")]
fn user_runs_after_then(world: &mut GivnWorld, command: String) {
    crate::steps::user_runs(world, command);
}

fn current_change_dir(world: &GivnWorld) -> std::path::PathBuf {
    let env = support::env(world);
    let id = world
        .visual_contract
        .last_change_id
        .as_deref()
        .expect("a change fixture must exist first");
    support::change_dir(env, id)
}

fn write_e2e_reference_steps(
    change_dir: &std::path::Path,
    screen: &str,
    state: &str,
    sizes: &[&str],
) {
    let steps: String = sizes
        .iter()
        .map(|size| {
            format!(
                "    Then record visual reference \"docs/design/screens/{screen}/{size}--{state}.png\"\n"
            )
        })
        .collect();
    let feature = format!(
        "@givn.delta @visual-reference-step\nFeature: Visual reference step\n\n  @givn.added @e2e\n  Scenario: Consumer records a visual reference\n    Given a fixture screen state\n{steps}"
    );
    support::write_delta_feature(change_dir, "visual-reference-step", &feature);
}

#[given(
    regex = r#"^the change's delta spec contains a visual reference step for `([^`]+)` state `([^`]+)` at both default web sizes$"#
)]
fn delta_spec_reference_steps(world: &mut GivnWorld, screen: String, state: String) {
    let change_dir = current_change_dir(world);
    write_e2e_reference_steps(&change_dir, &screen, &state, &["360x780", "1920x1080"]);
}

#[given(
    regex = r#"^the change's delta spec contains no visual reference step for `([^`]+)` state `([^`]+)`$"#
)]
fn delta_spec_contains_no_reference_step(world: &mut GivnWorld, screen: String, state: String) {
    let change_dir = current_change_dir(world);
    let feature = format!(
        "@givn.delta @visual-reference-step\nFeature: Visual reference step\n\n  @givn.added @e2e\n  Scenario: Consumer observes the {screen} {state} state\n    Given a fixture screen state\n    Then the fixture observes the screen\n"
    );
    support::write_delta_feature(&change_dir, "visual-reference-step", &feature);
}

#[given(
    regex = r#"^a change "([^"]+)" whose delta spec contains an @e2e scenario with `Then record visual reference "([^"]+)"`$"#
)]
fn change_delta_e2e_reference_step(world: &mut GivnWorld, id: String, path: String) {
    let env = support::env(world);
    let change_dir = support::start_change(env, &id);
    let feature = format!(
        "@givn.delta @visual-reference-step\nFeature: Visual reference step\n\n  @givn.added @e2e\n  Scenario: Consumer records a visual reference\n    Given a fixture screen state\n    Then record visual reference \"{path}\"\n"
    );
    support::write_delta_feature(&change_dir, "visual-reference-step", &feature);
    world.visual_contract.last_change_id = Some(id.clone());
    world.last_change_id = Some(id);
}

#[given(regex = r#"^a change "([^"]+)" whose two @e2e scenarios record `([^`]+)`$"#)]
fn change_two_e2e_scenarios_record_path(world: &mut GivnWorld, id: String, path: String) {
    let env = support::env(world);
    let change_dir = support::start_change(env, &id);
    let feature = format!(
        "@givn.delta @visual-reference-step\nFeature: Visual reference step\n\n  @givn.added @e2e\n  Scenario: First consumer records the reference\n    Given a fixture screen state\n    Then record visual reference \"{path}\"\n\n  @givn.added @e2e\n  Scenario: Second consumer records the reference\n    Given a fixture screen state\n    Then record visual reference \"{path}\"\n"
    );
    support::write_delta_feature(&change_dir, "visual-reference-step", &feature);
    world.visual_contract.last_change_id = Some(id.clone());
    world.last_change_id = Some(id);
}

#[given(
    regex = r#"^a change "([^"]+)" whose regular scenario contains `Then record visual reference "([^"]+)"`$"#
)]
fn change_regular_scenario_reference_step(world: &mut GivnWorld, id: String, path: String) {
    let env = support::env(world);
    let change_dir = support::start_change(env, &id);
    let feature = format!(
        "@givn.delta @visual-reference-step\nFeature: Visual reference step\n\n  @givn.added\n  Scenario: Regular consumer records the reference\n    Given a fixture screen state\n    Then record visual reference \"{path}\"\n"
    );
    support::write_delta_feature(&change_dir, "visual-reference-step", &feature);
    world.visual_contract.last_change_id = Some(id.clone());
    world.last_change_id = Some(id);
}
