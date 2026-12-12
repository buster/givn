//! `givn ise check --since <revision> [<path>...]`: confirm the
//! Specification stayed frozen and report changes outside the rebuild scope.
//!
//! The base revision's Ise configuration and tracked paths define the frozen set.
//! Every Specification file and End-to-end test is compared with the working
//! tree, and the working-tree content paths are scanned for newly added files
//! under a current `keep:` or `e2e:` entry. Paths that changed outside the
//! rebuild scope are reported separately and never change the exit code. The
//! comparison is read-only and runs no test command.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};

use crate::config::ise::{ISE_CONFIG_PATH, IseConfig, normalize_argument_path};
use crate::scm::{Backend, EntryKind, RevisionEntry};

use super::{IseMatcher, require_ise_addon};

/// How one compared path drifted from the base revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriftKind {
    Changed,
    Missing,
    Added,
}

/// One drifting path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drift {
    pub path: String,
    pub kind: DriftKind,
}

/// The compared sets after a successful read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckReport {
    pub specification: Vec<Drift>,
    pub end_to_end: Vec<Drift>,
    /// Advisory changes outside the rebuild scope: expected source changes make
    /// no member, and drift here never changes the exit code.
    pub outside_scope: Vec<Drift>,
}

impl CheckReport {
    /// Whether both frozen sets match the base revision.
    pub fn is_clean(&self) -> bool {
        self.specification.is_empty() && self.end_to_end.is_empty()
    }
}

/// Compare the base revision's Specification with the working tree.
///
/// An empty `paths` runs the whole-system scope: every declared `source:` path
/// is expected to change. Named paths run the component scope: only those
/// paths and their descendants may change.
pub fn check_since(project_root: &Path, since: &str, paths: &[String]) -> Result<CheckReport> {
    require_ise_addon(project_root)?;
    let backend = crate::scm::select(project_root)?;
    if !backend.commit_exists(since)? {
        bail!("revision '{since}' does not exist in this repository");
    }
    let config = base_config(&backend, since)?;
    let matcher = IseMatcher::new(&config);
    let scope = RebuildScope::new(project_root, paths)?;
    let entries = backend
        .revision_files(since, "")
        .with_context(|| format!("read revision '{since}'"))?;
    let baseline: BTreeSet<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
    let content = backend.content_paths()?;
    let changed: BTreeSet<String> = backend.changed_since(since)?.into_iter().collect();
    let gitlinks: BTreeMap<String, Option<String>> = content
        .iter()
        .map(|entry| {
            (
                entry.path.to_string_lossy().replace('\\', "/"),
                entry.gitlink.clone(),
            )
        })
        .collect();

    let mut report = CheckReport::default();
    for entry in &entries {
        if let Some(bucket) = bucket_of(&matcher, &entry.path) {
            if let Some(kind) = compare_entry(project_root, &backend, since, entry, &gitlinks)? {
                let drift = Drift {
                    path: entry.path.clone(),
                    kind,
                };
                match bucket {
                    Bucket::Specification => report.specification.push(drift),
                    Bucket::EndToEnd => report.end_to_end.push(drift),
                }
            }
            continue;
        }
        if !scope.is_outside(&matcher, &entry.path)
            || !outside_candidate(project_root, &changed, &entry.path)
        {
            continue;
        }
        if let Some(kind) = compare_entry(project_root, &backend, since, entry, &gitlinks)? {
            report.outside_scope.push(Drift {
                path: entry.path.clone(),
                kind,
            });
        }
    }

    let current = IseConfig::load(project_root)
        .ok()
        .flatten()
        .map(|config| IseMatcher::new(&config));
    for content in content {
        let path = content.path.to_string_lossy().replace('\\', "/");
        if baseline.contains(path.as_str()) {
            continue;
        }
        if std::fs::symlink_metadata(project_root.join(&content.path)).is_err() {
            continue;
        }
        let drift = Drift {
            path: path.clone(),
            kind: DriftKind::Added,
        };
        let current_is_e2e = current
            .as_ref()
            .is_some_and(|current| current.is_e2e(&path));
        let current_is_retained = current
            .as_ref()
            .is_some_and(|current| current.is_retained(&path));
        if matcher.is_e2e(&path) || current_is_e2e {
            report.end_to_end.push(drift);
        } else if matcher.is_retained(&path) || current_is_retained {
            report.specification.push(drift);
        } else if scope.is_outside(&matcher, &path) {
            report.outside_scope.push(drift);
        }
    }

    report
        .specification
        .sort_by(|left, right| left.path.cmp(&right.path));
    report
        .end_to_end
        .sort_by(|left, right| left.path.cmp(&right.path));
    report
        .outside_scope
        .sort_by(|left, right| left.path.cmp(&right.path));
    Ok(report)
}

