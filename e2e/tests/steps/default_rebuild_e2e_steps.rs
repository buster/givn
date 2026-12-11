//! E2E steps for the enforced default-rebuild scenarios.

use cucumber::{given, then, when};

use super::GivnWorld;
use super::default_rebuild_e2e_support as support;

#[given(regex = r"^an ise-enabled project with (.+)$")]
fn ise_enabled_project(world: &mut GivnWorld, phrase: String) {
    support::ensure(world, &format!("an ise-enabled project with {phrase}"));
}

#[given(regex = r"^the design records? (.+)$")]
fn design_records(world: &mut GivnWorld, phrase: String) {
    let path = support::change_dir(world).join("design.md");
    for value in support::backticks(&phrase) {
        support::append(&path, &value);
    }
}

#[given("the change otherwise passes the review preflight")]
fn otherwise_passes(world: &mut GivnWorld) {
    support::otherwise_passes_review(world);
}

#[given(regex = r"^the review records? (.+)$")]
fn review_records(world: &mut GivnWorld, phrase: String) {
    let path = support::change_dir(world).join("review.md");
    for value in support::backticks(&phrase) {
        support::append(&path, &value);
    }
}

#[then("the served content carries the implementation-step rules")]
fn served_implementation_rules(world: &mut GivnWorld) {
    let text = super::stdout(world);
    assert!(
        text.contains("Write the implementation task breakdown as coherent behavior batches"),
        "served implement content lacks the tasks instruction: {text}"
    );
}

#[then("the served content carries the enforced rebuild section")]
fn served_enforced_section(world: &mut GivnWorld) {
    let text = super::stdout(world);
    assert!(
        text.contains("## Enforced Rebuild decision"),
        "served implement content lacks the enforced section: {text}"
    );
}

#[when("the agent requests `givn instructions implement --change enforced-change`")]
fn agent_requests_implement(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let output = crate::harness::run_givn(
        env,
        &["instructions", "implement", "--change", "enforced-change"],
    );
    world.last_output = Some(output);
    world.last_command = Some("instructions".to_string());
}
