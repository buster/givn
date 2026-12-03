//! Project path, glob, and content-entry primitives shared by the
//! Ise-configuration health pass, the declared `e2e` boundary, the testing
//! receipt, the working-tree rebuild, and the archive guard.
//!
//! Everything here is project-relative: no package manifest, dependency
//! graph, or language-specific import is read. An Ise-configuration entry is a
//! path or glob, and an overlap is an ancestor relation between two matched
//! paths.

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::Path;

use crate::config::ise::IseConfig;

/// One entry of the bounded project walk: a project-relative path and whether
/// it is a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProjectPath {
    pub(crate) path: String,
    pub(crate) is_dir: bool,
}

/// Walk the project under the finding exclusions. Paths are project-relative
/// and use `/`; version-control, build, dependency, cache, archive, and
/// active-change trees are skipped because they are not retained behavior.
pub(crate) fn walk_project(project_root: &Path) -> Vec<ProjectPath> {
    let mut entries = Vec::new();
    walk_directory(project_root, project_root, &mut entries);
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    entries
}

/// Build the overlap tree from SCM content paths. Every path is included with
/// all of its ancestor directories, so a declared directory entry matches the
/// parent even when only a deep file is tracked. No ecosystem exclusion runs:
/// blocking gates must see a tracked path under `target/` or `node_modules/`.
pub(crate) fn project_paths_from_paths<'a>(
    paths: impl IntoIterator<Item = &'a str>,
) -> Vec<ProjectPath> {
    let mut all = BTreeSet::new();
    for path in paths {
        let mut current = path;
        loop {
            all.insert(current.to_string());
            match current.rsplit_once('/') {
                Some((parent, _)) if !parent.is_empty() => current = parent,
                _ => break,
            }
        }
    }
    all.into_iter()
        .map(|path| ProjectPath {
            path,
            is_dir: false,
        })
        .collect()
}

/// The state of a base path's parent chain between the project root and the
/// path itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AncestorState {
    Clear,
    Symlink(std::path::PathBuf),
    Missing(std::path::PathBuf),
    NotDirectory(std::path::PathBuf),
}

/// Inspect every parent directory of `path` with `symlink_metadata`. A parent
/// that was replaced by a symlink is reported; following it would read or
/// delete outside the project.
pub(crate) fn inspect_ancestors(project_root: &Path, path: &str) -> Result<AncestorState> {
    let mut relative = std::path::PathBuf::new();
    let Some(parent) = Path::new(path).parent() else {
        return Ok(AncestorState::Clear);
    };
    for component in parent.components() {
        relative.push(component);
        let absolute = project_root.join(&relative);
        match std::fs::symlink_metadata(&absolute) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Ok(AncestorState::Symlink(relative));
            }
            Ok(metadata) if !metadata.is_dir() => {
                return Ok(AncestorState::NotDirectory(relative));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(AncestorState::Missing(relative));
            }
            Err(error) => {
                return Err(error).with_context(|| format!("inspect '{}'", absolute.display()));
            }
        }
    }
    Ok(AncestorState::Clear)
}

fn walk_directory(project_root: &Path, directory: &Path, entries: &mut Vec<ProjectPath>) {
    let Ok(read_dir) = std::fs::read_dir(directory) else {
        return;
    };
    let mut children: Vec<std::fs::DirEntry> = read_dir.flatten().collect();
    children.sort_by_key(|entry| entry.file_name());
    for child in children {
        let path = child.path();
        let Ok(relative) = path.strip_prefix(project_root) else {
            continue;
        };
        let relative = relative
            .to_string_lossy()
            .replace(std::path::MAIN_SEPARATOR, "/");
        if is_excluded_from_findings(&relative) {
            continue;
        }
        let Ok(file_type) = child.file_type() else {
            continue;
        };
        let is_dir = file_type.is_dir();
        entries.push(ProjectPath {
            path: relative,
            is_dir,
        });
        if is_dir {
            walk_directory(project_root, &path, entries);
        }
    }
}

/// Whether a project-relative path belongs to a tree neither pass scans.
fn is_excluded_from_findings(relative: &str) -> bool {
    if relative == "givn/archive"
        || relative.starts_with("givn/archive/")
        || relative == "givn/changes"
        || relative.starts_with("givn/changes/")
    {
        return true;
    }
    relative.split('/').any(|segment| {
        matches!(
            segment,
            ".git"
                | ".hg"
                | ".svn"
                | ".fossil"
                | "target"
                | "node_modules"
                | ".venv"
                | "venv"
                | "__pycache__"
        )
    })
}

