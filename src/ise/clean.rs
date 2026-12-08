//! `givn ise clean`: remove the replaceable source from the working tree.
//!
//! The removal set is set arithmetic over the tracked files at the current
//! revision: every file under a `source:` entry that no retained `keep:` or
//! `e2e:` entry covers. A named path removes one Component. Every refusal runs
//! before the first deletion.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};

use crate::config::ise::{ISE_CONFIG_PATH, IseConfig, normalize_argument_path};
use crate::scm::{Backend, EntryKind, RevisionEntry};

use super::{IseMatcher, require_ise_addon};

/// One successful clean's report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanReport {
    pub backend: &'static str,
    pub revision: String,
    pub removed: usize,
    pub removed_paths: Vec<String>,
    pub kept_specification: usize,
    pub dry_run: bool,
}

/// Delete the replaceable source from `project_root` and report the counts.
pub fn clean(project_root: &Path, paths: &[String], dry_run: bool) -> Result<CleanReport> {
    require_ise_addon(project_root)?;
    let backend = crate::scm::select(project_root)?;
    require_clean(&backend)?;
    let revision = backend.revision()?;
    require_base_config(&backend, &revision, project_root)?;
    let config = load_config(project_root)?;
    require_retained_entries(&config)?;
    let entries = backend
        .revision_files(&revision, "")
        .with_context(|| format!("read revision '{revision}'"))?;
    let tracked: Vec<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
    let tree = crate::spec_paths::project_paths_from_paths(tracked.iter().copied());
    require_disjoint(&tree, &config)?;
    let matcher = IseMatcher::new(&config);
    let specification = matcher.specification_paths(tracked.iter().copied());

    let removal: Vec<String> = if paths.is_empty() {
        tracked
            .iter()
            .filter(|path| matcher.is_replaceable(path) && !specification.contains(**path))
            .map(|path| (*path).to_string())
            .collect()
    } else {
        resolve_named_paths(project_root, &matcher, &specification, &entries, paths)?
    };

    require_specification_anchor(&matcher, &tracked, &removal)?;
    require_removable(project_root, &backend, &revision, &entries, &removal)?;

    if !dry_run {
        remove_paths(project_root, &removal)?;
    }

    Ok(CleanReport {
        backend: backend.name(),
        revision,
        removed: removal.len(),
        removed_paths: removal.clone(),
        kept_specification: specification.len(),
        dry_run,
    })
}

/// Refuse a working tree that holds any pending change, naming every path.
fn require_clean(backend: &Backend) -> Result<()> {
    let dirty = backend.dirty_entries()?;
    if dirty.is_empty() {
        return Ok(());
    }
    let names: Vec<String> = dirty
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    bail!(
        "the working tree is dirty at {}; commit or restore these paths first",
        names.join(", ")
    );
}

/// Require the Ise configuration itself at the base revision and require the
/// working-tree copy to be that exact content. A changed configuration protected
/// by `assume-unchanged` must not choose a different removal set.
fn require_base_config(backend: &Backend, revision: &str, project_root: &Path) -> Result<()> {
    let recorded = backend
        .revision_blob(revision, ISE_CONFIG_PATH)
        .with_context(|| {
            format!("read '{ISE_CONFIG_PATH}' at revision '{revision}'")
        })?
        .ok_or_else(|| {
            anyhow!(
                "'{ISE_CONFIG_PATH}' is not recorded at revision '{revision}'; commit the Ise configuration before running `givn ise clean`"
            )
        })?;
    let working = std::fs::read(project_root.join(ISE_CONFIG_PATH))
        .with_context(|| format!("read '{ISE_CONFIG_PATH}'"))?;
    if recorded != working {
        bail!(
            "'{ISE_CONFIG_PATH}' differs from revision '{revision}'; commit the Ise configuration before running `givn ise clean`"
        );
    }
    Ok(())
}

/// Load the working-tree Ise configuration; a missing file is a named refusal.
fn load_config(project_root: &Path) -> Result<IseConfig> {
    IseConfig::load(project_root)?.ok_or_else(|| {
        anyhow!("'{ISE_CONFIG_PATH}' is missing; the ise addon needs its Ise configuration")
    })
}

