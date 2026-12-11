//! Archive proof: provenance, the runner-result contract, and the
//! verification receipt.
//!
//! `verification.json` is the durable record of an archive's state. Pending
//! receipts are committed with the candidate; proven receipts are committed
//! as the evidence-only finalization after every test level passed.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Versioned scope of the tested-content digest and documentation allowlist.
pub const CONTENT_SCOPE: &str = "change-proof/v1";

/// File name of the verification receipt inside `givn/archive/<id>/`.
pub const RECEIPT_FILE: &str = "verification.json";
/// Directory (relative to the archive directory) holding raw test-level results.
pub const RESULTS_DIR: &str = "results";
/// Receipt status before every test level passed.
pub const STATUS_PENDING: &str = "pending";
/// Receipt status after every test level passed.
pub const STATUS_PROVEN: &str = "proven";
/// Test level covering the non-`@e2e` suite.
pub const TEST_LEVEL_NON_E2E: &str = "non_e2e";
/// Test level covering `@e2e` scenarios.
pub const TEST_LEVEL_E2E: &str = "e2e";
/// The value older receipts recorded for the non-`@e2e` test level.
const TEST_LEVEL_NON_E2E_LEGACY: &str = "regular";

/// Normalize a test-level key read from an older receipt.
fn normalize_test_level_key(test_level: String) -> String {
    if test_level == TEST_LEVEL_NON_E2E_LEGACY {
        TEST_LEVEL_NON_E2E.to_string()
    } else {
        test_level
    }
}

/// Rename the legacy `regular` key to `non_e2e` while keeping the first value
/// when a receipt carries both names.
fn normalize_test_levels<T>(test_levels: BTreeMap<String, T>) -> BTreeMap<String, T> {
    let mut normalized = BTreeMap::new();
    for (test_level, value) in test_levels {
        normalized
            .entry(normalize_test_level_key(test_level))
            .or_insert(value);
    }
    normalized
}

fn deserialize_test_levels<'de, D>(
    deserializer: D,
) -> std::result::Result<BTreeMap<String, TestLevelOutcome>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let test_levels = BTreeMap::<String, TestLevelOutcome>::deserialize(deserializer)?;
    Ok(normalize_test_levels(test_levels))
}

fn deserialize_test_level_evidence<'de, D>(
    deserializer: D,
) -> std::result::Result<BTreeMap<String, TestLevelEvidence>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let evidence = BTreeMap::<String, TestLevelEvidence>::deserialize(deserializer)?;
    Ok(normalize_test_levels(evidence))
}

/// Archive provenance derived from the receipt file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveProof {
    /// No archive directory exists.
    None,
    /// An archive directory without a receipt (pre-receipt publication).
    Legacy,
    /// A committed candidate that has not passed verification.
    Pending,
    /// An interrupted transition left an identical active change beside the
    /// pending candidate. The active duplicate is safe to remove.
    PendingWithActive,
    /// A verified and finalized archive.
    Proven,
    /// The archive state cannot be trusted. `both_dirs` tells the caller
    /// whether the active and archive directories both exist;
    /// `pending_conflict` tells it whether both exist with a pending receipt
    /// whose active artifacts do not match the candidate.
    Corrupt {
        both_dirs: bool,
        pending_conflict: bool,
    },
}

/// Read the archive receipt, if it exists and parses.
pub fn read_receipt(archive_dir: &Path) -> Option<Receipt> {
    let text = std::fs::read_to_string(archive_dir.join(RECEIPT_FILE)).ok()?;
    serde_json::from_str(&text).ok()
}

/// Classify an archive by its receipt and, for a both-directory state, by
/// whether the active change's artifacts match the pending candidate.
pub fn read_status(project_root: &Path, id: &str) -> ArchiveProof {
    let active = project_root.join("givn/changes").join(id);
    let archive = project_root.join("givn/archive").join(id);
    if active.exists() && archive.exists() {
        return match read_receipt(&archive) {
            Some(receipt) if receipt.status == STATUS_PENDING => {
                if candidate_matches_active(project_root, id) {
                    ArchiveProof::PendingWithActive
                } else {
                    ArchiveProof::Corrupt {
                        both_dirs: true,
                        pending_conflict: true,
                    }
                }
            }
            _ => ArchiveProof::Corrupt {
                both_dirs: true,
                pending_conflict: false,
            },
        };
    }
    if !archive.exists() {
        return ArchiveProof::None;
    }
    match read_receipt(&archive) {
        Some(receipt) if receipt.status == STATUS_PENDING => ArchiveProof::Pending,
        Some(receipt) if receipt.status == STATUS_PROVEN => ArchiveProof::Proven,
        None if !archive.join(RECEIPT_FILE).exists() => ArchiveProof::Legacy,
        _ => ArchiveProof::Corrupt {
            both_dirs: false,
            pending_conflict: false,
        },
    }
}

/// Whether every active artifact exists byte-identically in the pending
/// archive candidate. Evidence paths are outputs and are ignored on both
/// sides; archive-only artifacts are allowed because the candidate is
/// authoritative and may carry evidence the active copy lost.
pub fn candidate_matches_active(project_root: &Path, id: &str) -> bool {
    let active = project_root.join("givn/changes").join(id);
    let archive = project_root.join("givn/archive").join(id);
    let mut stack = vec![(active.clone(), String::new())];
    while let Some((dir, prefix)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return false;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let relative = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            if path.is_dir() {
                stack.push((path, relative));
                continue;
            }
            if is_candidate_evidence(&relative) {
                continue;
            }
            let counterpart = archive.join(&relative);
            let (Ok(left), Ok(right)) = (std::fs::read(&path), std::fs::read(&counterpart)) else {
                return false;
            };
            if left != right {
                return false;
            }
        }
    }
    true
}

fn is_candidate_evidence(relative: &str) -> bool {
    relative == RECEIPT_FILE
        || relative.starts_with("results/")
        || relative.starts_with("evidence/")
        || relative.starts_with("verification/")
}

/// A verification receipt (`verification.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Receipt {
    pub schema: u32,
    pub change: String,
    pub status: String,
    #[serde(default, alias = "candidate_commit")]
    pub candidate_revision: Option<String>,
    #[serde(default, alias = "tested_commit")]
    pub tested_revision: Option<String>,
    #[serde(
        default,
        alias = "scopes",
        deserialize_with = "deserialize_test_levels"
    )]
    pub test_levels: BTreeMap<String, TestLevelOutcome>,
    #[serde(default)]
    pub coverage: Option<CoverageOutcome>,
    #[serde(
        default,
        alias = "scope_evidence",
        deserialize_with = "deserialize_test_level_evidence"
    )]
    pub test_level_evidence: BTreeMap<String, TestLevelEvidence>,
    #[serde(default)]
    pub coverage_inputs: Option<VerificationInputs>,
    #[serde(default)]
    pub merge_completed: bool,
    #[serde(default)]
    pub merged_deltas: Vec<String>,
    #[serde(default)]
    pub merge_in_progress: Option<String>,
    #[serde(default)]
    pub merge_plan: Vec<String>,
    #[serde(default)]
    pub merge_targets: BTreeMap<String, String>,
    #[serde(default)]
    pub started_at_unix: Option<u64>,
    #[serde(default)]
    pub finished_at_unix: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestLevelEvidence {
    pub inputs: VerificationInputs,
    pub result_digest: String,
}

impl Receipt {
    pub fn record_test_level(
        archive_dir: &Path,
        test_level: &str,
        outcome: TestLevelOutcome,
        inputs: VerificationInputs,
        result_path: &Path,
    ) -> Result<()> {
        let mut receipt = read_receipt(archive_dir).context("archive receipt missing")?;
        let result_digest = digest_text(&std::fs::read_to_string(result_path)?);
        receipt.test_levels.insert(test_level.to_owned(), outcome);
        receipt.test_level_evidence.insert(
            test_level.to_owned(),
            TestLevelEvidence {
                inputs,
                result_digest,
            },
        );
        write_receipt(archive_dir, &receipt)
    }

    pub fn reusable_test_level(
        &self,
        test_level: &str,
        inputs: &VerificationInputs,
        result_path: &Path,
    ) -> bool {
        let Some(evidence) = self.test_level_evidence.get(test_level) else {
            return false;
        };
        self.test_levels
            .get(test_level)
            .is_some_and(|outcome| outcome.status == "passed")
            && evidence.inputs.reusable_for(inputs)
            && std::fs::read_to_string(result_path)
                .is_ok_and(|text| digest_text(&text) == evidence.result_digest)
            && RunnerResult::read(result_path).is_ok()
    }

    pub fn record_coverage(
        archive_dir: &Path,
        outcome: CoverageOutcome,
        inputs: VerificationInputs,
    ) -> Result<()> {
        let mut receipt = read_receipt(archive_dir).context("archive receipt missing")?;
        receipt.coverage = Some(outcome);
        receipt.coverage_inputs = Some(inputs);
        write_receipt(archive_dir, &receipt)
    }

    pub fn resume_pending(archive_dir: &Path) -> Result<()> {
        let mut receipt = read_receipt(archive_dir).context("archive receipt missing")?;
        receipt.status = STATUS_PENDING.to_owned();
        write_receipt(archive_dir, &receipt)
    }
    /// Write the pending receipt committed with the candidate. It cannot name
    /// the candidate revision's own identifier, so both revision fields stay unset.
    #[cfg(test)]
    pub fn write_pending(archive_dir: &Path, change: &str, started_at_unix: u64) -> Result<()> {
        Self::write_pending_progress(
            archive_dir,
            change,
            started_at_unix,
            false,
            Vec::new(),
            None,
            Vec::new(),
            BTreeMap::new(),
        )
    }

    /// Write a pending receipt that carries the merge-progress state.
    #[allow(clippy::too_many_arguments)]
    pub fn write_pending_progress(
        archive_dir: &Path,
        change: &str,
        started_at_unix: u64,
        merge_completed: bool,
        merged_deltas: Vec<String>,
        merge_in_progress: Option<String>,
        merge_plan: Vec<String>,
        merge_targets: BTreeMap<String, String>,
    ) -> Result<()> {
        let receipt = Self {
            schema: 4,
            change: change.to_string(),
            status: STATUS_PENDING.to_string(),
            merge_completed,
            merged_deltas,
            merge_in_progress,
            merge_plan,
            merge_targets,
            candidate_revision: None,
            tested_revision: None,
            test_levels: BTreeMap::new(),
            coverage: None,
            test_level_evidence: BTreeMap::new(),
            coverage_inputs: None,
            started_at_unix: Some(started_at_unix),
            finished_at_unix: None,
        };
        write_receipt(archive_dir, &receipt)
    }

    /// Write the proven receipt. Callers must have already passed both
    /// finalization guards so a false `proven` state can never be written.
    #[allow(clippy::too_many_arguments)]
    pub fn write_proven(
        archive_dir: &Path,
        change: &str,
        tested_revision: &str,
        test_levels: BTreeMap<String, TestLevelOutcome>,
        coverage: Option<CoverageOutcome>,
        started_at_unix: u64,
        finished_at_unix: u64,
    ) -> Result<()> {
        let receipt = Self {
            schema: 4,
            change: change.to_string(),
            status: STATUS_PROVEN.to_string(),
            merge_completed: true,
            merged_deltas: Vec::new(),
            merge_in_progress: None,
            merge_plan: Vec::new(),
            merge_targets: BTreeMap::new(),
            candidate_revision: Some(tested_revision.to_string()),
            tested_revision: Some(tested_revision.to_string()),
            test_levels,
            coverage,
            test_level_evidence: read_receipt(archive_dir)
                .map(|r| r.test_level_evidence)
                .unwrap_or_default(),
            coverage_inputs: read_receipt(archive_dir).and_then(|r| r.coverage_inputs),
            started_at_unix: Some(started_at_unix),
            finished_at_unix: Some(finished_at_unix),
        };
        write_receipt(archive_dir, &receipt)
    }

    /// Mark the delta file currently being applied. The receipt update is
    /// written before the permanent spec so a crash leaves a retry marker.
    pub fn mark_merge_started(archive_dir: &Path, relative: &str) -> Result<()> {
        let mut receipt = read_receipt(archive_dir).ok_or_else(|| {
            anyhow::anyhow!(
                "archive blocked: pending receipt missing at {}",
                archive_dir.join(RECEIPT_FILE).display()
            )
        })?;
        if receipt.status != STATUS_PENDING {
            bail!("archive blocked: the archive receipt is not pending");
        }
        receipt.merge_in_progress = Some(relative.to_string());
        write_receipt(archive_dir, &receipt)
    }

    /// Record a completed delta file and clear the in-progress marker.
    pub fn mark_merge_file_done(archive_dir: &Path, relative: &str) -> Result<()> {
        let mut receipt = read_receipt(archive_dir).ok_or_else(|| {
            anyhow::anyhow!(
                "archive blocked: pending receipt missing at {}",
                archive_dir.join(RECEIPT_FILE).display()
            )
        })?;
        if !receipt.merged_deltas.iter().any(|entry| entry == relative) {
            receipt.merged_deltas.push(relative.to_string());
        }
        receipt.merge_in_progress = None;
        write_receipt(archive_dir, &receipt)
    }