/// One compiled role pattern. `*` matches within one segment, `?` matches one
/// character, and a `**` segment matches zero or more segments. Everything else
/// is literal, so a pattern without wildcards is an existence check.
#[derive(Debug, Clone)]
pub(crate) struct Glob {
    segments: Vec<String>,
}

impl Glob {
    /// Compile a declared pattern. `.` and repeated separators disappear and an
    /// inner `..` cancels the segment before it, so a pattern accepted by the
    /// Ise-configuration loader matches the path it spells.
    pub(crate) fn compile(pattern: &str) -> Self {
        let mut segments: Vec<String> = Vec::new();
        for component in Path::new(pattern).components() {
            match component {
                std::path::Component::Normal(segment) => {
                    segments.push(segment.to_string_lossy().into_owned())
                }
                std::path::Component::ParentDir => {
                    segments.pop();
                }
                std::path::Component::CurDir
                | std::path::Component::RootDir
                | std::path::Component::Prefix(_) => {}
            }
        }
        Glob { segments }
    }

    pub(crate) fn matches(&self, path: &str) -> bool {
        self.matches_segments(0, path)
    }

    fn matches_segments(&self, pattern_index: usize, rest: &str) -> bool {
        let Some(segment) = self.segments.get(pattern_index) else {
            return rest.is_empty();
        };
        if segment == "**" {
            let mut remaining = rest;
            loop {
                if self.matches_segments(pattern_index + 1, remaining) {
                    return true;
                }
                if remaining.is_empty() {
                    return false;
                }
                remaining = match remaining.find('/') {
                    Some(slash) => &remaining[slash + 1..],
                    None => "",
                };
            }
        }
        let (head, tail) = match rest.find('/') {
            Some(slash) => (&rest[..slash], &rest[slash + 1..]),
            None => (rest, ""),
        };
        !head.is_empty()
            && segment_matches(segment, head)
            && self.matches_segments(pattern_index + 1, tail)
    }
}

/// Whether the pattern matches the path or any ancestor directory of it. A
/// retained entry that names a directory covers every file beneath it.
pub(crate) fn glob_matches_path_or_parent(glob: &Glob, path: &str) -> bool {
    glob.matches(path)
        || path
            .match_indices('/')
            .any(|(index, _)| glob.matches(&path[..index]))
}

/// Whether one path segment matches one pattern segment. Wildcards consume
/// whole characters, so a multi-byte character counts as one `?`.
fn segment_matches(pattern: &str, text: &str) -> bool {
    match pattern.chars().next() {
        None => text.is_empty(),
        Some('*') => {
            let rest = &pattern[1..];
            segment_matches(rest, text)
                || text.chars().next().is_some_and(|character| {
                    segment_matches(pattern, &text[character.len_utf8()..])
                })
        }
        Some('?') => text
            .chars()
            .next()
            .is_some_and(|character| segment_matches(&pattern[1..], &text[character.len_utf8()..])),
        Some(literal) => text.chars().next().is_some_and(|character| {
            character == literal
                && segment_matches(
                    &pattern[literal.len_utf8()..],
                    &text[character.len_utf8()..],
                )
        }),
    }
}

/// One declared `e2e`/`source:` overlap: the matched path and the sentence the
/// caller renders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct E2eSourceOverlap {
    pub(crate) subject: String,
    pub(crate) message: String,
}

/// Report every overlap between a matched `e2e` path and a matched `source:`
/// path. A path is covered by a glob when the glob matches the path, an
/// ancestor, or the project root (`.`); the check runs in both directions.
/// Only tree-matched paths count, so a declared entry that matches nothing is
/// not an overlap.
pub(crate) fn e2e_source_overlaps(
    config: &IseConfig,
    tree: &[ProjectPath],
) -> Vec<E2eSourceOverlap> {
    let e2e_entries = config.e2e_entries();
    let source_entries = config.source_roots();
    if e2e_entries.is_empty() || source_entries.is_empty() {
        return Vec::new();
    }

    let e2e_globs: Vec<(&str, Glob)> = e2e_entries
        .iter()
        .map(|entry| (entry.as_str(), Glob::compile(entry)))
        .collect();
    let source_globs: Vec<(&str, Glob)> = source_entries
        .iter()
        .map(|entry| (entry.as_str(), Glob::compile(entry)))
        .collect();

    let mut overlaps = Vec::new();
    let mut seen = BTreeSet::new();
    for (e2e_entry, e2e_glob) in &e2e_globs {
        let e2e_paths = matched_paths(e2e_glob, tree);
        for (source_entry, source_glob) in &source_globs {
            if let Some(path) = e2e_paths.iter().find(|path| glob_covers(source_glob, path)) {
                let entry = display_path(source_entry);
                push_overlap(
                    &mut overlaps,
                    &mut seen,
                    display_path(path).to_string(),
                    format!(
                        "the e2e path '{}' sits under the source root '{entry}'",
                        display_path(path)
                    ),
                );
            }
            let source_paths = matched_paths(source_glob, tree);
            if let Some(path) = source_paths.iter().find(|path| glob_covers(e2e_glob, path)) {
                let entry = display_path(e2e_entry);
                push_overlap(
                    &mut overlaps,
                    &mut seen,
                    display_path(path).to_string(),
                    format!(
                        "the source root '{}' sits under the e2e path '{entry}'",
                        display_path(path)
                    ),
                );
            }
        }
    }
    overlaps
}

