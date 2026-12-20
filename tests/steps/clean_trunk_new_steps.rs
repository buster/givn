//! Step definitions for clean-trunk new-change scenarios.

use cucumber::{given, then};

use crate::common;
use crate::steps::{GivnWorld, stderr, stdout};

fn env(world: &GivnWorld) -> &common::TestEnv {
    world
        .env
        .as_ref()
        .expect("a project root is required first")
}

fn backend(world: &GivnWorld) -> givn::scm::Backend {
    givn::scm::select(&env(world).root()).expect("select the fixture SCM backend")
}

fn default_branch_name(world: &GivnWorld) -> String {
    backend(world)
        .default_branch()
        .expect("resolve the fixture default branch")
}

fn write_change(world: &GivnWorld, id: &str) {
    let change = env(world).path(&format!("givn/changes/{id}"));
    std::fs::create_dir_all(&change).expect("create active change directory");
    std::fs::write(change.join("proposal.md"), "# Proposal: fixture\n")
        .expect("write active change proposal");
}

fn switch_branch(world: &GivnWorld, name: &str) {
    let env = env(world);
    match env.backend() {
        common::BackendKind::Git => {
            let out = common::git(env, &["switch", "-c", name]);
            assert!(
                out.status.success(),
                "git switch -c {name} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        common::BackendKind::Fossil => {
            let out = common::fossil(env, &["branch", "new", name, "trunk"]);
            assert!(
                out.status.success(),
                "fossil branch new {name} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            let update = common::fossil(env, &["update", name]);
            assert!(
                update.status.success(),
                "fossil update {name} failed: {}",
                String::from_utf8_lossy(&update.stderr)
            );
        }
    }
}

fn create_branch_fixture(world: &GivnWorld, name: &str) {
    let env = env(world);
    match env.backend() {
        common::BackendKind::Git => {
            let out = common::git(env, &["branch", name]);
            assert!(
                out.status.success(),
                "git branch {name} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        common::BackendKind::Fossil => {
            let out = common::fossil(env, &["branch", "new", name, "trunk"]);
            assert!(
                out.status.success(),
                "fossil branch new {name} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }
}

#[given(
    regex = r#"^a clean (Git|Fossil) project with clean-trunk enabled on the default branch "([^"]+)"$"#
)]
fn clean_trunk_enabled_on_default(world: &mut GivnWorld, backend: String, default: String) {
    let kind = match backend.as_str() {
        "Git" => common::BackendKind::Git,
        "Fossil" => common::BackendKind::Fossil,
        other => panic!("unknown backend {other}"),
    };
    world.env = Some(common::make_clean_trunk_root(kind, &default));
}

#[given(regex = r#"^a clean (Git|Fossil) project with clean-trunk enabled on the default branch$"#)]
fn clean_trunk_enabled_on_default_any(world: &mut GivnWorld, backend: String) {
    let (kind, default) = match backend.as_str() {
        "Git" => (common::BackendKind::Git, "main"),
        "Fossil" => (common::BackendKind::Fossil, "trunk"),
        other => panic!("unknown backend {other}"),
    };
    world.env = Some(common::make_clean_trunk_root(kind, default));
}

#[given(
    regex = r#"^a clean (Git|Fossil) project with clean-trunk enabled on branch "other-work"$"#
)]
fn clean_trunk_enabled_on_other_branch(world: &mut GivnWorld, backend: String) {
    let (kind, default) = match backend.as_str() {
        "Git" => (common::BackendKind::Git, "main"),
        "Fossil" => (common::BackendKind::Fossil, "trunk"),
        other => panic!("unknown backend {other}"),
    };
    let env = common::make_clean_trunk_root(kind, default);
    world.env = Some(env);
    switch_branch(world, "other-work");
}

#[given(
    regex = r#"^a clean Git project with clean-trunk enabled on the default branch and an unarchived change "([^"]+)"$"#
)]
fn clean_trunk_with_active_change(world: &mut GivnWorld, id: String) {
    world.env = Some(common::make_clean_trunk_root(
        common::BackendKind::Git,
        "main",
    ));
    write_change(world, &id);
    common::commit_fixture(env(world));
}

