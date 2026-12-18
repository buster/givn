//! Harness-neutral visual approval request, receipt, and version 1 digest.
//!
//! A request records the version 1 digest of the deterministic
//! `visual-diff.md` and the visual contract Markdown. A decision binds the
//! request id and digest to an approved or rejected receipt. Both files live
//! under the change `verification/` directory and are written atomically.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::config::user_interfaces::UserInterfaceDeclaration;
use crate::visual::VisualFinding;
use crate::visual::contract::VisualDesignContract;
use crate::visual::diff::VisualDiffReport;

/// File name of the pending visual approval request.
pub const REQUEST_FILE: &str = "visual-approval-request.json";
/// File name of the visual approval receipt.
pub const RECEIPT_FILE: &str = "visual-approval-receipt.json";
/// Change-relative directory carrying the approval records.
pub const VERIFICATION_DIRECTORY: &str = "verification";
/// Version of the visual approval digest stream.
pub const DIGEST_VERSION: u32 = 1;
/// Algorithm name recorded with the digest.
pub const DIGEST_ALGORITHM: &str = "sha256";
/// Schema version of a request or receipt.
pub const SCHEMA_VERSION: u32 = 1;
/// Status recorded by a pending request.
pub const REQUEST_STATUS_PENDING: &str = "pending";

/// The human decision recorded in a receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ApprovalDecision {
    Approved,
    Rejected,
}

impl ApprovalDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }
}

/// The channel through which a decision was recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ApprovalChannel {
    AgentMediated,
    Tty,
}

impl ApprovalChannel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AgentMediated => "agent-mediated",
            Self::Tty => "tty",
        }
    }
}

/// The pending visual approval request written by `givn visual request`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualApprovalRequest {
    pub schema: u32,
    pub change: String,
    pub request_id: String,
    pub status: String,
    pub digest_version: u32,
    pub digest_algorithm: String,
    pub digest: String,
    pub requested_at: u64,
}

/// The visual approval receipt written by `givn visual approve|reject`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualApprovalReceipt {
    pub schema: u32,
    pub change: String,
    pub decision: ApprovalDecision,
    pub digest_version: u32,
    pub digest_algorithm: String,
    pub digest: String,
    pub request_id: String,
    pub timestamp: u64,
    pub approval_channel: ApprovalChannel,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// The `VisualApproval` Component interface.
pub struct VisualApproval;

impl VisualApproval {
    /// The pending request path inside a change directory.
    pub fn request_path(change_dir: &Path) -> PathBuf {
        change_dir.join(VERIFICATION_DIRECTORY).join(REQUEST_FILE)
    }

    /// The receipt path inside a change directory.
    pub fn receipt_path(change_dir: &Path) -> PathBuf {
        change_dir.join(VERIFICATION_DIRECTORY).join(RECEIPT_FILE)
    }

