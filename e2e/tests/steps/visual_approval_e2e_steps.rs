//! E2E step definitions for the `visual-approval` capability.

use cucumber::{given, then};

use crate::harness as common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

fn change_dir(world: &GivnWorld) -> std::path::PathBuf {
    let env = support::env(world);
    let id = support::current_change_id(world);
    support::change_dir(env, &id)
}

fn run_request(world: &GivnWorld) {
    let env = support::env(world);
    let id = support::current_change_id(world);
    let out = common::run_givn(env, &["visual", "request", "--change", &id]);
    assert!(
        out.status.success(),
        "givn visual request --change {id} failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn request_json(world: &GivnWorld) -> serde_json::Value {
    support::read_approval_json(&support::approval_request_path(&change_dir(world)))
}

fn receipt_json(world: &GivnWorld) -> serde_json::Value {
    support::read_approval_json(&support::approval_receipt_path(&change_dir(world)))
}

#[given(regex = r##"^the project sets `visual-approval: ([^`]+)` in `givn/config\.yaml`$"##)]
fn project_sets_visual_approval_policy(world: &mut GivnWorld, value: String) {
    support::set_visual_approval_policy(support::env(world), &value);
}

#[given("the change has a pending visual approval request")]
fn change_has_pending_visual_approval_request(world: &mut GivnWorld) {
    run_request(world);
}

#[then("the visual approval request records a digest and a request id")]
fn visual_approval_request_records_digest_and_request_id(world: &mut GivnWorld) {
    let request = request_json(world);
    let digest = request
        .get("digest")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_else(|| panic!("request missing digest: {request}"));
    assert!(
        digest.len() == 64
            && digest
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()),
        "request digest is not 64 lowercase hex characters: {digest:?}"
    );
    let request_id = request
        .get("request_id")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_else(|| panic!("request missing request_id: {request}"));
    let suffix = request_id
        .strip_prefix("va-")
        .unwrap_or_else(|| panic!("request id lacks the va- prefix: {request_id:?}"));
    assert!(
        suffix.len() == 16
            && suffix
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()),
        "request id suffix is not 16 lowercase hex characters: {request_id:?}"
    );
}

#[then(regex = r#"^the visual approval request records status "([^"]+)"$"#)]
fn visual_approval_request_records_status(world: &mut GivnWorld, status: String) {
    let request = request_json(world);
    assert_eq!(
        request.get("status").and_then(serde_json::Value::as_str),
        Some(status.as_str()),
        "request status mismatch: {request}"
    );
}

#[then("the generated `visual-diff.md` embeds the before and after screenshots")]
fn generated_diff_embeds_before_and_after(world: &mut GivnWorld) {
    let path = change_dir(world).join("visual-diff.md");
    let report = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read the generated {}: {error}", path.display()));
    for relative in [
        "reader/360x780--default.png",
        "reader/1920x1080--default.png",
    ] {
        let canonical = format!("docs/design/screens/{relative}");
        let before = format!("![before](../../../{canonical})");
        let after = format!("![after](evidence/visual/screens/{relative})");
        assert!(
            report.contains(&before),
            "visual-diff.md missing before embed {before:?}:\n{report}"
        );
        assert!(
            report.contains(&after),
            "visual-diff.md missing after embed {after:?}:\n{report}"
        );
    }
}

#[then(
    regex = r#"^the visual approval receipt records decision "([^"]+)" and approval channel "([^"]+)"$"#
)]
fn visual_approval_receipt_records_decision_and_channel(
    world: &mut GivnWorld,
    decision: String,
    channel: String,
) {
    let receipt = receipt_json(world);
    assert_eq!(
        receipt.get("decision").and_then(serde_json::Value::as_str),
        Some(decision.as_str()),
        "receipt decision mismatch: {receipt}"
    );
    assert_eq!(
        receipt
            .get("approval_channel")
            .and_then(serde_json::Value::as_str),
        Some(channel.as_str()),
        "receipt approval channel mismatch: {receipt}"
    );
}

#[then("the visual approval receipt records the request id and digest of the pending request")]
fn visual_approval_receipt_records_request_id_and_digest(world: &mut GivnWorld) {
    let request = request_json(world);
    let receipt = receipt_json(world);
    assert_eq!(
        receipt.get("request_id"),
        request.get("request_id"),
        "receipt request id does not match the pending request: {receipt}"
    );
    assert_eq!(
        receipt.get("digest"),
        request.get("digest"),
        "receipt digest does not match the pending request: {receipt}"
    );
}

#[then("the visual approval receipt records a timestamp")]
fn visual_approval_receipt_records_timestamp(world: &mut GivnWorld) {
    let receipt = receipt_json(world);
    let timestamp = receipt
        .get("timestamp")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or_else(|| panic!("receipt missing a numeric timestamp: {receipt}"));
    assert!(timestamp > 0, "receipt timestamp is zero: {receipt}");
}

#[then(
    regex = r#"^the visual approval receipt records decision "([^"]+)" and the note "([^"]+)"$"#
)]
fn visual_approval_receipt_records_decision_and_note(
    world: &mut GivnWorld,
    decision: String,
    note: String,
) {
    let receipt = receipt_json(world);
    assert_eq!(
        receipt.get("decision").and_then(serde_json::Value::as_str),
        Some(decision.as_str()),
        "receipt decision mismatch: {receipt}"
    );
    assert_eq!(
        receipt.get("note").and_then(serde_json::Value::as_str),
        Some(note.as_str()),
        "receipt note mismatch: {receipt}"
    );
}
