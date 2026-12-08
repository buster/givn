//! Working-tree rebuild support for the `ise` addon.
//!
//! `clean` deletes the replaceable source from the project working tree and
//! `check` confirms that the Specification and the End-to-end tests stayed
//! unchanged since a base revision. Both run through `crate::scm::Backend` and
//! operate on project-relative paths only; the CLI adapter in
//! `crate::cli::ise` formats the outcome and owns the exit codes.

use std::collections::BTreeSet;

use anyhow::{Result, bail};

use crate::config::ise::{ISE_CONFIG_PATH, IseConfig};
use crate::config::manifest::Manifest;
use crate::config::overlay::load_effective_at;
use crate::spec_paths::{Glob, glob_matches_path_or_parent};

pub(crate) mod adopt;
mod check;
pub(crate) mod enforcement;
mod clean;
pub(crate) mod scaffold;
mod units;

pub use check::{CheckReport, Drift, DriftKind, check_since};
pub use clean::{CleanReport, clean};

pub(crate) use units::retained_component_units;
/// Load the effective manifest and refuse a project where `ise` is off.
fn require_ise_addon(project_root: &std::path::Path) -> Result<Manifest> {
    let manifest = load_effective_at(project_root)?;
    if !manifest.addons.ise {
        bail!("ise is not enabled; run `givn addons enable ise` first");
    }
    Ok(manifest)
}

/// One Ise configuration's entries compiled once, so a scan over many tracked
/// paths does not recompile every pattern for every path.
pub(crate) struct IseMatcher {
    keep: Vec<Glob>,
    e2e: Vec<Glob>,
    source: Vec<Glob>,
    source_entries: Vec<String>,
}

impl IseMatcher {
    pub(crate) fn new(config: &IseConfig) -> Self {
        let compile = |entries: &[String]| {
            entries
                .iter()
                .map(|entry| Glob::compile(entry))
                .collect::<Vec<_>>()
        };
        let source_entries = config.source_roots().to_vec();
        Self {
            keep: compile(config.keep_entries()),
            e2e: compile(config.e2e_entries()),
            source: compile(&source_entries),
            source_entries,
        }
    }

    fn matches(entries: &[Glob], path: &str) -> bool {
        entries
            .iter()
            .any(|glob| glob.matches("") || glob_matches_path_or_parent(glob, path))
    }

    /// Whether `path` is covered by a declared `e2e:` entry.
    pub(crate) fn is_e2e(&self, path: &str) -> bool {
        Self::matches(&self.e2e, path)
    }

    /// Whether `path` is covered by a declared `keep:` or `e2e:` entry.
    pub(crate) fn is_retained(&self, path: &str) -> bool {
        self.is_e2e(path) || Self::matches(&self.keep, path)
    }

    /// The tracked Specification files: every path a retained entry matches
    /// plus `givn/ise.yaml` when the revision tracks it.
    pub(crate) fn specification_paths<'a>(
        &self,
        tracked: impl IntoIterator<Item = &'a str>,
    ) -> BTreeSet<String> {
        tracked
            .into_iter()
            .filter(|path| *path == ISE_CONFIG_PATH || self.is_retained(path))
            .map(str::to_string)
            .collect()
    }

    /// Whether any `source:` entry matches `path`.
    pub(crate) fn is_replaceable(&self, path: &str) -> bool {
        Self::matches(&self.source, path)
    }

    /// The declared `source:` entries, for a refusal that names them.
    pub(crate) fn source_roots(&self) -> &[String] {
        &self.source_entries
    }
}

/// The declared `e2e`/`source:` overlaps over the backend's content paths
/// (tracked, untracked non-ignored, and their parent directories). The project
/// walk is advisory-only; blocking gates must not miss a tracked path merely
/// because it sits under an ecosystem exclusion such as `target/`.
pub(crate) fn scm_overlaps(
    backend: &crate::scm::Backend,
    config: &IseConfig,
) -> Result<Vec<crate::spec_paths::E2eSourceOverlap>> {
    let paths: Vec<String> = backend
        .content_paths()?
        .iter()
        .map(|entry| entry.path.to_string_lossy().replace('\\', "/"))
        .collect();
    let tree = crate::spec_paths::project_paths_from_paths(paths.iter().map(String::as_str));
    Ok(crate::spec_paths::e2e_source_overlaps(config, &tree))
}

/// Refuse an effective Ise configuration whose matched `e2e` and `source:`
/// paths overlap in either direction. Shared by the change review preflight and
/// archive.
pub(crate) fn require_declared_boundary(
    backend: &crate::scm::Backend,
    config: &IseConfig,
) -> Result<()> {
    let overlaps = scm_overlaps(backend, config)?;
    if overlaps.is_empty() {
        return Ok(());
    }
    let refused = overlaps
        .iter()
        .map(|overlap| format!("  - {}", overlap.message))
        .collect::<Vec<_>>()
        .join("\n");
    bail!(
        "the declared e2e boundary overlaps the replaceable source and cannot be accepted:\n{refused}"
    )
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
    fn a_directory_entry_covers_the_paths_beneath_it() {
        let config = config();
        let matcher = IseMatcher::new(&config);
        assert!(matcher.is_retained("tests/e2e/run.py"));
        assert!(matcher.is_replaceable("src/keys/parser.py"));
    }

    #[test]
    fn the_project_root_entry_covers_every_path() {
        let config =
            IseConfig::from_content("keep: [\".\"]\ne2e: []\nsource: [\"src/**\"]\n").unwrap();
        let matcher = IseMatcher::new(&config);
        assert!(matcher.is_retained("src/keys/parser.py"));
        assert!(matcher.is_retained("docs/glossary.md"));
        let replaceable = IseConfig::from_content("keep: []\ne2e: []\nsource: [\".\"]\n").unwrap();
        let matcher = IseMatcher::new(&replaceable);
        assert!(matcher.is_replaceable("src/keys/parser.py"));
        assert!(matcher.is_replaceable("docs/glossary.md"));
    }

    #[test]
    fn the_end_to_end_entry_wins_on_an_overlap() {
        let config =
            IseConfig::from_content("keep: []\ne2e: [\"tests/**\"]\nsource: [\"src/**\"]\n")
                .unwrap();
        let matcher = IseMatcher::new(&config);
        assert!(matcher.is_e2e("tests/e2e/run.py"));
        assert!(matcher.is_retained("tests/e2e/run.py"));
    }

    #[test]
    fn the_configuration_is_an_implicit_specification_file() {
        let config = config();
        let matcher = IseMatcher::new(&config);
        let paths =
            matcher.specification_paths(["givn/ise.yaml", "src/one.py", "docs/glossary.md"]);
        assert!(paths.contains("givn/ise.yaml"));
        assert!(paths.contains("docs/glossary.md"));
        assert!(!paths.contains("src/one.py"));
    }
}
