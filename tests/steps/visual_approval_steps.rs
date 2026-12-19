//! Step definitions for the `visual-approval` capability.

use cucumber::{given, then, when};

use crate::common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

fn project(world: &GivnWorld) -> &common::TestEnv {
    support::env(world)
}

fn current_change_id(world: &GivnWorld) -> String {
    world
        .visual_contract
        .last_change_id
        .clone()
        .or_else(|| world.last_change_id.clone())
        .expect("a change fixture must exist first")
}

fn change_dir(world: &GivnWorld) -> std::path::PathBuf {
    support::change_dir(project(world), &current_change_id(world))
}

fn run_request(env: &common::TestEnv, id: &str) {
    let out = common::run_givn(env, &["visual", "request", "--change", id]);
    assert!(
        out.status.success(),
        "givn visual request --change {id} failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn run_decision(env: &common::TestEnv, id: &str, subcommand: &str) {
    let out = common::run_givn(env, &["visual", subcommand, "--change", id]);
    assert!(
        out.status.success(),
        "givn visual {subcommand} --change {id} failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn read_approval_json(path: &std::path::Path) -> serde_json::Value {
    let content = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&content)
        .unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

fn rewrite_evidence_files(directory: &std::path::Path, rewritten: &mut usize) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut paths: Vec<std::path::PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            rewrite_evidence_files(&path, rewritten);
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let mut bytes = std::fs::read(&path).expect("read visual evidence");
        bytes.extend_from_slice(b"\n");
        std::fs::write(&path, bytes).expect("rewrite visual evidence");
        *rewritten += 1;
    }
}

#[given(regex = r##"^the project sets `visual-approval: ([^`]+)` in `givn/config\.yaml`$"##)]
fn project_sets_visual_approval_policy(world: &mut GivnWorld, value: String) {
    support::set_visual_approval_policy(project(world), &value);
}

#[when(regex = r##"^the user changes the visual approval policy to `([^`]+)`$"##)]
fn user_changes_visual_approval_policy(world: &mut GivnWorld, value: String) {
    support::set_visual_approval_policy(project(world), &value);
}

#[given("the project disables the `ise` addon")]
fn project_disables_ise_addon(world: &mut GivnWorld) {
    crate::steps::template_conditional_rendering_support::set_addon(world, "ise", false);
}

#[given(regex = r##"^the project adds `([^`]+)` to `givn/ise\.yaml`$"##)]
fn project_adds_to_ise_yaml(world: &mut GivnWorld, declaration: String) {
    let path = project(world).path("givn/ise.yaml");
    let mut content =
        std::fs::read_to_string(&path).expect("read givn/ise.yaml for the fixture declaration");
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(&declaration);
    content.push('\n');
    std::fs::write(&path, content).expect("write givn/ise.yaml");
}

#[then(regex = r##"^the change lock for "([^"]+)" records `visual-approval: ([^`]+)`$"##)]
fn change_lock_records_visual_approval(world: &mut GivnWorld, id: String, expected: String) {
    let recorded = support::lock_visual_approval(project(world), &id);
    assert_eq!(
        recorded.as_deref(),
        Some(expected.as_str()),
        "change lock for '{id}' did not record the frozen visual-approval policy"
    );
}

