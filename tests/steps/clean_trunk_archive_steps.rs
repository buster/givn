//! Step definitions for clean-trunk archive branch scenarios.

use cucumber::{given, then};

use super::archive_proof_support as support;
use crate::common;
use crate::steps::{GivnWorld, stderr};

fn env(world: &GivnWorld) -> &common::TestEnv {
    world
        .env
        .as_ref()
        .expect("a project root is required first")
}

fn backend_kind(value: &str) -> common::BackendKind {
    match value {
        "Git" => common::BackendKind::Git,
        "Fossil" => common::BackendKind::Fossil,
        other => panic!("unknown backend {other}"),
    }
}

fn switch_branch(world: &mut GivnWorld, name: &str) {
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

fn clean_trunk_environment(
    backend: &str,
    enabled: bool,
    branch: Option<&str>,
    detached: bool,
) -> common::TestEnv {
    let kind = backend_kind(backend);
    let fixture = if enabled {
        let default = match kind {
            common::BackendKind::Git => "main",
            common::BackendKind::Fossil => "trunk",
        };
        common::make_clean_trunk_root(kind, default)
    } else {
        match kind {
            common::BackendKind::Git => common::make_init_root(),
            common::BackendKind::Fossil => common::make_fossil_root(),
        }
    };
    let mut world = GivnWorld {
        env: Some(fixture),
        ..GivnWorld::default()
    };
    if let Some(branch) = branch {
        switch_branch(&mut world, branch);
    }
    if detached {
        let out = common::git(env(&world), &["checkout", "--detach", "-q", "HEAD"]);
        assert!(
            out.status.success(),
            "git checkout --detach failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    world.env.take().expect("fixture environment")
}

#[given(
    regex = r#"^a committed (Git|Fossil) project with clean-trunk enabled on the default branch$"#
)]
fn committed_enabled_default(world: &mut GivnWorld, backend: String) {
    world.env = Some(clean_trunk_environment(&backend, true, None, false));
}

#[given(
    regex = r#"^a committed (Git|Fossil) project with clean-trunk enabled on branch "([^"]+)"$"#
)]
fn committed_enabled_branch(world: &mut GivnWorld, backend: String, branch: String) {
    world.env = Some(clean_trunk_environment(
        &backend,
        true,
        Some(&branch),
        false,
    ));
}

#[given("a committed Git project with clean-trunk enabled on a detached HEAD")]
fn committed_enabled_detached(world: &mut GivnWorld) {
    world.env = Some(clean_trunk_environment("Git", true, None, true));
}

#[given(
    regex = r#"^a committed (Git|Fossil) project with clean-trunk disabled on the default branch$"#
)]
fn committed_disabled_default(world: &mut GivnWorld, backend: String) {
    world.env = Some(clean_trunk_environment(&backend, false, None, false));
}

#[given(
    regex = r#"^a completed clean-trunk change "([^"]+)" ready to archive on branch "([^"]+)"$"#
)]
fn completed_change_on_branch(world: &mut GivnWorld, id: String, _branch: String) {
    let env = env(world);
    support::write_change_artifacts(env, &id, false);
    common::commit_fixture(env);
    world.last_change_id = Some(id);
}

#[given(regex = r#"^a completed clean-trunk change "([^"]+)" ready to archive$"#)]
fn completed_change_ready(world: &mut GivnWorld, id: String) {
    let env = env(world);
    support::disable_coverage(env);
    support::write_result_runner(env, "pass");
    support::configure_commands(env);
    support::write_change_artifacts(env, &id, false);
    common::commit_fixture(env);
    world.last_change_id = Some(id.clone());
    support::refresh_change_receipt(world, &id);
}

#[then(regex = r#"^stderr names the change branch "([^"]+)"$"#)]
fn stderr_names_change_branch(world: &mut GivnWorld, branch: String) {
    let text = stderr(world);
    assert!(
        text.contains(&branch),
        "stderr does not name change branch {branch:?}: {text}"
    );
}

#[then(
    regex = r#"^stderr guides the user to fast-forward merge the change branch into the default branch(?: after archiving)?$"#
)]
fn stderr_guides_fast_forward_merge(world: &mut GivnWorld) {
    let env = env(world);
    let default = givn::scm::select(&env.root())
        .expect("select backend")
        .default_branch()
        .expect("resolve default branch");
    let text = stderr(world);
    assert!(
        text.to_lowercase().contains("fast-forward merge") && text.contains(&default),
        "stderr does not guide the fast-forward merge into {default:?}: {text}"
    );
}

#[then("the change directory remains under givn/changes/")]
fn change_remains_active(world: &mut GivnWorld) {
    let id = world
        .last_change_id
        .clone()
        .expect("the archive command names a change id");
    let change = env(world).path(&format!("givn/changes/{id}"));
    assert!(
        change.is_dir(),
        "the active change directory disappeared: {}",
        change.display()
    );
}

#[then(regex = r#"^the archive at givn/archive/([^/]+)/ carries a proven verification receipt$"#)]
fn archive_carries_proven_receipt(world: &mut GivnWorld, id: String) {
    let receipt = support::receipt(world, &id);
    assert_eq!(
        receipt["status"].as_str(),
        Some("proven"),
        "the archive receipt is not proven: {receipt}"
    );
}
