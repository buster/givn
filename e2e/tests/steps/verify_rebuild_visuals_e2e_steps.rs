//! E2E step definitions for the `verify-rebuild-visuals` capability.

use cucumber::{given, then};

use crate::harness as common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

#[given("a declared web project with a complete valid visual contract and `ise` effective")]
fn declared_web_project_with_complete_contract_and_ise(world: &mut GivnWorld) {
    let env = common::make_init_root();
    support::write_complete_visual_contract(&env, true, false);
    let output = common::run_givn(&env, &["addons", "enable", "ise"]);
    assert!(
        output.status.success(),
        "givn addons enable ise failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    world.env = Some(env);
}

#[given(regex = r#"^a rebuild change "([^"]+)" with canonical screen references$"#)]
fn rebuild_change_with_canonical_references(world: &mut GivnWorld, id: String) {
    let env = support::env(world);
    let change = support::start_change(env, &id);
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
    let design = "# Design: fixture\n\n## Decisions\n\n- Rebuild scope: component\n- Rebuild access: working-tree\n- Rebuild outcome: discard\n\n## Visual Design Contract\n\n- Interface: web\n- Screens: reader (default)\n";
    support::write_design(&change, design);
    world.last_change_id = Some(id);
}

#[given("the rebuild change has fresh matching evidence for every canonical screen reference")]
fn rebuild_change_has_matching_evidence(world: &mut GivnWorld) {
    let env = support::env(world);
    let id = support::current_change_id(world);
    let change = support::change_dir(env, &id);
    let root = env.root();
    for relative in support::canonical_relative_references(&root) {
        let bytes = std::fs::read(root.join("docs/design/screens").join(&relative))
            .unwrap_or_else(|error| panic!("read canonical reference {relative}: {error}"));
        support::write_evidence(&change, &relative, &bytes);
    }
}

#[then("the generated `visual-diff.md` lists every canonical screen reference")]
fn generated_diff_lists_every_canonical(world: &mut GivnWorld) {
    let env = support::env(world);
    let id = support::current_change_id(world);
    let path = support::change_dir(env, &id).join("visual-diff.md");
    let report = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read the generated {}: {error}", path.display()));
    for relative in support::canonical_relative_references(&env.root()) {
        let canonical = format!("docs/design/screens/{relative}");
        assert!(
            report.contains(&canonical),
            "visual-diff.md does not list canonical reference {canonical:?}:\n{report}"
        );
    }
}