#[given(
    regex = r##"^the change "([^"]+)" declares a complete visual change with passing review$"##
)]
fn change_declares_complete_visual_change(world: &mut GivnWorld, id: String) {
    let env = support::env(world);
    let change = support::change_dir(env, &id);
    assert!(
        change.is_dir(),
        "change '{id}' must exist before declaring its visual change"
    );
    support::write_design(
        &change,
        &support::design_with_contract("web", "reader (default)"),
    );
    let steps = "    Then record visual reference \"docs/design/screens/reader/360x780--default.png\"\n    Then record visual reference \"docs/design/screens/reader/1920x1080--default.png\"\n";
    let feature = format!(
        "@givn.delta @visual-fixture\nFeature: Visual fixture\n\n  @givn.added @e2e\n  Scenario: Consumer records the reader default visual reference\n    Given a fixture screen state\n{steps}"
    );
    support::write_delta_feature(&change, "visual-fixture", &feature);
    for relative in [
        "reader/360x780--default.png",
        "reader/1920x1080--default.png",
    ] {
        support::write_evidence_for_size(&change, relative);
    }
    support::ensure_fixture_persona(&env.root());
    std::fs::write(
        change.join("review.md"),
        "# Review: fixture\n\nREADME-IMPACT: none\n\nPERSONAS: fixture-persona\n\nREVIEW: PASS\n\nVISUAL-REVIEW: PASS\n",
    )
    .expect("write review.md");
    common::clear_no_behavior_fixture(env, &id);
    common::declare_fixture_routing(env, &id);
    crate::steps::run_declaration_fixtures_support::declare_run(world, "cli");
    world.last_change_id = Some(id.clone());
    world.visual_contract.last_change_id = Some(id);
}

#[given("the change has a pending visual approval request")]
fn change_has_pending_visual_approval_request(world: &mut GivnWorld) {
    let id = current_change_id(world);
    run_request(project(world), &id);
}

#[given("the change has an approved visual approval receipt")]
fn change_has_approved_visual_approval_receipt(world: &mut GivnWorld) {
    let id = current_change_id(world);
    run_request(project(world), &id);
    run_decision(project(world), &id, "approve");
}

#[given("the change has a rejected visual approval receipt")]
fn change_has_rejected_visual_approval_receipt(world: &mut GivnWorld) {
    let id = current_change_id(world);
    run_request(project(world), &id);
    run_decision(project(world), &id, "reject");
}

#[given(regex = r#"^the visual approval digest input "([^"]+)" changes after approval$"#)]
fn visual_approval_digest_input_changes(world: &mut GivnWorld, path: String) {
    let env = project(world);
    let target = if path.starts_with("docs/") {
        env.path(&path)
    } else {
        change_dir(world).join(&path)
    };
    let content = std::fs::read_to_string(&target)
        .unwrap_or_else(|error| panic!("read {}: {error}", target.display()));
    let updated = format!("{content}\nVisual approval digest input changed.\n");
    assert_ne!(updated, content, "digest input {path} did not change");
    std::fs::write(&target, updated).expect("change visual approval digest input");
}

#[given(regex = r#"^the visual approval receipt digest version is changed to ([0-9]+)$"#)]
fn visual_approval_receipt_digest_version_changes(world: &mut GivnWorld, version: u64) {
    let path = support::approval_receipt_path(&change_dir(world));
    let mut receipt = read_approval_json(&path);
    receipt["digest_version"] = serde_json::json!(version);
    let mut text = serde_json::to_string_pretty(&receipt).expect("serialize receipt");
    text.push('\n');
    std::fs::write(&path, text).expect("rewrite receipt digest version");
}

#[given("the visual approval receipt is malformed")]
fn visual_approval_receipt_is_malformed(world: &mut GivnWorld) {
    let path = support::approval_receipt_path(&change_dir(world));
    std::fs::write(&path, "{\n  \"schema\": 1,\n").expect("write malformed receipt");
}

#[given("the visual approval request is malformed")]
fn visual_approval_request_is_malformed(world: &mut GivnWorld) {
    let path = support::approval_request_path(&change_dir(world));
    std::fs::write(&path, "{\n  \"schema\": 1,\n").expect("write malformed request");
}

#[given("the visual approval request is not readable")]
fn visual_approval_request_is_not_readable(world: &mut GivnWorld) {
    let path = support::approval_request_path(&change_dir(world));
    std::fs::write(&path, [0xff, 0xfe, 0xfd]).expect("write unreadable request");
}

