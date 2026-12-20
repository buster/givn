use crate::config::manifest::{Artifact, Manifest};
use anyhow::Result;
/// Filesystem-derived lifecycle state (ADR-014, arc42 ch.8.6).
///
/// There is no state file. State is computed entirely from which files exist,
/// driven by the effective manifest's artifact graph rather than hardcoded fields.
use std::path::Path;
use std::path::PathBuf;

/// The status of a single artifact within a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtifactStatus {
    /// All `generates` paths exist (and for tasks: all checkboxes are checked;
    /// for review: REVIEW: PASS is present).
    Done,
    /// Some `generates` paths exist but the artifact is not fully complete.
    Partial,
    /// No `generates` paths exist.
    Pending,
    /// Intentionally not produced for this change (listed in `.givn-skip`).
    Skipped,
}

/// The state of a single artifact within a change, with context.
#[derive(Debug, Clone)]
pub struct ArtifactState {
    pub id: String,
    pub status: ArtifactStatus,
    pub optional: bool,
    pub gates_archive: bool,
    /// Task progress, if this artifact tracks checkboxes.
    pub tasks_progress: Option<TasksProgress>,
}

/// Progress derived from tasks.md checkbox parsing.
#[derive(Debug, Clone)]
pub struct TasksProgress {
    pub total: usize,
    pub done: usize,
}

impl TasksProgress {
    pub fn is_complete(&self) -> bool {
        self.total > 0 && self.done == self.total
    }
}

/// Freshness and phase projection for the change verification receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangedScenarioVerification {
    Pending,
    Missing,
    Unreadable(String),
    Unavailable(String),
    Current {
        scenarios: u64,
        tested_revision: String,
    },
    DocumentationOnly {
        scenarios: u64,
        tested_revision: String,
        current_revision: String,
    },
    Stale {
        reasons: Vec<String>,
    },
    NotApplicable,
}

impl ChangedScenarioVerification {
    pub fn is_current(&self) -> bool {
        matches!(
            self,
            Self::Current { .. } | Self::DocumentationOnly { .. } | Self::NotApplicable
        )
    }

    pub fn state_name(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Missing => "missing",
            Self::Unreadable(_) => "unreadable",
            Self::Unavailable(_) => "unavailable",
            Self::Current { .. } => "valid",
            Self::DocumentationOnly { .. } => "documentation_only",
            Self::Stale { .. } => "stale",
            Self::NotApplicable => "not_required",
        }
    }

    pub fn state_detail(&self) -> String {
        match self {
            Self::Pending => "not created yet (first required in tasks)".to_string(),
            Self::Missing => "missing".to_string(),
            Self::Unreadable(_) => "cannot be read".to_string(),
            Self::Unavailable(_) => "cannot be checked".to_string(),
            Self::Current {
                scenarios,
                tested_revision,
            } => format!(
                "valid for the current inputs ({} at {})",
                scenario_count(*scenarios),
                short_revision(tested_revision)
            ),
            Self::DocumentationOnly {
                scenarios,
                tested_revision,
                current_revision,
            } => format!(
                "valid, only documentation changed since the test (tested {}, HEAD {}, {})",
                short_revision(tested_revision),
                short_revision(current_revision),
                scenario_count(*scenarios)
            ),
            Self::Stale { .. } => "stale".to_string(),
            Self::NotApplicable => "not required (Behavior change: none)".to_string(),
        }
    }

    pub fn required_by(&self) -> Vec<&'static str> {
        if matches!(self, Self::NotApplicable) {
            Vec::new()
        } else {
            vec!["givn check review", "givn archive"]
        }
    }

    pub fn error_detail(&self) -> Option<&str> {
        match self {
            Self::Unreadable(message) | Self::Unavailable(message) => Some(message),
            _ => None,
        }
    }

    pub fn scenarios(&self) -> Option<u64> {
        match self {
            Self::Current { scenarios, .. } | Self::DocumentationOnly { scenarios, .. } => {
                Some(*scenarios)
            }
            _ => None,
        }
    }

    pub fn tested_revision(&self) -> Option<&str> {
        match self {
            Self::Current {
                tested_revision, ..
            }
            | Self::DocumentationOnly {
                tested_revision, ..
            } => Some(tested_revision),
            _ => None,
        }
    }

    pub fn current_revision(&self) -> Option<&str> {
        match self {
            Self::DocumentationOnly {
                current_revision, ..
            } => Some(current_revision),
            _ => None,
        }
    }

    pub fn stale_reasons(&self) -> &[String] {
        match self {
            Self::Stale { reasons } => reasons,
            _ => &[],
        }
    }
}