    /// Mark the delta merge complete.
    pub fn mark_merge_completed(archive_dir: &Path) -> Result<()> {
        let mut receipt = read_receipt(archive_dir).ok_or_else(|| {
            anyhow::anyhow!(
                "archive blocked: pending receipt missing at {}",
                archive_dir.join(RECEIPT_FILE).display()
            )
        })?;
        receipt.merge_completed = true;
        receipt.merge_in_progress = None;
        write_receipt(archive_dir, &receipt)
    }
}

fn write_receipt(archive_dir: &Path, receipt: &Receipt) -> Result<()> {
    std::fs::create_dir_all(archive_dir)
        .with_context(|| format!("create archive directory {}", archive_dir.display()))?;
    let path = archive_dir.join(RECEIPT_FILE);
    let temporary = archive_dir.join(format!(".{RECEIPT_FILE}.givn-tmp"));
    let json = serde_json::to_string_pretty(receipt)?;
    std::fs::write(&temporary, format!("{json}\n"))
        .with_context(|| format!("write verification receipt {}", temporary.display()))?;
    std::fs::rename(&temporary, &path)
        .with_context(|| format!("publish verification receipt {}", path.display()))
}

/// The outcome of one test level.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestLevelOutcome {
    /// `passed` or `not_applicable`.
    pub status: String,
    #[serde(default)]
    pub total: u64,
    #[serde(default)]
    pub passed: u64,
    #[serde(default)]
    pub failed: u64,
    #[serde(default)]
    pub skipped: u64,
    #[serde(default)]
    pub seconds: f64,
}

impl TestLevelOutcome {
    pub fn passed(result: &RunnerResult, seconds: f64) -> Self {
        Self {
            status: "passed".to_string(),
            total: result.total,
            passed: result.passed,
            failed: result.failed,
            skipped: result.skipped,
            seconds,
        }
    }

    pub fn not_applicable() -> Self {
        Self {
            status: "not_applicable".to_string(),
            ..Self::default()
        }
    }
}

impl Default for TestLevelOutcome {
    fn default() -> Self {
        Self {
            status: String::new(),
            total: 0,
            passed: 0,
            failed: 0,
            skipped: 0,
            seconds: 0.0,
        }
    }
}

/// The coverage outcome recorded by a proven receipt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageOutcome {
    pub status: String,
    pub line_covered: u64,
    pub line_valid: u64,
    pub line_percent: u64,
}

impl CoverageOutcome {
    pub fn passed(report: &crate::cobertura::CoberturaReport) -> Self {
        let percent = (report.lines_covered * 100)
            .checked_div(report.lines_valid)
            .unwrap_or(0);
        Self {
            status: "passed".to_string(),
            line_covered: report.lines_covered,
            line_valid: report.lines_valid,
            line_percent: percent,
        }
    }
}

/// The machine-readable result a verification runner writes.
///
/// The contract is four counts. Unknown fields (for example the `scope` an
/// older runner wrote) are ignored.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunnerResult {
    pub total: u64,
    pub passed: u64,
    pub failed: u64,
    pub skipped: u64,
}

impl RunnerResult {
    /// Read and validate a runner result. Every failure is fail-closed and
    /// names the offending file.
    pub fn read(path: &Path) -> Result<Self> {
        Self::read_counts(path, "verification")
    }

    /// Read a runner result under a caller-provided label.
    pub fn read_counts(path: &Path, label: &str) -> Result<Self> {
        if !path.exists() {
            bail!(
                "verification blocked: {label} produced no runner result at {}",
                path.display()
            );
        }
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("read runner result {}", path.display()))?;
        let result: Self = serde_json::from_str(&text).map_err(|error| {
            anyhow::anyhow!(
                "verification blocked: {label} runner result at {} is malformed: {error}",
                path.display()
            )
        })?;
        if result.total == 0 {
            bail!("verification blocked: {label} runner result declares zero scenarios");
        }
        if result.failed != 0 {
            bail!(
                "verification blocked: {label} runner result reports {} failed {}",
                result.failed,
                if result.failed == 1 { "test" } else { "tests" }
            );
        }
        if result.skipped != 0 {
            bail!(
                "verification blocked: {label} runner result reports {} skipped {}",
                result.skipped,
                if result.skipped == 1 { "test" } else { "tests" }
            );
        }
        if result.passed + result.failed + result.skipped != result.total {
            bail!(
                "verification blocked: {label} runner result counts do not reconcile \
                 (passed {} + failed {} + skipped {} != total {})",
                result.passed,
                result.failed,
                result.skipped,
                result.total
            );
        }
        Ok(result)
    }
}

/// The retained component corpus evidence an adopted rebuild binds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeComponentEvidence {
    /// The corpus the run executed, relative to the project root.
    pub features_path: String,
    pub features_digest: String,
    pub result: RunnerResult,
}

/// One executed delta test level and the wall-clock seconds it took.
#[derive(Debug, Clone)]
pub struct ChangeTestLevelResult {
    pub result: RunnerResult,
    pub seconds: f64,
}

/// The verification outcome a change-scoped run records in its receipt.
#[derive(Debug, Clone, Default)]
pub struct ChangeVerification {
    /// The non-`@e2e` delta run; `None` records `not_applicable`.
    pub non_e2e: Option<ChangeTestLevelResult>,
    /// The `@e2e` delta run; `None` records `not_applicable`.
    pub e2e: Option<ChangeTestLevelResult>,
    /// The retained component corpus when an adopted rebuild requires it.
    pub component: Option<ChangeComponentEvidence>,
}

/// The receipt `givn check tasks` writes after a green change-scoped run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeReceipt {
    pub schema: u32,
    pub change: String,
    pub status: String,
    pub head: String,
    #[serde(default)]
    pub features_path: String,
    #[serde(default)]
    pub features_digest: String,
    #[serde(default)]
    pub command_digest: String,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub tested_content_digest: Option<String>,
    #[serde(default)]
    pub content_scope: Option<String>,
    #[serde(default)]
    pub runner_exit: i32,
    #[serde(default)]
    pub result: RunnerResult,
    /// Per-test-level outcomes. Schema 3 and later record both test levels,
    /// including `not_applicable`; an older schema keeps this map empty.
    #[serde(
        default,
        alias = "scopes",
        deserialize_with = "deserialize_test_levels"
    )]
    pub test_levels: BTreeMap<String, TestLevelOutcome>,
    #[serde(
        default,
        alias = "scope_evidence",
        deserialize_with = "deserialize_test_level_evidence"
    )]
    pub test_level_evidence: BTreeMap<String, TestLevelEvidence>,
    /// The retained component corpus when an adopted rebuild requires it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<ChangeComponentEvidence>,
    pub finished_at_unix: u64,
}

/// The shared freshness result used by review and archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProofStatus {
    Current,
    DocumentationOnly {
        tested_revision: String,
        current_revision: String,
    },
    Stale(Vec<StaleReason>),
}

/// One independently checkable reason a change verification receipt is stale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaleReason {
    NotGreen,
    FeaturesChanged {
        receipt: String,
        current: String,
    },
    CommandChanged {
        receipt: String,
        current: String,
    },
    TestedContentChanged {
        receipt: String,
        current: String,
    },
    TestedRevisionUnavailable {
        tested_revision: String,
    },
    EvidenceRevisionMismatch {
        test_level: String,
        head: String,
        evidence: String,
    },
    LegacyReceiptWithoutContentBinding {
        tested_revision: String,
    },
    UnsupportedContentScope {
        scope: String,
    },
    UnsupportedReceiptSchema {
        schema: u32,
    },
    TestLevelMissing {
        test_level: String,
    },
    TestLevelNotGreen {
        test_level: String,
    },
    TestLevelEvidenceMissing {
        test_level: String,
    },
    TestLevelResultChanged {
        test_level: String,
    },
    ComponentEvidenceMissing,
    ComponentEvidenceNotGreen,
    ComponentEvidenceCountMismatch {
        executed: usize,
        declared: usize,
    },
    ComponentCorpusChanged {
        receipt: String,
        current: String,
    },
}

impl StaleReason {
    pub fn render(&self) -> String {
        match self {
            Self::NotGreen => {
                "the receipt does not record a green run with at least one scenario".to_string()
            }
            Self::FeaturesChanged { receipt, current } => {
                format!("delta features changed: receipt {receipt}, current {current}")
            }
            Self::CommandChanged { receipt, current } => {
                format!("verify command changed: receipt {receipt}, current {current}")
            }
            Self::TestedContentChanged { receipt, current } => {
                format!("tested content changed: receipt {receipt}, current {current}")
            }
            Self::TestedRevisionUnavailable { tested_revision } => format!(
                "the tested revision {tested_revision} is not available from the current revision"
            ),
            Self::EvidenceRevisionMismatch {
                test_level,
                head,
                evidence,
            } => format!(
                "the {test_level} test level evidence was captured at revision {evidence}, not at the receipt's tested revision {head}; run `givn check tasks` once"
            ),
            Self::LegacyReceiptWithoutContentBinding { tested_revision } => format!(
                "the receipt is a legacy receipt without tested-content binding (tested revision {tested_revision}); run `givn check tasks` once"
            ),
            Self::UnsupportedContentScope { scope } => {
                format!("unsupported receipt content scope '{scope}'")
            }
            Self::UnsupportedReceiptSchema { schema } => {
                format!("unsupported change verification receipt schema {schema}")
            }
            Self::TestLevelMissing { test_level } => format!(
                "the receipt records no applicable {test_level} test level; run `givn check tasks`"
            ),
            Self::TestLevelNotGreen { test_level } => {
                format!("the {test_level} test level is not green")
            }
            Self::TestLevelEvidenceMissing { test_level } => {
                format!("the receipt records no {test_level} test level evidence")
            }
            Self::TestLevelResultChanged { test_level } => {
                format!("the {test_level} runner result is missing or changed from the receipt")
            }
            Self::ComponentEvidenceMissing => {
                "the receipt records no component corpus result for an \
                 adopted rebuild; run `givn check tasks` once"
                    .to_string()
            }
            Self::ComponentEvidenceNotGreen => {
                "the component corpus result is not green".to_string()
            }
            Self::ComponentEvidenceCountMismatch { executed, declared } => format!(
                "the component corpus executed {executed} of {declared} declared execution units"
            ),
            Self::ComponentCorpusChanged { receipt, current } => format!(
                "the retained component corpus changed: receipt {receipt}, current {current}"
            ),
        }
    }
}

/// Path of the change-scoped verification receipt.
pub const CHANGE_RECEIPT_FILE: &str = "verification/tasks-verification.json";
/// Path of the `non_e2e` delta runner result; the file name stays `regular-result.json`.
pub const CHANGE_NON_E2E_RESULT_FILE: &str = "verification/regular-result.json";
/// Path of the `@e2e` delta runner result.
pub const CHANGE_E2E_RESULT_FILE: &str = "verification/e2e-result.json";
/// Path of the retained component corpus result an adopted rebuild writes.
pub const CHANGE_COMPONENT_RESULT_FILE: &str = "verification/component-result.json";
pub fn remove_previous_output(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("remove stale output {}", path.display())),
    }
}

fn no_behavior_change_declared(change_dir: &Path) -> bool {
    let proposal = std::fs::read_to_string(change_dir.join("proposal.md")).unwrap_or_default();
    crate::state::actual_entries(&proposal, "Behavior change:")
        .iter()
        .any(|value| value == "none")
}

pub fn validate_no_behavior_change(change_dir: &Path) -> Result<()> {
    if !no_behavior_change_declared(change_dir) {
        return Ok(());
    }
    if !crate::gherkin::parse::collect_feature_files(&change_dir.join("specs")).is_empty() {
        bail!(
            "executable deltas contradict no behavior change; remove the declaration or delta feature files"
        );
    }
    if !crate::state::is_skipped("specs", change_dir) {
        bail!("Behavior change: none requires an explicit specs skip in .givn-skip");
    }
    Ok(())
}

pub fn change_verification_not_applicable(change_dir: &Path) -> Result<bool> {
    if no_behavior_change_declared(change_dir) {
        return Ok(true);
    }
    if crate::gherkin::parse::collect_feature_files(&change_dir.join("specs")).is_empty() {
        bail!("missing delta specs or explicit Behavior change: none declaration and specs skip");
    }
    Ok(false)
}