/// The rebuild scope that decides which changes are expected.
struct RebuildScope {
    /// `None` means the whole-system scope: every declared `source:` path.
    component: Option<Vec<String>>,
}

impl RebuildScope {
    fn new(project_root: &Path, paths: &[String]) -> Result<Self> {
        if paths.is_empty() {
            return Ok(Self { component: None });
        }
        Ok(Self {
            component: Some(normalized_scope_paths(project_root, paths)?),
        })
    }

    /// Whether a changed path falls outside the expected rebuild scope.
    fn is_outside(&self, matcher: &IseMatcher, path: &str) -> bool {
        match &self.component {
            None => !matcher.is_replaceable(path),
            Some(paths) => !paths.iter().any(|prefix| path_within(path, prefix)),
        }
    }
}

/// Normalize named component paths to project-relative forward-slash form.
/// An empty path or one that escapes the project is refused; `.` becomes the
/// empty prefix, which covers every project path.
fn normalized_scope_paths(project_root: &Path, paths: &[String]) -> Result<Vec<String>> {
    paths
        .iter()
        .map(|raw| {
            normalize_argument_path(project_root, raw).ok_or_else(|| {
                anyhow!(
                    "scope path '{raw}' lies outside the project root '{}'",
                    project_root.display()
                )
            })
        })
        .collect()
}

/// Whether `path` is `prefix` or lies beneath it.
fn path_within(path: &str, prefix: &str) -> bool {
    prefix.is_empty()
        || path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Whether a base path differs from the base revision. The changed set
/// covers committed changes, working-tree edits, and untracked files; a
/// missing filesystem entry still surfaces when a backend hides a deletion.
fn outside_candidate(project_root: &Path, changed: &BTreeSet<String>, path: &str) -> bool {
    changed.contains(path) || std::fs::symlink_metadata(project_root.join(path)).is_err()
}

/// One compared set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bucket {
    Specification,
    EndToEnd,
}

/// The set a base path belongs to. `e2e` wins on an overlap; the Ise
/// configuration itself is always a Specification file.
fn bucket_of(matcher: &IseMatcher, path: &str) -> Option<Bucket> {
    if path == ISE_CONFIG_PATH {
        return Some(Bucket::Specification);
    }
    if matcher.is_e2e(path) {
        Some(Bucket::EndToEnd)
    } else if matcher.is_retained(path) {
        Some(Bucket::Specification)
    } else {
        None
    }
}

/// The Ise configuration recorded at the base revision.
fn base_config(backend: &Backend, since: &str) -> Result<IseConfig> {
    let bytes = backend
        .revision_blob(since, ISE_CONFIG_PATH)
        .with_context(|| format!("read '{ISE_CONFIG_PATH}' at revision '{since}'"))?
        .ok_or_else(|| {
            anyhow!(
                "'{ISE_CONFIG_PATH}' is not recorded at revision '{since}'; commit the Ise configuration before rebuilding"
            )
        })?;
    let content =
        std::str::from_utf8(&bytes).map_err(|error| anyhow!("{ISE_CONFIG_PATH}: {error}"))?;
    IseConfig::from_content(content).map_err(|error| anyhow!("{error} (base revision '{since}')"))
}