fn scenario_count(scenarios: u64) -> String {
    if scenarios == 1 {
        "1 scenario".to_string()
    } else {
        format!("{scenarios} scenarios")
    }
}

fn short_revision(revision: &str) -> String {
    revision.chars().take(8).collect()
}

/// The full lifecycle state of a single change, manifest-aware.
#[derive(Debug, Clone)]
pub struct ChangeState {
    pub id: String,
    /// Artifacts in topological order with their current status.
    pub artifacts: Vec<ArtifactState>,
    pub verify_command: String,
    pub e2e_command: String,
    pub verification: ChangedScenarioVerification,
}

pub(crate) fn inspect_verification(
    change_dir: &Path,
    manifest: &Manifest,
    artifacts: &[ArtifactState],
) -> ChangedScenarioVerification {
    let project_root = change_dir
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent);
    let applicable = match crate::proof::change_verification_not_applicable(change_dir) {
        Ok(true) => project_root.is_some_and(|root| {
            crate::proof::change_verification_required(root, change_dir).unwrap_or(true)
        }),
        _ => true,
    };
    if !applicable {
        return ChangedScenarioVerification::NotApplicable;
    }
    let path = change_dir.join(crate::proof::CHANGE_RECEIPT_FILE);
    let tasks_in_progress = artifacts.iter().any(|artifact| {
        artifact.id == "tasks"
            && matches!(
                artifact.status,
                ArtifactStatus::Pending | ArtifactStatus::Partial
            )
    });
    if !path.exists() {
        return if tasks_in_progress {
            ChangedScenarioVerification::Pending
        } else {
            ChangedScenarioVerification::Missing
        };
    }
    let Some(project_root) = project_root else {
        return ChangedScenarioVerification::Unavailable("project root unavailable".to_string());
    };
    let receipt = match crate::proof::ChangeReceipt::read(change_dir) {
        Ok(receipt) => receipt,
        Err(error) => return ChangedScenarioVerification::Unreadable(error.to_string()),
    };
    let backend = match crate::scm::select(project_root) {
        Ok(backend) => backend,
        Err(error) => return ChangedScenarioVerification::Unavailable(error.to_string()),
    };
    let scenarios = receipt.executed_total();
    match receipt.freshness(manifest, change_dir, &backend, project_root) {
        Ok(crate::proof::ProofStatus::Current) => ChangedScenarioVerification::Current {
            scenarios,
            tested_revision: receipt.head.clone(),
        },
        Ok(crate::proof::ProofStatus::DocumentationOnly {
            tested_revision,
            current_revision,
        }) => ChangedScenarioVerification::DocumentationOnly {
            scenarios,
            tested_revision,
            current_revision,
        },
        Ok(crate::proof::ProofStatus::Stale(reasons)) => ChangedScenarioVerification::Stale {
            reasons: reasons.iter().map(|reason| reason.render()).collect(),
        },
        Err(error) => ChangedScenarioVerification::Unavailable(error.to_string()),
    }
}

