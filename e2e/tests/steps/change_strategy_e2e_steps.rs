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

#[then("the served design guidance requires a `Rebuild decision` value of `rebuild` or `skip`")]
fn served_design_requires_decision_value(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("Rebuild decision") && content.contains("`rebuild` or `skip`"),
        "the served design guidance does not require the enforced decision value: {content}"
    );
}

#[then(
    "the served design guidance states that the enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`"
)]
fn served_design_distinguishes_records(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("enforced `Rebuild decision`")
            && content.contains("distinct from the three-axis `Ise rebuild decision`"),
        "the served design guidance does not separate the records: {content}"
    );
}

#[then(
    "the served design guidance names `Rebuild targets`, `Rebuild execution`, and `Rebuild skip reason`"
)]
fn served_design_names_enforced_fields(world: &mut GivnWorld) {
    let content = served_guidance(world);
    for field in [
        "Rebuild targets",
        "Rebuild execution",
        "Rebuild skip reason",
    ] {
        assert!(
            content.contains(field),
            "the served design guidance does not name {field}: {content}"
        );
    }
}

#[then("the served design guidance names \"givn ise clean\" and \"givn ise check --since\"")]
fn served_design_names_evidence_commands(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("givn ise clean") && content.contains("givn ise check --since"),
        "the served design guidance does not name the evidence commands: {content}"
    );
}
