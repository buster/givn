//! Step definitions for the `visual-diff-report` capability.

use cucumber::{given, then};

use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

fn project_root(world: &GivnWorld) -> std::path::PathBuf {
    support::env(world).root()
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
    support::change_dir(support::env(world), &current_change_id(world))
}

fn diff_report(world: &GivnWorld) -> String {
    let path = change_dir(world).join("visual-diff.md");
    std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "read the generated visual diff report {}: {error}",
            path.display()
        )
    })
}

fn write_canonical_for_path(root: &std::path::Path, canonical: &str) {
    let relative = canonical
        .strip_prefix("docs/design/screens/")
        .unwrap_or_else(|| panic!("canonical screen reference path: {canonical}"));
    support::write_canonical_for_size(root, relative);
}

fn mark_behavior_none(change_dir: &std::path::Path) {
    let proposal_path = change_dir.join("proposal.md");
    let mut proposal = std::fs::read_to_string(&proposal_path).unwrap_or_default();
    if !proposal.contains("Behavior change:") {
        if !proposal.ends_with('\n') {
            proposal.push('\n');
        }
        proposal.push_str("\nBehavior change: none\n");
        std::fs::write(&proposal_path, proposal).expect("write proposal.md");
    }
    let skip_path = change_dir.join(".givn-skip");
    if !skip_path.exists() {
        std::fs::write(skip_path, "specs\n").expect("write .givn-skip");
    }
}

fn change_with_design(world: &mut GivnWorld, id: &str, design: String) {
    let env = support::env(world);
    let change = support::start_change(env, id);
    support::write_design(&change, &design);
    mark_behavior_none(&change);
    world.last_change_id = Some(id.to_string());
    world.visual_contract.last_change_id = Some(id.to_string());
}

#[given(regex = r#"^the canonical screen reference "([^"]+)" exists before the change$"#)]
fn canonical_reference_exists_before(world: &mut GivnWorld, canonical: String) {
    write_canonical_for_path(&project_root(world), &canonical);
}

#[given(regex = r#"^the canonical screen reference "([^"]+)" does not exist before the change$"#)]
fn canonical_reference_absent_before(world: &mut GivnWorld, canonical: String) {
    let path = project_root(world).join(&canonical);
    if path.exists() {
        std::fs::remove_file(path).expect("remove canonical screen reference");
    }
}

#[given(
    regex = r#"^a change "([^"]+)" whose design declares `Interface: web` and lists removed reference "([^"]+)"$"#
)]
fn change_with_removed_reference(world: &mut GivnWorld, id: String, removed: String) {
    let design = format!(
        "# Design: fixture\n\n## Visual Design Contract\n\n- Interface: web\n- Screens: reader (default)\n- Removed references: {removed}\n"
    );
    change_with_design(world, &id, design);
}

#[given(regex = r#"^a change "([^"]+)" whose design lists removed reference "([^"]+)"$"#)]
fn change_with_removed_reference_only(world: &mut GivnWorld, id: String, removed: String) {
    let design = format!(
        "# Design: fixture\n\n## Visual Design Contract\n\n- Interface: web\n- Screens: reader (default)\n- Removed references: {removed}\n"
    );
    change_with_design(world, &id, design);
}

#[given(regex = r#"^the canonical screen reference "([^"]+)" still exists$"#)]
fn canonical_reference_still_exists(world: &mut GivnWorld, canonical: String) {
    write_canonical_for_path(&project_root(world), &canonical);
}

#[given(
    regex = r#"^a change "([^"]+)" whose screen description drops `([^`]+)` without listing it as removed$"#
)]
fn change_drops_reference(world: &mut GivnWorld, id: String, reference: String) {
    let env = support::env(world);
    let change = support::start_change(env, &id);
    let _ = change;
    let (screen, _) = reference
        .split_once('/')
        .unwrap_or_else(|| panic!("screen reference path: {reference}"));
    support::drop_reference_from_screen_description(&env.root(), screen, &reference);
    world.last_change_id = Some(id.clone());
    world.visual_contract.last_change_id = Some(id);
}