impl ChangeState {
    /// Derive state by walking the manifest's artifact graph against the filesystem.
    pub fn from_manifest(change_dir: &Path, manifest: &Manifest) -> Self {
        let id = change_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let archive_requires: std::collections::HashSet<&str> =
            manifest.apply.requires.iter().map(|s| s.as_str()).collect();

        let ordered = topological_sort(&manifest.artifacts);

        let artifacts: Vec<ArtifactState> = ordered
            .iter()
            .map(|a| {
                let status = artifact_status(a, change_dir);
                let tasks_progress =
                    if a.id == "tasks" || a.generates.iter().any(|g| g.ends_with("tasks.md")) {
                        let tasks_path = change_dir.join("tasks.md");
                        if tasks_path.exists() {
                            Some(parse_tasks_progress(&tasks_path))
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                ArtifactState {
                    id: a.id.clone(),
                    status,
                    optional: a.optional,
                    gates_archive: archive_requires.contains(a.id.as_str()),
                    tasks_progress,
                }
            })
            .collect();

        let verification = inspect_verification(change_dir, manifest, &artifacts);

        ChangeState {
            id,
            artifacts,
            verify_command: manifest.verify.command.clone(),
            e2e_command: manifest.verify.e2e_command.clone(),
            verification,
        }
    }

    /// The first required artifact that is not yet Done or Skipped — the immediate next step.
    pub fn next_required(&self) -> Option<&ArtifactState> {
        self.artifacts.iter().find(|a| {
            !a.optional && a.status != ArtifactStatus::Done && a.status != ArtifactStatus::Skipped
        })
    }

    /// All optional artifacts that are still Pending.
    pub fn optional_pending(&self) -> Vec<&ArtifactState> {
        self.artifacts
            .iter()
            .filter(|a| a.optional && a.status == ArtifactStatus::Pending)
            .collect()
    }

    /// Whether all required artifacts are Done or Skipped (change is complete pending archive).
    pub fn all_required_done(&self) -> bool {
        self.artifacts
            .iter()
            .filter(|a| !a.optional)
            .all(|a| a.status == ArtifactStatus::Done || a.status == ArtifactStatus::Skipped)
    }

    /// Whether the change carries a current pass, an explicit not-applicable
    /// declaration, or documentation-only reuse of a current pass.
    pub fn verification_is_current(&self) -> bool {
        self.verification.is_current()
    }

    /// Human-readable stage label derived from manifest-aware state.
    pub fn stage_label(&self) -> String {
        if self.all_required_done() {
            if self.verification_is_current() {
                "verified".to_string()
            } else {
                "verification-pending".to_string()
            }
        } else if let Some(next) = self.next_required() {
            // Find the previous done artifact to describe current stage.
            let done_count = self
                .artifacts
                .iter()
                .filter(|a| !a.optional && a.status == ArtifactStatus::Done)
                .count();
            if done_count == 0 {
                "empty".to_string()
            } else if next.id == "tasks" {
                // Check if tasks is partial (in-progress).
                let tasks = self.artifacts.iter().find(|a| a.id == "tasks");
                if tasks
                    .map(|t| t.status == ArtifactStatus::Partial)
                    .unwrap_or(false)
                {
                    "in-progress".to_string()
                } else {
                    format!("{}-done", self.last_done_id())
                }
            } else {
                format!("{}-done", self.last_done_id())
            }
        } else {
            "empty".to_string()
        }
    }

    fn last_done_id(&self) -> &str {
        self.artifacts
            .iter()
            .rfind(|a| !a.optional && a.status == ArtifactStatus::Done)
            .map(|a| a.id.as_str())
            .unwrap_or("unknown")
    }
}

/// Determine whether an artifact's output exists in the change directory.
fn artifact_status(artifact: &Artifact, change_dir: &Path) -> ArtifactStatus {
    // Check the per-change skip file first. If the artifact id is listed,
    // the artifact was intentionally not produced for this change.
    if is_skipped(&artifact.id, change_dir) {
        return ArtifactStatus::Skipped;
    }

    if artifact.generates.is_empty() {
        return ArtifactStatus::Pending;
    }

    let mut any_exist = false;
    let mut all_exist = true;

    for pattern in &artifact.generates {
        let exists = if pattern.contains('*') {
            // Glob: check if any matching file exists.
            let base = pattern.split('*').next().unwrap_or("");
            let base_dir = change_dir.join(base.trim_end_matches('/'));
            !crate::gherkin::parse::collect_feature_files(&base_dir).is_empty()
        } else {
            change_dir.join(pattern).exists()
        };

        if exists {
            any_exist = true;
        } else {
            all_exist = false;
        }
    }

    if !any_exist {
        return ArtifactStatus::Pending;
    }

    // For tasks: check if all checkboxes are done.
    if artifact
        .generates
        .iter()
        .any(|g| g == "tasks.md" || g.ends_with("/tasks.md"))
    {
        let tasks_path = change_dir.join("tasks.md");
        if tasks_path.exists() {
            let progress = parse_tasks_progress(&tasks_path);
            return if progress.is_complete() {
                ArtifactStatus::Done
            } else {
                ArtifactStatus::Partial
            };
        }
    }

    // For review: check for REVIEW: PASS marker.
    if artifact
        .generates
        .iter()
        .any(|g| g == "review.md" || g.ends_with("/review.md"))
    {
        let review_path = change_dir.join("review.md");
        if review_path.exists() {
            return if detect_review_pass(&review_path) {
                ArtifactStatus::Done
            } else {
                ArtifactStatus::Partial
            };
        }
    }

    // For design-review: check for DESIGN-REVIEW: PASS marker.
    if artifact
        .generates
        .iter()
        .any(|g| g == "design-review.md" || g.ends_with("/design-review.md"))
    {
        let dr_path = change_dir.join("design-review.md");
        if dr_path.exists() {
            return if detect_design_review_pass(&dr_path) {
                ArtifactStatus::Done
            } else {
                ArtifactStatus::Partial
            };
        }
    }

    // For arc42-docs: check for STATUS: DONE marker in the change-level arc42.md.
    if artifact
        .generates
        .iter()
        .any(|g| g == "arc42.md" || g.ends_with("/arc42.md"))
    {
        let arc42_path = change_dir.join("arc42.md");
        if arc42_path.exists() {
            return if detect_arc42_done(&arc42_path) {
                ArtifactStatus::Done
            } else {
                ArtifactStatus::Partial
            };
        }
    }

    if all_exist {
        ArtifactStatus::Done
    } else {
        ArtifactStatus::Partial
    }
}

/// Topological sort of artifacts by their `requires` graph (Kahn's algorithm).
pub fn topological_sort(artifacts: &[Artifact]) -> Vec<&Artifact> {
    use std::collections::{HashMap, VecDeque};

    let index: HashMap<&str, usize> = artifacts
        .iter()
        .enumerate()
        .map(|(i, a)| (a.id.as_str(), i))
        .collect();

    let mut in_degree = vec![0usize; artifacts.len()];
    let mut dependents: Vec<Vec<usize>> = vec![vec![]; artifacts.len()];

    for (i, a) in artifacts.iter().enumerate() {
        for req in &a.requires {
            if let Some(&j) = index.get(req.as_str()) {
                dependents[j].push(i);
                in_degree[i] += 1;
            }
        }
    }

    let mut queue: VecDeque<usize> = in_degree
        .iter()
        .enumerate()
        .filter(|(_, d)| **d == 0)
        .map(|(i, _)| i)
        .collect();

    let mut result = Vec::new();
    while let Some(i) = queue.pop_front() {
        result.push(&artifacts[i]);
        for &j in &dependents[i] {
            in_degree[j] -= 1;
            if in_degree[j] == 0 {
                queue.push_back(j);
            }
        }
    }

    result
}

/// Parse the number of `[x]` and `[ ]` checkboxes in a tasks.md file.
pub fn parse_tasks_progress(path: &Path) -> TasksProgress {
    let content = std::fs::read_to_string(path).unwrap_or_default();
    let total = content.matches("[ ]").count()
        + content.matches("[x]").count()
        + content.matches("[X]").count();
    let done = content.matches("[x]").count() + content.matches("[X]").count();
    TasksProgress { total, done }
}

/// Detect if design-review.md ends with the `DESIGN-REVIEW: PASS` marker.
pub fn detect_design_review_pass(path: &Path) -> bool {
    final_marker(path, "DESIGN-REVIEW: PASS")
}

/// Detect if review.md ends with the `REVIEW: PASS` marker.
pub fn detect_review_pass(path: &Path) -> bool {
    final_marker(path, "REVIEW: PASS")
}

/// Detect if arc42.md (the change-level marker) ends with `STATUS: DONE`.
pub fn detect_arc42_done(path: &Path) -> bool {
    final_marker(path, "STATUS: DONE")
}

/// A sign-off marker counts only when it is the last non-empty line outside
/// fenced code blocks and HTML comments. A template example or a quoted guide
/// must never satisfy the gate.
fn final_marker(path: &Path, marker: &str) -> bool {
    let content = std::fs::read_to_string(path).unwrap_or_default();
    let content = actual_markdown(&content);
    if marker == "REVIEW: PASS"
        && actual_entries(&content, "VERDICT:")
            .iter()
            .any(|v| v != "PASS")
    {
        return false;
    }
    let key = marker.split_once(':').unwrap().0;
    if actual_entries(&content, &format!("{key}:"))
        .iter()
        .any(|value| format!("{key}: {value}") != marker)
    {
        return false;
    }
    content
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .is_some_and(|line| normalize_marker(line) == marker)
}

pub(crate) fn normalize_marker(line: &str) -> &str {
    line.trim().trim_matches(['*', '_', '`']).trim()
}

pub(crate) fn actual_markdown(content: &str) -> String {
    strip_fenced_blocks(&strip_html_comments(content))
}

pub(crate) fn actual_entries(content: &str, key: &str) -> Vec<String> {
    actual_markdown(content)
        .lines()
        .filter_map(|line| {
            normalize_marker(line)
                .strip_prefix(key)
                .map(|v| v.trim().to_owned())
        })
        .collect()
}

pub(crate) fn strip_fenced_blocks(content: &str) -> String {
    let mut out = String::new();
    let mut in_fence = false;
    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn strip_html_comments(content: &str) -> String {
    let mut out = String::new();
    let mut rest = content;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find("-->") else {
            return out;
        };
        rest = &rest[start + end + 3..];
    }
    out.push_str(rest);
    out
}

/// Per-change skip file name (one artifact-id per line).
pub const SKIP_FILE: &str = ".givn-skip";

/// Check whether an artifact id is listed in the change's `.givn-skip` file.
pub fn is_skipped(artifact_id: &str, change_dir: &Path) -> bool {
    let skip_path = change_dir.join(SKIP_FILE);
    if let Ok(content) = std::fs::read_to_string(&skip_path) {
        content
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .any(|id| id == artifact_id)
    } else {
        false
    }
}

/// Validate that a change id is valid kebab-case.
pub(crate) fn validate_id(id: &str) -> Result<()> {
    use anyhow::bail;
    if id.is_empty() {
        bail!("change id must not be empty");
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        bail!("change id must be kebab-case (lowercase letters, digits, hyphens): '{id}'");
    }
    if id.starts_with('-') || id.ends_with('-') {
        bail!("change id must not start or end with a hyphen: '{id}'");
    }
    Ok(())
}

/// Validate a change id and resolve to the change directory path.
pub(crate) fn resolve_change_dir(project_root: &Path, id: &str) -> Result<PathBuf> {
    validate_id(id)?;
    Ok(project_root.join("givn/changes").join(id))
}

/// Derive the change directory from a features_path.
/// If features_path looks like `givn/changes/<id>/specs`, returns `<project>/givn/changes/<id>`.
/// Otherwise returns None.
pub(crate) fn find_change_dir(features_path: &str) -> Option<PathBuf> {
    let p = Path::new(features_path);
    let components: Vec<_> = p.components().collect();
    let n = components.len();
    for i in (1..n).rev() {
        if components[i].as_os_str() == "specs"
            && i >= 2
            && components[i - 2].as_os_str() == "changes"
        {
            let mut change_dir = PathBuf::new();
            for c in &components[..i] {
                change_dir.push(c);
            }
            return Some(change_dir);
        }
    }
    None
}

/// Find all active changes under `givn/changes/`, manifest-aware.
pub fn list_changes(project_root: &Path, manifest: &Manifest) -> Vec<ChangeState> {
    let changes_dir = project_root.join("givn/changes");
    let mut changes = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&changes_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                changes.push(ChangeState::from_manifest(&path, manifest));
            }
        }
    }
    changes.sort_by(|a, b| a.id.cmp(&b.id));
    changes
}

