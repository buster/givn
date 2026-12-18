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
            "# Visual diff report: {change_id}\n\n| Status | Canonical screen reference | Before | After |\n|---|---|---|---|\n"
        );
        for entry in entries {
            let before = match entry.status {
                VisualDiffStatus::New => "(none)".to_string(),
                _ => format!("![before](../../../{})", entry.canonical),
            };
            let after = match entry.status {
                VisualDiffStatus::Removed => "(none)".to_string(),
                _ => match entry.evidence.as_deref() {
                    Some(evidence) if !evidence.is_empty() => format!("![after]({evidence})"),
                    _ => "(none)".to_string(),
                },
            };
            report.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                entry.status.as_str(),
                entry.canonical,
                before,
                after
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
        Self::refresh_for_change(project_root, change_dir, interfaces).map(|_| ())
    }

    /// Refresh the declared report for a change and return its diff entries.
    /// Legacy and non-visual declarations create no report and return no
    /// entries.
    pub fn refresh_for_change(
        project_root: &Path,
        change_dir: &Path,
        interfaces: &UserInterfaces,
    ) -> Result<Vec<VisualDiffEntry>> {
        if !interfaces.has_visual_interface() {
            return Ok(Vec::new());
        }
        let change_id = change_dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let entries = VisualReviewGate::diff_entries(project_root, change_dir, interfaces)?;
        Self::write(change_dir, change_id, &entries)?;
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_report_embeds_before_and_after_with_plain_status_and_canonical_columns() {
        let entries = vec![
            VisualDiffEntry {
                status: VisualDiffStatus::Changed,
                canonical: "docs/design/screens/reader/1920x1080--toc-open.png".to_string(),
                evidence: Some(
                    "evidence/visual/screens/reader/1920x1080--toc-open.png".to_string(),
                ),
            },
            VisualDiffEntry {
                status: VisualDiffStatus::Removed,
                canonical: "docs/design/screens/reader/360x780--old.png".to_string(),
                evidence: None,
            },
            VisualDiffEntry {
                status: VisualDiffStatus::New,
                canonical: "docs/design/screens/reader/360x780--new.png".to_string(),
                evidence: Some("evidence/visual/screens/reader/360x780--new.png".to_string()),
            },
            VisualDiffEntry {
                status: VisualDiffStatus::Changed,
                canonical: "docs/design/screens/reader/360x780--missing-after.png".to_string(),
                evidence: None,
            },
        ];
        let report = VisualDiffReport::render("reader-change", &entries);
        assert_eq!(
            report,
            "# Visual diff report: reader-change\n\n\
             | Status | Canonical screen reference | Before | After |\n\
             |---|---|---|---|\n\
             | new | docs/design/screens/reader/360x780--new.png | (none) | ![after](evidence/visual/screens/reader/360x780--new.png) |\n\
             | changed | docs/design/screens/reader/1920x1080--toc-open.png | ![before](../../../docs/design/screens/reader/1920x1080--toc-open.png) | ![after](evidence/visual/screens/reader/1920x1080--toc-open.png) |\n\
             | changed | docs/design/screens/reader/360x780--missing-after.png | ![before](../../../docs/design/screens/reader/360x780--missing-after.png) | (none) |\n\
             | removed | docs/design/screens/reader/360x780--old.png | ![before](../../../docs/design/screens/reader/360x780--old.png) | (none) |\n"
        );
    }
}
