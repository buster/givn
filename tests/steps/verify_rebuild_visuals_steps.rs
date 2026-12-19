//! Step definitions for the `verify-rebuild-visuals` capability.

use cucumber::{given, then};

use crate::common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

fn current_change_id(world: &GivnWorld) -> String {
    world
        .visual_contract
        .last_change_id
        .clone()
        .or_else(|| world.last_change_id.clone())
        .expect("a change fixture must exist first")
}

fn project_root(world: &GivnWorld) -> std::path::PathBuf {
    support::env(world).root()
}

fn change_dir(world: &GivnWorld) -> std::path::PathBuf {
    support::change_dir(support::env(world), &current_change_id(world))
}

fn create_rebuild_change_with_interface(
    world: &mut GivnWorld,
    id: &str,
    outcome: &str,
    interface: &str,
) {
    let env = support::env(world);
    let change = support::start_change(env, id);
    let proposal_path = change.join("proposal.md");
    let mut proposal = std::fs::read_to_string(&proposal_path).unwrap_or_default();
    if !proposal.contains("Behavior change:") {
        if !proposal.ends_with('\n') {
            proposal.push('\n');
        }
        proposal.push_str("\nBehavior change: none\n");
        std::fs::write(&proposal_path, proposal).expect("write proposal.md");
    }
    let skip_path = change.join(".givn-skip");
    if !skip_path.exists() {
        std::fs::write(&skip_path, "specs\n").expect("write .givn-skip");
    }
    let design = format!(
        "# Design: fixture\n\n## Decisions\n\n- Rebuild scope: component\n- Rebuild access: working-tree\n- Rebuild outcome: {outcome}\n\n## Visual Design Contract\n\n- Interface: {interface}\n- Screens: reader (default)\n"
    );
    support::write_design(&change, &design);
    world.last_change_id = Some(id.to_string());
    world.visual_contract.last_change_id = Some(id.to_string());
}

fn create_rebuild_change(world: &mut GivnWorld, id: &str, outcome: &str) {
    create_rebuild_change_with_interface(world, id, outcome, "web");
}

#[given("a declared tui project with a complete valid visual contract and `ise` effective")]
fn declared_tui_project_with_complete_contract_and_ise(world: &mut GivnWorld) {
    let env = common::make_init_root();
    support::write_complete_visual_contract(&env, false, true);
    let output = common::run_givn(&env, &["addons", "enable", "ise"]);
    assert!(
        output.status.success(),
        "givn addons enable ise failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    world.env = Some(env);
}

#[given(regex = r#"^a TUI rebuild change "([^"]+)" with canonical screen references$"#)]
fn tui_rebuild_change_with_canonical_references(world: &mut GivnWorld, id: String) {
    create_rebuild_change_with_interface(world, &id, "discard", "tui");
}

#[given(
    regex = r#"^the rebuild change has a fresh terminal reference for `([^`]+)` state `([^`]+)` at the "([^"]+)" size with dimensions ([0-9]+)x([0-9]+)$"#
)]
fn rebuild_has_terminal_reference_dimensions(
    world: &mut GivnWorld,
    screen: String,
    state: String,
    size: String,
    width: u32,
    height: u32,
) {
    let relative = format!("{screen}/{size}--{state}.png");
    support::write_evidence(
        &change_dir(world),
        &relative,
        &support::png_bytes(width, height),
    );
}

fn write_matching_evidence(world: &GivnWorld) -> Vec<String> {
    let root = project_root(world);
    let change = change_dir(world);
    let references = support::canonical_relative_references(&root);
    for relative in &references {
        let bytes = std::fs::read(root.join("docs/design/screens").join(relative))
            .unwrap_or_else(|error| panic!("read canonical reference {relative}: {error}"));
        support::write_evidence(&change, relative, &bytes);
    }
    references
}

#[given(regex = r#"^a rebuild change "([^"]+)" with canonical screen references$"#)]
fn rebuild_change_with_canonical_references(world: &mut GivnWorld, id: String) {
    create_rebuild_change(world, &id, "discard");
}

#[given(regex = r#"^an adopted rebuild change "([^"]+)" with canonical screen references$"#)]
fn adopted_rebuild_change_with_canonical_references(world: &mut GivnWorld, id: String) {
    create_rebuild_change(world, &id, "adopt");
}

#[given(
    regex = r#"^a rebuild change "([^"]+)" declaring "([^"]+)" with canonical screen references$"#
)]
fn rebuild_change_declaring_with_canonical_references(
    world: &mut GivnWorld,
    id: String,
    declaration: String,
) {
    create_rebuild_change(world, &id, "discard");
    assert_eq!(
        declaration, "Behavior change: none",
        "unsupported rebuild declaration {declaration:?}"
    );
}