    /// Refusal findings for the change's visual approval receipt.
    ///
    /// An absent receipt yields one missing finding; a malformed, rejected,
    /// unsupported-version, or stale receipt yields its finding. An approved
    /// receipt whose digest matches the recomputed version 1 digest yields no
    /// finding.
    pub fn gate_findings(project_root: &Path, change_dir: &Path) -> Result<Vec<VisualFinding>> {
        let relative = format!("{VERIFICATION_DIRECTORY}/{RECEIPT_FILE}");
        let path = Self::receipt_path(change_dir);
        let change_id = change_dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_string();
        let content = match std::fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(vec![VisualFinding {
                    path: relative,
                    message: "Visual approval receipt is missing; run `givn visual request --change <id>` and record the approval decision".to_string(),
                }]);
            }
            Err(error) => {
                return Ok(vec![VisualFinding {
                    path: relative,
                    message: format!("Visual approval receipt could not be read: {error}"),
                }]);
            }
        };
        let receipt: VisualApprovalReceipt = match serde_json::from_str(&content) {
            Ok(receipt) => receipt,
            Err(error) => {
                return Ok(vec![VisualFinding {
                    path: relative,
                    message: format!("Visual approval receipt is malformed: {error}"),
                }]);
            }
        };
        if receipt.schema != SCHEMA_VERSION {
            return Ok(vec![VisualFinding {
                path: relative,
                message: format!(
                    "Visual approval receipt has unsupported schema {}; expected {SCHEMA_VERSION}",
                    receipt.schema
                ),
            }]);
        }
        if receipt.change != change_id {
            return Ok(vec![VisualFinding {
                path: relative,
                message: format!(
                    "Visual approval receipt belongs to change '{}', not '{change_id}'",
                    receipt.change
                ),
            }]);
        }
        if receipt.digest_version != DIGEST_VERSION {
            return Ok(vec![VisualFinding {
                path: relative,
                message: format!(
                    "Visual approval receipt has unsupported digest version {}; expected {DIGEST_VERSION}",
                    receipt.digest_version
                ),
            }]);
        }
        if receipt.digest_algorithm != DIGEST_ALGORITHM {
            return Ok(vec![VisualFinding {
                path: relative,
                message: format!(
                    "Visual approval receipt has unsupported digest algorithm '{}'; expected {DIGEST_ALGORITHM}",
                    receipt.digest_algorithm
                ),
            }]);
        }
        if receipt.request_id.trim().is_empty() {
            return Ok(vec![VisualFinding {
                path: relative,
                message: "Visual approval receipt is malformed: missing request id".to_string(),
            }]);
        }
        if receipt.decision == ApprovalDecision::Rejected {
            return Ok(vec![VisualFinding {
                path: relative,
                message: format!(
                    "Visual approval receipt is rejected for change '{change_id}'; record an approval decision after the human reviews visual-diff.md"
                ),
            }]);
        }
        let current = Self::digest(project_root, change_dir)?;
        if current != receipt.digest {
            return Ok(vec![VisualFinding {
                path: relative,
                message: "Visual approval receipt is stale: the visual diff or visual contract changed; run `givn visual request --change <id>` and record a new approval decision".to_string(),
            }]);
        }
        Ok(Vec::new())
    }

    /// Refresh `visual-diff.md` and write a pending request for the change.
    pub fn request(
        project_root: &Path,
        change_dir: &Path,
        change_id: &str,
    ) -> Result<VisualApprovalRequest> {
        let interfaces = UserInterfaceDeclaration::effective_for_change(project_root, change_dir)?;
        if !interfaces.has_visual_interface() {
            bail!(
                "visual approval requires a declared web or tui user interface; effective interfaces: {}",
                interfaces.display()
            );
        }
        if design_records_visual_change_none(change_dir)? {
            bail!("the change records `Visual change: none` and has no visual diff to approve");
        }
        let entries = VisualDiffReport::refresh_for_change(project_root, change_dir, &interfaces)?;
        if entries.is_empty() {
            bail!(
                "the change has no visual diff to approve; record affected screens in the Visual Design Contract"
            );
        }
        let digest = Self::digest(project_root, change_dir)?;
        let requested_at = crate::proof::unix_now();
        let request_id = Self::request_id(change_id, DIGEST_VERSION, &digest, requested_at);
        let request = VisualApprovalRequest {
            schema: SCHEMA_VERSION,
            change: change_id.to_string(),
            request_id,
            status: REQUEST_STATUS_PENDING.to_string(),
            digest_version: DIGEST_VERSION,
            digest_algorithm: DIGEST_ALGORITHM.to_string(),
            digest,
            requested_at,
        };
        write_json_atomic(&Self::request_path(change_dir), &request)?;
        Ok(request)
    }

    /// Record an approved or rejected decision against the pending request.
    pub fn record_decision(
        project_root: &Path,
        change_dir: &Path,
        change_id: &str,
        decision: ApprovalDecision,
        channel: ApprovalChannel,
        note: Option<&str>,
    ) -> Result<VisualApprovalReceipt> {
        let request = load_pending_request(change_dir, change_id)?;
        let current = Self::digest(project_root, change_dir)?;
        if current != request.digest {
            bail!(
                "Visual approval request is stale: the visual diff or visual contract changed; run `givn visual request --change {change_id}` again"
            );
        }
        let note = note
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_string);
        let receipt = VisualApprovalReceipt {
            schema: SCHEMA_VERSION,
            change: change_id.to_string(),
            decision,
            digest_version: DIGEST_VERSION,
            digest_algorithm: DIGEST_ALGORITHM.to_string(),
            digest: request.digest,
            request_id: request.request_id,
            timestamp: crate::proof::unix_now(),
            approval_channel: channel,
            note,
        };
        write_json_atomic(&Self::receipt_path(change_dir), &receipt)?;
        Ok(receipt)
    }

    /// Compute the version 1 digest over `visual-diff.md`,
    /// `docs/design/design-system.md`, and sorted `docs/design/screens/**/*.md`.
    pub fn digest(project_root: &Path, change_dir: &Path) -> Result<String> {
        let diff_path = change_dir.join(VisualDiffReport::FILE_NAME);
        let diff = std::fs::read(&diff_path).with_context(|| {
            format!(
                "read '{}' for the visual approval digest",
                diff_path.display()
            )
        })?;
        let design_system_path = project_root.join("docs/design/design-system.md");
        let design_system = std::fs::read(&design_system_path).with_context(|| {
            format!(
                "read '{}' for the visual approval digest",
                design_system_path.display()
            )
        })?;
        let mut inputs: Vec<(String, Vec<u8>)> = vec![
            (VisualDiffReport::FILE_NAME.to_string(), diff),
            ("docs/design/design-system.md".to_string(), design_system),
        ];
        let screens = project_root.join("docs/design/screens");
        for relative in screen_markdown_paths(project_root, &screens)? {
            let path = project_root.join(&relative);
            let bytes = std::fs::read(&path).with_context(|| {
                format!("read '{}' for the visual approval digest", path.display())
            })?;
            inputs.push((relative, bytes));
        }
        let mut stream = Vec::new();
        stream.extend_from_slice(b"givn-visual-approval-digest\n");
        stream.extend_from_slice(format!("version: {DIGEST_VERSION}\n").as_bytes());
        stream.extend_from_slice(format!("algorithm: {DIGEST_ALGORITHM}\n").as_bytes());
        for (label, bytes) in &inputs {
            stream.extend_from_slice(format!("input: {label}\n").as_bytes());
            stream.extend_from_slice(format!("bytes: {}\n", bytes.len()).as_bytes());
            stream.extend_from_slice(bytes);
            stream.extend_from_slice(b"\n");
        }
        let mut hasher = Sha256::new();
        hasher.update(&stream);
        Ok(hex_lower(&hasher.finalize()))
    }

    /// Derive the request id from the change, digest version, digest, and timestamp.
    pub fn request_id(
        change_id: &str,
        digest_version: u32,
        digest: &str,
        requested_at: u64,
    ) -> String {
        let mut hasher = Sha256::new();
        hasher
            .update(format!("{change_id}\n{digest_version}\n{digest}\n{requested_at}").as_bytes());
        let hex = hex_lower(&hasher.finalize());
        format!("va-{}", &hex[..16])
    }
}

