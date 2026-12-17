//! E2E step definitions for the `visual-reference-step` capability.

use cucumber::given;

use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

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
}