#[given(regex = r#"^the canonical screen reference "([^"]+)" bytes are recorded$"#)]
fn canonical_screen_reference_bytes_are_recorded(world: &mut GivnWorld, canonical: String) {
    let bytes = std::fs::read(project_root(world).join(&canonical))
        .unwrap_or_else(|error| panic!("read canonical screen reference {canonical}: {error}"));
    world.visual_contract.recorded_canonical = Some((canonical, bytes));
}

#[given("the rebuild change has fresh matching evidence for every canonical screen reference")]
fn rebuild_has_matching_evidence(world: &mut GivnWorld) {
    write_matching_evidence(world);
}

#[given("the rebuild change has fresh evidence for one canonical reference but not another")]
fn rebuild_has_partial_evidence(world: &mut GivnWorld) {
    let root = project_root(world);
    let change = change_dir(world);
    for relative in support::canonical_relative_references(&root) {
        if relative.contains("1920x1080--default") {
            continue;
        }
        let bytes = std::fs::read(root.join("docs/design/screens").join(&relative))
            .unwrap_or_else(|error| panic!("read canonical reference {relative}: {error}"));
        support::write_evidence(&change, &relative, &bytes);
    }
}

#[given(
    regex = r#"^the rebuild change has fresh evidence for every canonical reference and an extra reference "([^"]+)"$"#
)]
fn rebuild_has_extra_reference(world: &mut GivnWorld, extra: String) {
    write_matching_evidence(world);
    let relative = extra
        .strip_prefix("docs/design/screens/")
        .unwrap_or_else(|| panic!("canonical reference path: {extra}"));
    support::write_evidence_for_size(&change_dir(world), relative);
}

#[given(
    "the rebuild change has a fresh reference for every canonical screen reference and one with mismatched dimensions"
)]
fn rebuild_has_mismatched_dimensions(world: &mut GivnWorld) {
    write_matching_evidence(world);
    support::write_evidence(
        &change_dir(world),
        "reader/1920x1080--default.png",
        &support::png_bytes(100, 100),
    );
}

#[given("the rebuild change has fresh evidence that differs from one canonical screen reference")]
fn rebuild_has_differing_evidence(world: &mut GivnWorld) {
    write_matching_evidence(world);
    let path = change_dir(world).join("evidence/visual/screens/reader/1920x1080--default.png");
    let mut bytes = std::fs::read(&path).expect("read matching evidence");
    bytes.extend_from_slice(b"\0");
    std::fs::write(&path, bytes).expect("write differing evidence");
}

#[given(
    regex = r#"^the rebuild change has fresh evidence with the defect "(.*)" for one canonical reference$"#
)]
fn rebuild_has_defect_evidence(world: &mut GivnWorld, defect: String) {
    write_matching_evidence(world);
    let change = change_dir(world);
    let relative = "reader/1920x1080--default.png";
    match defect.as_str() {
        "empty" => support::write_evidence(&change, relative, b""),
        "invalid image" => support::write_evidence(&change, relative, b"not a png image\n"),
        "malformed extra evidence" => {
            support::write_evidence(&change, "reader/desktop.png", b"extra evidence\n")
        }
        other => panic!("unknown rebuild evidence defect: {other}"),
    }
}

#[given(regex = r#"^the rebuild change records an extra visual reference step "([^"]+)"$"#)]
fn rebuild_records_extra_reference_step(world: &mut GivnWorld, canonical: String) {
    let change = change_dir(world);
    let feature = format!(
        "@givn.delta @visual-fixture\nFeature: Visual fixture\n\n  @givn.added @e2e\n  Scenario: Consumer records an extra rebuild reference\n    Given a fixture screen state\n    Then record visual reference \"{canonical}\"\n"
    );
    support::write_delta_feature(&change, "visual-fixture", &feature);
}

#[then("the generated `visual-diff.md` lists every canonical screen reference")]
fn generated_diff_lists_every_canonical(world: &mut GivnWorld) {
    let root = project_root(world);
    let report = std::fs::read_to_string(change_dir(world).join("visual-diff.md"))
        .expect("read generated visual-diff.md");
    for relative in support::canonical_relative_references(&root) {
        let canonical = format!("docs/design/screens/{relative}");
        assert!(
            report.contains(&canonical),
            "visual-diff.md does not list canonical reference {canonical:?}:\n{report}"
        );
    }
}