fn design_records_visual_change_none(change_dir: &Path) -> Result<bool> {
    let path = change_dir.join("design.md");
    let design = match std::fs::read_to_string(&path) {
        Ok(design) => design,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error).with_context(|| format!("read '{}'", path.display())),
    };
    Ok(VisualDesignContract::parse(&design).is_some_and(|section| section.visual_change_none))
}

fn load_pending_request(change_dir: &Path, change_id: &str) -> Result<VisualApprovalRequest> {
    let path = VisualApproval::request_path(change_dir);
    let content = match std::fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => bail!(
            "Visual approval request is missing at '{}'; run `givn visual request --change {change_id}` first",
            path.display()
        ),
        Err(error) => {
            return Err(error)
                .with_context(|| format!("read Visual approval request '{}'", path.display()));
        }
    };
    let request: VisualApprovalRequest = serde_json::from_str(&content).map_err(|error| {
        anyhow::anyhow!(
            "Visual approval request '{}' is malformed: {error}",
            path.display()
        )
    })?;
    validate_request(&request, change_id)?;
    Ok(request)
}

fn validate_request(request: &VisualApprovalRequest, change_id: &str) -> Result<()> {
    if request.schema != SCHEMA_VERSION {
        bail!(
            "Visual approval request has unsupported schema {}; expected {SCHEMA_VERSION}",
            request.schema
        );
    }
    if request.change != change_id {
        bail!(
            "Visual approval request belongs to change '{}', not '{change_id}'",
            request.change
        );
    }
    if request.status != REQUEST_STATUS_PENDING {
        bail!(
            "Visual approval request status '{}' is not pending",
            request.status
        );
    }
    if request.digest_version != DIGEST_VERSION {
        bail!(
            "Visual approval request has unsupported digest version {}; expected {DIGEST_VERSION}",
            request.digest_version
        );
    }
    if request.digest_algorithm != DIGEST_ALGORITHM {
        bail!(
            "Visual approval request has unsupported digest algorithm '{}'; expected {DIGEST_ALGORITHM}",
            request.digest_algorithm
        );
    }
    if request.request_id.trim().is_empty() {
        bail!("Visual approval request is malformed: missing request id");
    }
    if request.digest.trim().is_empty() {
        bail!("Visual approval request is malformed: missing digest");
    }
    Ok(())
}

