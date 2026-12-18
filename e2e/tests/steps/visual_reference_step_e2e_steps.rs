//! E2E step definitions for the `visual-reference-step` capability.

use cucumber::{given, then};

use crate::steps::GivnWorld;
use crate::steps::development_report_e2e_steps;
use crate::steps::visual_contract_support as support;

#[then(regex = r#"^record visual reference "([^"]+)"$"#)]
fn record_visual_reference(world: &mut GivnWorld, canonical: String) {
    let driver = development_report_e2e_steps::ensure_visual_reference_browser(world);
    driver.record_visual_reference(&canonical);
}

#[given(
    regex = r#"^a change "([^"]+)" whose design declares `Interface: ([^`]+)` and `Screens: ([^`]+)`$"#
)]
fn change_declares_interface_and_screens(
    world: &mut GivnWorld,
    id: String,
    interface: String,
    screens: String,
) {
    let env = support::env(world);
    let change = support::start_change(env, &id);
    support::write_design(
        &change,
        &support::design_with_contract(&interface, &screens),
    );
    let design = std::fs::read_to_string(change.join("design.md")).expect("read written design.md");
    assert!(
        design.contains(&format!("- Interface: {interface}"))
            && design.contains(&format!("- Screens: {screens}")),
        "the design fixture does not declare `Interface: {interface}` and `Screens: {screens}`:\n{design}"
    );
    world.last_change_id = Some(id);
}

#[given(
    regex = r#"^the change's delta spec contains an @e2e scenario with visual reference steps for `([^`]+)` state `([^`]+)` at both default web sizes$"#
)]
fn change_delta_reference_steps_web(world: &mut GivnWorld, screen: String, state: String) {
    let env = support::env(world);
    let id = support::current_change_id(world);
    let change = support::change_dir(env, &id);
    support::write_visual_reference_delta(env, &change, "web", &screen, &state);
    let feature =
        std::fs::read_to_string(change.join("specs/visual-fixture/visual-fixture.feature"))
            .expect("read written delta feature");
    assert!(
        feature.contains("@e2e")
            && ["360x780", "1920x1080"]
                .iter()
                .all(|size| feature.contains(&format!(
                    "record visual reference \"docs/design/screens/{screen}/{size}--{state}.png\""
                ))),
        "the delta fixture does not carry both @e2e visual reference steps:\n{feature}"
    );
}
