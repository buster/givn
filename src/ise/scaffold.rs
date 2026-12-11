//! The initial `keep:` seed for a scaffolded Ise configuration.
//!
//! The first effective enable of `ise`, and a managed upgrade that finds the
//! Ise configuration absent, call the same renderer. The seed names only the
//! durable Specification paths that already exist in the working tree; it never
//! names generated or historical paths and never uses a broad tree.

use std::path::Path;

use anyhow::{Result, anyhow};

/// The template insertion point for the rendered `keep:` block.
const KEEP_PLACEHOLDER: &str = "{{KEEP_BLOCK}}";

/// Which existence probe applies to one durable-path entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SeedKind {
    /// The entry names one regular file.
    File,
    /// The entry names a directory and seeds only when it holds a file.
    Directory,
}

/// The durable Specification paths the scaffold seeds, in render order.
const SEED_ENTRIES: &[(&str, SeedKind)] = &[
    ("givn/specs/**", SeedKind::Directory),
    ("givn/personas/**", SeedKind::Directory),
    ("givn/commands.yaml", SeedKind::File),
    ("givn/config.yaml", SeedKind::File),
    ("docs/glossary.md", SeedKind::File),
    ("docs/domain-model.md", SeedKind::File),
    ("docs/reference.md", SeedKind::File),
    ("docs/arc42/02-architecture-constraints.md", SeedKind::File),
    ("docs/arc42/03-context-and-scope.md", SeedKind::File),
    ("docs/design/**", SeedKind::Directory),
];

/// The seed entries that exist under `project_root`, in table order.
pub(crate) fn keep_entries(project_root: &Path) -> Vec<&'static str> {
    SEED_ENTRIES
        .iter()
        .filter(|(entry, kind)| match kind {
            SeedKind::File => project_root.join(entry).is_file(),
            SeedKind::Directory => {
                let directory = entry.strip_suffix("/**").unwrap_or(entry);
                directory_holds_a_file(&project_root.join(directory))
            }
        })
        .map(|(entry, _)| *entry)
        .collect()
}

/// Whether `directory` holds at least one regular file beneath it. A symlink
/// to a regular file counts; a symlinked directory is not followed, so a link
/// cycle cannot recurse.
fn directory_holds_a_file(directory: &Path) -> bool {
    let Ok(metadata) = std::fs::symlink_metadata(directory) else {
        return false;
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(directory) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            return true;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() && directory_holds_a_file(&path) {
            return true;
        }
    }
    false
}

/// Render the Ise configuration scaffold for `project_root`.
pub(crate) fn render(project_root: &Path) -> Result<String> {
    let template = crate::config::embedded::Assets::get_str("ise.yaml.tmpl")
        .ok_or_else(|| anyhow!("embedded Ise configuration template missing: ise.yaml.tmpl"))?;
    if !template.contains(KEEP_PLACEHOLDER) {
        return Err(anyhow!(
            "embedded Ise configuration template is missing the {KEEP_PLACEHOLDER} placeholder"
        ));
    }
    let entries = keep_entries(project_root);
    Ok(template.replacen(KEEP_PLACEHOLDER, &render_keep_block(&entries), 1))
}