/// Compare one base entry with its working-tree entry. `None` means unchanged.
fn compare_entry(
    project_root: &Path,
    backend: &Backend,
    revision: &str,
    entry: &RevisionEntry,
    gitlinks: &BTreeMap<String, Option<String>>,
) -> Result<Option<DriftKind>> {
    match crate::spec_paths::inspect_ancestors(project_root, &entry.path)? {
        crate::spec_paths::AncestorState::Clear => {}
        crate::spec_paths::AncestorState::Symlink(_)
        | crate::spec_paths::AncestorState::NotDirectory(_) => {
            return Ok(Some(DriftKind::Changed));
        }
        crate::spec_paths::AncestorState::Missing(_) => return Ok(Some(DriftKind::Missing)),
    }
    let target = project_root.join(&entry.path);
    let metadata = match std::fs::symlink_metadata(&target) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Some(DriftKind::Missing));
        }
        Err(error) => {
            return Err(error).with_context(|| format!("inspect '{}'", target.display()));
        }
    };
    match entry.kind {
        EntryKind::Submodule => {
            if !metadata.file_type().is_dir() {
                return Ok(Some(DriftKind::Changed));
            }
            let recorded = entry.gitlink.as_deref().ok_or_else(|| {
                anyhow!(
                    "the backend recorded no gitlink object id for '{}' at revision '{revision}'; the repository link cannot be verified",
                    entry.path
                )
            })?;
            let Some(Some(current)) = gitlinks.get(&entry.path) else {
                anyhow::bail!(
                    "the working tree records no gitlink object id for '{}'; the repository link cannot be verified",
                    entry.path
                );
            };
            Ok((current != recorded).then_some(DriftKind::Changed))
        }
        EntryKind::Regular => {
            if !metadata.file_type().is_file() || !executable_matches(&metadata, entry.executable) {
                return Ok(Some(DriftKind::Changed));
            }
            let expected = base_bytes(backend, revision, &entry.path)?;
            let actual =
                std::fs::read(&target).with_context(|| format!("read '{}'", target.display()))?;
            Ok((actual != expected).then_some(DriftKind::Changed))
        }
        EntryKind::Symlink => {
            if !metadata.file_type().is_symlink() {
                return Ok(Some(DriftKind::Changed));
            }
            let expected = base_bytes(backend, revision, &entry.path)?;
            let actual = std::fs::read_link(&target)
                .with_context(|| format!("read the link '{}'", target.display()))?;
            Ok((actual.to_string_lossy().as_bytes() != expected.as_slice())
                .then_some(DriftKind::Changed))
        }
    }
}

/// One base path's bytes; a path the backend cannot return is a named refusal.
fn base_bytes(backend: &Backend, revision: &str, path: &str) -> Result<Vec<u8>> {
    backend.revision_blob(revision, path)?.ok_or_else(|| {
        anyhow!("the backend returned no content for '{path}' at revision '{revision}'")
    })
}

#[cfg(unix)]
fn executable_matches(metadata: &std::fs::Metadata, executable: bool) -> bool {
    use std::os::unix::fs::PermissionsExt;
    (metadata.permissions().mode() & 0o111 != 0) == executable
}

