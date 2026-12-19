//! E2E step definitions for the `visual-diff-report` capability.

use cucumber::{given, then};

use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

#[given(
    regex = r#"^the change has valid screen reference evidence for `([^`]+)` state `([^`]+)` at both default web sizes$"#
)]
fn change_has_valid_web_evidence(world: &mut GivnWorld, screen: String, state: String) {
    let env = support::env(world);
    let id = support::current_change_id(world);
    let change = support::change_dir(env, &id);
    support::write_screen_state_evidence(&change, "web", &screen, &state);
    for size in ["360x780", "1920x1080"] {
        support::embed_reference_in_screen_description(
            &env.root(),
            &screen,
            &format!("{screen}/{size}--{state}.png"),
        );
    }
}

#[given(regex = r#"^the canonical screen reference "([^"]+)" exists before the change$"#)]
fn canonical_reference_exists_before(world: &mut GivnWorld, canonical: String) {
    let env = support::env(world);
    let relative = canonical
        .strip_prefix("docs/design/screens/")
        .unwrap_or_else(|| panic!("canonical screen reference path: {canonical}"));
    support::write_canonical_for_size(&env.root(), relative);
}

#[then(regex = r#"^the generated `visual-diff\.md` contains "([^"]+)"$"#)]
fn generated_diff_contains(world: &mut GivnWorld, needle: String) {
    let env = support::env(world);
    let id = support::current_change_id(world);
    let path = support::change_dir(env, &id).join("visual-diff.md");
    let report = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read the generated {}: {error}", path.display()));
    assert!(
        report.contains(&needle),
        "visual-diff.md missing {needle:?}:\n{report}"
    );
}

fn visual_diff_report(world: &GivnWorld) -> String {
    let env = support::env(world);
    let id = support::current_change_id(world);
    let path = support::change_dir(env, &id).join("visual-diff.md");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read the generated {}: {error}", path.display()))
}

fn before_link(canonical: &str) -> String {
    format!("![before](../../../{canonical})")
}

fn after_link(canonical: &str) -> String {
    let relative = canonical
        .strip_prefix("docs/design/screens/")
        .unwrap_or_else(|| panic!("canonical screen reference path: {canonical}"));
    format!("![after](evidence/visual/screens/{relative})")
}

#[then(
    regex = r#"^the generated `visual-diff\.md` embeds the before and after screenshots for "([^"]+)"$"#
)]
fn generated_diff_embeds_both(world: &mut GivnWorld, canonical: String) {
    let report = visual_diff_report(world);
    let before = before_link(&canonical);
    let after = after_link(&canonical);
    assert!(
        report.contains(&before),
        "visual-diff.md missing before embed {before:?} for {canonical:?}:\n{report}"
    );
    assert!(
        report.contains(&after),
        "visual-diff.md missing after embed {after:?} for {canonical:?}:\n{report}"
    );
}
