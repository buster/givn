//! E2E step definitions for the `screen-reference-promotion` capability.

use cucumber::{given, then};

use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

#[given(
    regex = r#"^a completed change "([^"]+)" whose design declares `Interface: ([^`]+)` and `Screens: ([^`]+)`$"#
)]
fn completed_change_declares_interface_and_screens(
    world: &mut GivnWorld,
    id: String,
    interface: String,
    screens: String,
) {
    let env = support::env(world);
    support::prepare_archive_environment(env);
    let change = support::start_completed_change(env, &id);
    support::write_design(
        &change,
        &support::design_with_contract(&interface, &screens),
    );
    world.last_change_id = Some(id);
}

#[then(regex = r#"^the canonical file "([^"]+)" equals the change visual evidence$"#)]
fn canonical_file_equals_change_evidence(world: &mut GivnWorld, canonical: String) {
    let env = support::env(world);
    let id = support::current_change_id(world);
    let relative = canonical
        .strip_prefix("docs/design/screens/")
        .unwrap_or_else(|| panic!("canonical screen reference path: {canonical}"));
    let canonical_path = env.path(&canonical);
    let canonical_bytes = std::fs::read(&canonical_path)
        .unwrap_or_else(|error| panic!("read {}: {error}", canonical_path.display()));
    let archived_evidence = env.path(&format!(
        "givn/archive/{id}/evidence/visual/screens/{relative}"
    ));
    let active_evidence = support::change_dir(env, &id)
        .join("evidence/visual/screens")
        .join(relative);
    let evidence_path = if archived_evidence.is_file() {
        archived_evidence
    } else {
        active_evidence
    };
    let evidence_bytes = std::fs::read(&evidence_path)
        .unwrap_or_else(|error| panic!("read {}: {error}", evidence_path.display()));
    assert_eq!(
        canonical_bytes, evidence_bytes,
        "canonical file '{canonical}' does not equal the change visual evidence"
    );
}

fn any_file(directory: &std::path::Path) -> bool {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return false;
    };
    entries
        .flatten()
        .any(|entry| entry.path().is_file() || any_file(&entry.path()))
}

#[then("the archived change keeps the visual evidence file")]
fn archived_change_keeps_visual_evidence(world: &mut GivnWorld) {
    let env = support::env(world);
    let id = support::current_change_id(world);
    let evidence_dir = env.path(&format!("givn/archive/{id}/evidence/visual/screens"));
    assert!(
        any_file(&evidence_dir),
        "the archived change has no retained visual evidence under {}",
        evidence_dir.display()
    );
}
