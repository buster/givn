//! Step definitions for the `ise-rebuild-decision` capability.
//!
//! The scenario requests the served design or design-review guidance on an
//! `ise`-enabled project and asserts the Ise rebuild decision block; it never
//! reads the asset.

use cucumber::{given, then, when};

use crate::steps::GivnWorld;
use crate::steps::serve_extended_rules_steps as serving;

fn served_guidance(world: &GivnWorld) -> String {
    crate::steps::stdout(world)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[given(
    regex = r#"^the Ise configuration sets guidance scope "([^"]+)", access "([^"]+)", outcome "([^"]+)", and fresh_subagent (true|false)$"#
)]
fn ise_configuration_sets_guidance(
    world: &mut GivnWorld,
    scope: String,
    access: String,
    outcome: String,
    fresh_subagent: String,
) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    serving::write_guidance_config(env, &scope, &access, &outcome, fresh_subagent == "true");
}

#[given("the Ise configuration leaves the default rebuild setting at false")]
fn ise_configuration_leaves_default_rebuild_false(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    serving::write_guidance_config(env, "component", "working-tree", "adopt", false);
}

fn ise_project_synced_with_fresh_subagent_value(world: &mut GivnWorld, fresh_subagent: bool) {
    let env = crate::common::make_init_root();
    let enabled = crate::common::run_givn(&env, &["addons", "enable", "ise"]);
    assert!(
        enabled.status.success(),
        "enabling the ise addon failed: {}",
        String::from_utf8_lossy(&enabled.stderr)
    );
    let synced = crate::common::run_givn(&env, &["skills", "sync"]);
    assert!(
        synced.status.success(),
        "skill sync failed: {}",
        String::from_utf8_lossy(&synced.stderr)
    );
    serving::write_guidance_config(&env, "component", "working-tree", "adopt", fresh_subagent);
    world.env = Some(env);
}

#[given(
    "a Givn project with the ise addon enabled, the skills synchronized, and the Ise configuration setting guidance fresh_subagent true"
)]
fn ise_project_synced_with_fresh_subagent(world: &mut GivnWorld) {
    ise_project_synced_with_fresh_subagent_value(world, true);
}

#[given(
    "a Givn project with the ise addon enabled, the skills synchronized, and the Ise configuration setting guidance fresh_subagent false"
)]
fn ise_project_synced_without_fresh_subagent(world: &mut GivnWorld) {
    ise_project_synced_with_fresh_subagent_value(world, false);
}

#[when("the consumer requests the design-review guidance")]
fn consumer_requests_design_review_guidance(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.last_output = Some(serving::request_change_guidance(env, "design-review"));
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

#[then(
    "the served design guidance states that a single-component rebuild with `Rebuild access: working-tree` and `Rebuild outcome: adopt` follows the working-tree sequence"
)]
fn served_design_names_the_working_tree_sequence(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains(
            "`single-component rebuild` with `Rebuild access: working-tree` and `Rebuild outcome: adopt` follows the working-tree sequence"
        ),
        "the served design guidance does not name the working-tree rebuild practice: {content}"
    );
}

#[then("the served design guidance names the `ise` instruction as the owner of that sequence")]
fn served_design_points_at_the_ise_instruction(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("working-tree sequence in `givn instructions ise`"),
        "the served design guidance does not name the ise instruction as the sequence owner: {content}"
    );
}

#[then(
    "the served design guidance states that a change that does not rebuild records no Ise rebuild decision"
)]
fn served_design_omits_the_decision_for_a_non_rebuild(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("A change that does not rebuild records no Ise rebuild decision"),
        "the served design guidance does not omit the decision for a change that does not rebuild: {content}"
    );
}

#[then(
    "the served design-review guidance keeps a rebuilding change with a missing rebuild axis a finding"
)]
fn rebuilding_change_with_a_missing_axis_is_a_finding(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("rebuilding change with a missing axis line is a finding"),
        "the served design-review guidance omits the missing-axis requirement: {content}"
    );
}

#[then("the served design-review guidance keeps an unresolved Ise rebuild decision a finding")]
fn unresolved_rebuild_decision_is_a_finding(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("unresolved or unrecorded decision"),
        "the served design-review guidance omits the unresolved decision: {content}"
    );
    assert!(
        content.contains("is a finding"),
        "the served design-review guidance does not classify the unresolved decision: {content}"
    );
}