/// Refuse an Ise configuration that retains nothing. An all-empty one makes
/// the removal set equal to every tracked path under `source:`, so the first
/// rebuild refuses until the project names what it keeps.
fn require_retained_entries(config: &IseConfig) -> Result<()> {
    if config.keep_entries().is_empty() && config.e2e_entries().is_empty() {
        bail!(
            "'{ISE_CONFIG_PATH}' declares no keep: or e2e: entry; declare at least one 'keep:' or 'e2e:' entry before running `givn ise clean`"
        );
    }
    Ok(())
}

/// Refuse a non-empty removal set that no tracked file anchors in an explicit
/// `keep:` or `e2e:` entry. A typo in every entry pattern would otherwise make
/// the whole source root replaceable without anything being retained.
fn require_specification_anchor(
    matcher: &IseMatcher,
    tracked: &[&str],
    removal: &[String],
) -> Result<()> {
    if removal.is_empty() {
        return Ok(());
    }
    if tracked.iter().any(|path| matcher.is_retained(path)) {
        return Ok(());
    }
    bail!(
        "'{ISE_CONFIG_PATH}' matches no tracked file in a keep: or e2e: entry; a typo in the Ise configuration would let `givn ise clean` delete the Specification"
    )
}

/// Refuse a removal set the filesystem cannot delete as a regular file or a
/// symlink, or whose recorded content no longer matches the working tree. The
/// whole set is checked before the first deletion so a refusal leaves the
/// working tree unchanged.
fn require_removable(
    project_root: &Path,
    backend: &Backend,
    revision: &str,
    entries: &[RevisionEntry],
    removal: &[String],
) -> Result<()> {
    let by_path: BTreeMap<&str, &RevisionEntry> = entries
        .iter()
        .map(|entry| (entry.path.as_str(), entry))
        .collect();
    let mut unwritable: BTreeSet<String> = BTreeSet::new();
    for path in removal {
        let entry = by_path.get(path.as_str()).ok_or_else(|| {
            anyhow!("'{path}' is in the removal set but the revision does not record it")
        })?;
        if entry.kind == EntryKind::Submodule {
            bail!(
                "'{path}' is a submodule; givn ise clean removes regular files and symlinks only"
            );
        }
        require_matching_entry(project_root, backend, revision, entry, path)?;
        if let Some(parent) = Path::new(path).parent()
            && !parent.as_os_str().is_empty()
        {
            let directory = project_root.join(parent);
            let metadata = std::fs::metadata(&directory)
                .with_context(|| format!("inspect '{}'", directory.display()))?;
            if metadata.permissions().readonly() {
                unwritable.insert(parent.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    if !unwritable.is_empty() {
        bail!(
            "the removal set cannot be deleted because these parent directories are not writable: {}; no file was removed",
            unwritable.into_iter().collect::<Vec<_>>().join(", ")
        );
    }
    Ok(())
}

/// Compare one removal candidate with its recorded revision entry before any
/// deletion. Content, entry kind, executable bit, and symlink target must all
/// match, so a change hidden from the SCM's dirty check cannot be discarded.
fn require_matching_entry(
    project_root: &Path,
    backend: &Backend,
    revision: &str,
    entry: &RevisionEntry,
    path: &str,
) -> Result<()> {
    match crate::spec_paths::inspect_ancestors(project_root, path)? {
        crate::spec_paths::AncestorState::Clear => {}
        crate::spec_paths::AncestorState::Symlink(parent) => bail!(
            "'{path}' has a symlink parent '{}'; givn ise clean refuses to delete through it",
            parent.display()
        ),
        crate::spec_paths::AncestorState::Missing(parent) => bail!(
            "'{path}' has no parent directory '{}' in the working tree",
            parent.display()
        ),
        crate::spec_paths::AncestorState::NotDirectory(parent) => bail!(
            "'{path}' has a non-directory parent '{}' in the working tree",
            parent.display()
        ),
    }
    let target = project_root.join(path);
    let metadata = std::fs::symlink_metadata(&target)
        .with_context(|| format!("inspect '{}'", target.display()))?;
    match entry.kind {
        EntryKind::Submodule => {
            bail!("'{path}' is a submodule; givn ise clean removes regular files and symlinks only")
        }
        EntryKind::Regular => {
            if !metadata.file_type().is_file() {
                bail!(
                    "'{path}' is not a regular file in the working tree; the revision records a regular file"
                );
            }
            if !executable_matches(&metadata, entry.executable) {
                bail!(
                    "'{path}' changed its executable bit since revision '{revision}'; restore it before running `givn ise clean`"
                );
            }
            let expected = base_blob(backend, revision, path)?;
            let actual =
                std::fs::read(&target).with_context(|| format!("read '{}'", target.display()))?;
            if actual != expected {
                bail!(
                    "'{path}' differs from revision '{revision}'; restore it before running `givn ise clean` so an SCM-undetected edit is not deleted"
                );
            }
        }
        EntryKind::Symlink => {
            if !metadata.file_type().is_symlink() {
                bail!(
                    "'{path}' is not a symlink in the working tree; the revision records a symlink"
                );
            }
            let expected = base_blob(backend, revision, path)?;
            let actual = std::fs::read_link(&target)
                .with_context(|| format!("read the link '{}'", target.display()))?;
            if actual.to_string_lossy().as_bytes() != expected.as_slice() {
                bail!(
                    "'{path}' has a different symlink target than revision '{revision}'; restore it before running `givn ise clean`"
                );
            }
        }
    }
    Ok(())
}

/// The recorded bytes for a removal candidate; a missing blob is a refusal,
/// not an implicit permission to delete.
fn base_blob(backend: &Backend, revision: &str, path: &str) -> Result<Vec<u8>> {
    backend
        .revision_blob(revision, path)?
        .ok_or_else(|| anyhow!("the revision '{revision}' records no content for '{path}'"))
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

/// Delete the preflighted files. A failure after the first removal names the
/// paths already gone and the paths still present.
fn remove_paths(project_root: &Path, removal: &[String]) -> Result<()> {
    for (index, path) in removal.iter().enumerate() {
        let target = project_root.join(path);
        if let Err(error) = std::fs::remove_file(&target) {
            let removed = if index == 0 {
                "none".to_string()
            } else {
                removal[..index].join(", ")
            };
            bail!(
                "remove '{}' failed: {error}; removed before the failure: {removed}; not removed: {}",
                target.display(),
                removal[index..].join(", ")
            );
        }
        prune_empty_parents(project_root, &target);
    }
    Ok(())
}

/// Refuse a config whose `e2e` entries overlap the replaceable source.
/// The shared declared-boundary check counts every matched SCM path and its
/// parent directories, so a tracked path under an ignored tree is covered.
fn require_disjoint(tree: &[crate::spec_paths::ProjectPath], config: &IseConfig) -> Result<()> {
    let overlaps = crate::spec_paths::e2e_source_overlaps(config, tree);
    if overlaps.is_empty() {
        return Ok(());
    }
    let refused = overlaps
        .iter()
        .map(|overlap| format!("  - {}", overlap.message))
        .collect::<Vec<_>>()
        .join("\n");
    bail!("the End-to-end tests must stay disjoint from the replaceable source:\n{refused}")
}

/// Resolve the named paths to tracked removal candidates. The whole set is
/// checked before any deletion: a path outside `source:` or inside the
/// Specification refuses.
fn resolve_named_paths(
    project_root: &Path,
    matcher: &IseMatcher,
    specification: &BTreeSet<String>,
    entries: &[RevisionEntry],
    paths: &[String],
) -> Result<Vec<String>> {
    let tracked: BTreeMap<&str, &RevisionEntry> = entries
        .iter()
        .map(|entry| (entry.path.as_str(), entry))
        .collect();
    let mut resolved: BTreeSet<String> = BTreeSet::new();
    for raw in paths {
        let path = normalize_argument_path(project_root, raw)
            .ok_or_else(|| anyhow!("'{raw}' is outside the project"))?;
        let candidates: Vec<String> = if path.is_empty() {
            tracked
                .keys()
                .map(|tracked_path| (*tracked_path).to_string())
                .collect()
        } else if tracked.contains_key(path.as_str()) {
            vec![path.clone()]
        } else {
            let prefix = format!("{path}/");
            tracked
                .keys()
                .filter(|tracked_path| tracked_path.starts_with(&prefix))
                .map(|tracked_path| (*tracked_path).to_string())
                .collect()
        };
        for candidate in candidates {
            require_replaceable(matcher, specification, &candidate)?;
            resolved.insert(candidate);
        }
    }
    Ok(resolved.into_iter().collect())
}

/// Refuse one removal candidate that is part of the Specification or lies
/// outside every `source:` entry.
fn require_replaceable(
    matcher: &IseMatcher,
    specification: &BTreeSet<String>,
    path: &str,
) -> Result<()> {
    if specification.contains(path) {
        let reason = if path == ISE_CONFIG_PATH {
            "the Ise configuration".to_string()
        } else if matcher.is_e2e(path) {
            "e2e".to_string()
        } else {
            "keep".to_string()
        };
        bail!(
            "'{path}' is part of the Specification ({reason}); givn ise clean removes only replaceable source"
        );
    }
    if !matcher.is_replaceable(path) {
        bail!(
            "'{path}' is outside every source root ({}); name a file or directory under a source root",
            matcher.source_roots().join(", ")
        );
    }
    Ok(())
}

/// Remove the directories the deletion left empty, up to but never including
/// the project root.
fn prune_empty_parents(project_root: &Path, deleted: &Path) {
    let mut current: Option<&Path> = deleted.parent();
    while let Some(directory) = current {
        if directory == project_root || !directory.starts_with(project_root) {
            break;
        }
        if std::fs::remove_dir(directory).is_err() {
            break;
        }
        current = directory.parent();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(e2e: &[&str], source: &[&str]) -> IseConfig {
        let quoted = |entries: &[&str]| {
            entries
                .iter()
                .map(|entry| format!("\"{entry}\""))
                .collect::<Vec<_>>()
                .join(", ")
        };
        IseConfig::from_content(&format!(
            "keep: []\ne2e: [{}]\nsource: [{}]\n",
            quoted(e2e),
            quoted(source)
        ))
        .unwrap()
    }

    fn entries(paths: &[&str]) -> Vec<RevisionEntry> {
        paths
            .iter()
            .map(|path| RevisionEntry {
                path: (*path).to_string(),
                kind: EntryKind::Regular,
                executable: false,
                gitlink: None,
            })
            .collect()
    }

    fn tree(paths: &[&str]) -> Vec<crate::spec_paths::ProjectPath> {
        crate::spec_paths::project_paths_from_paths(paths.iter().copied())
    }

    fn run_git(root: &Path, args: &[&str]) {
        let output = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_AUTHOR_NAME", "fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.com")
            .env("GIT_COMMITTER_NAME", "fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.com")
            .output()
            .expect("run git");
        assert!(
            output.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// A committed Git project with a retained feature, one source file, and
    /// `src/**` declared as replaceable.
    fn git_project() -> (tempfile::TempDir, String) {
        let root = tempfile::TempDir::new().unwrap();
        run_git(root.path(), &["init", "-q"]);
        std::fs::create_dir_all(root.path().join("givn/specs")).unwrap();
        std::fs::create_dir_all(root.path().join("src")).unwrap();
        std::fs::write(
            root.path().join("givn/config.yaml"),
            "addons:\n  ise: true\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join(ISE_CONFIG_PATH),
            "keep: [\"givn/specs/**\"]\ne2e: []\nsource: [\"src/**\"]\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("givn/specs/demo.feature"),
            "Feature: demo\n  Scenario: demo\n    Given nothing\n",
        )
        .unwrap();
        std::fs::write(root.path().join("src/one.py"), "value = 1\n").unwrap();
        run_git(root.path(), &["add", "-A"]);
        run_git(root.path(), &["commit", "-q", "-m", "fixture"]);
        let revision = String::from_utf8_lossy(
            &std::process::Command::new("git")
                .args(["rev-parse", "HEAD"])
                .current_dir(root.path())
                .output()
                .unwrap()
                .stdout,
        )
        .trim()
        .to_string();
        (root, revision)
    }

    #[test]
    fn the_root_dot_path_expands_to_every_tracked_path() {
        let config = config(&[], &["src/**"]);
        let matcher = IseMatcher::new(&config);
        let entries = entries(&["src/one.py", "src/two.py"]);
        let specification =
            matcher.specification_paths(entries.iter().map(|entry| entry.path.as_str()));
        let resolved = resolve_named_paths(
            Path::new("/project"),
            &matcher,
            &specification,
            &entries,
            &[".".to_string()],
        )
        .unwrap();
        assert_eq!(
            resolved,
            vec!["src/one.py".to_string(), "src/two.py".to_string()]
        );
    }

    #[test]
    fn the_root_dot_path_refuses_a_tracked_ise_config() {
        let config = config(&[], &["src/**"]);
        let matcher = IseMatcher::new(&config);
        let entries = entries(&["givn/ise.yaml", "src/one.py"]);
        let specification =
            matcher.specification_paths(entries.iter().map(|entry| entry.path.as_str()));
        let error = resolve_named_paths(
            Path::new("/project"),
            &matcher,
            &specification,
            &entries,
            &["./".to_string()],
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("'givn/ise.yaml' is part of the Specification"),
            "{error}"
        );
    }

    #[test]
    fn a_root_end_to_end_entry_overlaps_a_nested_source_root() {
        let error =
            require_disjoint(&tree(&["src/one.py"]), &config(&["."], &["src/**"])).unwrap_err();
        assert!(error.to_string().contains("source root 'src'"), "{error}");
    }

    #[test]
    fn disjoint_entries_are_accepted() {
        require_disjoint(
            &tree(&["src/one.py", "tests/e2e/run.py"]),
            &config(&["tests/e2e"], &["src/**"]),
        )
        .unwrap();
    }

    #[test]
    fn a_non_empty_removal_set_requires_a_matching_specification_entry() {
        let config = config(&[], &["src/**"]);
        let matcher = IseMatcher::new(&config);
        let error =
            require_specification_anchor(&matcher, &["src/one.py"], &["src/one.py".to_string()])
                .unwrap_err();
        assert!(
            error.to_string().contains("matches no tracked file"),
            "{error}"
        );
    }

    #[test]
    fn an_empty_removal_set_needs_no_specification_anchor() {
        let config = config(&[], &["src/**"]);
        let matcher = IseMatcher::new(&config);
        require_specification_anchor(&matcher, &["src/one.py"], &[]).unwrap();
    }

    #[test]
    fn clean_refuses_a_file_changed_under_assume_unchanged() {
        let (project, revision) = git_project();
        run_git(
            project.path(),
            &["update-index", "--assume-unchanged", "src/one.py"],
        );
        std::fs::write(project.path().join("src/one.py"), "value = 99\n").unwrap();
        let backend = crate::scm::select(project.path()).unwrap();
        let entries = backend.revision_files(&revision, "").unwrap();
        let error = require_removable(
            project.path(),
            &backend,
            &revision,
            &entries,
            &["src/one.py".to_string()],
        )
        .unwrap_err();
        assert!(
            error.to_string().contains("differs from revision"),
            "{error}"
        );
        assert!(project.path().join("src/one.py").exists());
    }

    #[test]
    fn clean_refuses_to_delete_through_a_symlinked_parent() {
        let (project, revision) = git_project();
        std::fs::remove_dir_all(project.path().join("src")).unwrap();
        let outside = project.path().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("one.py"), "value = 1\n").unwrap();
        std::os::unix::fs::symlink(&outside, project.path().join("src")).unwrap();
        let backend = crate::scm::select(project.path()).unwrap();
        let entries = backend.revision_files(&revision, "").unwrap();
        let error = require_removable(
            project.path(),
            &backend,
            &revision,
            &entries,
            &["src/one.py".to_string()],
        )
        .unwrap_err();
        assert!(error.to_string().contains("symlink parent"), "{error}");
        assert!(outside.join("one.py").exists());
    }
}
