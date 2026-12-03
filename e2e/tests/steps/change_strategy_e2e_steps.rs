//! E2E step definitions for the `ise-rebuild-decision` capability.
//!
//! The scenario requests the served design guidance on an `ise`-enabled
//! project with one active change and asserts the rebuild-decision block; it
//! never reads the asset.

use crate::steps::GivnWorld;
use crate::steps::serve_extended_rules_steps as serving;
use cucumber::{then, when};

fn served_guidance(world: &GivnWorld) -> String {
    crate::steps::stdout(world)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[when("the consumer requests the design guidance for an active change")]
fn consumer_requests_design_guidance(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.last_output = Some(serving::request_change_guidance(env, "design"));
    world.last_command = Some("instructions".to_string());
}

#[then(
    "the served design guidance requires exactly one Ise rebuild decision as a `Decides D` entry"
)]
fn served_design_requires_one_rebuild_decision(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("records one `Ise rebuild decision`")
            && content.contains("as a `Decides D<n>` entry"),
        "the served design guidance does not require one Ise rebuild decision in the Decisions ledger: {content}"
    );
}

#[then(
    "the served design guidance names \"Rebuild scope\", \"Rebuild access\", and \"Rebuild outcome\""
)]
fn served_design_names_the_three_axes(world: &mut GivnWorld) {
    let content = served_guidance(world);
    for axis in ["`Rebuild scope`", "`Rebuild access`", "`Rebuild outcome`"] {
        assert!(
            content.contains(axis),
            "the served design guidance does not name {axis}: {content}"
        );
    }
}

#[then(
    "the served design guidance records \"component\" or \"system\", \"working-tree\" or \"clean-room\", and \"adopt\" or \"discard\""
)]
fn served_design_records_the_axis_values(world: &mut GivnWorld) {
    let content = served_guidance(world);
    for value in [
        "`component`",
        "`system`",
        "`working-tree`",
        "`clean-room`",
        "`adopt`",
        "`discard`",
    ] {
        assert!(
            content.contains(value),
            "the served design guidance does not record the axis value {value}: {content}"
        );
    }
}

#[then(
    "the served design guidance requires the affected consumers, the persisted state, and the rebuild boundary"
)]
fn served_design_requires_rebuild_facts(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("the affected consumers")
            && content.contains("the persisted state")
            && content.contains("the rebuild boundary"),
        "the served design guidance does not require the rebuild facts: {content}"
    );
}