#[given("the visual approval receipt is not readable")]
fn visual_approval_receipt_is_not_readable(world: &mut GivnWorld) {
    let path = support::approval_receipt_path(&change_dir(world));
    std::fs::write(&path, [0xff, 0xfe, 0xfd]).expect("write unreadable receipt");
}

fn replace_approval_field(path: &std::path::Path, field: &str, raw_value: &str) {
    let mut record = read_approval_json(path);
    let value: serde_json::Value = serde_json::from_str(raw_value)
        .unwrap_or_else(|error| panic!("parse value {raw_value:?}: {error}"));
    record[field] = value;
    let mut text = serde_json::to_string_pretty(&record).expect("serialize approval record");
    text.push('\n');
    std::fs::write(path, text).expect("rewrite approval record");
}

#[given(regex = r#"^the visual approval request field "([^"]+)" is (.+)$"#)]
fn visual_approval_request_field_is(world: &mut GivnWorld, field: String, value: String) {
    let path = support::approval_request_path(&change_dir(world));
    replace_approval_field(&path, &field, &value);
}

#[given(regex = r#"^the visual approval receipt field "([^"]+)" is (.+)$"#)]
fn visual_approval_receipt_field_is(world: &mut GivnWorld, field: String, value: String) {
    let path = support::approval_receipt_path(&change_dir(world));
    replace_approval_field(&path, &field, &value);
}

#[given(regex = r#"^the visual approval digest input "([^"]+)" is removed$"#)]
fn visual_approval_digest_input_removed(world: &mut GivnWorld, path: String) {
    let env = project(world);
    let target = if path.starts_with("docs/") {
        env.path(&path)
    } else {
        change_dir(world).join(&path)
    };
    std::fs::remove_file(&target)
        .unwrap_or_else(|error| panic!("remove {}: {error}", target.display()));
    assert!(!target.exists(), "digest input {path} still exists");
}

#[given("a legacy project with a required approval policy and a visual change")]
fn legacy_project_with_required_approval_policy_and_visual_change(world: &mut GivnWorld) {
    let env = common::make_init_root();
    support::replace_config_declaration(&env, "# legacy visual path");
    world.env = Some(env);
    let env = support::env(world);
    support::set_visual_approval_policy(env, "required");
    let change = support::start_change(env, "test-change");

    crate::steps::workflow_enforcement_steps::set_verify_true(world);
    crate::steps::workflow_enforcement_steps::set_coverage_true(world);
    crate::steps::workflow_enforcement_steps::disable_outline_addon(world);

    std::fs::write(change.join("design-review.md"), "DESIGN-REVIEW: PASS\n")
        .expect("write design-review.md");
    support::ensure_fixture_persona(&env.root());
    crate::steps::workflow_enforcement_steps::declare_fixture_review_baseline(world, "test-change");

    support::write_design(
        &change,
        "# Design: fixture\n\n## Visual Design Contract\n\n- Interface: web\n- Viewports: mobile (360x780), desktop (1920x1080)\n",
    );
    let title = "Consumer opens the legacy screen";
    let feature = format!(
        "@givn.delta @legacy-fixture\nFeature: Legacy fixture\n\n  @givn.added @e2e\n  Scenario: {title}\n    Given a fixture screen state\n    Then the legacy screen is observed\n"
    );
    support::write_delta_feature(&change, "legacy-fixture", &feature);
    common::clear_no_behavior_fixture(env, "test-change");
    common::declare_fixture_routing(env, "test-change");
    let slug = givn::integrity_hook::scenario_slug(title);
    for viewport in ["mobile", "desktop"] {
        let path = change
            .join("evidence/visual")
            .join(&slug)
            .join(format!("{viewport}.png"));
        std::fs::create_dir_all(path.parent().expect("legacy evidence parent"))
            .expect("create legacy evidence dir");
        std::fs::write(&path, b"legacy screenshot bytes").expect("write legacy evidence");
    }
    std::fs::write(
        change.join("review.md"),
        "# Review: fixture\n\nREADME-IMPACT: none\n\nPERSONAS: fixture-persona\n\nVISUAL-REVIEW: PASS\n\nREVIEW: PASS\n",
    )
    .expect("write review.md");
    crate::steps::workflow_enforcement_steps::write_fixture_change_receipt(world, "test-change");
    world.last_change_id = Some("test-change".to_string());
    world.visual_contract.last_change_id = Some("test-change".to_string());
}

