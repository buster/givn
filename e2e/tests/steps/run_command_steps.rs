//! Unit-level step definitions for the run-command declaration capability.
//!
//! These steps work directly on the manifest/overlay layer
//! and the validation/render/backfill paths — no
//! subprocess is started.

use super::GivnWorld;
use cucumber::then;

fn status_text(world: &GivnWorld) -> String {
    let out = crate::steps::output(world);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn verification_state_from_status(world: &GivnWorld) -> String {
    let text = status_text(world);
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
        return match value["changed_scenario_verification"]["state"].as_str() {
            Some("not_required") => "not required".to_string(),
            Some("documentation_only") => "documentation-only reuse".to_string(),
            Some(state) => state.to_string(),
            None => "missing".to_string(),
        };
    }
    text.lines()
        .skip_while(|line| line.trim() != "Changed-scenario verification:")
        .skip(1)
        .find_map(|line| line.trim().strip_prefix("Receipt:").map(str::trim))
        .map(|detail| {
            if detail.starts_with("valid, only documentation changed") {
                "documentation-only reuse".to_string()
            } else if detail.starts_with("valid for the current inputs") {
                "valid".to_string()
            } else if detail.starts_with("not created yet") {
                "pending".to_string()
            } else if detail.starts_with("cannot be read") {
                "unreadable".to_string()
            } else if detail.starts_with("cannot be checked") {
                "unavailable".to_string()
            } else if detail.starts_with("not required") {
                "not required".to_string()
            } else {
                detail
                    .split_whitespace()
                    .next()
                    .unwrap_or("missing")
                    .to_string()
            }
        })
        .unwrap_or_else(|| "missing".to_string())
}

#[then(regex = r#"^the status reports changed-scenario verification state "([^"]+)"$"#)]
fn status_reports_changed_scenario_verification(world: &mut GivnWorld, state: String) {
    let observed = verification_state_from_status(world);
    assert_eq!(observed, state, "{}", status_text(world));
}

#[then("the status reports required artifacts as complete")]
fn status_reports_artifacts_complete(world: &mut GivnWorld) {
    let text = status_text(world);
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
        assert_eq!(value["all_required_done"], true, "{text}");
    } else {
        assert!(text.contains("All required artifacts complete."), "{text}");
    }
}

#[then("stdout reports that required artifacts are complete")]
fn stdout_reports_required_complete(world: &mut GivnWorld) {
    status_reports_artifacts_complete(world);
}

#[then("stdout does not claim \"ready-to-archive\" or \"Ready to archive\"")]
fn stdout_does_not_claim_ready(world: &mut GivnWorld) {
    let text = status_text(world);
    assert!(!text.contains("ready-to-archive"), "{text}");
    assert!(!text.contains("Ready to archive"), "{text}");
}