#[given(
    regex = r#"^a clean Git project with clean-trunk enabled on the default branch and an unproven archive candidate "([^"]+)"$"#
)]
fn clean_trunk_with_pending_archive(world: &mut GivnWorld, id: String) {
    world.env = Some(common::make_clean_trunk_root(
        common::BackendKind::Git,
        "main",
    ));
    let archive = env(world).path(&format!("givn/archive/{id}"));
    crate::steps::archive_proof_support::write_pending_receipt(
        &archive,
        &id,
        false,
        &[],
        None,
        &[],
        &[],
    );
    common::commit_fixture(env(world));
}

#[given(
    regex = r#"^a clean Git project with clean-trunk enabled on the default branch and a proven archive "([^"]+)"$"#
)]
fn clean_trunk_with_proven_archive(world: &mut GivnWorld, id: String) {
    world.env = Some(common::make_clean_trunk_root(
        common::BackendKind::Git,
        "main",
    ));
    let archive = env(world).path(&format!("givn/archive/{id}"));
    crate::steps::archive_proof_support::write_pending_receipt(
        &archive,
        &id,
        false,
        &[],
        None,
        &[],
        &[],
    );
    let receipt = archive.join("verification.json");
    let text = std::fs::read_to_string(&receipt).expect("read pending receipt");
    std::fs::write(&receipt, text.replace("\"pending\"", "\"proven\""))
        .expect("write proven receipt");
    common::commit_fixture(env(world));
}

#[given("a branch named \"givn/taken-change\" exists")]
fn branch_taken_exists(world: &mut GivnWorld) {
    create_branch_fixture(world, "givn/taken-change");
}

#[given("a clean Git project with clean-trunk enabled on a detached HEAD")]
fn clean_trunk_detached_head(world: &mut GivnWorld) {
    world.env = Some(common::make_clean_trunk_root(
        common::BackendKind::Git,
        "main",
    ));
    let out = common::git(env(world), &["checkout", "--detach", "-q", "HEAD"]);
    assert!(
        out.status.success(),
        "git checkout --detach failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[given("an initialized project without version control and with clean-trunk enabled")]
fn clean_trunk_without_scm(world: &mut GivnWorld) {
    let env = common::make_init_root_without_git();
    common::set_addon(&env, "clean-trunk", true);
    world.env = Some(env);
}

#[given(
    regex = r#"^a clean (Git|Fossil) project with clean-trunk disabled on the default branch and an unarchived change "([^"]+)"$"#
)]
fn clean_trunk_disabled_with_active_change(world: &mut GivnWorld, backend: String, id: String) {
    let fixture = match backend.as_str() {
        "Git" => common::make_init_root(),
        "Fossil" => common::make_fossil_root(),
        other => panic!("unknown backend {other}"),
    };
    world.env = Some(fixture);
    write_change(world, &id);
    common::commit_fixture(env(world));
}

#[then(regex = r#"^the checkout is on branch "([^"]+)"$"#)]
fn checkout_is_on_branch(world: &mut GivnWorld, branch: String) {
    let current = backend(world)
        .current_branch()
        .expect("read the current branch");
    assert_eq!(
        current.as_deref(),
        Some(branch.as_str()),
        "the checkout is not on branch {branch}: {current:?}"
    );
}

#[then("the checkout remains on the default branch")]
fn checkout_remains_on_default(world: &mut GivnWorld) {
    let backend = backend(world);
    let current = backend.current_branch().expect("read the current branch");
    let default = backend
        .default_branch()
        .expect("resolve the default branch");
    assert_eq!(
        current.as_deref(),
        Some(default.as_str()),
        "the checkout moved off the default branch {default}: {current:?}"
    );
}

#[then(regex = r#"^stdout names the branch "([^"]+)"$"#)]
fn stdout_names_branch(world: &mut GivnWorld, branch: String) {
    let text = stdout(world);
    assert!(
        text.contains(&branch),
        "stdout does not name branch {branch:?}: {text}"
    );
}

