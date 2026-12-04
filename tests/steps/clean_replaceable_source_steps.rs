//! Step definitions for the `clean-replaceable-source` capability.
//!
//! Every step drives the compiled binary in a real Git or Fossil fixture; the
//! builders live in `tests/steps/ise_worktree_support.rs` and bind no `ise`
//! module.

use cucumber::{given, then};

use crate::steps::ise_worktree_support::{
    self, DEFINITIONS_ISE_CONFIG, EMPTY_ISE_CONFIG, FOSSIL_ISE_CONFIG, GIT_ISE_CONFIG,
    MULTI_SOURCE_ISE_CONFIG, OVERLAP_ISE_CONFIG, ROOT_KEEP_ISE_CONFIG, ROOT_SOURCE_ISE_CONFIG,
    SUBMODULE_ISE_CONFIG, quoted_paths,
};
use crate::steps::{GivnWorld, stdout};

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
    regex = r#"^a Git project with ise enabled and an Ise configuration that retains "givn/specs/\*\*" and "docs/glossary\.md", declares no End-to-end path, and replaces "\."$"#
)]
fn root_source_git_project(world: &mut GivnWorld) {
    world.env = Some(ise_worktree_support::git_project(ROOT_SOURCE_ISE_CONFIG));
}

#[given(
    regex = r#"^a Git project with ise enabled and an Ise configuration that retains "\." and replaces "src/\*\*"$"#
)]
fn root_keep_git_project(world: &mut GivnWorld) {
    world.env = Some(ise_worktree_support::git_project(ROOT_KEEP_ISE_CONFIG));
}

#[given(
    regex = r#"^a Git project with ise enabled and an Ise configuration that retains "docs/glossary\.md" and replaces "src/\*\*" and "tests/\*\*"$"#
)]
fn multi_source_git_project(world: &mut GivnWorld) {
    world.env = Some(ise_worktree_support::git_project(MULTI_SOURCE_ISE_CONFIG));
}

#[given(
    regex = r#"^a Git project with ise enabled and an Ise configuration that retains "docs/glossary\.md" and replaces "src/\*\*" and "vendor/\*\*"$"#
)]
fn submodule_git_project(world: &mut GivnWorld) {
    world.env = Some(ise_worktree_support::git_project(SUBMODULE_ISE_CONFIG));
}

#[given(
    regex = r#"^a Git project with ise enabled and an Ise configuration whose keep and e2e entries are empty and replaces "\*\*"$"#
)]
fn empty_ise_config_git_project(world: &mut GivnWorld) {
    world.env = Some(ise_worktree_support::git_project(EMPTY_ISE_CONFIG));
}

#[given(regex = r#"^the committed revision records a submodule at "([^"]+)"$"#)]
fn committed_submodule(world: &mut GivnWorld, relative: String) {
    ise_worktree_support::commit_submodule(world, &relative);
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

#[given(regex = r#"^the developer records the Git index and touches "([^"]+)"$"#)]
fn records_index_and_touches(world: &mut GivnWorld, path: String) {
    let (index, target) = {
        let env = ise_worktree_support::project_env(world);
        (env.path(".git/index"), env.path(&path))
    };
    let before = std::fs::read(&index).expect("read the Git index");
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(&target)
        .expect("open the tracked file");
    let when = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
    file.set_times(std::fs::FileTimes::new().set_modified(when))
        .expect("change the tracked file's modification time");
    world.recorded_git_index = Some(before);
}

#[then("the Git index is unchanged")]
fn git_index_unchanged(world: &mut GivnWorld) {
    let after = {
        let env = ise_worktree_support::project_env(world);
        std::fs::read(env.path(".git/index")).expect("read the Git index")
    };
    let before = world
        .recorded_git_index
        .as_ref()
        .expect("the Given step records the Git index");
    assert_eq!(
        &after, before,
        "the clean-state check rewrote the Git index"
    );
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
}