/// Render the `keep:` block: `keep: []` when empty, a block list otherwise.
fn render_keep_block(entries: &[&str]) -> String {
    if entries.is_empty() {
        return "keep: []".to_string();
    }
    let mut block = String::from("keep:\n");
    for (index, entry) in entries.iter().enumerate() {
        if index > 0 {
            block.push('\n');
        }
        block.push_str(&format!("  - \"{entry}\""));
    }
    block
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> tempfile::TempDir {
        tempfile::tempdir().expect("create a temporary project root")
    }

    fn write_file(root: &Path, relative: &str) {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create the fixture parent");
        }
        std::fs::write(path, "fixture\n").expect("write the fixture file");
    }

    #[test]
    fn exact_files_seed_in_table_order() {
        let project = root();
        write_file(project.path(), "givn/config.yaml");
        write_file(project.path(), "givn/commands.yaml");
        assert_eq!(
            keep_entries(project.path()),
            vec!["givn/commands.yaml", "givn/config.yaml"]
        );
    }

    #[test]
    fn a_directory_seeds_only_when_it_holds_a_file() {
        let project = root();
        std::fs::create_dir_all(project.path().join("givn/specs/nested"))
            .expect("create an empty specification directory");
        assert!(keep_entries(project.path()).is_empty());

        write_file(project.path(), "givn/specs/nested/demo.feature");
        assert_eq!(keep_entries(project.path()), vec!["givn/specs/**"]);
    }

    #[test]
    fn generated_and_historical_paths_never_seed() {
        let project = root();
        for path in [
            ".claude/skills/givn-propose/SKILL.md",
            "givn/changes/active-change/tasks.md",
            "givn/archive/old-change/proposal.md",
            "givn/ideation/topic/frame.md",
            "givn/trials/2026-12-03/report.md",
            "docs/screenshots/home.png",
        ] {
            write_file(project.path(), path);
        }
        assert!(keep_entries(project.path()).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_directory_is_not_followed() {
        let project = root();
        let outside = root();
        write_file(outside.path(), "hidden/demo.feature");
        std::fs::create_dir_all(project.path().join("givn")).expect("create the givn directory");
        std::os::unix::fs::symlink(
            outside.path().join("hidden"),
            project.path().join("givn/specs"),
        )
        .expect("create the symlinked specifications directory");
        assert!(!keep_entries(project.path()).contains(&"givn/specs/**"));
    }

    #[test]
    fn all_durable_paths_seed_in_order() {
        let project = root();
        write_file(project.path(), "givn/specs/demo/demo.feature");
        write_file(project.path(), "givn/personas/developer.md");
        write_file(project.path(), "givn/commands.yaml");
        write_file(project.path(), "givn/config.yaml");
        write_file(project.path(), "docs/glossary.md");
        write_file(project.path(), "docs/domain-model.md");
        write_file(project.path(), "docs/reference.md");
        write_file(project.path(), "docs/arc42/02-architecture-constraints.md");
        write_file(project.path(), "docs/arc42/03-context-and-scope.md");
        write_file(project.path(), "docs/design/design-system.md");
        assert_eq!(
            keep_entries(project.path()),
            vec![
                "givn/specs/**",
                "givn/personas/**",
                "givn/commands.yaml",
                "givn/config.yaml",
                "docs/glossary.md",
                "docs/domain-model.md",
                "docs/reference.md",
                "docs/arc42/02-architecture-constraints.md",
                "docs/arc42/03-context-and-scope.md",
                "docs/design/**",
            ]
        );
    }

    #[test]
    fn an_empty_seed_renders_an_empty_keep_list() {
        let project = root();
        let rendered = render(project.path()).expect("render the scaffold");
        assert!(rendered.contains("keep: []"), "{rendered}");
        assert!(!rendered.contains(KEEP_PLACEHOLDER), "{rendered}");
    }

    #[test]
    fn a_seeded_scaffold_renders_a_block_list_and_keeps_the_guidance() {
        let project = root();
        write_file(project.path(), "givn/config.yaml");
        let rendered = render(project.path()).expect("render the scaffold");
        assert!(
            rendered.contains("keep:\n  - \"givn/config.yaml\""),
            "{rendered}"
        );
        assert!(!rendered.contains(KEEP_PLACEHOLDER), "{rendered}");
        assert!(rendered.contains("guidance:"), "{rendered}");
        assert!(rendered.contains("  default_rebuild: false"), "{rendered}");
    }

    #[test]
    fn the_template_carries_the_placeholder() {
        let template = crate::config::embedded::Assets::get_str("ise.yaml.tmpl")
            .expect("the Ise configuration template is embedded");
        assert!(
            template.contains(KEEP_PLACEHOLDER),
            "assets/ise.yaml.tmpl has no {KEEP_PLACEHOLDER} placeholder"
        );
    }
}