#[given(regex = r#"^the change carries a stale hand-written "([^"]+)" containing "([^"]+)"$"#)]
fn change_carries_stale_report(world: &mut GivnWorld, file: String, marker: String) {
    let change_dir = change_dir(world);
    std::fs::write(
        change_dir.join(file),
        format!("# Stale report\n\n{marker}\n"),
    )
    .expect("write stale visual diff report");
}

#[then(regex = r#"^the generated `visual-diff\.md` contains "([^"]+)"$"#)]
fn generated_diff_contains(world: &mut GivnWorld, needle: String) {
    let report = diff_report(world);
    assert!(
        report.contains(&needle),
        "visual-diff.md missing {needle:?}:\n{report}"
    );
}

#[then(regex = r#"^the generated `visual-diff\.md` does not contain "([^"]+)"$"#)]
fn generated_diff_does_not_contain(world: &mut GivnWorld, needle: String) {
    let report = diff_report(world);
    assert!(
        !report.contains(&needle),
        "visual-diff.md unexpectedly contains {needle:?}:\n{report}"
    );
}

fn row_status<'a>(report: &'a str, canonical: &str) -> Option<&'a str> {
    for line in report.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() >= 2 && cells[1] == canonical {
            return Some(cells[0]);
        }
    }
    None
}

fn evidence_link(canonical: &str) -> String {
    let relative = canonical
        .strip_prefix("docs/design/screens/")
        .unwrap_or_else(|| panic!("canonical screen reference path: {canonical}"));
    format!("![after](evidence/visual/screens/{relative})")
}

fn before_link(canonical: &str) -> String {
    format!("![before](../../../{canonical})")
}

#[then(
    regex = r#"^the generated `visual-diff\.md` embeds the before and after screenshots for "([^"]+)"$"#
)]
fn generated_diff_embeds_both(world: &mut GivnWorld, canonical: String) {
    let report = diff_report(world);
    let before = before_link(&canonical);
    let after = evidence_link(&canonical);
    assert!(
        report.contains(&before),
        "visual-diff.md missing before embed {before:?} for {canonical:?}:\n{report}"
    );
    assert!(
        report.contains(&after),
        "visual-diff.md missing after embed {after:?} for {canonical:?}:\n{report}"
    );
}

#[then(
    regex = r#"^the generated `visual-diff\.md` embeds only the after screenshot for "([^"]+)"$"#
)]
fn generated_diff_embeds_only_after(world: &mut GivnWorld, canonical: String) {
    let report = diff_report(world);
    let before = before_link(&canonical);
    let after = evidence_link(&canonical);
    assert!(
        report.contains(&after),
        "visual-diff.md missing after embed {after:?} for {canonical:?}:\n{report}"
    );
    assert!(
        !report.contains(&before),
        "visual-diff.md unexpectedly embeds before {before:?} for {canonical:?}:\n{report}"
    );
}

#[then(
    regex = r#"^the generated `visual-diff\.md` embeds only the before screenshot for "([^"]+)"$"#
)]
fn generated_diff_embeds_only_before(world: &mut GivnWorld, canonical: String) {
    let report = diff_report(world);
    let before = before_link(&canonical);
    let after = evidence_link(&canonical);
    assert!(
        report.contains(&before),
        "visual-diff.md missing before embed {before:?} for {canonical:?}:\n{report}"
    );
    assert!(
        !report.contains(&after),
        "visual-diff.md unexpectedly embeds after {after:?} for {canonical:?}:\n{report}"
    );
}

#[then(regex = r#"^the generated `visual-diff\.md` marks "([^"]+)" as new$"#)]
fn generated_diff_marks_new(world: &mut GivnWorld, canonical: String) {
    let report = diff_report(world);
    match row_status(&report, &canonical) {
        Some("new") => {}
        other => panic!(
            "visual-diff.md did not mark {canonical:?} as new (status: {other:?}):\n{report}"
        ),
    }
}

#[then(regex = r#"^the generated `visual-diff\.md` marks "([^"]+)" as removed$"#)]
fn generated_diff_marks_removed(world: &mut GivnWorld, canonical: String) {
    let report = diff_report(world);
    match row_status(&report, &canonical) {
        Some("removed") => {}
        other => panic!(
            "visual-diff.md did not mark {canonical:?} as removed (status: {other:?}):\n{report}"
        ),
    }
}
