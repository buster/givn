//! The prepared visual migration change metadata and detection.
//!
//! `givn upgrade` prepares one normal visual migration change on the
//! migration-free managed upgrade path when the project configuration version
//! is below `1.1.0`. `VisualMigrationChange` owns the deterministic change id,
//! the separate `visual-migration.yaml` metadata, the honest proposal render,
//! and existing-change detection. Release `migration.yaml` detection stays in
//! `src/cli/migration.rs` and never reads this file.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// The Givn release that rejects the legacy visual path and triggers the
/// prepared visual migration change.
pub const VISUAL_MIGRATION_VERSION: &str = "1.1.0";

/// The metadata file distinguishing a prepared visual migration change from a
/// release migration plan (`migration.yaml`).
pub const VISUAL_MIGRATION_METADATA_FILE: &str = "visual-migration.yaml";

/// The metadata kind for a prepared visual migration change.
pub const VISUAL_MIGRATION_KIND: &str = "visual-contract";

const VISUAL_MIGRATION_SCHEMA_VERSION: u32 = 1;
const VISUAL_MIGRATION_PROPOSAL_ASSET: &str = "migrations/visual-contract/proposal.md";

/// The `visual-migration.yaml` document recorded in the prepared change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualMigrationMetadata {
    pub schema_version: u32,
    pub kind: String,
    pub source_version: String,
    pub target_version: String,
    pub tool_version: String,
    pub upgrade_commit: String,
}

impl VisualMigrationMetadata {
    /// Build the metadata for a prepared visual migration change.
    pub fn new(
        source_version: &str,
        target_version: &str,
        tool_version: &str,
        upgrade_commit: &str,
    ) -> Self {
        Self {
            schema_version: VISUAL_MIGRATION_SCHEMA_VERSION,
            kind: VISUAL_MIGRATION_KIND.to_string(),
            source_version: source_version.to_string(),
            target_version: target_version.to_string(),
            tool_version: tool_version.to_string(),
            upgrade_commit: upgrade_commit.to_string(),
        }
    }

    /// Render the metadata YAML.
    pub fn render(&self) -> Result<String> {
        serde_yaml_ng::to_string(self).context("render visual migration metadata")
    }

    /// Parse and validate visual migration metadata from a file path.
    pub fn read(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path).map_err(|error| {
            anyhow::anyhow!(
                "malformed visual migration metadata at {}: {error}",
                path.display()
            )
        })?;
        let metadata: Self = serde_yaml_ng::from_str(&content).map_err(|error| {
            anyhow::anyhow!(
                "malformed visual migration metadata at {}: {error}",
                path.display()
            )
        })?;
        metadata.validate(path)?;
        Ok(metadata)
    }

    fn validate(&self, path: &Path) -> Result<()> {
        if self.schema_version != VISUAL_MIGRATION_SCHEMA_VERSION {
            bail!(
                "malformed visual migration metadata at {}: unsupported schema_version {}",
                path.display(),
                self.schema_version
            );
        }
        if self.kind != VISUAL_MIGRATION_KIND {
            bail!(
                "malformed visual migration metadata at {}: kind must be '{VISUAL_MIGRATION_KIND}'",
                path.display()
            );
        }
        for (field, value) in [
            ("source_version", &self.source_version),
            ("target_version", &self.target_version),
            ("tool_version", &self.tool_version),
            ("upgrade_commit", &self.upgrade_commit),
        ] {
            if value.trim().is_empty() {
                bail!(
                    "malformed visual migration metadata at {}: {field} is empty",
                    path.display()
                );
            }
        }
        Ok(())
    }
}

/// The `VisualMigrationChange` Component interface.
pub struct VisualMigrationChange;

impl VisualMigrationChange {
    /// The deterministic prepared visual migration change id for `target_version`.
    pub fn change_id(target_version: &str) -> String {
        format!(
            "migrate-visual-contract-{}",
            target_version
                .chars()
                .map(|character| {
                    if character.is_ascii_alphanumeric() {
                        character
                    } else {
                        '-'
                    }
                })
                .collect::<String>()
        )
    }