#[then(
    regex = r#"^the served design guidance states the configured rebuild guidance with scope "([^"]+)", access "([^"]+)", and outcome "([^"]+)"$"#
)]
fn served_design_states_configured_rebuild_guidance(
    world: &mut GivnWorld,
    scope: String,
    access: String,
    outcome: String,
) {
    serving::assert_configured_rebuild_guidance(&served_guidance(world), &scope, &access, &outcome);
}

#[then(
    "the served design guidance clarifies that the configured rebuild settings are guidance and not a runtime guarantee"
)]
fn served_design_clarifies_configured_guidance(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains(serving::CONFIGURED_GUIDANCE_ADVISORY),
        "the served design guidance does not clarify that the configured settings are advisory: {content}"
    );
}

#[then(
    "the served design guidance states that a new change rebuilds only when it explicitly records a rebuild decision"
)]
fn served_design_states_the_explicit_rebuild_decision(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains(serving::DEFAULT_REBUILD_FALSE_GUIDANCE),
        "the served design guidance does not state that a new change rebuilds only when it explicitly records a rebuild decision: {content}"
    );
}

#[then("the served design guidance includes fresh subagent rebuild guidance")]
fn served_design_includes_fresh_subagent_guidance(world: &mut GivnWorld) {
    serving::assert_fresh_subagent_guidance(&served_guidance(world));
}

#[then(
    "the served design guidance requires a `Rebuild execution` value of `fresh context` or `same context` with a reason when a requested fresh context cannot start"
)]
fn served_design_requires_the_rebuild_execution_value(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains(
            "A rebuilding change records one `Rebuild execution` value of `fresh context` or `same context`, with the reason when a requested fresh context cannot start."
        ),
        "the served design guidance does not require the rebuild execution value: {content}"
    );
}

#[then(
    "the served design guidance states that `Rebuild execution` follows the configured rebuild-context default unless the human requests otherwise"
)]
fn served_design_states_the_configured_default(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains(
            "The value follows the configured rebuild-context default unless the human explicitly requests the other context"
        ),
        "the served design guidance does not follow the configured rebuild-context default: {content}"
    );
}

#[then(
    "the served design guidance states that a human request overrides the default rebuild context"
)]
fn served_design_states_the_human_override(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("an explicit request overrides the default"),
        "the served design guidance does not let a human request override the default: {content}"
    );
}

#[then("the served design guidance states that the override never changes the configuration")]
fn served_design_states_the_override_keeps_configuration(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("never changes `givn/ise.yaml`"),
        "the served design guidance does not state that the override never changes the configuration: {content}"
    );
}

#[then("the served design guidance states that `Rebuild execution` is not a rebuild axis")]
fn served_design_states_rebuild_execution_is_not_an_axis(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains(
            "It sits beside the three axis lines inside the same entry; it is not a rebuild axis and no gate reads it."
        ),
        "the served design guidance does not state that Rebuild execution is not a rebuild axis: {content}"
    );
}

#[then(
    "the served design-review guidance keeps a rebuilding change without a `Rebuild execution` value a finding"
)]
fn served_design_review_keeps_a_missing_execution_value_a_finding(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains(
            "a rebuilding change without a `Rebuild execution` value is a finding"
        ),
        "the served design-review guidance does not keep a missing rebuild execution value a finding: {content}"
    );
}

#[then(
    "the served design-review guidance keeps an edit to the configured fresh-context default for a one-off request a finding"
)]
fn served_design_review_keeps_a_default_edit_a_finding(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains(
            "edits the configured fresh-context default to record a one-off rebuild request is a finding"
        ),
        "the served design-review guidance does not keep a one-off default edit a finding: {content}"
    );
}

#[then(
    "the served review guidance keeps a `Rebuild execution` claim of `fresh context` without a fresh-context start task a finding"
)]
fn served_review_keeps_a_fresh_context_claim_without_a_start_task_a_finding(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains(
            "A `Rebuild execution` claim of `fresh context` without a fresh-context start task is a finding."
        ),
        "the served review guidance does not keep a fresh-context claim without a start task a finding: {content}"
    );
}
