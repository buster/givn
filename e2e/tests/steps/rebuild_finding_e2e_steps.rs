//! E2E step definitions for the `rebuild-finding` capability.
//!
//! The scenario requests the served review guidance on a synchronized
//! `ise`-enabled project (the shared Given from `change_strategy_e2e_steps`)
//! and asserts the Rebuild finding block; it never reads the asset.

use crate::steps::GivnWorld;
use cucumber::then;

fn served_guidance(world: &GivnWorld) -> String {
    crate::steps::stdout(world)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[then("the served review guidance requires exactly one rebuild finding outcome before any fix")]
fn served_review_requires_one_rebuild_finding_outcome(world: &mut GivnWorld) {
    let content = served_guidance(world);
    assert!(
        content.contains("One `Rebuild finding` outcome before any fix")
            && content.contains("Record exactly one `Rebuild finding` outcome before any fix"),
        "the served review guidance does not require one rebuild finding outcome before any fix: {content}"
    );
}

#[then(
    regex = r#"^the served review guidance names "([^"]+)", "([^"]+)", "([^"]+)", and "([^"]+)"$"#
)]
fn served_review_names_the_four_outcomes(
    world: &mut GivnWorld,
    spec_gap: String,
    implementation_bug: String,
    e2e_test_bug: String,
    irrelevant_deviation: String,
) {
    let content = served_guidance(world);
    for outcome in [
        spec_gap,
        implementation_bug,
        e2e_test_bug,
        irrelevant_deviation,
    ] {
        assert!(
            content.contains(&format!("`{outcome}`")),
            "the served review guidance does not name the outcome `{outcome}`: {content}"
        );
    }
}

#[then(
    regex = r#"^the served review guidance states that only "([^"]+)" is a gap in the Specification$"#
)]
fn served_review_states_the_only_specification_gap(world: &mut GivnWorld, outcome: String) {
    let content = served_guidance(world);
    assert!(
        content.contains(&format!("Only `{outcome}` is a gap in the Specification")),
        "the served review guidance does not name `{outcome}` as the only Specification gap: {content}"
    );
}