/// Whether the change must carry a green verification receipt.
///
/// A change with delta scenarios always does. A `Behavior change: none` change
/// normally does not, except when it is an adopted rebuild whose retained
/// component corpus would otherwise be skipped: `adopt` keeps the rebuilt code,
/// so the retained scenarios must execute. `check tasks`, `check review`,
/// `archive`, and the lifecycle status all read this one predicate.
pub fn change_verification_required(project_root: &Path, change_dir: &Path) -> Result<bool> {
    if !change_verification_not_applicable(change_dir)? {
        return Ok(true);
    }
    Ok(crate::ise::adopt::adopted_component_test_level(project_root, change_dir)?.is_some())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationInputs {
    pub revision: String,
    pub features_digest: String,
    pub command_digest: String,
    pub content_digest: String,
    #[serde(alias = "scope")]
    pub test_level: String,
}

impl VerificationInputs {
    pub fn reusable_for(&self, current: &Self) -> bool {
        self.features_digest == current.features_digest
            && self.command_digest == current.command_digest
            && self.content_digest == current.content_digest
            && self.test_level == current.test_level
    }

    pub fn capture_archive(
        project_root: &Path,
        backend: &crate::scm::Backend,
        change: &str,
        manifest: &crate::config::manifest::Manifest,
        command: &str,
        test_level: &str,
    ) -> Result<Self> {
        let inputs = Self {
            revision: backend.revision()?,
            features_digest: digest_features(&project_root.join(&manifest.verify.features_path))?,
            command_digest: digest_text(command),
            content_digest: digest_content(project_root, backend, change, manifest, true)?,
            test_level: test_level.to_owned(),
        };
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(project_root.join(".git/givn-content-debug.txt"))
        {
            use std::io::Write;
            let _ = writeln!(
                file,
                "=== {} {} {} ===",
                test_level, command, inputs.content_digest
            );
            for entry in backend.content_paths()? {
                if !is_documentation_or_evidence_path(
                    project_root,
                    change,
                    manifest,
                    &entry.path,
                ) {
                    let _ = writeln!(file, "{}", entry.path.display());
                }
            }
        }
        Ok(inputs)
    }

    pub fn capture(
        project_root: &Path,
        backend: &crate::scm::Backend,
        change: &str,
        manifest: &crate::config::manifest::Manifest,
        features: &Path,
        command: &str,
        test_level: &str,
    ) -> Result<Self> {
        Ok(Self {
            revision: backend.revision()?,
            features_digest: digest_features(features)?,
            command_digest: digest_text(command),
            content_digest: digest_tested_content(project_root, backend, change, manifest)?,
            test_level: test_level.to_owned(),
        })
    }

    pub fn ensure_unchanged(&self, after: &Self) -> Result<()> {
        if self != after {
            eprintln!("DEBUG ensure_unchanged before={self:?}");
            eprintln!("DEBUG ensure_unchanged after={after:?}");
            bail!(
                "tested inputs changed during execution — the tested tree changed outside the declared \
                 evidence; no passing verification evidence was issued"
            );
        }
        Ok(())
    }
}

pub fn digest_text(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Digest the selected feature files by sorted relative path and content.
pub fn digest_features(dir: &Path) -> Result<String> {
    let mut files = Vec::new();
    crate::gherkin::parse::collect_feature_files(dir)
        .into_iter()
        .for_each(|path| files.push(path));
    files.sort();
    let mut hasher = Sha256::new();
    for path in files {
        let relative = path.strip_prefix(dir).unwrap_or(&path);
        hasher.update(relative.to_string_lossy().as_bytes());
        hasher.update(b"\0");
        hasher.update(std::fs::read(&path)?);
        hasher.update(b"\0");
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

impl ChangeReceipt {
    /// The number of scenarios the tested execution covered.
    pub fn executed_total(&self) -> u64 {
        let executed: u64 = self.test_levels.values().map(|outcome| outcome.total).sum();
        if executed > 0 {
            executed
        } else {
            self.component
                .as_ref()
                .map_or(self.result.total, |component| component.result.total)
        }
    }

    pub fn read(change_dir: &Path) -> Result<Self> {
        let path = change_dir.join(CHANGE_RECEIPT_FILE);
        let text = std::fs::read_to_string(&path).with_context(|| {
            format!(
                "change verification receipt missing at {}; run `givn check tasks --change <id>`",
                path.display()
            )
        })?;
        serde_json::from_str(&text).with_context(|| {
            format!(
                "change verification receipt at {} is malformed; run `givn check tasks --change <id>`",
                path.display()
            )
        })
    }

    /// The shared review/archive freshness rule. Every independently
    /// checkable stale reason is collected.
    pub fn freshness(
        &self,
        manifest: &crate::config::manifest::Manifest,
        change_dir: &Path,
        backend: &crate::scm::Backend,
        project_root: &Path,
    ) -> Result<ProofStatus> {
        if !matches!(self.schema, 1..=4) {
            return Ok(ProofStatus::Stale(vec![
                StaleReason::UnsupportedReceiptSchema {
                    schema: self.schema,
                },
            ]));
        }

        let current_revision = backend.revision()?;
        let mut reasons = Vec::new();
        let mut documentation_only = false;

        if self.schema >= 3 {
            self.scope_stale_reasons(
                manifest,
                change_dir,
                backend,
                project_root,
                &current_revision,
                &mut reasons,
                &mut documentation_only,
            )?;
        } else {
            let green = self.status == "passed"
                && self.runner_exit == 0
                && self.result.failed == 0
                && self.result.skipped == 0
                && self.result.total > 0
                && self.result.passed == self.result.total
                && self.result.passed + self.result.failed + self.result.skipped
                    == self.result.total;
            if !green {
                reasons.push(StaleReason::NotGreen);
            }

            if self.features_path.is_empty() {
                let current_features = digest_features(&change_dir.join("specs"))?;
                if self.features_digest != current_features {
                    reasons.push(StaleReason::FeaturesChanged {
                        receipt: self.features_digest.clone(),
                        current: current_features,
                    });
                }
            } else {
                let recorded = project_root.join(&self.features_path);
                let current_features = digest_features(&recorded)?;
                if self.features_digest != current_features {
                    reasons.push(StaleReason::FeaturesChanged {
                        receipt: self.features_digest.clone(),
                        current: current_features,
                    });
                }
            }
            let current_command = digest_text(&manifest.verify.command);
            if self.command_digest != current_command {
                reasons.push(StaleReason::CommandChanged {
                    receipt: self.command_digest.clone(),
                    current: current_command,
                });
            }

            match self.schema {
                1 => {
                    if self.head != current_revision {
                        reasons.push(StaleReason::LegacyReceiptWithoutContentBinding {
                            tested_revision: self.head.clone(),
                        });
                    }
                }
                2 => match self.content_scope.as_deref() {
                    Some(scope) if scope != CONTENT_SCOPE => {
                        reasons.push(StaleReason::UnsupportedContentScope {
                            scope: scope.to_string(),
                        });
                    }
                    Some(CONTENT_SCOPE) => match &self.tested_content_digest {
                        None => {
                            if self.head != current_revision {
                                reasons.push(StaleReason::LegacyReceiptWithoutContentBinding {
                                    tested_revision: self.head.clone(),
                                });
                            }
                        }
                        Some(receipt_digest) => {
                            let current_digest = digest_tested_content(
                                project_root,
                                backend,
                                &self.change,
                                manifest,
                            )?;
                            if receipt_digest != &current_digest {
                                reasons.push(StaleReason::TestedContentChanged {
                                    receipt: receipt_digest.clone(),
                                    current: current_digest,
                                });
                            } else if self.head != current_revision {
                                if backend.is_ancestor(&self.head)? {
                                    documentation_only = true;
                                } else {
                                    reasons.push(StaleReason::TestedRevisionUnavailable {
                                        tested_revision: self.head.clone(),
                                    });
                                }
                            }
                        }
                    },
                    _ => {
                        if self.head != current_revision {
                            reasons.push(StaleReason::LegacyReceiptWithoutContentBinding {
                                tested_revision: self.head.clone(),
                            });
                        }
                    }
                },
                _ => unreachable!("schema was checked above"),
            }
        }

        if let Some(declared) =
            crate::ise::adopt::adopted_component_test_level(project_root, change_dir)?
        {
            reasons.extend(self.component_stale_reasons(
                project_root,
                backend,
                manifest,
                change_dir,
                &current_revision,
                declared,
                &mut documentation_only,
            )?);
            Self::deduplicate_stale_reasons(&mut reasons);
        }

        if !reasons.is_empty() {
            Ok(ProofStatus::Stale(reasons))
        } else if documentation_only {
            Ok(ProofStatus::DocumentationOnly {
                tested_revision: self.head.clone(),
                current_revision,
            })
        } else {
            Ok(ProofStatus::Current)
        }
    }

    /// The schema-3-and-later rule: every applicable test level must be green, bound to
    /// the current runner result, and carry reusable inputs.
    #[allow(clippy::too_many_arguments)]
    fn scope_stale_reasons(
        &self,
        manifest: &crate::config::manifest::Manifest,
        change_dir: &Path,
        backend: &crate::scm::Backend,
        project_root: &Path,
        current_revision: &str,
        reasons: &mut Vec<StaleReason>,
        documentation_only: &mut bool,
    ) -> Result<()> {
        if self.status != "passed" || self.runner_exit != 0 {
            reasons.push(StaleReason::NotGreen);
        }
        match self.content_scope.as_deref() {
            Some(scope) if scope != CONTENT_SCOPE => {
                reasons.push(StaleReason::UnsupportedContentScope {
                    scope: scope.to_string(),
                });
                return Ok(());
            }
            None => {
                reasons.push(StaleReason::UnsupportedContentScope {
                    scope: "<missing>".to_string(),
                });
                return Ok(());
            }
            _ => {}
        }

        let delta = change_dir.join("specs");
        let current_features = digest_features(&delta)?;
        let content_bound = self.content_scope.as_deref() == Some(CONTENT_SCOPE);
        let current_content = content_bound
            .then(|| digest_tested_content(project_root, backend, &self.change, manifest))
            .transpose()?;
        let mut features_reported = false;
        let mut content_reported = false;
        let mut any_applicable = false;
        let mut checked_revisions: BTreeSet<String> = BTreeSet::new();

        for (test_level, applicable, command) in [
            (
                TEST_LEVEL_NON_E2E,
                crate::gherkin::parse::has_regular_scenarios(&delta),
                &manifest.verify.command,
            ),
            (
                TEST_LEVEL_E2E,
                crate::gherkin::parse::has_e2e_scenarios(&delta),
                &manifest.verify.e2e_command,
            ),
        ] {
            if !applicable {
                continue;
            }
            any_applicable = true;
            let Some(outcome) = self.test_levels.get(test_level) else {
                reasons.push(StaleReason::TestLevelMissing {
                    test_level: test_level.to_string(),
                });
                continue;
            };
            let green = outcome.status == "passed"
                && outcome.failed == 0
                && outcome.skipped == 0
                && outcome.total > 0
                && outcome.passed == outcome.total
                && outcome.passed + outcome.failed + outcome.skipped == outcome.total;
            if !green {
                reasons.push(StaleReason::TestLevelNotGreen {
                    test_level: test_level.to_string(),
                });
            }
            let Some(evidence) = self.test_level_evidence.get(test_level) else {
                reasons.push(StaleReason::TestLevelEvidenceMissing {
                    test_level: test_level.to_string(),
                });
                continue;
            };

            if !features_reported && evidence.inputs.features_digest != current_features {
                reasons.push(StaleReason::FeaturesChanged {
                    receipt: evidence.inputs.features_digest.clone(),
                    current: current_features.clone(),
                });
                features_reported = true;
            }

            let current_command = digest_text(command);
            if evidence.inputs.command_digest != current_command {
                reasons.push(StaleReason::CommandChanged {
                    receipt: evidence.inputs.command_digest.clone(),
                    current: current_command,
                });
            }

            if content_bound
                && !content_reported
                && let Some(current_content) = current_content.as_deref()
            {
                match self.tested_content_digest.as_deref() {
                    Some(recorded) if recorded == evidence.inputs.content_digest => {
                        if evidence.inputs.content_digest != current_content {
                            reasons.push(StaleReason::TestedContentChanged {
                                receipt: recorded.to_string(),
                                current: current_content.to_string(),
                            });
                            content_reported = true;
                        }
                    }
                    Some(recorded) => {
                        reasons.push(StaleReason::TestedContentChanged {
                            receipt: recorded.to_string(),
                            current: current_content.to_string(),
                        });
                        content_reported = true;
                    }
                    None => {
                        reasons.push(StaleReason::TestedContentChanged {
                            receipt: "<missing>".to_string(),
                            current: current_content.to_string(),
                        });
                        content_reported = true;
                    }
                }
            }

            let result_path = change_dir.join(change_test_level_result_relative(test_level));
            let current_result_digest = std::fs::read_to_string(&result_path)
                .ok()
                .map(|text| digest_text(&text));
            if current_result_digest.as_deref() != Some(evidence.result_digest.as_str()) {
                reasons.push(StaleReason::TestLevelResultChanged {
                    test_level: test_level.to_string(),
                });
            }

            if evidence.inputs.revision != self.head {
                reasons.push(StaleReason::EvidenceRevisionMismatch {
                    test_level: test_level.to_string(),
                    head: self.head.clone(),
                    evidence: evidence.inputs.revision.clone(),
                });
            }

            if evidence.inputs.revision != current_revision
                && checked_revisions.insert(evidence.inputs.revision.clone())
            {
                let inputs_unchanged = evidence.inputs.features_digest == current_features
                    && evidence.inputs.command_digest == digest_text(command)
                    && (!content_bound
                        || current_content.as_deref()
                            == Some(evidence.inputs.content_digest.as_str()));
                if inputs_unchanged {
                    if backend.is_ancestor(&evidence.inputs.revision)? {
                        *documentation_only = true;
                    } else {
                        reasons.push(StaleReason::TestedRevisionUnavailable {
                            tested_revision: evidence.inputs.revision.clone(),
                        });
                    }
                }
            }
        }

        if !any_applicable {
            if self.features_digest != current_features {
                reasons.push(StaleReason::FeaturesChanged {
                    receipt: self.features_digest.clone(),
                    current: current_features.clone(),
                });
            }
            if content_bound
                && let Some(current_content) = current_content.as_deref()
                && let Some(recorded) = self.tested_content_digest.as_deref()
                && recorded != current_content
            {
                reasons.push(StaleReason::TestedContentChanged {
                    receipt: recorded.to_string(),
                    current: current_content.to_string(),
                });
            }
            if self.tested_content_digest.is_none() && content_bound {
                reasons.push(StaleReason::TestedContentChanged {
                    receipt: "<missing>".to_string(),
                    current: current_content.unwrap_or_default(),
                });
            }
            if self.head != current_revision {
                if backend.is_ancestor(&self.head)? {
                    *documentation_only = true;
                } else {
                    reasons.push(StaleReason::TestedRevisionUnavailable {
                        tested_revision: self.head.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    /// Remove identical stale reasons so a defect shared by the delta and
    /// component rules is reported once.
    fn deduplicate_stale_reasons(reasons: &mut Vec<StaleReason>) {
        let mut unique = Vec::with_capacity(reasons.len());
        for reason in reasons.drain(..) {
            if !unique.contains(&reason) {
                unique.push(reason);
            }
        }
        *reasons = unique;
    }

    /// The retained component corpus reasons an adopted rebuild adds to the
    /// shared freshness rule. A schema-3-or-later receipt records the component
    /// separately and binds it to the current source, command, result file,
    /// and revision; an older receipt may record the corpus as its primary run.
    #[allow(clippy::too_many_arguments)]
    fn component_stale_reasons(
        &self,
        project_root: &Path,
        backend: &crate::scm::Backend,
        manifest: &crate::config::manifest::Manifest,
        change_dir: &Path,
        current_revision: &str,
        declared: usize,
        documentation_only: &mut bool,
    ) -> Result<Vec<StaleReason>> {
        let mut reasons = Vec::new();
        let evidence = if self.schema >= 3 {
            self.component
                .as_ref()
                .map(|component| (&component.result, component.features_digest.as_str()))
        } else if self.features_path == manifest.verify.features_path {
            Some((&self.result, self.features_digest.as_str()))
        } else {
            self.component
                .as_ref()
                .map(|component| (&component.result, component.features_digest.as_str()))
        };
        let Some((result, recorded_digest)) = evidence else {
            return Ok(vec![StaleReason::ComponentEvidenceMissing]);
        };
        let green = result.failed == 0
            && result.skipped == 0
            && result.total > 0
            && result.passed == result.total
            && result.passed + result.failed + result.skipped == result.total;
        if !green {
            reasons.push(StaleReason::ComponentEvidenceNotGreen);
        }
        if result.total != declared as u64 {
            reasons.push(StaleReason::ComponentEvidenceCountMismatch {
                executed: usize::try_from(result.total).unwrap_or(usize::MAX),
                declared,
            });
        }
        let corpus = project_root.join(&manifest.verify.features_path);
        let current_features = digest_features(&corpus)?;
        let corpus_reported = recorded_digest != current_features;
        if corpus_reported {
            reasons.push(StaleReason::ComponentCorpusChanged {
                receipt: recorded_digest.to_string(),
                current: current_features.clone(),
            });
        }

        if self.schema < 3 {
            return Ok(reasons);
        }

        let Some(test_level_evidence) = self.test_level_evidence.get("component") else {
            reasons.push(StaleReason::TestLevelEvidenceMissing {
                test_level: "component".to_string(),
            });
            return Ok(reasons);
        };

        if !corpus_reported && test_level_evidence.inputs.features_digest != current_features {
            reasons.push(StaleReason::ComponentCorpusChanged {
                receipt: test_level_evidence.inputs.features_digest.clone(),
                current: current_features.clone(),
            });
        }

        let current_command = digest_text(&manifest.verify.command);
        if test_level_evidence.inputs.command_digest != current_command {
            reasons.push(StaleReason::CommandChanged {
                receipt: test_level_evidence.inputs.command_digest.clone(),
                current: current_command.clone(),
            });
        }

        let current_content = digest_tested_content(project_root, backend, &self.change, manifest)?;
        let content_matches = self.tested_content_digest.as_deref()
            == Some(current_content.as_str())
            && test_level_evidence.inputs.content_digest == current_content;
        if !content_matches {
            reasons.push(StaleReason::TestedContentChanged {
                receipt: self
                    .tested_content_digest
                    .clone()
                    .unwrap_or_else(|| "<missing>".to_string()),
                current: current_content.clone(),
            });
        }

        let result_path = change_dir.join(CHANGE_COMPONENT_RESULT_FILE);
        let current_result_digest = std::fs::read_to_string(&result_path)
            .ok()
            .map(|text| digest_text(&text));
        if current_result_digest.as_deref() != Some(test_level_evidence.result_digest.as_str()) {
            reasons.push(StaleReason::TestLevelResultChanged {
                test_level: "component".to_string(),
            });
        }

        if test_level_evidence.inputs.revision != self.head {
            reasons.push(StaleReason::EvidenceRevisionMismatch {
                test_level: "component".to_string(),
                head: self.head.clone(),
                evidence: test_level_evidence.inputs.revision.clone(),
            });
        }

        if test_level_evidence.inputs.revision != current_revision {
            let inputs_unchanged = test_level_evidence.inputs.features_digest == current_features
                && test_level_evidence.inputs.command_digest == current_command
                && test_level_evidence.inputs.content_digest == current_content;
            if inputs_unchanged {
                if backend.is_ancestor(&test_level_evidence.inputs.revision)? {
                    *documentation_only = true;
                } else {
                    reasons.push(StaleReason::TestedRevisionUnavailable {
                        tested_revision: test_level_evidence.inputs.revision.clone(),
                    });
                }
            }
        }
        Ok(reasons)
    }

    /// Strict revision equality used by older callers and tests.
    #[allow(dead_code)]
    pub fn is_current(&self, change_dir: &Path, head: &str, command: &str) -> Result<bool> {
        let features = change_dir.join("specs");
        Ok(self.status == "passed"
            && self.head == head
            && self.features_digest == digest_features(&features)?
            && self.command_digest == digest_text(command)
            && self.result.failed == 0
            && self.result.skipped == 0
            && self.result.total > 0)
    }
}

/// Whether a path is documentation or evidence for the tested-content
/// boundary. The change-scoped evidence rules mirror `is_evidence_path`, but
/// README is always documentation and configured coverage outputs are not.
pub fn is_documentation_or_evidence_path(
    project_root: &Path,
    change: &str,
    manifest: &crate::config::manifest::Manifest,
    path: &Path,
) -> bool {
    let relative = path.strip_prefix(project_root).unwrap_or(path);
    let normalized = relative.to_string_lossy().replace('\\', "/");
    let normalized = normalized.trim_start_matches("./");
    let change_root = format!("givn/changes/{change}");

    if let Some(name) = normalized.strip_prefix(&format!("{change_root}/"))
        && !name.contains('/')
        && name.ends_with(".md")
    {
        return true;
    }
    if normalized == format!("{change_root}/verification.json")
        || normalized.starts_with(&format!("{change_root}/evidence/"))
        || normalized.starts_with(&format!("{change_root}/verification/"))
        || normalized.starts_with(&format!("{change_root}/results/"))
    {
        return is_evidence_path(project_root, change, manifest, path);
    }
    if normalized.starts_with(&format!("{change_root}/specs/"))
        && (normalized.ends_with("/usecase.md") || normalized.ends_with("/fragment.md"))
    {
        return true;
    }
    let features_path = manifest.verify.features_path.trim_end_matches('/');
    if normalized == format!("{features_path}/fragments/fragment.md")
        || (normalized.starts_with(&format!("{features_path}/"))
            && normalized.ends_with("/usecase.md"))
    {
        return true;
    }
    if normalized.starts_with("givn/personas/")
        || normalized.starts_with("givn/archive/")
        || normalized.starts_with("givn/history/")
    {
        return true;
    }
    if normalized == "givn/.spec-index.json"
        || (normalized.starts_with("givn/.spec-") && normalized.ends_with("-cache.json"))
    {
        return true;
    }
    if normalized.starts_with("docs/arc42/") || normalized == "README.md" {
        return true;
    }
    false
}

/// Digest every tested content path. Documentation/evidence paths are
/// excluded; the path, executable marker, and bytes (or gitlink id / symlink
/// target) are hashed in sorted order.
pub fn digest_tested_content(
    project_root: &Path,
    backend: &crate::scm::Backend,
    change: &str,
    manifest: &crate::config::manifest::Manifest,
) -> Result<String> {
    digest_content(project_root, backend, change, manifest, false)
}

fn digest_content(
    project_root: &Path,
    backend: &crate::scm::Backend,
    change: &str,
    manifest: &crate::config::manifest::Manifest,
    archive: bool,
) -> Result<String> {
    let mut entries = backend.content_paths()?;
    entries.retain(|entry| {
        !is_documentation_or_evidence_path(project_root, change, manifest, &entry.path)
            && !(archive
                && (entry.path == Path::new("givn/commands.yaml")
                    || is_evidence_path(project_root, change, manifest, &entry.path)))
    });
    entries.sort_by(|left, right| left.path.cmp(&right.path));

    let mut hasher = Sha256::new();
    if archive {
        let mut settings = serde_json::to_value(manifest)?;
        if let Some(verify) = settings.get_mut("verify").and_then(|v| v.as_object_mut()) {
            verify.remove("command");
            verify.remove("e2e_command");
        }
        hasher.update(serde_json::to_vec(&settings)?);
    }
    for entry in entries {
        let relative = entry.path.to_string_lossy().replace('\\', "/");
        crate::spec_paths::hash_entry(
            &mut hasher,
            project_root,
            &relative,
            entry.gitlink.as_deref(),
        )?;
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// Write a change-scoped receipt atomically.
#[allow(clippy::too_many_arguments)]
pub fn write_change_receipt(
    project_root: &Path,
    change_dir: &Path,
    change: &str,
    head: &str,
    command: &str,
    e2e_command: &str,
    tested_content_digest: &str,
    verification: ChangeVerification,
    finished_at_unix: u64,
) -> Result<()> {
    let delta = change_dir.join("specs");
    let features_path = delta
        .strip_prefix(project_root)
        .unwrap_or(&delta)
        .to_string_lossy()
        .replace('\\', "/");
    let features_digest = digest_features(&delta)?;

    let mut test_levels = BTreeMap::new();
    let mut test_level_evidence = BTreeMap::new();
    for (test_level, run, test_level_command) in [
        (TEST_LEVEL_NON_E2E, verification.non_e2e.as_ref(), command),
        (TEST_LEVEL_E2E, verification.e2e.as_ref(), e2e_command),
    ] {
        let Some(run) = run else {
            test_levels.insert(test_level.to_string(), TestLevelOutcome::not_applicable());
            continue;
        };
        let relative_result = change_test_level_result_relative(test_level);
        let result_path = change_dir.join(relative_result);
        if let Some(parent) = result_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if !result_path.exists() {
            std::fs::write(
                &result_path,
                format!(
                    "{}\n",
                    serde_json::json!({
                        "total": run.result.total,
                        "passed": run.result.passed,
                        "failed": run.result.failed,
                        "skipped": run.result.skipped,
                    })
                ),
            )?;
        }
        let result_digest = digest_text(&std::fs::read_to_string(&result_path)?);
        test_levels.insert(
            test_level.to_string(),
            TestLevelOutcome::passed(&run.result, run.seconds),
        );
        test_level_evidence.insert(
            test_level.to_string(),
            TestLevelEvidence {
                inputs: VerificationInputs {
                    revision: head.to_string(),
                    features_digest: features_digest.clone(),
                    command_digest: digest_text(test_level_command),
                    content_digest: tested_content_digest.to_string(),
                    test_level: test_level.to_string(),
                },
                result_digest,
            },
        );
    }

    let summary = verification
        .non_e2e
        .as_ref()
        .map(|run| run.result.clone())
        .or_else(|| verification.e2e.as_ref().map(|run| run.result.clone()))
        .unwrap_or_default();
    if let Some(component) = &verification.component {
        let result_path = change_dir.join(CHANGE_COMPONENT_RESULT_FILE);
        let result_digest =
            digest_text(&std::fs::read_to_string(&result_path).with_context(|| {
                format!(
                    "read the component corpus result '{}'",
                    result_path.display()
                )
            })?);
        test_level_evidence.insert(
            "component".to_string(),
            TestLevelEvidence {
                inputs: VerificationInputs {
                    revision: head.to_string(),
                    features_digest: component.features_digest.clone(),
                    command_digest: digest_text(command),
                    content_digest: tested_content_digest.to_string(),
                    test_level: "component".to_string(),
                },
                result_digest,
            },
        );
    }
    let summary_command = if verification.non_e2e.is_some() || verification.e2e.is_none() {
        command
    } else {
        e2e_command
    };
    let receipt = ChangeReceipt {
        schema: 4,
        change: change.to_string(),
        status: "passed".to_string(),
        head: head.to_string(),
        features_path,
        features_digest,
        command_digest: digest_text(summary_command),
        command: Some(summary_command.to_string()),
        tested_content_digest: Some(tested_content_digest.to_string()),
        content_scope: Some(CONTENT_SCOPE.to_string()),
        runner_exit: 0,
        result: summary,
        test_levels,
        test_level_evidence,
        component: verification.component,
        finished_at_unix,
    };
    let dir = change_dir.join("verification");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("tasks-verification.json");
    let temporary = dir.join(format!(
        ".tasks-verification.json.{}.givn-tmp",
        std::process::id()
    ));
    let json = format!("{}\n", serde_json::to_string_pretty(&receipt)?);
    std::fs::write(&temporary, json)?;
    std::fs::rename(&temporary, &path)?;
    Ok(())
}

/// The single allowed-path predicate shared by the clean-state witness and
/// the finalization guard. Evidence paths are outputs, not inputs: they may
/// be dirty before and after verification without changing the tested tree.
pub fn is_evidence_path(
    project_root: &Path,
    id: &str,
    manifest: &crate::config::manifest::Manifest,
    path: &Path,
) -> bool {
    let relative = path.strip_prefix(project_root).unwrap_or(path);
    let normalized = relative.to_string_lossy().replace('\\', "/");
    let normalized = normalized.trim_start_matches("./");

    if normalized == format!("givn/archive/{id}")
        || normalized.starts_with(&format!("givn/archive/{id}/"))
    {
        return true;
    }
    // Evidence produced by another archive's verification is an output, not
    // an input to this change's tested tree. Browser screenshot replays can
    // rewrite it while the current archive runs.
    if let Some(rest) = normalized.strip_prefix("givn/archive/")
        && let Some((_other, tail)) = rest.split_once('/')
        && (tail == RECEIPT_FILE
            || tail.starts_with("results/")
            || tail.starts_with("evidence/")
            || tail.starts_with("verification/"))
    {
        return true;
    }
    let change_root = format!("givn/changes/{id}");
    if normalized == format!("{change_root}/verification.json")
        || normalized.starts_with(&format!("{change_root}/evidence/"))
        || normalized.starts_with(&format!("{change_root}/verification/"))
    {
        return true;
    }
    if manifest.addons.readme && normalized == "README.md" {
        return true;
    }
    if manifest.addons.coverage {
        for candidate in [
            &manifest.coverage.non_e2e_path,
            &manifest.coverage.e2e_path,
            &manifest.coverage.output_path,
        ] {
            if normalized == candidate.trim_start_matches("./") {
                return true;
            }
        }
    }
    false
}

/// Current Unix time in seconds.
pub fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Path of a test-level result file inside the archive directory.
pub fn result_path(archive_dir: &Path, test_level: &str) -> PathBuf {
    archive_dir
        .join(RESULTS_DIR)
        .join(format!("{test_level}.json"))
}

/// The raw result file a change test level writes, relative to the change directory.
pub fn change_test_level_result_relative(test_level: &str) -> &'static str {
    match test_level {
        TEST_LEVEL_NON_E2E => CHANGE_NON_E2E_RESULT_FILE,
        TEST_LEVEL_E2E => CHANGE_E2E_RESULT_FILE,
        _ => CHANGE_COMPONENT_RESULT_FILE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::manifest::Manifest;

    #[test]
    fn archive_exclusive_commands_and_shared_inputs_have_distinct_fingerprints() {
        let (root, backend) = git_fixture();
        let mut manifest = Manifest::load_embedded().unwrap();
        std::fs::create_dir_all(root.path().join("givn")).unwrap();
        std::fs::write(root.path().join("givn/commands.yaml"), "first").unwrap();
        let capture = |manifest: &Manifest, test_level: &str| {
            VerificationInputs::capture_archive(
                root.path(),
                &backend,
                "demo",
                manifest,
                if test_level == TEST_LEVEL_NON_E2E {
                    &manifest.verify.command
                } else {
                    &manifest.verify.e2e_command
                },
                test_level,
            )
            .unwrap()
        };
        let non_e2e = capture(&manifest, TEST_LEVEL_NON_E2E);
        let e2e = capture(&manifest, TEST_LEVEL_E2E);
        manifest.verify.e2e_command = "repaired e2e runner".into();
        std::fs::write(root.path().join("givn/commands.yaml"), "reformatted").unwrap();
        assert!(non_e2e.reusable_for(&capture(&manifest, TEST_LEVEL_NON_E2E)));
        assert!(!e2e.reusable_for(&capture(&manifest, TEST_LEVEL_E2E)));
        std::fs::write(root.path().join("src/lib.rs"), "changed source").unwrap();
        assert!(!non_e2e.reusable_for(&capture(&manifest, TEST_LEVEL_NON_E2E)));
        let before = capture(&manifest, TEST_LEVEL_NON_E2E);
        manifest.verify.features_path = "other features".into();
        assert!(!before.reusable_for(&capture(&manifest, TEST_LEVEL_NON_E2E)));
    }

    #[test]
    fn stable_fingerprint_rejects_changes_in_each_input() {
        let (root, backend) = git_fixture();
        let mut manifest = Manifest::load_embedded().unwrap();
        let features = root.path().join("givn/changes/demo/specs");
        std::fs::create_dir_all(&features).unwrap();
        std::fs::write(features.join("demo.feature"), "Feature: Demo\n").unwrap();
        let capture = |m: &Manifest| {
            VerificationInputs::capture(
                root.path(),
                &backend,
                "demo",
                m,
                &features,
                &m.verify.command,
                "change",
            )
            .unwrap()
        };
        let before = capture(&manifest);
        assert!(before.ensure_unchanged(&before).is_ok());
        manifest.verify.command = "changed runner".into();
        assert!(before.ensure_unchanged(&capture(&manifest)).is_err());
        let before = capture(&manifest);
        std::fs::write(features.join("demo.feature"), "Feature: Changed\n").unwrap();
        assert!(before.ensure_unchanged(&capture(&manifest)).is_err());
        let before = capture(&manifest);
        std::fs::write(root.path().join("src/lib.rs"), "changed source").unwrap();
        assert!(before.ensure_unchanged(&capture(&manifest)).is_err());
        let before = capture(&manifest);
        commit_git(root.path(), "repair");
        assert!(before.ensure_unchanged(&capture(&manifest)).is_err());
    }

    #[test]
    fn no_behavior_change_requires_both_skip_and_absent_features() {
        let root = tempfile::TempDir::new().unwrap();
        assert!(change_verification_not_applicable(root.path()).is_err());
        std::fs::write(root.path().join("proposal.md"), "Behavior change: none").unwrap();
        assert!(change_verification_not_applicable(root.path()).unwrap());
        assert!(validate_no_behavior_change(root.path()).is_err());
        std::fs::write(root.path().join(".givn-skip"), "specs\n").unwrap();
        assert!(change_verification_not_applicable(root.path()).unwrap());
        assert!(validate_no_behavior_change(root.path()).is_ok());
        std::fs::create_dir_all(root.path().join("specs")).unwrap();
        std::fs::write(root.path().join("specs/demo.feature"), "Feature: Demo\n").unwrap();
        assert!(validate_no_behavior_change(root.path()).is_err());
    }

    #[test]
    fn archive_evidence_survives_finalization_and_checks_result_bytes() {
        let root = tempfile::TempDir::new().unwrap();
        Receipt::write_pending(root.path(), "demo", 1).unwrap();
        let path = result_path(root.path(), TEST_LEVEL_NON_E2E);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"{"scope":"regular","total":1,"passed":1,"failed":0,"skipped":0}"#,
        )
        .unwrap();
        let inputs = VerificationInputs {
            revision: "a".into(),
            features_digest: "f".into(),
            command_digest: "c".into(),
            content_digest: "s".into(),
            test_level: TEST_LEVEL_NON_E2E.into(),
        };
        Receipt::record_test_level(
            root.path(),
            TEST_LEVEL_NON_E2E,
            TestLevelOutcome::passed(&RunnerResult::read(&path).unwrap(), 1.0),
            inputs.clone(),
            &path,
        )
        .unwrap();
        let receipt = read_receipt(root.path()).unwrap();
        assert!(receipt.reusable_test_level(TEST_LEVEL_NON_E2E, &inputs, &path));
        let mut repaired = inputs.clone();
        repaired.revision = "b".into();
        assert!(receipt.reusable_test_level(TEST_LEVEL_NON_E2E, &repaired, &path));
        repaired.content_digest = "changed".into();
        assert!(!receipt.reusable_test_level(TEST_LEVEL_NON_E2E, &repaired, &path));
        Receipt::write_proven(root.path(), "demo", "a", receipt.test_levels, None, 1, 2).unwrap();
        assert!(read_receipt(root.path()).unwrap().reusable_test_level(
            TEST_LEVEL_NON_E2E,
            &inputs,
            &path
        ));
        std::fs::write(&path, "tampered").unwrap();
        assert!(!read_receipt(root.path()).unwrap().reusable_test_level(
            TEST_LEVEL_NON_E2E,
            &inputs,
            &path
        ));
    }

    fn temp_receipt_dir() -> tempfile::TempDir {
        tempfile::TempDir::new().unwrap()
    }

    #[test]
    fn read_status_classifies_provenance() {
        let root = tempfile::TempDir::new().unwrap();
        let id = "demo";
        assert_eq!(read_status(root.path(), id), ArchiveProof::None);

        let archive = root.path().join("givn/archive/demo");
        std::fs::create_dir_all(&archive).unwrap();
        assert_eq!(read_status(root.path(), id), ArchiveProof::Legacy);

        Receipt::write_pending(&archive, id, 1).unwrap();
        assert_eq!(read_status(root.path(), id), ArchiveProof::Pending);

        Receipt::write_proven(&archive, id, "abc", BTreeMap::new(), None, 1, 2).unwrap();
        assert_eq!(read_status(root.path(), id), ArchiveProof::Proven);

        let active = root.path().join("givn/changes/demo");
        std::fs::create_dir_all(&active).unwrap();
        std::fs::write(active.join("proposal.md"), "# proposal\n").unwrap();
        std::fs::remove_file(archive.join(RECEIPT_FILE)).unwrap();
        assert_eq!(
            read_status(root.path(), id),
            ArchiveProof::Corrupt {
                both_dirs: true,
                pending_conflict: false,
            }
        );

        Receipt::write_pending(&archive, id, 1).unwrap();
        assert_eq!(
            read_status(root.path(), id),
            ArchiveProof::Corrupt {
                both_dirs: true,
                pending_conflict: true,
            }
        );

        std::fs::write(archive.join("proposal.md"), "# proposal\n").unwrap();
        assert_eq!(
            read_status(root.path(), id),
            ArchiveProof::PendingWithActive
        );
    }

    #[test]
    fn candidate_comparison_is_an_active_subset_with_evidence_ignored() {
        let root = tempfile::TempDir::new().unwrap();
        let id = "demo";
        let active = root.path().join("givn/changes/demo");
        let archive = root.path().join("givn/archive/demo");
        std::fs::create_dir_all(active.join("evidence")).unwrap();
        std::fs::create_dir_all(archive.join("results")).unwrap();
        std::fs::write(active.join("proposal.md"), "same\n").unwrap();
        std::fs::write(archive.join("proposal.md"), "same\n").unwrap();
        std::fs::write(active.join("evidence/run.log"), "active-only\n").unwrap();
        std::fs::write(archive.join("verification.json"), "{}\n").unwrap();
        std::fs::write(archive.join("results/regular.json"), "{}\n").unwrap();
        assert!(candidate_matches_active(root.path(), id));

        std::fs::write(active.join("proposal.md"), "changed\n").unwrap();
        assert!(!candidate_matches_active(root.path(), id));
    }

    #[test]
    fn candidate_comparison_rejects_an_active_only_artifact() {
        let root = tempfile::TempDir::new().unwrap();
        let id = "demo";
        let active = root.path().join("givn/changes/demo");
        let archive = root.path().join("givn/archive/demo");
        std::fs::create_dir_all(&active).unwrap();
        std::fs::create_dir_all(&archive).unwrap();
        std::fs::write(active.join("proposal.md"), "same\n").unwrap();
        std::fs::write(archive.join("proposal.md"), "same\n").unwrap();
        std::fs::write(active.join("extra.md"), "active-only artifact\n").unwrap();
        assert!(!candidate_matches_active(root.path(), id));
    }

    #[test]
    fn candidate_comparison_ignores_receipts_on_both_sides() {
        let root = tempfile::TempDir::new().unwrap();
        let id = "demo";
        let active = root.path().join("givn/changes/demo");
        let archive = root.path().join("givn/archive/demo");
        std::fs::create_dir_all(&active).unwrap();
        std::fs::create_dir_all(&archive).unwrap();
        std::fs::write(active.join("proposal.md"), "same\n").unwrap();
        std::fs::write(archive.join("proposal.md"), "same\n").unwrap();
        std::fs::write(active.join("verification.json"), "active receipt\n").unwrap();
        std::fs::write(archive.join("verification.json"), "archive receipt\n").unwrap();
        assert!(candidate_matches_active(root.path(), id));
    }

    #[test]
    fn receipt_progress_roundtrip_preserves_plan_targets_and_in_progress() {
        let dir = tempfile::TempDir::new().unwrap();
        let archive = dir.path().join("archive");
        let mut targets = BTreeMap::new();
        targets.insert(
            "cap/file.feature".to_string(),
            "givn/specs/group/cap.feature".to_string(),
        );
        Receipt::write_pending_progress(
            &archive,
            "demo",
            7,
            false,
            Vec::new(),
            None,
            vec!["cap/file.feature".to_string()],
            targets,
        )
        .unwrap();
        let receipt = read_receipt(&archive).unwrap();
        assert_eq!(receipt.started_at_unix, Some(7));
        assert!(!receipt.merge_completed);
        assert_eq!(receipt.merge_plan, vec!["cap/file.feature"]);
        assert_eq!(
            receipt
                .merge_targets
                .get("cap/file.feature")
                .map(String::as_str),
            Some("givn/specs/group/cap.feature")
        );

        Receipt::mark_merge_started(&archive, "cap/file.feature").unwrap();
        assert_eq!(
            read_receipt(&archive).unwrap().merge_in_progress.as_deref(),
            Some("cap/file.feature")
        );
        Receipt::mark_merge_file_done(&archive, "cap/file.feature").unwrap();
        let receipt = read_receipt(&archive).unwrap();
        assert_eq!(receipt.merged_deltas, vec!["cap/file.feature"]);
        assert!(receipt.merge_in_progress.is_none());
        Receipt::mark_merge_completed(&archive).unwrap();
        assert!(read_receipt(&archive).unwrap().merge_completed);
    }

    #[test]
    fn evidence_paths_include_active_change_evidence_only_with_separator() {
        let manifest = Manifest::load_embedded().unwrap();
        let root = Path::new("/project");
        for path in [
            "/project/givn/changes/demo/verification.json",
            "givn/changes/demo/evidence/run.log",
            "givn/changes/demo/evidence/cli/session.txt",
            "givn/changes/demo/verification/notes.txt",
        ] {
            assert!(
                is_evidence_path(root, "demo", &manifest, Path::new(path)),
                "{path} should be evidence"
            );
        }
        assert!(!is_evidence_path(
            root,
            "demo",
            &manifest,
            Path::new("givn/changes/demo/evidence-other/run.log")
        ));
        assert!(!is_evidence_path(
            root,
            "demo",
            &manifest,
            Path::new("givn/changes/demo/proposal.md")
        ));
        assert!(is_evidence_path(
            root,
            "demo",
            &manifest,
            Path::new("givn/archive/demo-other/verification.json")
        ));
        assert!(is_evidence_path(
            root,
            "demo",
            &manifest,
            Path::new("givn/archive/demo-other/evidence/visual/run.png")
        ));
        assert!(!is_evidence_path(
            root,
            "demo",
            &manifest,
            Path::new("givn/archive/demo-other/design.md")
        ));
    }

    #[test]
    fn write_receipt_is_atomic_and_readable() {
        let dir = tempfile::TempDir::new().unwrap();
        let archive = dir.path().join("archive");
        Receipt::write_pending(&archive, "demo", 1).unwrap();
        assert!(read_receipt(&archive).is_some());
        assert!(!archive.join(format!(".{RECEIPT_FILE}.givn-tmp")).exists());
    }

    #[test]
    fn proven_receipt_names_the_tested_revision() {
        let dir = tempfile::TempDir::new().unwrap();
        let archive = dir.path().join("archive");
        Receipt::write_proven(&archive, "demo", "abc123", BTreeMap::new(), None, 1, 2).unwrap();
        let receipt = read_receipt(&archive).unwrap();
        assert_eq!(receipt.status, STATUS_PROVEN);
        assert_eq!(receipt.tested_revision.as_deref(), Some("abc123"));
        assert!(receipt.merge_completed);
    }

    #[test]
    fn change_receipt_rejects_a_changed_command() {
        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path();
        let change = root.join("givn/changes/demo");
        std::fs::create_dir_all(change.join("specs")).unwrap();
        write_change_receipt(
            root,
            &change,
            "demo",
            "abc",
            "runner",
            "e2e-runner",
            "digest",
            ChangeVerification {
                non_e2e: Some(ChangeTestLevelResult {
                    result: RunnerResult {
                        total: 1,
                        passed: 1,
                        failed: 0,
                        skipped: 0,
                    },
                    seconds: 0.0,
                }),
                e2e: None,
                component: None,
            },
            1,
        )
        .unwrap();
        let receipt = ChangeReceipt::read(&change).unwrap();
        assert!(!receipt.is_current(&change, "abc", "other-runner").unwrap());
    }

    #[test]
    fn change_receipt_read_names_the_missing_receipt() {
        let dir = tempfile::TempDir::new().unwrap();
        let err = ChangeReceipt::read(dir.path()).unwrap_err();
        assert!(
            err.to_string().contains("verification receipt missing"),
            "{err}"
        );
    }

    #[test]
    fn change_receipt_is_current_and_roundtrips() {
        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path();
        let change = root.join("givn/changes/demo");
        let specs = change.join("specs");
        std::fs::create_dir_all(&specs).unwrap();
        std::fs::write(specs.join("demo.feature"), "Feature: Demo\n").unwrap();
        write_change_receipt(
            root,
            &change,
            "demo",
            "abc",
            "runner",
            "e2e-runner",
            "digest",
            ChangeVerification {
                non_e2e: Some(ChangeTestLevelResult {
                    result: RunnerResult {
                        total: 2,
                        passed: 2,
                        failed: 0,
                        skipped: 0,
                    },
                    seconds: 0.0,
                }),
                e2e: None,
                component: None,
            },
            1,
        )
        .unwrap();
        let receipt = ChangeReceipt::read(&change).unwrap();
        assert!(receipt.is_current(&change, "abc", "runner").unwrap());
        assert!(!receipt.is_current(&change, "def", "runner").unwrap());
        std::fs::write(specs.join("demo.feature"), "Feature: Changed\n").unwrap();
        assert!(!receipt.is_current(&change, "abc", "runner").unwrap());
    }

    fn git_fixture() -> (tempfile::TempDir, crate::scm::Backend) {
        use std::process::Command;
        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path();
        let run = |args: &[&str]| {
            let output = Command::new("git")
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
        };
        run(&["init", "-q"]);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("src/lib.rs"), "pub fn fixture() -> u32 { 1 }\n").unwrap();
        std::fs::write(root.join("README.md"), "fixture readme\n").unwrap();
        run(&["add", "."]);
        run(&["commit", "-q", "-m", "fixture"]);
        let backend = crate::scm::select(root).expect("select the git fixture");
        (dir, backend)
    }

    fn commit_git(root: &Path, message: &str) {
        use std::process::Command;
        for args in [vec!["add", "-A"], vec!["commit", "-q", "-m", message]] {
            let output = Command::new("git")
                .args(&args)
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
    }

    fn git_output(root: &Path, args: &[&str]) -> String {
        use std::process::Command;
        let output = Command::new("git")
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
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    /// A real commit that exists but is not an ancestor of HEAD.
    fn unreachable_commit(root: &Path, label: &str) -> String {
        let tree = git_output(root, &["rev-parse", "HEAD^{tree}"]);
        git_output(root, &["commit-tree", &tree, "-p", "HEAD", "-m", label])
    }

    fn manifest() -> crate::config::manifest::Manifest {
        crate::config::manifest::Manifest::load_embedded().unwrap()
    }

    #[test]
    fn tested_content_digest_ignores_documentation_and_tracks_source() {
        let (dir, backend) = git_fixture();
        let root = dir.path();
        let manifest = manifest();
        let before = digest_tested_content(root, &backend, "demo", &manifest).unwrap();
        std::fs::write(root.join("README.md"), "changed readme\n").unwrap();
        let after_docs = digest_tested_content(root, &backend, "demo", &manifest).unwrap();
        assert_eq!(before, after_docs, "README must not change tested content");
        std::fs::write(root.join("src/lib.rs"), "pub fn fixture() -> u32 { 2 }\n").unwrap();
        let after_source = digest_tested_content(root, &backend, "demo", &manifest).unwrap();
        assert_ne!(before, after_source, "source must change tested content");
    }

    #[test]
    fn freshness_reuses_tested_content_across_a_documentation_only_commit() {
        let (dir, backend) = git_fixture();
        let root = dir.path();
        let change = root.join("givn/changes/demo");
        std::fs::create_dir_all(change.join("specs")).unwrap();
        std::fs::write(
            change.join("specs/demo.feature"),
            "Feature: Demo\n\n  Scenario: One\n    Given a step\n",
        )
        .unwrap();
        let manifest = manifest();
        let head = backend.revision().unwrap();
        let digest = digest_tested_content(root, &backend, "demo", &manifest).unwrap();
        write_change_receipt(
            root,
            &change,
            "demo",
            &head,
            &manifest.verify.command,
            &manifest.verify.e2e_command,
            &digest,
            ChangeVerification {
                non_e2e: Some(ChangeTestLevelResult {
                    result: RunnerResult {
                        total: 1,
                        passed: 1,
                        failed: 0,
                        skipped: 0,
                    },
                    seconds: 0.0,
                }),
                e2e: None,
                component: None,
            },
            1,
        )
        .unwrap();
        std::fs::write(root.join("README.md"), "documentation-only change\n").unwrap();
        commit_git(root, "docs");
        let receipt = ChangeReceipt::read(&change).unwrap();
        let status = receipt
            .freshness(&manifest, &change, &backend, root)
            .unwrap();
        assert!(
            matches!(status, ProofStatus::DocumentationOnly { .. }),
            "expected documentation-only reuse, got {status:?}"
        );

        std::fs::write(root.join("src/lib.rs"), "pub fn fixture() -> u32 { 3 }\n").unwrap();
        commit_git(root, "source");
        let receipt = ChangeReceipt::read(&change).unwrap();
        let status = receipt
            .freshness(&manifest, &change, &backend, root)
            .unwrap();
        assert!(
            matches!(
                status,
                ProofStatus::Stale(ref reasons)
                    if reasons.iter().any(|reason| matches!(reason, StaleReason::TestedContentChanged { .. }))
            ),
            "expected a tested-content stale reason, got {status:?}"
        );
    }

    #[test]
    fn freshness_binds_a_component_only_receipt_to_tested_content() {
        let (dir, backend) = git_fixture();
        let root = dir.path();
        let manifest = manifest();
        std::fs::create_dir_all(root.join("givn")).unwrap();
        std::fs::write(root.join("givn/config.yaml"), "addons:\n  ise: true\n").unwrap();
        let corpus = root.join("givn/specs");
        std::fs::create_dir_all(&corpus).unwrap();
        std::fs::write(
            corpus.join("demo.feature"),
            "Feature: Demo\n\n  Scenario: One\n    Given a step\n\n  Scenario: Two\n    Given a step\n",
        )
        .unwrap();
        let change = root.join("givn/changes/demo");
        std::fs::create_dir_all(&change).unwrap();
        std::fs::write(
            change.join("proposal.md"),
            "# Proposal\n\nBehavior change: none\n",
        )
        .unwrap();
        std::fs::write(change.join(".givn-skip"), "specs\n").unwrap();
        std::fs::write(
            change.join("design.md"),
            "# Design\n\nRebuild scope: component\nRebuild access: working-tree\nRebuild outcome: adopt\n",
        )
        .unwrap();
        std::fs::write(
            change.join("config-lock.yaml"),
            "version: 1\naddons:\n  ise: true\noverrides: []\n",
        )
        .unwrap();
        commit_git(root, "component fixture");
        let head = backend.revision().unwrap();
        let digest = digest_tested_content(root, &backend, "demo", &manifest).unwrap();
        std::fs::create_dir_all(change.join("verification")).unwrap();
        std::fs::write(
            change.join(CHANGE_COMPONENT_RESULT_FILE),
            "{\"total\":2,\"passed\":2,\"failed\":0,\"skipped\":0}\n",
        )
        .unwrap();
        let write = |digest: &str| {
            write_change_receipt(
                root,
                &change,
                "demo",
                &head,
                &manifest.verify.command,
                &manifest.verify.e2e_command,
                digest,
                ChangeVerification {
                    non_e2e: None,
                    e2e: None,
                    component: Some(ChangeComponentEvidence {
                        features_path: manifest.verify.features_path.clone(),
                        features_digest: digest_features(&corpus).unwrap(),
                        result: RunnerResult {
                            total: 2,
                            passed: 2,
                            failed: 0,
                            skipped: 0,
                        },
                    }),
                },
                1,
            )
            .unwrap();
            ChangeReceipt::read(&change).unwrap()
        };
        let receipt = write(&digest);
        assert!(receipt.test_level_evidence.contains_key("component"));
        assert_eq!(
            receipt
                .freshness(&manifest, &change, &backend, root)
                .unwrap(),
            ProofStatus::Current
        );

        let receipt_path = change.join(CHANGE_RECEIPT_FILE);
        let mut value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&receipt_path).unwrap()).unwrap();
        value["test_level_evidence"]["component"]["inputs"]["revision"] =
            serde_json::json!(unreachable_commit(root, "unreachable-component"));
        std::fs::write(&receipt_path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
        let status = ChangeReceipt::read(&change)
            .unwrap()
            .freshness(&manifest, &change, &backend, root)
            .unwrap();
        assert!(
            matches!(
                status,
                ProofStatus::Stale(ref reasons)
                    if reasons.iter().any(|reason| matches!(reason, StaleReason::EvidenceRevisionMismatch { test_level, .. } if test_level == "component"))
            ),
            "a component revision outside the receipt head must be stale, got {status:?}"
        );

        write(&digest);
        let mut value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&receipt_path).unwrap()).unwrap();
        value
            .as_object_mut()
            .unwrap()
            .remove("tested_content_digest");
        std::fs::write(&receipt_path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
        let status = ChangeReceipt::read(&change)
            .unwrap()
            .freshness(&manifest, &change, &backend, root)
            .unwrap();
        assert!(
            matches!(
                status,
                ProofStatus::Stale(ref reasons)
                    if reasons.iter().any(|reason| matches!(reason, StaleReason::TestedContentChanged { .. }))
            ),
            "a receipt without tested_content_digest must be stale, got {status:?}"
        );

        write(&digest);
        std::fs::write(root.join("src/lib.rs"), "pub fn fixture() -> u32 { 2 }\n").unwrap();
        commit_git(root, "source");
        let status = ChangeReceipt::read(&change)
            .unwrap()
            .freshness(&manifest, &change, &backend, root)
            .unwrap();
        assert!(
            matches!(
                status,
                ProofStatus::Stale(ref reasons)
                    if reasons.iter().any(|reason| matches!(reason, StaleReason::TestedContentChanged { .. }))
            ),
            "a source commit after the component test level must be stale, got {status:?}"
        );
    }

    #[test]
    fn freshness_requires_every_applicable_delta_scope() {
        let (dir, backend) = git_fixture();
        let root = dir.path();
        let change = root.join("givn/changes/demo");
        let specs = change.join("specs");
        std::fs::create_dir_all(&specs).unwrap();
        std::fs::write(
            specs.join("demo.feature"),
            "Feature: Demo\n\n  Scenario: Regular\n    Given a step\n\n  @e2e\n  Scenario: Real interaction\n    Given a browser\n",
        )
        .unwrap();
        let manifest = manifest();
        let head = backend.revision().unwrap();
        let digest = digest_tested_content(root, &backend, "demo", &manifest).unwrap();
        let passed = || ChangeTestLevelResult {
            result: RunnerResult {
                total: 2,
                passed: 2,
                failed: 0,
                skipped: 0,
            },
            seconds: 0.0,
        };
        let write = |verification: ChangeVerification| {
            write_change_receipt(
                root,
                &change,
                "demo",
                &head,
                &manifest.verify.command,
                &manifest.verify.e2e_command,
                &digest,
                verification,
                1,
            )
            .unwrap();
            ChangeReceipt::read(&change).unwrap()
        };

        let both = write(ChangeVerification {
            non_e2e: Some(passed()),
            e2e: Some(passed()),
            component: None,
        });
        assert_eq!(
            both.freshness(&manifest, &change, &backend, root).unwrap(),
            ProofStatus::Current
        );

        let regular_only = write(ChangeVerification {
            non_e2e: Some(passed()),
            e2e: None,
            component: None,
        });
        let status = regular_only
            .freshness(&manifest, &change, &backend, root)
            .unwrap();
        assert!(
            matches!(
                status,
                ProofStatus::Stale(ref reasons)
                    if reasons.contains(&StaleReason::TestLevelNotGreen { test_level: TEST_LEVEL_E2E.to_string() })
                        && reasons.contains(&StaleReason::TestLevelEvidenceMissing { test_level: TEST_LEVEL_E2E.to_string() })
            ),
            "expected the missing e2e test level to be refused, got {status:?}"
        );

        let both = write(ChangeVerification {
            non_e2e: Some(passed()),
            e2e: Some(passed()),
            component: None,
        });
        let mut changed_command = manifest.clone();
        changed_command.verify.e2e_command = "changed e2e runner".to_string();
        let status = both
            .freshness(&changed_command, &change, &backend, root)
            .unwrap();
        assert!(
            matches!(
                status,
                ProofStatus::Stale(ref reasons)
                    if reasons.iter().any(|reason| matches!(reason, StaleReason::CommandChanged { .. }))
            ),
            "expected the E2E command change to be stale, got {status:?}"
        );
    }

    #[test]
    fn freshness_refuses_a_test_level_receipt_without_content_scope() {
        let (dir, backend) = git_fixture();
        let root = dir.path();
        let change = root.join("givn/changes/demo");
        let specs = change.join("specs");
        std::fs::create_dir_all(&specs).unwrap();
        std::fs::write(
            specs.join("demo.feature"),
            "Feature: Demo\n\n  Scenario: Regular\n    Given a step\n",
        )
        .unwrap();
        let manifest = manifest();
        let head = backend.revision().unwrap();
        let digest = digest_tested_content(root, &backend, "demo", &manifest).unwrap();
        write_change_receipt(
            root,
            &change,
            "demo",
            &head,
            &manifest.verify.command,
            &manifest.verify.e2e_command,
            &digest,
            ChangeVerification {
                non_e2e: Some(ChangeTestLevelResult {
                    result: RunnerResult {
                        total: 1,
                        passed: 1,
                        failed: 0,
                        skipped: 0,
                    },
                    seconds: 0.0,
                }),
                e2e: None,
                component: None,
            },
            1,
        )
        .unwrap();

        let receipt_path = change.join(CHANGE_RECEIPT_FILE);
        let mut value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&receipt_path).unwrap()).unwrap();
        assert_eq!(value["head"], head, "the receipt must be bound to HEAD");
        value.as_object_mut().unwrap().remove("content_scope");
        std::fs::write(&receipt_path, serde_json::to_string_pretty(&value).unwrap()).unwrap();

        std::fs::write(root.join("src/lib.rs"), "pub fn fixture() -> u32 { 2 }\n").unwrap();
        let status = ChangeReceipt::read(&change)
            .unwrap()
            .freshness(&manifest, &change, &backend, root)
            .unwrap();
        assert!(
            matches!(
                status,
                ProofStatus::Stale(ref reasons)
                    if reasons.contains(&StaleReason::UnsupportedContentScope {
                        scope: "<missing>".to_string()
                    })
            ),
            "a test-level receipt without content_scope must be refused even at HEAD, got {status:?}"
        );
    }

    #[test]
    fn freshness_binds_a_receipt_with_no_applicable_scope() {
        let (dir, backend) = git_fixture();
        let root = dir.path();
        let change = root.join("givn/changes/demo");
        let specs = change.join("specs");
        std::fs::create_dir_all(&specs).unwrap();
        std::fs::write(
            specs.join("retired.feature"),
            "@givn.delta @givn.retired @dead-cap\nFeature: Dead capability\n",
        )
        .unwrap();
        let manifest = manifest();
        let write = || {
            let head = backend.revision().unwrap();
            let digest = digest_tested_content(root, &backend, "demo", &manifest).unwrap();
            write_change_receipt(
                root,
                &change,
                "demo",
                &head,
                &manifest.verify.command,
                &manifest.verify.e2e_command,
                &digest,
                ChangeVerification {
                    non_e2e: None,
                    e2e: None,
                    component: None,
                },
                1,
            )
            .unwrap();
            ChangeReceipt::read(&change).unwrap()
        };

        let receipt = write();
        assert_eq!(
            receipt
                .freshness(&manifest, &change, &backend, root)
                .unwrap(),
            ProofStatus::Current
        );

        std::fs::write(root.join("README.md"), "documentation-only change\n").unwrap();
        commit_git(root, "docs");
        let status = ChangeReceipt::read(&change)
            .unwrap()
            .freshness(&manifest, &change, &backend, root)
            .unwrap();
        assert!(
            matches!(status, ProofStatus::DocumentationOnly { .. }),
            "expected documentation-only reuse, got {status:?}"
        );

        write();
        std::fs::write(root.join("src/lib.rs"), "pub fn fixture() -> u32 { 9 }\n").unwrap();
        commit_git(root, "source");
        let status = ChangeReceipt::read(&change)
            .unwrap()
            .freshness(&manifest, &change, &backend, root)
            .unwrap();
        assert!(
            matches!(
                status,
                ProofStatus::Stale(ref reasons)
                    if reasons.iter().any(|reason| matches!(reason, StaleReason::TestedContentChanged { .. }))
            ),
            "expected a tested-content stale reason, got {status:?}"
        );
    }

    #[test]
    fn freshness_checks_each_scope_revision_once_and_binds_it_to_head() {
        let (dir, backend) = git_fixture();
        let root = dir.path();
        let change = root.join("givn/changes/demo");
        let specs = change.join("specs");
        std::fs::create_dir_all(&specs).unwrap();
        std::fs::write(
            specs.join("demo.feature"),
            "Feature: Demo\n\n  Scenario: Regular\n    Given a step\n\n  @e2e\n  Scenario: Browser\n    Given a browser\n",
        )
        .unwrap();
        let manifest = manifest();
        let head = backend.revision().unwrap();
        let digest = digest_tested_content(root, &backend, "demo", &manifest).unwrap();
        let passed = || ChangeTestLevelResult {
            result: RunnerResult {
                total: 2,
                passed: 2,
                failed: 0,
                skipped: 0,
            },
            seconds: 0.0,
        };
        write_change_receipt(
            root,
            &change,
            "demo",
            &head,
            &manifest.verify.command,
            &manifest.verify.e2e_command,
            &digest,
            ChangeVerification {
                non_e2e: Some(passed()),
                e2e: Some(passed()),
                component: None,
            },
            1,
        )
        .unwrap();

        let first = unreachable_commit(root, "unreachable-one");
        let second = unreachable_commit(root, "unreachable-two");
        let path = change.join(CHANGE_RECEIPT_FILE);
        let mut value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        value["head"] = serde_json::json!(first);
        value["test_level_evidence"]["non_e2e"]["inputs"]["revision"] = serde_json::json!(first);
        value["test_level_evidence"]["e2e"]["inputs"]["revision"] = serde_json::json!(second);
        std::fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();

        let status = ChangeReceipt::read(&change)
            .unwrap()
            .freshness(&manifest, &change, &backend, root)
            .unwrap();
        let ProofStatus::Stale(reasons) = status else {
            panic!("expected stale reasons, got {status:?}");
        };
        assert_eq!(
            reasons
                .iter()
                .filter(|reason| matches!(reason, StaleReason::TestedRevisionUnavailable { .. }))
                .count(),
            2,
            "{reasons:?}"
        );
        assert!(
            reasons.contains(&StaleReason::EvidenceRevisionMismatch {
                test_level: TEST_LEVEL_E2E.to_string(),
                head: first,
                evidence: second,
            }),
            "{reasons:?}"
        );
    }

    #[test]
    fn schema_1_and_unknown_schemas_keep_the_compatibility_boundary() {
        let (dir, backend) = git_fixture();
        let root = dir.path();
        let change = root.join("givn/changes/demo");
        std::fs::create_dir_all(change.join("specs")).unwrap();
        let manifest = manifest();
        let write = |schema: u32, scope: Option<&str>| {
            let head = backend.revision().unwrap();
            let mut value = serde_json::json!({
                "schema": schema,
                "change": "demo",
                "status": "passed",
                "head": head,
                "features_path": "givn/changes/demo/specs",
                "features_digest": digest_features(&change.join("specs")).unwrap(),
                "command_digest": digest_text(&manifest.verify.command),
                "command": manifest.verify.command,
                "runner_exit": 0,
                "result": {"scope": null, "total": 1, "passed": 1, "failed": 0, "skipped": 0},
                "finished_at_unix": 1,
            });
            if schema == 2 {
                value["tested_content_digest"] = serde_json::json!(
                    digest_tested_content(root, &backend, "demo", &manifest).unwrap()
                );
                value["content_scope"] = serde_json::json!(scope.unwrap_or(CONTENT_SCOPE));
            }
            std::fs::create_dir_all(change.join("verification")).unwrap();
            std::fs::write(
                change.join(CHANGE_RECEIPT_FILE),
                serde_json::to_string_pretty(&value).unwrap(),
            )
            .unwrap();
            ChangeReceipt::read(&change).unwrap()
        };

        let schema_1 = write(1, None);
        let status = schema_1
            .freshness(&manifest, &change, &backend, root)
            .unwrap();
        assert_eq!(status, ProofStatus::Current);

        let unknown = write(99, None);
        assert_eq!(
            unknown
                .freshness(&manifest, &change, &backend, root)
                .unwrap(),
            ProofStatus::Stale(vec![StaleReason::UnsupportedReceiptSchema { schema: 99 }])
        );

        let future_scope = write(2, Some("change-proof/v2"));
        assert_eq!(
            future_scope
                .freshness(&manifest, &change, &backend, root)
                .unwrap(),
            ProofStatus::Stale(vec![StaleReason::UnsupportedContentScope {
                scope: "change-proof/v2".to_string()
            }])
        );
    }

    #[test]
    fn a_schema_4_receipt_serializes_test_levels_and_reads_a_legacy_regular_key() {
        let (dir, backend) = git_fixture();
        let root = dir.path();
        let change = root.join("givn/changes/demo");
        let specs = change.join("specs");
        std::fs::create_dir_all(&specs).unwrap();
        std::fs::write(
            specs.join("demo.feature"),
            "Feature: Demo\n\n  Scenario: Regular\n    Given a step\n",
        )
        .unwrap();
        let manifest = manifest();
        let head = backend.revision().unwrap();
        let digest = digest_tested_content(root, &backend, "demo", &manifest).unwrap();
        write_change_receipt(
            root,
            &change,
            "demo",
            &head,
            &manifest.verify.command,
            &manifest.verify.e2e_command,
            &digest,
            ChangeVerification {
                non_e2e: Some(ChangeTestLevelResult {
                    result: RunnerResult {
                        total: 1,
                        passed: 1,
                        failed: 0,
                        skipped: 0,
                    },
                    seconds: 0.0,
                }),
                e2e: None,
                component: None,
            },
            1,
        )
        .unwrap();

        let receipt_path = change.join(CHANGE_RECEIPT_FILE);
        let mut value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&receipt_path).unwrap()).unwrap();
        assert_eq!(value["schema"], 4);
        assert!(value["test_levels"]["non_e2e"].is_object());
        assert!(value["test_levels"].get("regular").is_none());
        assert!(value["test_level_evidence"]["non_e2e"].is_object());
        assert!(value.get("scopes").is_none());
        assert!(value.get("scope_evidence").is_none());

        let mut levels = value["test_levels"].as_object().unwrap().clone();
        let non_e2e = levels.remove("non_e2e").unwrap();
        levels.insert("regular".to_string(), non_e2e);
        let mut evidence = value["test_level_evidence"].as_object().unwrap().clone();
        let non_e2e_evidence = evidence.remove("non_e2e").unwrap();
        evidence.insert("regular".to_string(), non_e2e_evidence);
        value["schema"] = serde_json::json!(3);
        value["scopes"] = serde_json::Value::Object(levels);
        value["scope_evidence"] = serde_json::Value::Object(evidence);
        value.as_object_mut().unwrap().remove("test_levels");
        value.as_object_mut().unwrap().remove("test_level_evidence");
        std::fs::write(&receipt_path, serde_json::to_string_pretty(&value).unwrap()).unwrap();

        let receipt = ChangeReceipt::read(&change).unwrap();
        assert_eq!(receipt.schema, 3);
        assert!(receipt.test_levels.contains_key(TEST_LEVEL_NON_E2E));
        assert!(receipt.test_level_evidence.contains_key(TEST_LEVEL_NON_E2E));
        assert!(!receipt.test_levels.contains_key(TEST_LEVEL_NON_E2E_LEGACY));
    }

    #[test]
    fn runner_result_reads_counts_and_ignores_unknown_fields() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("change.json");
        std::fs::write(
            &path,
            r#"{"scope":"legacy","total":2,"passed":2,"failed":0,"skipped":0,"extra":true}"#,
        )
        .unwrap();
        let result = RunnerResult::read(&path).unwrap();
        assert_eq!(result.total, 2);
        assert_eq!(result.passed, 2);
    }

    #[test]
    fn runner_result_rejects_every_untrusted_shape() {
        let dir = temp_receipt_dir();
        let path = dir.path().join("regular.json");
        let write = |json: &str| std::fs::write(&path, json).unwrap();

        write(r#"{"total":2,"passed":2,"failed":0,"skipped":0}"#);
        assert!(RunnerResult::read(&path).is_ok());

        write(r#"{"total":0,"passed":0,"failed":0,"skipped":0}"#);
        assert!(
            RunnerResult::read(&path)
                .unwrap_err()
                .to_string()
                .contains("zero scenarios")
        );

        write(r#"{"total":2,"passed":1,"failed":1,"skipped":0}"#);
        assert!(
            RunnerResult::read(&path)
                .unwrap_err()
                .to_string()
                .contains("failed")
        );

        write(r#"{"total":2,"passed":1,"failed":0,"skipped":1}"#);
        assert!(
            RunnerResult::read(&path)
                .unwrap_err()
                .to_string()
                .contains("skipped")
        );

        write(r#"{"total":3,"passed":2,"failed":0,"skipped":0}"#);
        assert!(
            RunnerResult::read(&path)
                .unwrap_err()
                .to_string()
                .contains("reconcile")
        );

        write("{ not json");
        assert!(
            RunnerResult::read(&path)
                .unwrap_err()
                .to_string()
                .contains("malformed")
        );

        std::fs::remove_file(&path).unwrap();
        let error = RunnerResult::read(&path).unwrap_err().to_string();
        assert!(error.contains("no runner result"), "{error}");
        assert!(error.starts_with("verification blocked:"), "{error}");
    }

    #[test]
    fn evidence_paths_cover_archive_readme_and_coverage_outputs() {
        let manifest = Manifest::load_embedded().unwrap();
        let root = Path::new("/project");
        assert!(is_evidence_path(
            root,
            "demo",
            &manifest,
            Path::new("/project/givn/archive/demo/results/regular.json")
        ));
        assert!(is_evidence_path(
            root,
            "demo",
            &manifest,
            Path::new("givn/archive/demo/verification.json")
        ));
        if manifest.addons.readme {
            assert!(is_evidence_path(
                root,
                "demo",
                &manifest,
                Path::new("README.md")
            ));
        }
        assert!(!is_evidence_path(
            root,
            "demo",
            &manifest,
            Path::new("givn/specs/demo.feature")
        ));
        assert!(!is_evidence_path(
            root,
            "demo",
            &manifest,
            Path::new("src/lib.rs")
        ));
    }

    fn rebuild_project(design: &str, corpus: Option<&str>) -> tempfile::TempDir {
        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path();
        let change = root.join("givn/changes/rebuild");
        std::fs::create_dir_all(&change).unwrap();
        std::fs::write(
            change.join("proposal.md"),
            "# Proposal: rebuild\n\nBehavior change: none\n",
        )
        .unwrap();
        std::fs::write(change.join(".givn-skip"), "specs\n").unwrap();
        std::fs::write(root.join("givn/config.yaml"), "addons:\n  ise: true\n").unwrap();
        std::fs::write(
            change.join("config-lock.yaml"),
            "version: 1\naddons:\n  ise: true\noverrides: []\n",
        )
        .unwrap();
        std::fs::write(change.join("design.md"), design).unwrap();
        if let Some(corpus) = corpus {
            let specs = root.join("givn/specs/demo");
            std::fs::create_dir_all(&specs).unwrap();
            std::fs::write(specs.join("demo.feature"), corpus).unwrap();
        }
        dir
    }

    #[test]
    fn an_adopted_rebuild_requires_change_verification() {
        let dir = rebuild_project(
            "**Decides D1: a whole-system rebuild with `Rebuild outcome: adopt`.**\n\n\
             Rebuild scope: system\nRebuild access: working-tree\nRebuild outcome: adopt\n",
            Some(
                "Feature: Demo\n\n  Scenario: One\n    Given a step\n\n  Scenario: Two\n    Given a step\n",
            ),
        );
        let root = dir.path();
        let change = root.join("givn/changes/rebuild");
        assert!(change_verification_required(root, &change).unwrap());
        assert_eq!(
            crate::ise::adopt::adopted_component_test_level(root, &change).unwrap(),
            Some(2)
        );
    }

    #[test]
    fn a_change_without_an_adopt_outcome_needs_no_component_test_level() {
        let dir = rebuild_project(
            "**Decides D1: a formatting fix.**\n",
            Some("Feature: Demo\n\n  Scenario: One\n    Given a step\n"),
        );
        let root = dir.path();
        let change = root.join("givn/changes/rebuild");
        assert!(!change_verification_required(root, &change).unwrap());
        assert_eq!(
            crate::ise::adopt::adopted_component_test_level(root, &change).unwrap(),
            None
        );
    }

    #[test]
    fn an_invalid_rebuild_outcome_is_refused_by_the_adopt_gate() {
        let dir = rebuild_project(
            "Rebuild scope: component\nRebuild access: working-tree\nRebuild outcome: ship\n",
            None,
        );
        let root = dir.path();
        let change = root.join("givn/changes/rebuild");
        let error = crate::ise::adopt::adopted_component_test_level(root, &change)
            .expect_err("an invalid outcome is refused");
        let message = format!("{error:#}");
        assert!(message.contains("Rebuild outcome:"), "{message}");
        assert!(message.contains("ship"), "{message}");
    }

    #[test]
    fn a_discard_outcome_needs_no_component_test_level() {
        let dir = rebuild_project(
            "Rebuild scope: component\nRebuild access: clean-room\nRebuild outcome: discard\n",
            Some("Feature: Demo\n\n  Scenario: One\n    Given a step\n"),
        );
        let root = dir.path();
        let change = root.join("givn/changes/rebuild");
        assert!(!change_verification_required(root, &change).unwrap());
        assert_eq!(
            crate::ise::adopt::adopted_component_test_level(root, &change).unwrap(),
            None
        );
    }

    #[test]
    fn an_adopt_outcome_with_no_component_units_needs_no_component_test_level() {
        let dir = rebuild_project(
            "Rebuild scope: system\nRebuild access: working-tree\nRebuild outcome: adopt\n",
            None,
        );
        let root = dir.path();
        let change = root.join("givn/changes/rebuild");
        assert!(!change_verification_required(root, &change).unwrap());
        assert_eq!(
            crate::ise::adopt::adopted_component_test_level(root, &change).unwrap(),
            None
        );
    }

    #[test]
    fn an_adopted_rebuild_that_executes_too_few_units_is_refused() {
        let dir = rebuild_project(
            "Rebuild scope: system\nRebuild access: working-tree\nRebuild outcome: adopt\n",
            None,
        );
        let root = dir.path();
        let change = root.join("givn/changes/rebuild");
        let specs = root.join("givn/specs/demo");
        std::fs::create_dir_all(&specs).unwrap();
        std::fs::write(
            specs.join("demo.feature"),
            "Feature: Demo\n\n  Scenario: One\n    Given a step\n\n  Scenario: Two\n    Given a step\n",
        )
        .unwrap();
        let manifest = manifest();
        let digest = digest_features(&root.join(&manifest.verify.features_path)).unwrap();
        let receipt = ChangeReceipt {
            schema: 3,
            change: "rebuild".to_string(),
            status: "green".to_string(),
            head: "head".to_string(),
            features_path: "change-specs".to_string(),
            features_digest: "delta".to_string(),
            command_digest: "command".to_string(),
            command: None,
            tested_content_digest: None,
            content_scope: None,
            runner_exit: 0,
            result: RunnerResult {
                total: 1,
                passed: 1,
                failed: 0,
                skipped: 0,
            },
            test_levels: BTreeMap::new(),
            test_level_evidence: BTreeMap::new(),
            component: Some(ChangeComponentEvidence {
                features_path: manifest.verify.features_path.clone(),
                features_digest: digest,
                result: RunnerResult {
                    total: 1,
                    passed: 1,
                    failed: 0,
                    skipped: 0,
                },
            }),
            finished_at_unix: 0,
        };
        let backend = crate::scm::Backend::Git(crate::git::Worktree::at(root));
        let reasons = receipt
            .component_stale_reasons(root, &backend, &manifest, &change, "head", 2, &mut false)
            .unwrap();
        assert_eq!(
            reasons,
            vec![
                StaleReason::ComponentEvidenceCountMismatch {
                    executed: 1,
                    declared: 2,
                },
                StaleReason::TestLevelEvidenceMissing {
                    test_level: "component".to_string(),
                },
            ]
        );
    }
}
