//! Step definitions for the `clean-replaceable-source` capability.
//!
//! Every step drives the compiled binary in a real Git or Fossil fixture; the
//! builders live in `e2e/tests/steps/ise_worktree_support.rs` and bind no `ise`
//! module.

use cucumber::{given, then};

use crate::steps::ise_worktree_support::{
    self, DEFINITIONS_ISE_CONFIG, FOSSIL_ISE_CONFIG, GIT_ISE_CONFIG, OVERLAP_ISE_CONFIG,
    quoted_paths,
};
use crate::steps::{GivnWorld, output, stdout};

#[given(
    regex = r#"^a Git project with ise enabled and an Ise configuration that retains "givn/specs/\*\*" and "docs/glossary\.md", declares "tests/e2e", and replaces "src/\*\*"$"#
)]
fn standard_git_project(world: &mut GivnWorld) {
    world.env = Some(ise_worktree_support::git_project(GIT_ISE_CONFIG));
}

#[given(
    regex = r#"^a Git project with ise enabled and an Ise configuration that retains "docs/glossary\.md" and replaces "src/\*\*"$"#
)]
fn definitions_git_project(world: &mut GivnWorld) {
    world.env = Some(ise_worktree_support::git_project(DEFINITIONS_ISE_CONFIG));
}

#[given(
    regex = r#"^a Git project with ise enabled, an Ise configuration that declares "tests/e2e" and replaces "tests/\*\*", and one committed End-to-end test$"#
)]
fn overlap_git_project(world: &mut GivnWorld) {
    world.env = Some(ise_worktree_support::git_project(OVERLAP_ISE_CONFIG));
    ise_worktree_support::commit_files(
        world,
        &[
            ("tests/e2e/case.py", "print('e2e')\n"),
            ("tests/unit/one.py", "value = 1\n"),
        ],
    );
}

#[given(regex = r#"^a Git project with ise enabled and no Ise configuration$"#)]
fn git_project_without_ise_config(world: &mut GivnWorld) {
    world.env = Some(ise_worktree_support::git_project_without_ise_config());
}

#[given(regex = r#"^a Git project with an Ise configuration and ise off$"#)]
fn git_project_with_ise_off(world: &mut GivnWorld) {
    let env = ise_worktree_support::git_project(GIT_ISE_CONFIG);
    ise_worktree_support::prepare(&env, GIT_ISE_CONFIG, false);
    world.env = Some(env);
}

#[given(
    regex = r#"^a Fossil project with ise enabled and an Ise configuration that retains "givn/specs/\*\*", declares "tests/e2e", and replaces "service/\*\*"$"#
)]
fn fossil_project(world: &mut GivnWorld) {
    world.env = Some(ise_worktree_support::fossil_project(FOSSIL_ISE_CONFIG));
}

#[given(regex = r#"^the developer adds the untracked file "([^"]+)"$"#)]
fn developer_adds_untracked(world: &mut GivnWorld, path: String) {
    let env = ise_worktree_support::project_env(world);
    ise_worktree_support::write_file(env, &path, "untracked\n");
}

#[then(regex = r#"^the clean report prints (.+)$"#)]
fn report_prints(world: &mut GivnWorld, list: String) {
    let text = stdout(world);
    for expected in quoted_paths(&list) {
        assert!(
            text.lines().any(|line| line.trim() == expected),
            "stdout has no line {expected:?}: {text}"
        );
    }
}

#[then(regex = r#"^the working tree holds (.+)$"#)]
fn working_tree_holds(world: &mut GivnWorld, list: String) {
    let env = ise_worktree_support::project_env(world);
    for path in quoted_paths(&list) {
        assert!(
            ise_worktree_support::exists(env, &path),
            "the working tree lost {path:?}"
        );
    }
}

#[then(regex = r#"^the working tree omits (.+)$"#)]
fn working_tree_omits(world: &mut GivnWorld, list: String) {
    let env = ise_worktree_support::project_env(world);
    for path in quoted_paths(&list) {
        assert!(
            !ise_worktree_support::exists(env, &path),
            "the working tree still holds {path:?}"
        );
    }
    write_transcript(world);
}

/// Capture the @e2e scenario's run for the visual-evidence gate.
fn write_transcript(world: &GivnWorld) {
    const TITLE: &str = "Developer cleans the whole replaceable source from the working tree";
    if world.scenario_title.as_deref() != Some(TITLE) {
        return;
    }
    let out = output(world);
    let env = ise_worktree_support::project_env(world);
    let directory = crate::harness::terminal_evidence::transcript_dir(TITLE);
    std::fs::create_dir_all(&directory).expect("create the transcript directory");
    let text = format!(
        "Scenario: {TITLE}\n\
         argv: givn ise clean\n\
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
