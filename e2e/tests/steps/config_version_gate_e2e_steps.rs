//! E2E step definitions for the configuration-version gate scenario.

use std::collections::BTreeMap;
use std::path::Path;

use cucumber::{given, then};
use serde::{Deserialize, Serialize};

use crate::harness as common;
use crate::steps::GivnWorld;

#[derive(Debug, Default, Serialize, Deserialize)]
struct GateSnapshot {
    files: BTreeMap<String, Vec<u8>>,
    revisions: usize,
}

fn installed_version() -> String {
    common::binary::product_version()
}

fn write_config_version(env: &common::TestEnv, version: &str) {
    let path = env.path("givn/config.yaml");
    let content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    let mut lines = Vec::new();
    let mut replaced = false;
    for line in content.lines() {
        if !line.trim_start().starts_with('#')
            && line.trim_start().starts_with("givn_config_version:")
        {
            replaced = true;
            lines.push(format!("givn_config_version: \"{version}\""));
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

#[given(
    regex = r#"^a checkpointed Givn project whose configuration records Givn version "([^"]+)"$"#
)]
fn given_config_records_version(world: &mut GivnWorld, version: String) {
    let env = common::make_init_root();
    write_config_version(&env, &version);
    common::git_commit_all(&env, "fixture: configuration version");
    let snapshot = capture_snapshot(&env);
    world.changed_boundary = Some(serde_json::to_string(&snapshot).expect("encode gate snapshot"));
    world.env = Some(env);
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