fn push_overlap(
    overlaps: &mut Vec<E2eSourceOverlap>,
    seen: &mut BTreeSet<String>,
    subject: String,
    message: String,
) {
    if seen.insert(message.clone()) {
        overlaps.push(E2eSourceOverlap { subject, message });
    }
}

/// The paths one glob matches in the tree, including the project root when the
/// glob matches the empty path.
fn matched_paths(glob: &Glob, tree: &[ProjectPath]) -> Vec<String> {
    let mut paths: Vec<String> = tree
        .iter()
        .filter(|entry| glob.matches(&entry.path))
        .map(|entry| entry.path.clone())
        .collect();
    if glob.matches("") {
        paths.push(String::new());
    }
    paths
}

pub(crate) fn glob_covers(glob: &Glob, path: &str) -> bool {
    glob.matches("") || glob_matches_path_or_parent(glob, path)
}

fn display_path(path: &str) -> &str {
    if path.is_empty() { "." } else { path }
}

/// Hash one content entry into `hasher`. A gitlink entry hashes its recorded
/// object id; a symlink hashes its target; a directory hashes a marker; every
/// other entry hashes its bytes.
pub(crate) fn hash_entry(
    hasher: &mut Sha256,
    project_root: &Path,
    relative: &str,
    gitlink: Option<&str>,
) -> Result<()> {
    hasher.update(relative.as_bytes());
    hasher.update(b"\0");
    let absolute = project_root.join(relative);
    let metadata = match std::fs::symlink_metadata(&absolute) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            hasher.update(b"missing\0");
            return Ok(());
        }
        Err(error) => {
            return Err(error)
                .with_context(|| format!("cannot read tested content path '{relative}'"));
        }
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
    if let Some(object) = gitlink {
        hasher.update(b"gitlink\0");
        hasher.update(object.as_bytes());
    } else if metadata.file_type().is_symlink() {
        let target = std::fs::read_link(&absolute)
            .with_context(|| format!("cannot read symlink target '{relative}'"))?;
        hasher.update(target.to_string_lossy().as_bytes());
    } else if metadata.is_dir() {
        hasher.update(b"directory\0");
    } else {
        let bytes = std::fs::read(&absolute)
            .with_context(|| format!("cannot read tested content path '{relative}'"))?;
        hasher.update(&bytes);
    }
    hasher.update(b"\0");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_star_matches_within_one_segment() {
        let glob = Glob::compile("givn/specs/*.feature");
        assert!(glob.matches("givn/specs/a.feature"));
        assert!(!glob.matches("givn/specs/nested/a.feature"));
    }

    #[test]
    fn a_question_mark_matches_one_character() {
        let glob = Glob::compile("src/?.rs");
        assert!(glob.matches("src/a.rs"));
        assert!(!glob.matches("src/ab.rs"));
        assert!(!glob.matches("src/.rs"));
    }

    #[test]
    fn wildcards_count_a_multi_byte_character_once() {
        assert!(Glob::compile("src/?.rs").matches("src/é.rs"));
        assert!(Glob::compile("sp*/x").matches("spéc/x"));
        assert!(!Glob::compile("src/??.rs").matches("src/é.rs"));
    }

    #[test]
    fn an_inner_parent_segment_compiles_to_the_same_pattern() {
        let glob = Glob::compile("docs/../docs/glossary.md");
        assert!(glob.matches("docs/glossary.md"));
        assert!(!glob.matches("docs/../docs/glossary.md"));
    }

    #[test]
    fn an_empty_pattern_matches_the_project_root_only() {
        assert!(Glob::compile(".").matches(""));
        assert!(!Glob::compile(".").matches("src"));
    }

    fn config(e2e: &str, source: &str) -> IseConfig {
        IseConfig::from_content(&format!(
            "keep: []\ne2e: [\"{e2e}\"]\nsource: [\"{source}\"]\n"
        ))
        .unwrap()
    }

    fn tree(paths: &[&str]) -> Vec<ProjectPath> {
        paths
            .iter()
            .map(|path| ProjectPath {
                path: (*path).to_string(),
                is_dir: false,
            })
            .collect()
    }

    #[test]
    fn an_e2e_path_under_a_source_entry_is_reported() {
        let overlaps = e2e_source_overlaps(
            &config("tests/e2e", "tests/**"),
            &tree(&["tests", "tests/e2e", "tests/e2e/run.py"]),
        );
        assert!(
            overlaps
                .iter()
                .any(|overlap| overlap.message.contains("e2e path 'tests/e2e'")),
            "{overlaps:?}"
        );
    }

    #[test]
    fn a_source_path_under_an_e2e_entry_is_reported() {
        let overlaps = e2e_source_overlaps(&config(".", "src/**"), &tree(&["src", "src/lib.rs"]));
        assert!(
            overlaps
                .iter()
                .any(|overlap| overlap.message.contains("source root 'src'")),
            "{overlaps:?}"
        );
    }

    #[test]
    fn disjoint_entries_report_nothing() {
        assert!(
            e2e_source_overlaps(
                &config("tests/e2e", "src/**"),
                &tree(&["tests/e2e/run.py", "src/lib.rs"]),
            )
            .is_empty()
        );
    }

    #[test]
    fn a_missing_e2e_entry_is_not_an_overlap() {
        assert!(
            e2e_source_overlaps(
                &config("tests/e2e", "tests/**"),
                &tree(&["tests/unit/run.py"]),
            )
            .is_empty()
        );
    }

    #[test]
    fn a_slash_star_glob_matches_its_anchored_directory() {
        assert!(Glob::compile("src/**").matches("src"));
    }

    #[test]
    fn scm_paths_include_every_parent_directory() {
        let paths = project_paths_from_paths(["target/debug/app", "src/lib.rs"]);
        let names: Vec<&str> = paths.iter().map(|entry| entry.path.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "src",
                "src/lib.rs",
                "target",
                "target/debug",
                "target/debug/app"
            ]
        );
    }

    #[test]
    fn a_symlinked_parent_is_reported() {
        let root = tempfile::TempDir::new().unwrap();
        std::fs::create_dir_all(root.path().join("outside")).unwrap();
        std::os::unix::fs::symlink(root.path().join("outside"), root.path().join("src")).unwrap();
        assert_eq!(
            inspect_ancestors(root.path(), "src/lib.rs").unwrap(),
            AncestorState::Symlink(std::path::PathBuf::from("src"))
        );
    }

    #[test]
    fn a_missing_parent_is_reported() {
        let root = tempfile::TempDir::new().unwrap();
        assert_eq!(
            inspect_ancestors(root.path(), "src/lib.rs").unwrap(),
            AncestorState::Missing(std::path::PathBuf::from("src"))
        );
    }

    #[test]
    fn a_missing_tracked_entry_hashes_deterministically() {
        let root = tempfile::TempDir::new().unwrap();
        std::fs::create_dir_all(root.path().join("src")).unwrap();
        std::fs::write(root.path().join("src/lib.rs"), "source\n").unwrap();
        let mut present = Sha256::new();
        hash_entry(&mut present, root.path(), "src/lib.rs", None).unwrap();
        std::fs::remove_file(root.path().join("src/lib.rs")).unwrap();
        let mut missing = Sha256::new();
        hash_entry(&mut missing, root.path(), "src/lib.rs", None).unwrap();
        let mut missing_again = Sha256::new();
        hash_entry(&mut missing_again, root.path(), "src/lib.rs", None).unwrap();
        let present = present.finalize();
        let missing = missing.finalize();
        let missing_again = missing_again.finalize();
        assert_eq!(missing, missing_again);
        assert_ne!(present, missing);
    }

    #[test]
    fn the_project_walk_skips_dependency_and_cache_trees() {
        let root = tempfile::TempDir::new().unwrap();
        for path in [
            "src/lib.rs",
            "target/debug/app",
            "node_modules/pkg/index.js",
            ".venv/lib/python.py",
            "venv/bin/python",
            "__pycache__/module.pyc",
        ] {
            let target = root.path().join(path);
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::write(target, "x").unwrap();
        }
        let paths: Vec<String> = walk_project(root.path())
            .into_iter()
            .map(|entry| entry.path)
            .collect();
        assert!(paths.contains(&"src/lib.rs".to_string()), "{paths:?}");
        for excluded in ["target", "node_modules", ".venv", "venv", "__pycache__"] {
            assert!(
                !paths.iter().any(|path| path.starts_with(excluded)),
                "{excluded} leaked into {paths:?}"
            );
        }
    }
}
