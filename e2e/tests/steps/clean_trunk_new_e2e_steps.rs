//! E2E step definitions for clean-trunk new-change scenarios.

use cucumber::{given, then};

use crate::harness as common;
use crate::steps::{GivnWorld, stdout};

fn env(world: &GivnWorld) -> &common::TestEnv {
    world
        .env
        .as_ref()
        .expect("a project root is required first")
}

fn current_branch(env: &common::TestEnv) -> String {
    let output = match env.backend() {
        common::BackendKind::Git => common::git(env, &["rev-parse", "--abbrev-ref", "HEAD"]),
        common::BackendKind::Fossil => common::fossil(env, &["branch", "current"]),
    };
    assert!(
        output.status.success(),
        "reading the current branch failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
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

#[then(regex = r#"^the checkout is on branch "([^"]+)"$"#)]
fn checkout_is_on_branch(world: &mut GivnWorld, branch: String) {
    let actual = current_branch(env(world));
    assert_eq!(actual, branch, "checkout is on the wrong branch");
}

#[then(regex = r"^the directory (givn/changes/[^/]+/) exists$")]
fn change_directory_exists(world: &mut GivnWorld, relative: String) {
    let path = env(world).path(&relative);
    assert!(
        path.is_dir(),
        "directory {relative:?} does not exist at {}",
        path.display()
    );
}

#[then(regex = r"^the file (givn/changes/[^/]+/proposal\.md) exists$")]
fn change_file_exists(world: &mut GivnWorld, relative: String) {
    let path = env(world).path(&relative);
    assert!(
        path.is_file(),
        "file {relative:?} does not exist at {}",
        path.display()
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
