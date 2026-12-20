//! Step definitions for the configuration-version gate scenarios.

use std::collections::BTreeMap;
use std::path::Path;

use cucumber::{given, then};
use serde::{Deserialize, Serialize};

use crate::common;
use crate::steps::GivnWorld;

#[derive(Debug, Default, Serialize, Deserialize)]
struct GateSnapshot {
    files: BTreeMap<String, Vec<u8>>,
    revisions: usize,
}

fn installed_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

fn config_path(env: &common::TestEnv) -> std::path::PathBuf {
    env.path("givn/config.yaml")
}

fn write_config_version(env: &common::TestEnv, version: Option<&str>) {
    let path = config_path(env);
    let content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    let mut lines = Vec::new();
    let mut replaced = false;
    for line in content.lines() {
        if !line.trim_start().starts_with('#')
            && line.trim_start().starts_with("givn_config_version:")
        {
            replaced = true;
            if let Some(version) = version {
                lines.push(format!("givn_config_version: \"{version}\""));
            }
            continue;
        }
        lines.push(line.to_string());
    }
    assert!(
        replaced,
        "fixture config must carry an active version marker"
    );
    std::fs::write(&path, format!("{}\n", lines.join("\n"))).expect("write givn/config.yaml");
}

fn collect_files(root: &Path, directory: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if name == ".git" {
            continue;
        }
        if path.is_dir() {
            collect_files(root, &path, files);
        } else if path.is_file() {
            let relative = path
                .strip_prefix(root)
                .expect("snapshot path under project root")
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = std::fs::read(&path).expect("read snapshot file");
            files.insert(relative, bytes);
        }
    }
}

fn revision_count(env: &common::TestEnv) -> usize {
    let output = common::git(env, &["rev-list", "--count", "HEAD"]);
    assert!(
        output.status.success(),
        "git rev-list --count HEAD failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .expect("numeric Git revision count")
}

fn capture_snapshot(env: &common::TestEnv) -> GateSnapshot {
    let root = env.root();
    let mut files = BTreeMap::new();
    collect_files(&root, &root, &mut files);
    GateSnapshot {
        files,
        revisions: revision_count(env),
    }
}

fn checkpointed_project_with_version(world: &mut GivnWorld, marker: Option<&str>) {
    let env = common::make_init_root();
    write_config_version(&env, marker);
    common::git_commit_all(&env, "fixture: configuration version");
    let snapshot = capture_snapshot(&env);
    world.changed_boundary = Some(serde_json::to_string(&snapshot).expect("encode gate snapshot"));
    world.env = Some(env);
}

#[given(
    regex = r#"^a checkpointed Givn project whose configuration records Givn version "([^"]+)"$"#
)]
fn given_config_records_version(world: &mut GivnWorld, version: String) {
    checkpointed_project_with_version(world, Some(&version));
}

#[given("a checkpointed Givn project whose configuration records the installed Givn version")]
fn given_config_records_installed_version(world: &mut GivnWorld) {
    let env = common::make_init_root();
    let content = std::fs::read_to_string(config_path(&env)).expect("read givn/config.yaml");
    assert!(
        content.contains(&format!("givn_config_version: \"{}\"", installed_version())),
        "fixture config does not record the installed version:\n{content}"
    );
    world.env = Some(env);
}

#[given(regex = r#"^a checkpointed Givn project whose configuration version marker is (\S+)$"#)]
fn given_config_version_marker(world: &mut GivnWorld, marker: String) {
    let marker = if marker == "absent" {
        None
    } else {
        Some(marker.as_str())
    };
    checkpointed_project_with_version(world, marker);
}

#[then(
    regex = r#"^stderr names configuration version "([^"]+)", the installed Givn version, and "givn upgrade"$"#
)]
fn then_stderr_names_older_config(world: &mut GivnWorld, version: String) {
    let stderr = crate::steps::stderr(world);
    assert!(
        stderr.contains(&version),
        "stderr does not name configuration version {version}:\n{stderr}"
    );
    assert!(
        stderr.contains(&installed_version()),
        "stderr does not name installed version {}:\n{stderr}",
        installed_version()
    );
    assert!(
        stderr.contains("givn upgrade"),
        "stderr does not name `givn upgrade`:\n{stderr}"
    );
}

#[then("stderr names both Givn versions and says the configuration is newer than this binary")]
fn then_stderr_names_newer_config(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    assert!(
        stderr.contains("99.0.0"),
        "stderr does not name configuration version 99.0.0:\n{stderr}"
    );
    assert!(
        stderr.contains(&installed_version()),
        "stderr does not name installed version {}:\n{stderr}",
        installed_version()
    );
    assert!(
        stderr.contains("newer than this binary"),
        "stderr does not say the configuration is newer than this binary:\n{stderr}"
    );
}

#[then(regex = r#"^stderr names the unreadable configuration version marker and "givn upgrade"$"#)]
fn then_stderr_names_unreadable_marker(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    assert!(
        stderr.contains("no readable Givn version marker"),
        "stderr does not name the unreadable version marker:\n{stderr}"
    );
    assert!(
        stderr.contains("givn upgrade"),
        "stderr does not name `givn upgrade`:\n{stderr}"
    );
}

#[then("the configuration records the installed Givn version")]
fn then_config_records_installed_version(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = std::fs::read_to_string(config_path(env)).expect("read givn/config.yaml");
    assert!(
        content.lines().any(|line| {
            line.trim() == format!("givn_config_version: \"{}\"", installed_version())
        }),
        "configuration does not record the installed version:\n{content}"
    );
}

#[then("no project files, revisions, or development record changed")]
fn then_snapshot_unchanged(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let before: GateSnapshot = serde_json::from_str(
        world
            .changed_boundary
            .as_deref()
            .expect("the checkpointed project fixture must snapshot first"),
    )
    .expect("decode gate snapshot");
    let after = capture_snapshot(env);
    let added: Vec<&String> = after
        .files
        .keys()
        .filter(|path| !before.files.contains_key(*path))
        .collect();
    let removed: Vec<&String> = before
        .files
        .keys()
        .filter(|path| !after.files.contains_key(*path))
        .collect();
    let changed: Vec<&String> = before
        .files
        .iter()
        .filter(|(path, bytes)| after.files.get(*path).is_some_and(|after| after != *bytes))
        .map(|(path, _)| path)
        .collect();
    assert_eq!(
        after.revisions, before.revisions,
        "the refused command created or removed a revision"
    );
    assert!(
        added.is_empty() && removed.is_empty() && changed.is_empty(),
        "the refused command changed project files or the development record: added={added:?} removed={removed:?} changed={changed:?}"
    );
}

#[then("stdout is not empty")]
fn then_stdout_not_empty(world: &mut GivnWorld) {
    let stdout = crate::steps::stdout(world);
    assert!(
        !stdout.trim().is_empty(),
        "expected non-empty stdout for a global command"
    );
}
