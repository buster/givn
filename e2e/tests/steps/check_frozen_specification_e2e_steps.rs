//! Step definitions for the `check-frozen-specification` capability.
//!
//! Every step drives the compiled binary in a real Git or Fossil fixture; the
//! builders live in `e2e/tests/steps/ise_worktree_support.rs` and bind no `ise`
//! module.

use cucumber::{given, when};

use crate::steps::GivnWorld;
use crate::steps::ise_worktree_support;
use crate::steps::output;

#[when(regex = r#"^the developer checks the Specification since the base revision for "([^"]+)"$"#)]
fn checks_since_the_base_revision_for_a_component(world: &mut GivnWorld, path: String) {
    let revision = world.ise_worktree.base_revision().to_string();
    crate::steps::user_runs_quoted(world, format!("givn ise check --since {revision} {path}"));
    write_transcript(world);
}

#[given(regex = r#"^the developer deletes "([^"]+)" from the working tree$"#)]
fn developer_deletes(world: &mut GivnWorld, path: String) {
    let env = ise_worktree_support::project_env(world);
    std::fs::remove_file(env.path(&path)).expect("delete the working-tree file");
}

#[given(regex = r#"^the developer adds "([^"]+)" in the working tree$"#)]
fn developer_adds(world: &mut GivnWorld, path: String) {
    let env = ise_worktree_support::project_env(world);
    let content = if path.ends_with(".feature") {
        "Feature: extra\n  Scenario: extra\n    Given nothing\n"
    } else {
        "added\n"
    };
    ise_worktree_support::write_file(env, &path, content);
}

#[given(regex = r#"^the developer rebuilds the replaceable source in the working tree$"#)]
fn developer_rebuilds(world: &mut GivnWorld) {
    let env = ise_worktree_support::project_env(world);
    ise_worktree_support::rebuild_source(env);
}

#[when(regex = r#"^the developer checks the Specification since the base revision$"#)]
fn checks_since_the_base_revision(world: &mut GivnWorld) {
    let revision = world.ise_worktree.base_revision().to_string();
    crate::steps::user_runs_quoted(world, format!("givn ise check --since {revision}"));
    write_transcript(world);
}

/// Capture the @e2e scenario's run for the visual-evidence gate.
fn write_transcript(world: &GivnWorld) {
    const TITLE: &str = "Verifier confirms the Specification stayed frozen during the rebuild";
    if world.scenario_title.as_deref() != Some(TITLE) {
        return;
    }
    let out = output(world);
    let env = ise_worktree_support::project_env(world);
    let directory = crate::harness::terminal_evidence::transcript_dir(TITLE);
    std::fs::create_dir_all(&directory).expect("create the transcript directory");
    let text = format!(
        "Scenario: {TITLE}\n\
         argv: givn ise check --since <base-revision>\n\
         cwd (fixture project root): {}\n\
         binary: the compiled `givn` the scenario spawns through GIVN_BIN\n\
         exit code: {}\n\
         \n--- stdout (raw) ---\n{}\n--- stderr (raw) ---\n{}\n",
        env.root().display(),
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    std::fs::write(directory.join("transcript.txt"), text).expect("write the transcript");
}
