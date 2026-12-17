//! Generated visual diff report for a declared visual change.
//!
//! `givn check review --change <id>` overwrites
//! `givn/changes/<id>/visual-diff.md` fresh on every run with a deterministic
//! table of new, changed, and removed canonical screen references.

use std::path::Path;

use anyhow::{Context, Result};

use crate::config::user_interfaces::UserInterfaces;
use crate::visual::review::VisualReviewGate;

/// The status of one diff entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VisualDiffStatus {
    New,
    Changed,
    Removed,
}

impl VisualDiffStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Changed => "changed",
            Self::Removed => "removed",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::New => 0,
            Self::Changed => 1,
            Self::Removed => 2,
        }
    }
}

/// One row of the visual diff report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualDiffEntry {
    pub status: VisualDiffStatus,
    pub canonical: String,
    pub evidence: Option<String>,
}

/// The `VisualDiffReport` Component interface.
pub struct VisualDiffReport;

impl VisualDiffReport {
    /// The report file name inside the change directory.
    pub const FILE_NAME: &'static str = "visual-diff.md";

    /// Render the deterministic Markdown report.
    pub fn render(change_id: &str, entries: &[VisualDiffEntry]) -> String {
        let mut entries: Vec<&VisualDiffEntry> = entries.iter().collect();
        entries.sort_by(|left, right| {
            (
                left.status.rank(),
                left.canonical.as_str(),
                left.evidence.as_deref().unwrap_or(""),
            )
                .cmp(&(
                    right.status.rank(),
                    right.canonical.as_str(),
                    right.evidence.as_deref().unwrap_or(""),
                ))
        });
        let mut report = format!(
            "# Visual diff report: {change_id}\n\n| Status | Canonical screen reference | Visual evidence |\n|---|---|---|\n"
        );
        for entry in entries {
            report.push_str(&format!(
                "| {} | {} | {} |\n",
                entry.status.as_str(),
                entry.canonical,
                entry.evidence.as_deref().unwrap_or("")
            ));
        }
        report
    }

    /// Write `visual-diff.md` fresh, replacing any stale content.
    pub fn write(change_dir: &Path, change_id: &str, entries: &[VisualDiffEntry]) -> Result<()> {
        let path = change_dir.join(Self::FILE_NAME);
        let report = Self::render(change_id, entries);
        std::fs::write(&path, report).with_context(|| format!("write '{}'", path.display()))
    }

    /// Generate and write the declared report for a change. Legacy and
    /// non-visual declarations create no report.
    pub fn write_for_change(
        project_root: &Path,
        change_dir: &Path,
        interfaces: &UserInterfaces,
    ) -> Result<()> {
        if !interfaces.has_visual_interface() {
            return Ok(());
        }
        let change_id = change_dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let entries = VisualReviewGate::diff_entries(project_root, change_dir, interfaces)?;
        Self::write(change_dir, change_id, &entries)
    }
}