#[given("the visual diff report changes after the approval request")]
fn visual_diff_report_changes_after_request(world: &mut GivnWorld) {
    let path = change_dir(world).join("visual-diff.md");
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    std::fs::write(
        &path,
        format!("{content}\n<!-- visual diff changed after request -->\n"),
    )
    .expect("change visual-diff.md after the approval request");
}

#[given("the visual evidence images are rewritten in place")]
fn visual_evidence_images_rewritten_in_place(world: &mut GivnWorld) {
    let root = change_dir(world).join("evidence/visual/screens");
    let mut rewritten = 0usize;
    rewrite_evidence_files(&root, &mut rewritten);
    assert!(
        rewritten > 0,
        "no visual evidence images were found under {}",
        root.display()
    );
}

#[given(regex = r#"^the approval-excluded file "([^"]+)" changes after approval$"#)]
fn approval_excluded_file_changes(world: &mut GivnWorld, path: String) {
    let env = project(world);
    let target = if path.starts_with("docs/") {
        env.path(&path)
    } else {
        change_dir(world).join(&path)
    };
    let content = std::fs::read_to_string(&target)
        .unwrap_or_else(|error| panic!("read {}: {error}", target.display()));
    let updated = if path.ends_with(".json") {
        format!("{content}\n")
    } else {
        format!("{content}\nApproval-excluded input changed.\n")
    };
    assert_ne!(updated, content, "excluded input {path} did not change");
    std::fs::write(&target, updated).expect("change approval-excluded input");
}

#[when(regex = r#"^the developer runs the visual approval command for "([^"]+)" in a terminal$"#)]
fn developer_runs_visual_approval_in_terminal(world: &mut GivnWorld, id: String) {
    let command = format!(
        "{} visual approve --change {} --channel tty",
        env!("CARGO_BIN_EXE_givn"),
        id
    );
    let out = common::run_command_in_terminal(project(world), &command);
    world.set_last_output(out);
}

#[then("the visual approval request records a digest and a request id")]
fn visual_approval_request_records_digest_and_request_id(world: &mut GivnWorld) {
    let path = support::approval_request_path(&change_dir(world));
    let request = read_approval_json(&path);
    let digest = request
        .get("digest")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_else(|| panic!("request missing digest: {request}"));
    assert!(
        digest.len() == 64
            && digest
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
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
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
        "request id suffix is not 16 lowercase hex characters: {request_id:?}"
    );
}

#[then(regex = r#"^the visual approval request records status "([^"]+)"$"#)]
fn visual_approval_request_records_status(world: &mut GivnWorld, status: String) {
    let path = support::approval_request_path(&change_dir(world));
    let request = read_approval_json(&path);
    assert_eq!(
        request.get("status").and_then(serde_json::Value::as_str),
        Some(status.as_str()),
        "request status mismatch: {request}"
    );
}

#[then(
    regex = r#"^the visual approval receipt records decision "([^"]+)" and approval channel "([^"]+)"$"#
)]
fn visual_approval_receipt_records_decision_and_channel(
    world: &mut GivnWorld,
    decision: String,
    channel: String,
) {
    let path = support::approval_receipt_path(&change_dir(world));
    let receipt = read_approval_json(&path);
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

#[then("no visual approval receipt exists")]
fn no_visual_approval_receipt_exists(world: &mut GivnWorld) {
    let path = support::approval_receipt_path(&change_dir(world));
    assert!(
        !path.exists(),
        "visual approval receipt unexpectedly exists at {}",
        path.display()
    );
}
