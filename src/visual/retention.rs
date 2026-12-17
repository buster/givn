//! Ise `keep:` coverage for the durable visual contract under `docs/design/`.
//!
//! The durable visual files are part of the Specification while `ise` is
//! effective. `VisualRetention` reports durable files that no `keep:` entry
//! covers: as a project-scope lint advisory while the project has `ise`
//! effective, and as a refusal for a declared `web` or `tui` change while
//! `ise` is effective for that change.

use std::path::Path;

use anyhow::{Result, bail};

use crate::config::ise::IseConfig;
use crate::config::manifest::Manifest;
use crate::spec_paths::{Glob, glob_covers};

/// The `VisualRetention` Component interface.
pub struct VisualRetention;

impl VisualRetention {
    /// Durable `docs/design/` files, sorted project-relative with `/`.
    pub fn durable_files(project_root: &Path) -> Vec<String> {
        let mut files = Vec::new();
        collect_design_files(&project_root.join("docs/design"), "docs/design", &mut files);
        files.sort();
        files
    }

    /// The durable `docs/design/` files that no `keep:` entry covers.
    pub fn unretained_files(project_root: &Path, config: &IseConfig) -> Vec<String> {
        let keep_globs: Vec<Glob> = config
            .keep_entries()
            .iter()
            .map(|entry| Glob::compile(entry))
            .collect();
        Self::durable_files(project_root)
            .into_iter()
            .filter(|path| !keep_globs.iter().any(|glob| glob_covers(glob, path)))
            .collect()
    }

    /// The project-scope advisory input: the uncovered durable files while
    /// `ise` is effective. The caller reads the configuration only while `ise`
    /// is effective and reports configuration errors itself.
    pub fn advisory(project_root: &Path, config: &IseConfig) -> Option<Vec<String>> {
        let uncovered = Self::unretained_files(project_root, config);
        (!uncovered.is_empty()).then_some(uncovered)
    }

    /// Refuse a declared `web` or `tui` change whose durable `docs/design/`
    /// files are not all retained by `keep:` while `ise` is effective for the
    /// change.
    pub fn check(project_root: &Path, change_dir: &Path, manifest: &Manifest) -> Result<()> {
        if !crate::config::lock::ise_effective_for_change(change_dir, manifest)? {
            return Ok(());
        }
        let config = match IseConfig::load(project_root) {
            Ok(Some(config)) => config,
            Ok(None) => {
                bail!("docs/design/ is not retained by keep: because givn/ise.yaml is absent")
            }
            Err(error) => bail!("docs/design/ is not retained by keep: because {error}"),
        };
        let uncovered = Self::unretained_files(project_root, &config);
        if uncovered.is_empty() {
            return Ok(());
        }
        bail!(
            "docs/design/ is not retained by keep: in givn/ise.yaml; add docs/design/** to keep: (uncovered: {})",
            uncovered.join(", ")
        )
    }
}

fn collect_design_files(directory: &Path, relative: &str, files: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    entries.sort();
    for path in entries {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let child_relative = format!("{relative}/{name}");
        if path.is_dir() {
            collect_design_files(&path, &child_relative, files);
        } else if path.is_file() {
            files.push(child_relative);
        }
    }
}