    /// Whether an absent, unparseable, or lower configuration version triggers
    /// visual migration preparation.
    pub fn is_version_below_target(version: Option<&str>) -> bool {
        let Some(version) = version else {
            return true;
        };
        let Some(parsed) = parse_release_version(version) else {
            return true;
        };
        parsed < (1, 1, 0)
    }

    /// Render the honest migration proposal from the embedded asset.
    pub fn render_proposal(
        change_id: &str,
        source_version: &str,
        target_version: &str,
        upgrade_commit: &str,
    ) -> Result<String> {
        let asset = crate::config::embedded::Assets::get_str(VISUAL_MIGRATION_PROPOSAL_ASSET)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "embedded visual migration proposal asset not found: {VISUAL_MIGRATION_PROPOSAL_ASSET}"
                )
            })?;
        Ok(asset
            .replace("{{CHANGE_ID}}", change_id)
            .replace("{{SOURCE_VERSION}}", source_version)
            .replace("{{TARGET_VERSION}}", target_version)
            .replace("{{UPGRADE_COMMIT}}", upgrade_commit))
    }

    /// Detect an existing prepared visual migration change: a valid
    /// `visual-migration.yaml` in any active change, or an existing
    /// deterministic change directory in active or archived storage.
    ///
    /// Malformed metadata is refused before preparation can overwrite it.
    pub fn existing(project_root: &Path, change_id: &str) -> Result<Option<String>> {
        let mut metadata_ids = Vec::new();
        let changes_dir = project_root.join("givn/changes");
        if let Ok(entries) = std::fs::read_dir(&changes_dir) {
            let mut directories: Vec<_> = entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.is_dir())
                .collect();
            directories.sort();
            for directory in directories {
                let metadata_path = directory.join(VISUAL_MIGRATION_METADATA_FILE);
                if !metadata_path.is_file() {
                    continue;
                }
                VisualMigrationMetadata::read(&metadata_path)?;
                if let Some(id) = directory
                    .file_name()
                    .and_then(|name| name.to_str())
                    .map(str::to_string)
                {
                    metadata_ids.push(id);
                }
            }
        }
        if !metadata_ids.is_empty() {
            if metadata_ids.iter().any(|id| id == change_id) {
                return Ok(Some(change_id.to_string()));
            }
            metadata_ids.sort();
            return Ok(metadata_ids.into_iter().next());
        }
        if project_root.join("givn/changes").join(change_id).exists()
            || project_root.join("givn/archive").join(change_id).exists()
        {
            return Ok(Some(change_id.to_string()));
        }
        Ok(None)
    }
}

/// Find a pending prepared visual migration change by its metadata file only.
/// Release pending detection stays keyed on `migration.yaml`.
pub fn pending_visual_migration_change(project_root: &Path) -> Option<String> {
    let entries = std::fs::read_dir(project_root.join("givn/changes")).ok()?;
    let mut ids: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_dir() || !path.join(VISUAL_MIGRATION_METADATA_FILE).is_file() {
                return None;
            }
            entry.file_name().to_str().map(str::to_string)
        })
        .collect();
    ids.sort();
    ids.into_iter().next()
}

fn parse_release_version(version: &str) -> Option<(u64, u64, u64)> {
    let core = version
        .split_once('-')
        .map(|(value, _)| value)
        .unwrap_or(version);
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn change_id_matches_the_release_contract() {
        assert_eq!(
            VisualMigrationChange::change_id(VISUAL_MIGRATION_VERSION),
            "migrate-visual-contract-1-1-0"
        );
    }

    #[test]
    fn lower_missing_and_unparseable_versions_trigger_preparation() {
        for version in [
            None,
            Some(""),
            Some("incompatible"),
            Some("0.9.9"),
            Some("1.0.0"),
        ] {
            assert!(
                VisualMigrationChange::is_version_below_target(version),
                "{version:?} should trigger preparation"
            );
        }
        for version in [Some("1.1.0"), Some("1.1.1"), Some("2.0.0")] {
            assert!(
                !VisualMigrationChange::is_version_below_target(version),
                "{version:?} should not trigger preparation"
            );
        }
    }
}
