//! Change-receipt fixtures.
//!
//! A scenario that needs a *passed* change verification receipt before the
//! product writes one itself writes the receipt here, in the product's
//! schema-4 shape with one outcome per test level. This is the record's file
//! format, not its rule: every digest below is computed exactly as the product
//! computes it (`sha2` over the same byte streams), and the product still
//! validates the receipt it reads.

use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest as _, Sha256};

use crate::harness::{BackendKind, TestEnv};

/// The tested-content digest scope recorded by a schema-4 receipt.
const CONTENT_SCOPE: &str = "change-proof/v1";
/// The permanent feature corpus the embedded manifest reads.
const FEATURES_PATH: &str = "givn/specs";

/// Write a passed change verification receipt for `change`.
pub fn write_change_receipt(
    env: &TestEnv,
    change_dir: &Path,
    change: &str,
    head: &str,
    verify_command: &str,
    e2e_command: &str,
) {
    let root = env.root();
    let delta = change_dir.join("specs");
    let (has_regular, has_e2e) = feature_test_levels(&delta);
    let features_digest = digest_features(&delta);
    let tested_content_digest = tested_content_digest(env, change);
    let result = serde_json::json!({
        "total": 2,
        "passed": 2,
        "failed": 0,
        "skipped": 0,
    });
    let result_text = format!("{result}\n");
    let result_digest = digest_text(&result_text);
    let dir = change_dir.join("verification");
    std::fs::create_dir_all(&dir).expect("create the verification directory");

    let mut test_levels = serde_json::Map::new();
    let mut evidence = serde_json::Map::new();
    for (test_level, result_file, applicable, command) in [
        (
            "non_e2e",
            "regular-result.json",
            has_regular,
            verify_command,
        ),
        ("e2e", "e2e-result.json", has_e2e, e2e_command),
    ] {
        if applicable {
            let result_path = dir.join(result_file);
            std::fs::write(&result_path, &result_text)
                .unwrap_or_else(|error| panic!("write {}: {error}", result_path.display()));
            test_levels.insert(
                test_level.to_string(),
                serde_json::json!({
                    "status": "passed",
                    "total": 2,
                    "passed": 2,
                    "failed": 0,
                    "skipped": 0,
                    "seconds": 0.0,
                }),
            );
            evidence.insert(
                test_level.to_string(),
                serde_json::json!({
                    "inputs": {
                        "revision": head,
                        "features_digest": features_digest,
                        "command_digest": digest_text(command),
                        "content_digest": tested_content_digest,
                        "test_level": test_level,
                    },
                    "result_digest": result_digest,
                }),
            );
        } else {
            test_levels.insert(
                test_level.to_string(),
                serde_json::json!({
                    "status": "not_applicable",
                    "total": 0,
                    "passed": 0,
                    "failed": 0,
                    "skipped": 0,
                    "seconds": 0.0,
                }),
            );
        }
    }

    let features_path = delta
        .strip_prefix(&root)
        .unwrap_or(&delta)
        .to_string_lossy()
        .replace('\\', "/");
    let summary_command = if has_regular {
        verify_command
    } else {
        e2e_command
    };
    let receipt = serde_json::json!({
        "schema": 4,
        "change": change,
        "status": "passed",
        "head": head,
        "features_path": features_path,
        "features_digest": features_digest,
        "command_digest": digest_text(summary_command),
        "command": summary_command,
        "tested_content_digest": tested_content_digest,
        "content_scope": CONTENT_SCOPE,
        "runner_exit": 0,
        "result": result,
        "test_levels": test_levels,
        "test_level_evidence": evidence,
        "finished_at_unix": 1,
    });
    let path = dir.join("tasks-verification.json");
    std::fs::write(&path, format!("{receipt}\n"))
        .unwrap_or_else(|error| panic!("write {}: {error}", path.display()));
}