fn screen_markdown_paths(project_root: &Path, screens: &Path) -> Result<Vec<String>> {
    let mut relative_paths = Vec::new();
    collect_markdown_files(project_root, screens, &mut relative_paths)?;
    relative_paths.sort();
    Ok(relative_paths)
}

fn collect_markdown_files(
    project_root: &Path,
    directory: &Path,
    relative_paths: &mut Vec<String>,
) -> Result<()> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(error).with_context(|| {
                format!(
                    "read '{}' for the visual approval digest",
                    directory.display()
                )
            });
        }
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_markdown_files(project_root, &path, relative_paths)?;
        } else if path.is_file() && path.extension().is_some_and(|extension| extension == "md") {
            let relative = path
                .strip_prefix(project_root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            relative_paths.push(relative);
        }
    }
    Ok(())
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let parent = path
        .parent()
        .context("visual approval record path has no parent directory")?;
    std::fs::create_dir_all(parent).with_context(|| format!("create '{}'", parent.display()))?;
    let mut json =
        serde_json::to_string_pretty(value).context("serialize visual approval record")?;
    json.push('\n');
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("visual-approval-record.json");
    let temporary = parent.join(format!(".{file_name}.tmp-{}", std::process::id()));
    if let Err(error) = std::fs::write(&temporary, json.as_bytes()) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error).with_context(|| format!("write temporary '{}'", temporary.display()));
    }
    if let Err(error) = std::fs::rename(&temporary, path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error).with_context(|| format!("publish '{}'", path.display()));
    }
    Ok(())
}