#[cfg(not(unix))]
fn executable_matches(_metadata: &std::fs::Metadata, _executable: bool) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> IseConfig {
        IseConfig::from_content(
            "keep: [\"givn/specs/**\", \"docs/glossary.md\"]\n\
             e2e: [\"tests/e2e\"]\n\
             source: [\"src/**\"]\n",
        )
        .unwrap()
    }

    #[test]
    fn the_ise_configuration_is_a_specification_file() {
        let config = config();
        let matcher = IseMatcher::new(&config);
        assert_eq!(
            bucket_of(&matcher, ISE_CONFIG_PATH),
            Some(Bucket::Specification)
        );
    }

    #[test]
    fn an_end_to_end_path_belongs_to_its_own_set() {
        let config = config();
        let matcher = IseMatcher::new(&config);
        assert_eq!(
            bucket_of(&matcher, "tests/e2e/run.py"),
            Some(Bucket::EndToEnd)
        );
    }

    #[test]
    fn an_unmatched_path_belongs_to_no_set() {
        let config = config();
        let matcher = IseMatcher::new(&config);
        assert_eq!(bucket_of(&matcher, "src/one.py"), None);
    }

    #[test]
    fn the_whole_system_scope_treats_every_source_path_as_expected() {
        let config = config();
        let matcher = IseMatcher::new(&config);
        let scope = RebuildScope::new(Path::new("/project"), &[]).unwrap();
        assert!(!scope.is_outside(&matcher, "src/parser/one.py"));
        assert!(scope.is_outside(&matcher, "README.md"));
    }

    #[test]
    fn the_component_scope_treats_only_the_named_paths_as_expected() {
        let config = config();
        let matcher = IseMatcher::new(&config);
        let scope = RebuildScope::new(Path::new("/project"), &["src/parser".to_string()]).unwrap();
        assert!(!scope.is_outside(&matcher, "src/parser/one.py"));
        assert!(!scope.is_outside(&matcher, "src/parser"));
        assert!(scope.is_outside(&matcher, "src/tui.py"));
        assert!(scope.is_outside(&matcher, "src/parserish.py"));
    }

    #[test]
    fn named_component_paths_are_normalized() {
        let paths = vec!["./src/parser/".to_string(), "src\\tui.py".to_string()];
        assert_eq!(
            normalized_scope_paths(Path::new("/project"), &paths).unwrap(),
            vec!["src/parser".to_string(), "src/tui.py".to_string()]
        );
    }

    #[test]
    fn the_project_root_scope_is_the_empty_prefix() {
        assert_eq!(
            normalized_scope_paths(Path::new("/project"), &[".".to_string()]).unwrap(),
            vec![String::new()]
        );
        assert_eq!(
            normalized_scope_paths(Path::new("/project"), &["src/../src/parser".to_string()])
                .unwrap(),
            vec!["src/parser".to_string()]
        );
    }

    #[test]
    fn empty_and_escaping_component_paths_are_refused() {
        for path in ["", "../outside", "/outside"] {
            assert!(
                normalized_scope_paths(Path::new("/project"), &[path.to_string()]).is_err(),
                "{path:?} was accepted"
            );
        }
    }

    #[test]
    fn an_added_path_uses_the_base_matcher_when_the_current_config_is_absent() {
        let (dir, base) = git_fixture();
        let root = dir.path();
        std::fs::remove_file(root.join(ISE_CONFIG_PATH)).unwrap();
        std::fs::write(root.join("givn/specs/extra.feature"), "Feature: extra\n").unwrap();
        let report = check_since(root, &base, &[]).unwrap();
        assert!(
            report
                .specification
                .iter()
                .any(|drift| drift.path == "givn/specs/extra.feature"
                    && drift.kind == DriftKind::Added),
            "{report:?}"
        );
    }

    #[test]
    fn an_added_path_matches_the_base_or_the_current_matcher() {
        let (dir, _) = git_fixture();
        let root = dir.path();
        std::fs::write(
            root.join(ISE_CONFIG_PATH),
            "keep: [\"givn/specs/**\", \"docs/**\"]\n\
             e2e: [\"tests/e2e\"]\n\
             source: [\"src/**\"]\n",
        )
        .unwrap();
        git_commit_all(root, "broaden the retained set");
        let base = crate::scm::select(root).unwrap().revision().unwrap();
        std::fs::write(
            root.join(ISE_CONFIG_PATH),
            "keep: [\"givn/specs/**\"]\n\
             e2e: [\"tests/e2e\"]\n\
             source: [\"src/**\"]\n",
        )
        .unwrap();
        std::fs::write(root.join("docs/new.md"), "new\n").unwrap();
        let report = check_since(root, &base, &[]).unwrap();
        assert!(
            report
                .specification
                .iter()
                .any(|drift| drift.path == "docs/new.md" && drift.kind == DriftKind::Added),
            "{report:?}"
        );
    }

    #[test]
    fn path_within_respects_component_boundaries() {
        assert!(path_within("src/parser", "src"));
        assert!(path_within("src/parser", "src/parser"));
        assert!(!path_within("src/parserish", "src/parser"));
        assert!(path_within("src/parser", ""));
    }

    #[test]
    fn a_symlinked_parent_of_a_base_path_is_changed() {
        let project = tempfile::TempDir::new().unwrap();
        std::fs::create_dir_all(project.path().join("specs")).unwrap();
        std::fs::write(project.path().join("specs/demo.feature"), "Feature: demo\n").unwrap();
        let outside = project.path().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        let entry = RevisionEntry {
            path: "specs/demo.feature".to_string(),
            kind: EntryKind::Regular,
            executable: false,
            gitlink: None,
        };
        std::fs::remove_dir_all(project.path().join("specs")).unwrap();
        std::os::unix::fs::symlink(&outside, project.path().join("specs")).unwrap();
        let state = crate::spec_paths::inspect_ancestors(project.path(), &entry.path).unwrap();
        assert!(
            matches!(state, crate::spec_paths::AncestorState::Symlink(_)),
            "{state:?}"
        );
    }

    fn submodule_entry(gitlink: &str) -> RevisionEntry {
        RevisionEntry {
            path: "vendor/lib".to_string(),
            kind: EntryKind::Submodule,
            executable: false,
            gitlink: Some(gitlink.to_string()),
        }
    }

    #[test]
    fn a_changed_gitlink_identity_is_changed() {
        let project = tempfile::TempDir::new().unwrap();
        std::fs::create_dir_all(project.path().join("vendor/lib")).unwrap();
        let backend = Backend::Git(crate::git::Worktree::at(project.path()));
        let gitlinks = BTreeMap::from([(
            "vendor/lib".to_string(),
            Some("2222222222222222222222222222222222222222".to_string()),
        )]);
        let drift = compare_entry(
            project.path(),
            &backend,
            "base",
            &submodule_entry("1111111111111111111111111111111111111111"),
            &gitlinks,
        )
        .unwrap();
        assert_eq!(drift, Some(DriftKind::Changed));
    }

    #[test]
    fn an_unverifiable_gitlink_is_refused() {
        let project = tempfile::TempDir::new().unwrap();
        std::fs::create_dir_all(project.path().join("vendor/lib")).unwrap();
        let backend = Backend::Git(crate::git::Worktree::at(project.path()));
        let error = compare_entry(
            project.path(),
            &backend,
            "base",
            &submodule_entry("1111111111111111111111111111111111111111"),
            &BTreeMap::new(),
        )
        .unwrap_err();
        assert!(error.to_string().contains("cannot be verified"), "{error}");
    }

    fn git_fixture() -> (tempfile::TempDir, String) {
        use std::process::Command;

        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path();
        for path in [
            "givn/config.yaml",
            "givn/ise.yaml",
            "docs/glossary.md",
            "givn/specs/demo.feature",
            "tests/e2e/run.py",
            "src/parser/one.py",
            "src/tui.py",
            "README.md",
        ] {
            std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        }
        std::fs::write(root.join("givn/config.yaml"), "addons:\n  ise: true\n").unwrap();
        std::fs::write(
            root.join("givn/ise.yaml"),
            "keep: [\"givn/specs/**\", \"docs/glossary.md\"]\n\
             e2e: [\"tests/e2e\"]\n\
             source: [\"src/**\"]\n",
        )
        .unwrap();
        std::fs::write(root.join("docs/glossary.md"), "glossary\n").unwrap();
        std::fs::write(
            root.join("givn/specs/demo.feature"),
            "Feature: demo\n  Scenario: demo\n    Given nothing\n",
        )
        .unwrap();
        std::fs::write(root.join("tests/e2e/run.py"), "print('e2e')\n").unwrap();
        std::fs::write(root.join("src/parser/one.py"), "def one():\n    return 1\n").unwrap();
        std::fs::write(root.join("src/tui.py"), "def tui():\n    return 1\n").unwrap();
        std::fs::write(root.join("README.md"), "readme\n").unwrap();
        for args in [
            vec!["init", "-q"],
            vec!["config", "user.email", "fixture@example.com"],
            vec!["config", "user.name", "fixture"],
            vec!["add", "."],
            vec!["commit", "-q", "-m", "fixture"],
        ] {
            let output = Command::new("git")
                .args(&args)
                .current_dir(root)
                .output()
                .expect("run git");
            assert!(
                output.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&output.stderr)
            );
        }
        let head = Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(root)
            .output()
            .expect("read HEAD");
        assert!(head.status.success());
        (
            dir,
            String::from_utf8_lossy(&head.stdout).trim().to_string(),
        )
    }

    fn git_commit_all(root: &Path, message: &str) {
        use std::process::Command;

        for args in [vec!["add", "-A"], vec!["commit", "-q", "-m", message]] {
            let output = Command::new("git")
                .args(&args)
                .current_dir(root)
                .output()
                .expect("run git");
            assert!(
                output.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    fn git_run(root: &Path, args: &[&str]) {
        use std::process::Command;

        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("run git");
        assert!(
            output.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// A Git project with a real submodule at a path containing a space. The
    /// base revision records the submodule's initial object id.
    fn git_fixture_with_submodule() -> (tempfile::TempDir, std::path::PathBuf, String) {
        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path().join("project");
        let child = dir.path().join("child");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&child).unwrap();

        git_run(&child, &["init", "-q"]);
        git_run(&child, &["config", "user.email", "fixture@example.com"]);
        git_run(&child, &["config", "user.name", "fixture"]);
        std::fs::write(child.join("nested.txt"), "nested\n").unwrap();
        git_run(&child, &["add", "."]);
        git_run(&child, &["commit", "-q", "-m", "nested fixture"]);

        for path in [
            "givn/config.yaml",
            "givn/ise.yaml",
            "docs/glossary.md",
            "givn/specs/demo.feature",
            "src/parser/one.py",
        ] {
            std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        }
        std::fs::write(root.join("givn/config.yaml"), "addons:\n  ise: true\n").unwrap();
        std::fs::write(
            root.join("givn/ise.yaml"),
            "keep: [\"givn/specs/**\", \"docs/glossary.md\"]\n\
             e2e: []\n\
             source: [\"src/**\"]\n",
        )
        .unwrap();
        std::fs::write(root.join("docs/glossary.md"), "glossary\n").unwrap();
        std::fs::write(
            root.join("givn/specs/demo.feature"),
            "Feature: demo\n  Scenario: demo\n    Given nothing\n",
        )
        .unwrap();
        std::fs::write(root.join("src/parser/one.py"), "def one():\n    return 1\n").unwrap();

        git_run(&root, &["init", "-q"]);
        git_run(&root, &["config", "user.email", "fixture@example.com"]);
        git_run(&root, &["config", "user.name", "fixture"]);
        git_run(
            &root,
            &[
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "add",
                child.to_str().unwrap(),
                "vendor/sub module",
            ],
        );
        git_run(&root, &["add", "."]);
        git_run(&root, &["commit", "-q", "-m", "fixture"]);
        let head = std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(&root)
            .output()
            .expect("read HEAD");
        assert!(head.status.success());
        (
            dir,
            root,
            String::from_utf8_lossy(&head.stdout).trim().to_string(),
        )
    }

    #[test]
    fn content_paths_and_check_since_read_a_real_submodule_gitlink() {
        let (_dir, root, base) = git_fixture_with_submodule();
        let backend = Backend::Git(crate::git::Worktree::at(&root));
        let entries = backend.content_paths().unwrap();
        let submodule = entries
            .iter()
            .find(|entry| entry.path == Path::new("vendor/sub module"))
            .expect("the submodule path survives a space");
        assert!(submodule.gitlink.is_some(), "{submodule:?}");

        let submodule_root = root.join("vendor/sub module");
        git_run(
            &submodule_root,
            &["config", "user.email", "fixture@example.com"],
        );
        git_run(&submodule_root, &["config", "user.name", "fixture"]);
        std::fs::write(submodule_root.join("nested.txt"), "advanced\n").unwrap();
        git_run(&submodule_root, &["add", "."]);
        git_run(
            &submodule_root,
            &["commit", "-q", "-m", "advance nested fixture"],
        );
        git_run(&root, &["add", "vendor/sub module"]);

        let report = check_since(&root, &base, &[]).unwrap();
        assert!(report.is_clean(), "{report:?}");
        assert!(
            report.outside_scope.contains(&Drift {
                path: "vendor/sub module".to_string(),
                kind: DriftKind::Changed,
            }),
            "{report:?}"
        );
    }

    #[test]
    fn a_committed_sibling_source_change_is_reported_outside_the_component_scope() {
        let (dir, base) = git_fixture();
        let root = dir.path();
        std::fs::write(root.join("src/parser/one.py"), "def one():\n    return 3\n").unwrap();
        std::fs::write(root.join("src/tui.py"), "def tui():\n    return 3\n").unwrap();
        git_commit_all(root, "rebuild the parser component");
        let report = check_since(root, &base, &["src/parser".to_string()]).unwrap();
        assert!(report.is_clean(), "{report:?}");
        assert_eq!(
            report.outside_scope,
            vec![Drift {
                path: "src/tui.py".to_string(),
                kind: DriftKind::Changed,
            }]
        );
    }

    #[test]
    fn a_committed_addition_and_deletion_outside_scope_are_reported() {
        let (dir, base) = git_fixture();
        let root = dir.path();
        std::fs::remove_file(root.join("README.md")).unwrap();
        std::fs::write(root.join("NOTES.md"), "notes\n").unwrap();
        git_commit_all(root, "record notes");
        let report = check_since(root, &base, &[]).unwrap();
        assert!(report.is_clean(), "{report:?}");
        assert_eq!(
            report.outside_scope,
            vec![
                Drift {
                    path: "NOTES.md".to_string(),
                    kind: DriftKind::Added,
                },
                Drift {
                    path: "README.md".to_string(),
                    kind: DriftKind::Missing,
                },
            ]
        );
    }

    #[test]
    fn a_changed_readme_is_reported_outside_the_whole_system_scope() {
        let (dir, base) = git_fixture();
        let root = dir.path();
        std::fs::write(root.join("README.md"), "changed readme\n").unwrap();
        let report = check_since(root, &base, &[]).unwrap();
        assert!(report.is_clean(), "{report:?}");
        assert_eq!(
            report.outside_scope,
            vec![Drift {
                path: "README.md".to_string(),
                kind: DriftKind::Changed,
            }]
        );
    }

    #[test]
    fn a_component_check_reports_a_sibling_source_change_outside_scope() {
        let (dir, base) = git_fixture();
        let root = dir.path();
        std::fs::write(root.join("src/parser/one.py"), "def one():\n    return 2\n").unwrap();
        std::fs::write(root.join("src/tui.py"), "def tui():\n    return 2\n").unwrap();
        let report = check_since(root, &base, &["src/parser".to_string()]).unwrap();
        assert!(report.is_clean(), "{report:?}");
        assert_eq!(
            report.outside_scope,
            vec![Drift {
                path: "src/tui.py".to_string(),
                kind: DriftKind::Changed,
            }]
        );
        let whole = check_since(root, &base, &[]).unwrap();
        assert!(whole.outside_scope.is_empty(), "{whole:?}");
    }

    #[test]
    fn a_stat_identical_rewrite_is_still_reported_outside_scope() {
        let (dir, base) = git_fixture();
        let root = dir.path();
        // Simulate a filesystem whose timestamps are too coarse to separate
        // the rewrite from the original write: the stat data matches the
        // index, so only a content comparison can find the change.
        git_run(root, &["config", "core.checkStat", "minimal"]);
        git_run(root, &["config", "core.trustctime", "false"]);
        let file = root.join("src/tui.py");
        // Age the entry so the copied index is written in a later second and
        // Git sees a non-racy, matching entry instead of re-checking content.
        let aged = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(aged)
            .unwrap();
        git_run(root, &["add", "src/tui.py"]);
        std::fs::write(&file, "def tui():\n    return 2\n").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(aged)
            .unwrap();
        let report = check_since(root, &base, &["src/parser".to_string()]).unwrap();
        assert!(report.is_clean(), "{report:?}");
        assert_eq!(
            report.outside_scope,
            vec![Drift {
                path: "src/tui.py".to_string(),
                kind: DriftKind::Changed,
            }]
        );
    }

    #[test]
    fn missing_and_added_outside_paths_are_reported() {
        let (dir, base) = git_fixture();
        let root = dir.path();
        std::fs::remove_file(root.join("README.md")).unwrap();
        std::fs::write(root.join("NOTES.md"), "notes\n").unwrap();
        let report = check_since(root, &base, &[]).unwrap();
        assert!(report.is_clean(), "{report:?}");
        assert_eq!(
            report.outside_scope,
            vec![
                Drift {
                    path: "NOTES.md".to_string(),
                    kind: DriftKind::Added,
                },
                Drift {
                    path: "README.md".to_string(),
                    kind: DriftKind::Missing,
                },
            ]
        );
    }

    #[test]
    fn specification_drift_still_decides_the_exit_code() {
        let (dir, base) = git_fixture();
        let root = dir.path();
        std::fs::write(root.join("docs/glossary.md"), "changed glossary\n").unwrap();
        std::fs::write(root.join("README.md"), "changed readme\n").unwrap();
        let report = check_since(root, &base, &[]).unwrap();
        assert!(!report.is_clean());
        assert_eq!(report.outside_scope.len(), 1);
    }
}