#[then(regex = r#"^no branch "([^"]+)" exists$"#)]
fn no_branch_exists(world: &mut GivnWorld, branch: String) {
    let exists = backend(world)
        .branch_exists(&branch)
        .expect("inspect branch existence");
    assert!(!exists, "branch {branch:?} unexpectedly exists");
}

#[then(regex = r"^the directory (givn/changes/[^/]+/) does not exist$")]
fn change_directory_does_not_exist(world: &mut GivnWorld, relative: String) {
    let path = env(world).path(&relative);
    assert!(
        !path.exists(),
        "directory {relative:?} unexpectedly exists at {}",
        path.display()
    );
}

#[then("stderr names the clean-trunk addon")]
fn stderr_names_clean_trunk(world: &mut GivnWorld) {
    let text = stderr(world);
    assert!(
        text.contains("clean-trunk"),
        "stderr does not name the clean-trunk addon: {text}"
    );
}

#[then(regex = r#"^stderr names the current branch "([^"]+)"$"#)]
fn stderr_names_current_branch(world: &mut GivnWorld, branch: String) {
    let text = stderr(world);
    assert!(
        text.contains(&branch),
        "stderr does not name current branch {branch:?}: {text}"
    );
}

#[then("stderr names the default branch")]
fn stderr_names_default_branch(world: &mut GivnWorld) {
    let default = default_branch_name(world);
    let text = stderr(world);
    assert!(
        text.contains(&default),
        "stderr does not name default branch {default:?}: {text}"
    );
}

#[then("stderr guides the user to switch to the default branch")]
fn stderr_guides_switch(world: &mut GivnWorld) {
    let default = default_branch_name(world);
    let text = stderr(world);
    assert!(
        text.to_lowercase().contains("switch") && text.contains(&default),
        "stderr does not guide switching to {default:?}: {text}"
    );
}

#[then(regex = r#"^stderr names the unarchived change "([^"]+)"$"#)]
fn stderr_names_unarchived_change(world: &mut GivnWorld, id: String) {
    let text = stderr(world);
    assert!(
        text.contains(&id) && text.to_lowercase().contains("unarchived"),
        "stderr does not name unarchived change {id:?}: {text}"
    );
}

#[then(
    regex = r#"^stderr guides the user to archive "([^"]+)" on its branch and merge it into the default branch$"#
)]
fn stderr_guides_archive_and_merge(world: &mut GivnWorld, id: String) {
    let text = stderr(world);
    let default = default_branch_name(world);
    let archive = format!("givn archive --change {id}");
    let branch = format!("givn/{id}");
    assert!(
        text.contains(&archive)
            && text.contains(&branch)
            && text.to_lowercase().contains("fast-forward merge")
            && text.contains(&default),
        "stderr does not guide archiving and merging {id:?}: {text}"
    );
}

#[then(regex = r#"^stderr guides the user to resume `([^`]+)`$"#)]
fn stderr_guides_resume(world: &mut GivnWorld, command: String) {
    let text = stderr(world);
    assert!(
        text.contains("resume") && text.contains(&command),
        "stderr does not guide resuming {command:?}: {text}"
    );
}

#[then("stderr guides the user to commit or stash the changes")]
fn stderr_guides_commit_or_stash(world: &mut GivnWorld) {
    let text = stderr(world);
    let lower = text.to_lowercase();
    assert!(
        lower.contains("commit") && lower.contains("stash"),
        "stderr does not guide commit or stash: {text}"
    );
}

#[then("stderr names Git and Fossil")]
fn stderr_names_git_and_fossil(world: &mut GivnWorld) {
    let text = stderr(world);
    assert!(
        text.contains("Git") && text.contains("Fossil"),
        "stderr does not name Git and Fossil: {text}"
    );
}

#[then(regex = r#"^stderr names the branch "([^"]+)"$"#)]
fn stderr_names_branch(world: &mut GivnWorld, branch: String) {
    let text = stderr(world);
    assert!(
        text.contains(&branch),
        "stderr does not name branch {branch:?}: {text}"
    );
}