fn hex_lower(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::*;

    const VISUAL_DIFF: &str = "# Visual diff report: demo\n\n| Status | Canonical screen reference | Before | After |\n|---|---|---|---|\n";
    const DESIGN_SYSTEM: &str = "# Design system\n\nGlobal design rules.\n";
    const READER_SCREEN: &str = "# Screen: reader\n\n## Hierarchy\n\nPrimary content first.\n";
    const OTHER_SCREEN: &str = "# Screen: other\n";

    fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let directory = tempfile::tempdir().expect("temp dir");
        let root = directory.path().to_path_buf();
        let change = root.join("givn/changes/demo");
        std::fs::create_dir_all(change.join("evidence/visual/screens/reader"))
            .expect("create change evidence dir");
        std::fs::create_dir_all(root.join("docs/design/screens/nested"))
            .expect("create screens dir");
        std::fs::create_dir_all(root.join("docs/design/screens/reader"))
            .expect("create reader reference dir");
        std::fs::write(change.join(VisualDiffReport::FILE_NAME), VISUAL_DIFF)
            .expect("write visual diff");
        std::fs::write(root.join("docs/design/design-system.md"), DESIGN_SYSTEM)
            .expect("write design system");
        std::fs::write(root.join("docs/design/screens/reader.md"), READER_SCREEN)
            .expect("write reader screen description");
        std::fs::write(
            root.join("docs/design/screens/nested/other.md"),
            OTHER_SCREEN,
        )
        .expect("write nested screen description");
        std::fs::write(root.join("docs/design/tokens.json"), "{}\n").expect("write tokens");
        std::fs::write(root.join("givn/config.yaml"), "user-interfaces: [web]\n")
            .expect("write config");
        std::fs::write(change.join("review.md"), "REVIEW: PASS\n").expect("write review");
        std::fs::write(
            change.join("design.md"),
            "# Design: fixture\n\n## Visual Design Contract\n\n- Interface: web\n- Screens: reader (default)\n",
        )
        .expect("write design");
        let specs = change.join("specs/visual-fixture");
        std::fs::create_dir_all(&specs).expect("create delta specs dir");
        std::fs::write(
            specs.join("visual-fixture.feature"),
            "@givn.delta @visual-fixture\nFeature: Visual fixture\n\n  @givn.added @e2e\n  Scenario: Consumer records the reader default visual reference\n    Given a fixture screen state\n    Then record visual reference \"docs/design/screens/reader/360x780--default.png\"\n",
        )
        .expect("write delta feature");
        std::fs::write(
            change.join("evidence/visual/screens/reader/360x780--default.png"),
            b"first bytes",
        )
        .expect("write evidence");
        std::fs::write(
            root.join("docs/design/screens/reader/360x780--default.png"),
            b"canonical bytes",
        )
        .expect("write canonical reference");
        (directory, root, change)
    }

    #[test]
    fn digest_version_one_matches_the_canonical_length_delimited_stream() {
        let (_directory, root, change) = fixture();
        assert_eq!(
            VisualApproval::digest(&root, &change).expect("digest"),
            "a63cffcd1180dca2c4f1d5fbd9e26e1d116ba461566799ec5bd1f0ca6b7907f1"
        );
    }

    #[test]
    fn digest_excludes_binaries_tokens_verification_and_other_markdown() {
        let (_directory, root, change) = fixture();
        let initial = VisualApproval::digest(&root, &change).expect("digest");

        std::fs::write(root.join("docs/design/tokens.json"), "{\"color\":{}}\n")
            .expect("change tokens");
        std::fs::write(change.join("review.md"), "REVIEW: PASS\nchanged\n").expect("change review");
        std::fs::write(change.join("design.md"), "# Design\nchanged\n").expect("change design");
        std::fs::write(
            change.join("evidence/visual/screens/reader/360x780--default.png"),
            b"rewritten first bytes",
        )
        .expect("rewrite evidence");
        std::fs::write(
            root.join("docs/design/screens/reader/360x780--default.png"),
            b"rewritten canonical bytes",
        )
        .expect("rewrite canonical reference");
        std::fs::write(root.join("docs/design/screens/reader/notes.txt"), "ignored")
            .expect("write non-markdown screenshot note");

        assert_eq!(
            VisualApproval::digest(&root, &change).expect("digest"),
            initial
        );
    }

    #[test]
    fn digest_tracks_the_diff_design_system_and_screen_markdown() {
        let (_directory, root, change) = fixture();
        let initial = VisualApproval::digest(&root, &change).expect("digest");

        let visual_diff = change.join(VisualDiffReport::FILE_NAME);
        let original_diff = std::fs::read_to_string(&visual_diff).expect("read diff");
        std::fs::write(&visual_diff, format!("{original_diff}\nchanged\n")).expect("change diff");
        let changed_diff = VisualApproval::digest(&root, &change).expect("digest");
        assert_ne!(changed_diff, initial);
        std::fs::write(&visual_diff, &original_diff).expect("restore diff");

        let design_system = root.join("docs/design/design-system.md");
        std::fs::write(&design_system, format!("{DESIGN_SYSTEM}\nchanged\n"))
            .expect("change design system");
        assert_ne!(
            VisualApproval::digest(&root, &change).expect("digest"),
            initial
        );
        std::fs::write(&design_system, DESIGN_SYSTEM).expect("restore design system");

        let reader = root.join("docs/design/screens/reader.md");
        std::fs::write(&reader, format!("{READER_SCREEN}\nchanged\n")).expect("change screen");
        assert_ne!(
            VisualApproval::digest(&root, &change).expect("digest"),
            initial
        );
        std::fs::write(&reader, READER_SCREEN).expect("restore screen");

        let nested = root.join("docs/design/screens/nested/other.md");
        std::fs::write(&nested, format!("{OTHER_SCREEN}\nchanged\n"))
            .expect("change nested screen");
        assert_ne!(
            VisualApproval::digest(&root, &change).expect("digest"),
            initial
        );
        std::fs::write(&nested, OTHER_SCREEN).expect("restore nested screen");

        std::fs::write(
            root.join("docs/design/screens/extra.md"),
            "# Screen: extra\n",
        )
        .expect("add screen description");
        assert_ne!(
            VisualApproval::digest(&root, &change).expect("digest"),
            initial
        );
    }

    #[test]
    fn request_writes_a_pending_record_with_a_derived_request_id() {
        let (_directory, root, change) = fixture();
        let request = VisualApproval::request(&root, &change, "demo").expect("request");
        assert_eq!(request.schema, 1);
        assert_eq!(request.change, "demo");
        assert_eq!(request.status, "pending");
        assert_eq!(request.digest_version, 1);
        assert_eq!(request.digest_algorithm, "sha256");
        assert_eq!(
            request.request_id,
            VisualApproval::request_id("demo", 1, &request.digest, request.requested_at)
        );
        assert_eq!(
            VisualApproval::request_id(
                "demo",
                1,
                "a63cffcd1180dca2c4f1d5fbd9e26e1d116ba461566799ec5bd1f0ca6b7907f1",
                1767225600
            ),
            "va-f8f54d46fc0d7815"
        );
        let written: VisualApprovalRequest = serde_json::from_str(
            &std::fs::read_to_string(VisualApproval::request_path(&change)).expect("read request"),
        )
        .expect("parse request");
        assert_eq!(written, request);
        let entries: Vec<PathBuf> = std::fs::read_dir(change.join("verification"))
            .expect("read verification dir")
            .flatten()
            .map(|entry| entry.path())
            .collect();
        assert_eq!(entries, vec![VisualApproval::request_path(&change)]);
    }

    #[test]
    fn decision_requires_a_pending_request_and_refuses_a_stale_request() {
        let (_directory, root, change) = fixture();
        let error = VisualApproval::record_decision(
            &root,
            &change,
            "demo",
            ApprovalDecision::Approved,
            ApprovalChannel::AgentMediated,
            None,
        )
        .expect_err("missing request must refuse");
        assert!(
            error.to_string().contains("Visual approval request"),
            "{error}"
        );
        assert!(!VisualApproval::receipt_path(&change).exists());

        VisualApproval::request(&root, &change, "demo").expect("request");
        let visual_diff = change.join(VisualDiffReport::FILE_NAME);
        let original = std::fs::read_to_string(&visual_diff).expect("read diff");
        std::fs::write(&visual_diff, format!("{original}\nchanged\n")).expect("change diff");
        let error = VisualApproval::record_decision(
            &root,
            &change,
            "demo",
            ApprovalDecision::Approved,
            ApprovalChannel::AgentMediated,
            None,
        )
        .expect_err("stale request must refuse");
        assert!(error.to_string().contains("stale"), "{error}");
        assert!(!VisualApproval::receipt_path(&change).exists());
    }

    #[test]
    fn decision_binds_the_request_id_digest_and_channel() {
        let (_directory, root, change) = fixture();
        let request = VisualApproval::request(&root, &change, "demo").expect("request");
        let receipt = VisualApproval::record_decision(
            &root,
            &change,
            "demo",
            ApprovalDecision::Rejected,
            ApprovalChannel::AgentMediated,
            Some("  layout regressed  "),
        )
        .expect("record decision");
        assert_eq!(receipt.decision, ApprovalDecision::Rejected);
        assert_eq!(receipt.approval_channel, ApprovalChannel::AgentMediated);
        assert_eq!(receipt.request_id, request.request_id);
        assert_eq!(receipt.digest, request.digest);
        assert_eq!(receipt.note.as_deref(), Some("layout regressed"));
        let text =
            std::fs::read_to_string(VisualApproval::receipt_path(&change)).expect("read receipt");
        assert!(text.contains("\"decision\": \"rejected\""), "{text}");
        assert!(
            text.contains("\"approval_channel\": \"agent-mediated\""),
            "{text}"
        );
        assert!(text.contains("\"note\": \"layout regressed\""), "{text}");

        let approved = VisualApproval::record_decision(
            &root,
            &change,
            "demo",
            ApprovalDecision::Approved,
            ApprovalChannel::Tty,
            Some("   "),
        )
        .expect("record approved decision");
        assert_eq!(approved.decision, ApprovalDecision::Approved);
        assert_eq!(approved.approval_channel, ApprovalChannel::Tty);
        assert_eq!(approved.note, None);
        let text =
            std::fs::read_to_string(VisualApproval::receipt_path(&change)).expect("read receipt");
        assert!(!text.contains("\"note\""), "{text}");
        assert!(text.contains("\"approval_channel\": \"tty\""), "{text}");
    }

    #[test]
    fn request_refuses_legacy_and_backend_only_changes() {
        let (_directory, root, change) = fixture();
        std::fs::write(
            root.join("givn/config.yaml"),
            "givn_config_version: \"1.0.0\"\n",
        )
        .expect("write legacy config");
        let error = VisualApproval::request(&root, &change, "demo").expect_err("legacy refuses");
        assert!(error.to_string().contains("declared"), "{error}");

        std::fs::write(root.join("givn/config.yaml"), "user-interfaces: [web]\n")
            .expect("write declared config");
        std::fs::write(
            change.join("design.md"),
            "# Design\n\n## Visual Design Contract\n\n- Visual change: none\n- Visual change reason: backend only\n",
        )
        .expect("write backend-only design");
        let error =
            VisualApproval::request(&root, &change, "demo").expect_err("backend-only refuses");
        assert!(error.to_string().contains("visual diff"), "{error}");
    }
}