/// SHA-256 over the tested content the product would digest for `change`.
///
/// Mirrors `proof::digest_tested_content`: the selected backend's tracked plus
/// untracked non-ignored paths, minus documentation and evidence, hashed in
/// sorted order with the executable marker and the bytes (or symlink target).
fn tested_content_digest(env: &TestEnv, change: &str) -> String {
    let root = env.root();
    let mut paths: Vec<PathBuf> = content_paths(env)
        .into_iter()
        .filter(|path| !is_documentation_or_evidence_path(change, path))
        .collect();
    paths.sort();
    paths.dedup();
    let mut hasher = Sha256::new();
    for path in paths {
        let relative = path.to_string_lossy().replace('\\', "/");
        hash_entry(&mut hasher, &root, &relative);
    }
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn content_paths(env: &TestEnv) -> Vec<PathBuf> {
    match env.backend {
        BackendKind::Git => {
            let output = Command::new("git")
                .args([
                    "ls-files",
                    "-z",
                    "--cached",
                    "--others",
                    "--exclude-standard",
                ])
                .current_dir(env.root())
                .output()
                .expect("run git ls-files");
            assert!(
                output.status.success(),
                "git ls-files failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8_lossy(&output.stdout)
                .split('\0')
                .filter(|path| !path.is_empty())
                .map(PathBuf::from)
                .collect()
        }
        BackendKind::Fossil => {
            let mut paths = Vec::new();
            let listed = fossil(env, &["ls"]);
            assert!(
                listed.status.success(),
                "fossil ls failed: {}",
                String::from_utf8_lossy(&listed.stderr)
            );
            for line in String::from_utf8_lossy(&listed.stdout).lines() {
                let path = line.trim();
                if !path.is_empty() {
                    paths.push(PathBuf::from(path));
                }
            }
            let extras = fossil(env, &["extras"]);
            if extras.status.success() {
                for line in String::from_utf8_lossy(&extras.stdout).lines() {
                    let path = line.trim().trim_start_matches("EXTRA ").trim();
                    if !path.is_empty() {
                        paths.push(PathBuf::from(path));
                    }
                }
            }
            paths
        }
    }
}

fn fossil(env: &TestEnv, args: &[&str]) -> std::process::Output {
    Command::new("fossil")
        .args(args)
        .current_dir(env.root())
        .env("FOSSIL_USER", "fixture")
        .env("USER", "fixture")
        .env("FOSSIL_HOME", env.fossil_home())
        .output()
        .expect("run fossil")
}

/// The product's documentation/evidence exclusion for tested content.
fn is_documentation_or_evidence_path(change: &str, path: &Path) -> bool {
    let normalized = path.to_string_lossy().replace('\\', "/");
    let normalized = normalized.trim_start_matches("./");
    let change_root = format!("givn/changes/{change}");

    if let Some(name) = normalized.strip_prefix(&format!("{change_root}/"))
        && !name.contains('/')
        && name.ends_with(".md")
    {
        return true;
    }
    if normalized == format!("{change_root}/verification.json")
        || normalized.starts_with(&format!("{change_root}/evidence/"))
        || normalized.starts_with(&format!("{change_root}/verification/"))
        || normalized.starts_with(&format!("{change_root}/results/"))
    {
        return true;
    }
    if normalized.starts_with(&format!("{change_root}/specs/"))
        && (normalized.ends_with("/usecase.md") || normalized.ends_with("/fragment.md"))
    {
        return true;
    }
    if normalized == format!("{FEATURES_PATH}/fragments/fragment.md")
        || (normalized.starts_with(&format!("{FEATURES_PATH}/"))
            && normalized.ends_with("/usecase.md"))
    {
        return true;
    }
    if normalized.starts_with("givn/personas/")
        || normalized.starts_with("givn/archive/")
        || normalized.starts_with("givn/history/")
    {
        return true;
    }
    if normalized == "givn/.spec-index.json"
        || (normalized.starts_with("givn/.spec-") && normalized.ends_with("-cache.json"))
    {
        return true;
    }
    if normalized.starts_with("docs/arc42/") || normalized == "README.md" {
        return true;
    }
    false
}

/// Hash one content entry exactly as the product does.
fn hash_entry(hasher: &mut Sha256, root: &Path, relative: &str) {
    hasher.update(relative.as_bytes());
    hasher.update(b"\0");
    let absolute = root.join(relative);
    let metadata = match std::fs::symlink_metadata(&absolute) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            hasher.update(b"missing\0");
            return;
        }
        Err(error) => panic!("read {}: {error}", absolute.display()),
    };
    #[cfg(unix)]
    let executable = {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    };
    #[cfg(not(unix))]
    let executable = false;
    hasher.update(if executable { b"1" } else { b"0" });
    hasher.update(b"\0");
    if metadata.file_type().is_symlink() {
        let target =
            std::fs::read_link(&absolute).unwrap_or_else(|error| panic!("read link: {error}"));
        hasher.update(target.to_string_lossy().as_bytes());
    } else if metadata.is_dir() {
        hasher.update(b"directory\0");
    } else {
        let bytes = std::fs::read(&absolute).unwrap_or_else(|error| panic!("read file: {error}"));
        hasher.update(&bytes);
    }
    hasher.update(b"\0");
}

/// Whether the delta selects the `non_e2e` and `@e2e` test levels.
fn feature_test_levels(dir: &Path) -> (bool, bool) {
    let mut regular = false;
    let mut e2e = false;
    let mut files = Vec::new();
    collect_feature_files(dir, &mut files);
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let mut feature_e2e = false;
        let mut pending_e2e = false;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('@') {
                pending_e2e = trimmed.split_whitespace().any(|tag| tag == "@e2e");
            } else if trimmed.starts_with("Feature:") {
                feature_e2e = pending_e2e;
                pending_e2e = false;
            } else if trimmed.starts_with("Scenario:") || trimmed.starts_with("Scenario Outline:") {
                if feature_e2e || pending_e2e {
                    e2e = true;
                } else {
                    regular = true;
                }
                pending_e2e = false;
            }
        }
    }
    (regular, e2e)
}

/// SHA-256 over the sorted feature files' relative paths and contents.
pub fn digest_features(dir: &Path) -> String {
    let mut files = Vec::new();
    collect_feature_files(dir, &mut files);
    files.sort();
    let mut hasher = Sha256::new();
    for path in files {
        let relative = path.strip_prefix(dir).unwrap_or(&path);
        hasher.update(relative.to_string_lossy().as_bytes());
        hasher.update(b"\0");
        let bytes =
            std::fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        hasher.update(&bytes);
        hasher.update(b"\0");
    }
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// SHA-256 of a text input, hex-encoded.
pub fn digest_text(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn collect_feature_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_feature_files(&path, out);
        } else if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("feature"))
        {
            out.push(path);
        }
    }
}
