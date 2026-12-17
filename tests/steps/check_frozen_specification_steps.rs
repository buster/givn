//! Step definitions for the `check-frozen-specification` capability.
//!
//! Every step drives the compiled binary in a real Git or Fossil fixture; the
//! builders live in `tests/steps/ise_worktree_support.rs` and bind no `ise`
//! module.

use cucumber::{given, when};

use crate::steps::GivnWorld;
use crate::steps::ise_worktree_support::{self, ROOT_E2E_ISE_CONFIG};

#[given(
    regex = r#"^a Git project with ise enabled and an Ise configuration that retains "givn/specs/\*\*" and declares "\." as End-to-end, and replaces "src/\*\*"$"#
)]
fn root_e2e_git_project(world: &mut GivnWorld) {
    world.env = Some(ise_worktree_support::git_project(ROOT_E2E_ISE_CONFIG));
}

#[when(regex = r#"^the developer checks the Specification since the base revision for "([^"]+)"$"#)]
fn checks_since_the_base_revision_for_a_component(world: &mut GivnWorld, path: String) {
    let revision = world.ise_worktree.base_revision().to_string();
    crate::steps::user_runs_quoted(world, format!("givn ise check --since {revision} {path}"));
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

#[given("a committed base revision retaining `docs/design/**` in `keep:`")]
fn committed_base_revision_retaining_docs_design(world: &mut GivnWorld) {
    let env = ise_worktree_support::project_env(world);
    ise_worktree_support::write_file(
        env,
        "givn/ise.yaml",
        "keep: [\"docs/design/**\", \"givn/specs/**\"]\ne2e: []\nsource: [\"src/**\"]\n",
    );
    crate::common::git_commit_all(env, "fixture: base revision");
    world.ise_worktree.base_revision = Some(ise_worktree_support::git_head(env));
}

#[given(regex = r#"^the screen description "([^"]+)" is changed after the base revision$"#)]
fn screen_description_changed_after_base_revision(world: &mut GivnWorld, path: String) {
    let env = ise_worktree_support::project_env(world);
    let target = env.path(&path);
    let mut content = std::fs::read_to_string(&target).expect("read the screen description");
    content.push_str("\n<!-- changed after the base revision -->\n");
    std::fs::write(&target, content).expect("write the changed screen description");
    crate::common::git_commit_all(env, "fixture: post-base screen description change");
}

#[given(regex = r#"^the canonical screen reference "([^"]+)" is deleted after the base revision$"#)]
fn canonical_reference_deleted_after_base_revision(world: &mut GivnWorld, path: String) {
    let env = ise_worktree_support::project_env(world);
    std::fs::remove_file(env.path(&path)).expect("delete the canonical screen reference");
    crate::common::git_commit_all(env, "fixture: post-base canonical reference deletion");
}