/// Find all archived changes under `givn/archive/`.
pub fn list_archived(project_root: &Path) -> Vec<String> {
    let archive_dir = project_root.join("givn/archive");
    let mut ids = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&archive_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir()
                && let Some(name) = path.file_name().and_then(|n| n.to_str())
            {
                ids.push(name.to_string());
            }
        }
    }
    ids.sort();
    ids
}

/// Find archived changes that are unproven candidates (a pending receipt).
pub fn list_unproven_archives(project_root: &Path) -> Vec<String> {
    list_archived(project_root)
        .into_iter()
        .filter(|id| {
            matches!(
                crate::proof::read_status(project_root, id),
                crate::proof::ArchiveProof::Pending | crate::proof::ArchiveProof::PendingWithActive
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn proof_inspection_does_not_turn_missing_or_unavailable_evidence_green() {
        let root = tempfile::TempDir::new().unwrap();
        let manifest = crate::config::manifest::Manifest::load_embedded().unwrap();
        assert_eq!(
            super::inspect_verification(root.path(), &manifest, &[]),
            ChangedScenarioVerification::Missing
        );
        let pending = vec![ArtifactState {
            id: "tasks".to_string(),
            status: ArtifactStatus::Pending,
            optional: false,
            gates_archive: true,
            tasks_progress: None,
        }];
        assert_eq!(
            super::inspect_verification(root.path(), &manifest, &pending),
            ChangedScenarioVerification::Pending
        );
        std::fs::write(root.path().join("proposal.md"), "Behavior change: none").unwrap();
        std::fs::write(root.path().join(".givn-skip"), "specs").unwrap();
        assert_eq!(
            super::inspect_verification(root.path(), &manifest, &pending),
            ChangedScenarioVerification::NotApplicable
        );
    }

    #[test]
    fn actual_signoff_rejects_prose_and_conflicts() {
        let root = tempfile::TempDir::new().unwrap();
        let path = root.path().join("review.md");
        for text in [
            "This is not REVIEW: PASS",
            "REVIEW: FAIL\nREVIEW: PASS",
            "VERDICT: FAIL\nREVIEW: PASS",
        ] {
            std::fs::write(&path, text).unwrap();
            assert!(!super::detect_review_pass(&path), "{text}");
        }
        std::fs::write(
            &path,
            "<!-- REVIEW: FAIL -->\n~~~md\nREVIEW: FAIL\n~~~\n**REVIEW: PASS**",
        )
        .unwrap();
        assert!(super::detect_review_pass(&path));
    }
    use super::*;
    use crate::config::manifest::Manifest;

    #[test]
    fn parse_tasks_progress_counts_checkboxes() {
        let content = "- [x] done\n- [ ] pending\n- [x] also done\n";
        let dir = std::env::temp_dir().join("givn_state_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("tasks.md");
        std::fs::write(&path, content).unwrap();

        let progress = parse_tasks_progress(&path);
        assert_eq!(progress.total, 3);
        assert_eq!(progress.done, 2);
        assert!(!progress.is_complete());
    }

    #[test]
    fn detect_review_pass_finds_marker() {
        let dir = std::env::temp_dir().join("givn_state_test2");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("review.md");

        std::fs::write(&path, "Some content\n\n**REVIEW: PASS**\n").unwrap();
        assert!(detect_review_pass(&path));

        std::fs::write(&path, "Some content\n\n**REVIEW: FAIL**\n").unwrap();
        assert!(!detect_review_pass(&path));
    }

    #[test]
    fn a_fenced_marker_does_not_satisfy_the_gate() {
        let dir = std::env::temp_dir().join("givn_state_marker_fence");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("review.md");
        std::fs::write(
            &path,
            "## Sign-off\n\n```text\nREVIEW: PASS\n```\n\nREVIEW: FAIL\n",
        )
        .unwrap();
        assert!(!detect_review_pass(&path));
    }

    #[test]
    fn a_marker_before_trailing_text_does_not_satisfy_the_gate() {
        let dir = std::env::temp_dir().join("givn_state_marker_trailing");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("review.md");
        std::fs::write(&path, "REVIEW: PASS\n\nFollow-up notes.\n").unwrap();
        assert!(!detect_review_pass(&path));
    }

    #[test]
    fn a_trailing_html_comment_does_not_hide_the_marker() {
        let dir = std::env::temp_dir().join("givn_state_marker_comment");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("review.md");
        std::fs::write(
            &path,
            "## Sign-off\n\n**REVIEW: PASS** <!-- change to FAIL if needed -->\n",
        )
        .unwrap();
        assert!(detect_review_pass(&path));
    }

    #[test]
    fn detect_design_review_pass_finds_marker() {
        let dir = std::env::temp_dir().join("givn_state_dr_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("design-review.md");

        std::fs::write(&path, "Some content\n\n**DESIGN-REVIEW: PASS**\n").unwrap();
        assert!(detect_design_review_pass(&path));

        std::fs::write(&path, "Some content\n\n**DESIGN-REVIEW: FAIL**\n").unwrap();
        assert!(!detect_design_review_pass(&path));
    }

    #[test]
    fn topological_sort_respects_requires() {
        let manifest = Manifest::load_embedded().unwrap();
        let sorted = topological_sort(&manifest.artifacts);
        let ids: Vec<&str> = sorted.iter().map(|a| a.id.as_str()).collect();
        let pos = |id: &str| ids.iter().position(|&x| x == id).unwrap();
        assert!(pos("proposal") < pos("specs"));
        assert!(pos("specs") < pos("design"));
        assert!(pos("design") < pos("design-review"));
        assert!(pos("design-review") < pos("tasks"));
        assert!(pos("tasks") < pos("review"));
    }

    #[test]
    fn next_required_returns_first_pending() {
        let manifest = Manifest::load_embedded().unwrap();
        let dir = std::env::temp_dir().join("givn_state_test3");
        std::fs::create_dir_all(&dir).unwrap();
        // Write only proposal.md.
        std::fs::write(dir.join("proposal.md"), "# Proposal").unwrap();

        let state = ChangeState::from_manifest(&dir, &manifest);
        let next = state.next_required().unwrap();
        assert_eq!(next.id, "specs");
    }

    #[test]
    fn detect_arc42_done_finds_marker() {
        let dir = std::env::temp_dir().join("givn_state_arc42_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("arc42.md");

        std::fs::write(&path, "## Status\n\nSTATUS: DONE\n").unwrap();
        assert!(detect_arc42_done(&path));

        std::fs::write(&path, "## Status\n\nSTATUS: PARTIAL\n").unwrap();
        assert!(!detect_arc42_done(&path));
    }

    #[test]
    fn arc42_addon_artifact_is_required_and_requires_design() {
        use crate::config::overlay::apply;
        let base = Manifest::load_embedded().unwrap();
        let result = apply(base, "addons:\n  arc42: true").unwrap();
        let arc42 = result
            .artifacts
            .iter()
            .find(|a| a.id == "arc42-docs")
            .unwrap();
        assert!(
            !arc42.optional,
            "arc42-docs must be required (not optional)"
        );
        assert!(
            arc42.requires.contains(&"design".to_string()),
            "arc42-docs must require design"
        );
        assert_eq!(arc42.generates, vec!["arc42.md"]);
    }

    #[test]
    fn arc42_addon_gates_archive_when_enabled() {
        use crate::config::overlay::apply;
        let base = Manifest::load_embedded().unwrap();
        let result = apply(base, "addons:\n  arc42: true").unwrap();
        assert!(
            result.apply.requires.contains(&"arc42-docs".to_string()),
            "arc42-docs must gate archive when the arc42 addon is enabled"
        );
    }

    #[test]
    fn arc42_addon_not_in_apply_requires_when_disabled() {
        use crate::config::overlay::apply;
        let base = Manifest::load_embedded().unwrap();
        let result = apply(base, "addons:\n  arc42: false").unwrap();
        assert!(
            !result.apply.requires.contains(&"arc42-docs".to_string()),
            "arc42-docs must not appear in apply.requires when the addon is disabled"
        );
    }

    #[test]
    fn arc42_addon_makes_design_review_require_it() {
        use crate::config::overlay::apply;
        let base = Manifest::load_embedded().unwrap();
        let result = apply(base, "addons:\n  arc42: true").unwrap();
        let design_review = result
            .artifacts
            .iter()
            .find(|a| a.id == "design-review")
            .unwrap();
        assert!(
            design_review.requires.contains(&"arc42-docs".to_string()),
            "design-review must require arc42-docs once the arc42 addon is enabled, so the \
             arc42 document is produced during design and checked in design-review"
        );
    }

    #[test]
    fn is_skipped_reads_skip_file() {
        let dir = std::env::temp_dir().join("givn_state_skip_test");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(SKIP_FILE), "proposal\ndesign\n# comment\n\n").unwrap();

        assert!(is_skipped("proposal", &dir));
        assert!(is_skipped("design", &dir));
        assert!(!is_skipped("tasks", &dir));
        assert!(!is_skipped("review", &dir));
    }

    #[test]
    fn is_skipped_returns_false_when_no_skip_file() {
        let dir = std::env::temp_dir().join("givn_state_skip_test2");
        std::fs::create_dir_all(&dir).unwrap();
        // No .givn-skip file.
        assert!(!is_skipped("proposal", &dir));
    }

    #[test]
    fn skipped_artifact_is_not_next_required() {
        let manifest = Manifest::load_embedded().unwrap();
        let dir = std::env::temp_dir().join("givn_state_skip_next_test");
        std::fs::create_dir_all(&dir).unwrap();
        // Skip proposal — no proposal.md, no specs, no design.
        std::fs::write(dir.join(SKIP_FILE), "proposal\n").unwrap();

        let state = ChangeState::from_manifest(&dir, &manifest);
        // proposal is skipped, so next_required should skip it and return specs.
        let next = state.next_required().unwrap();
        assert_eq!(next.id, "specs");
        // proposal itself should be Skipped.
        let proposal = state.artifacts.iter().find(|a| a.id == "proposal").unwrap();
        assert_eq!(proposal.status, ArtifactStatus::Skipped);
    }

    #[test]
    fn all_required_done_treats_skipped_as_satisfied() {
        let manifest = Manifest::load_embedded().unwrap();
        let dir = std::env::temp_dir().join("givn_state_skip_all_test");
        std::fs::create_dir_all(&dir).unwrap();
        // Skip everything except tasks and review.
        std::fs::write(dir.join(SKIP_FILE), "proposal\ndesign\ndesign-review\n").unwrap();
        // Write tasks.md (complete) and review.md (PASS).
        std::fs::write(dir.join("tasks.md"), "- [x] done\n").unwrap();
        std::fs::write(dir.join("review.md"), "REVIEW: PASS\n").unwrap();
        // Also need specs to exist for the specs artifact to be Done.
        std::fs::create_dir_all(dir.join("specs/cap")).unwrap();
        std::fs::write(
            dir.join("specs/cap/cap.feature"),
            "@givn.delta @cap\nFeature: cap\n  Scenario: s\n    Given x\n",
        )
        .unwrap();

        let state = ChangeState::from_manifest(&dir, &manifest);
        assert!(
            state.all_required_done(),
            "all required should be done or skipped"
        );
    }

    #[test]
    fn pending_with_active_is_listed_as_unproven() {
        let root = tempfile::TempDir::new().unwrap();
        let id = "demo";
        let active = root.path().join("givn/changes/demo");
        let archive = root.path().join("givn/archive/demo");
        std::fs::create_dir_all(&active).unwrap();
        std::fs::create_dir_all(&archive).unwrap();
        std::fs::write(active.join("proposal.md"), "# proposal\n").unwrap();
        std::fs::write(archive.join("proposal.md"), "# proposal\n").unwrap();
        std::fs::write(
            archive.join("verification.json"),
            r#"{"schema":1,"change":"demo","status":"pending"}"#,
        )
        .unwrap();
        assert_eq!(list_unproven_archives(root.path()), vec![id.to_string()]);
    }
}
