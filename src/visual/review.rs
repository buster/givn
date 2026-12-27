//! Declared visual review gate: evidence completeness, image headers,
//! dimensions, verdict, Persona disposition, removed references, and rebuild
//! completeness.

use std::path::Path;

use anyhow::{Context, Result};

use crate::config::user_interfaces::{LEGACY_VISUAL_PATH_REFUSAL, UserInterface, UserInterfaces};
use crate::config::visual_approval::VisualApprovalPolicy;
use crate::ise::adopt::RebuildOutcome;
use crate::state::actual_entries;
use crate::visual::VisualFinding;
use crate::visual::approval::VisualApproval;
use crate::visual::contract::{VisualContractSection, VisualDesignContract};
use crate::visual::diff::{VisualDiffEntry, VisualDiffStatus};
use crate::visual::image::ImageHeader;
use crate::visual::paths::{CanonicalReference, PixelSize, canonical_references};
use crate::visual::rebuild::{RebuildVisuals, design_records_rebuild};
use crate::visual::reference_steps::VisualReferenceSteps;
use crate::visual::screens::ScreenDescriptions;
use crate::visual::tokens::{TOKENS_PATH, VisualTokens};

/// The validated review outcome: diff report entries plus refusal findings.
#[derive(Debug, Clone, Default)]
pub struct VisualReviewOutcome {
    pub entries: Vec<VisualDiffEntry>,
    pub findings: Vec<VisualFinding>,
}

/// The `VisualReviewGate` Component interface.
pub struct VisualReviewGate;

impl VisualReviewGate {
    /// Validate a declared change's visual review evidence.
    pub fn check(
        project_root: &Path,
        change_dir: &Path,
        interfaces: &UserInterfaces,
    ) -> Result<VisualReviewOutcome> {
        if interfaces.is_legacy() {
            return Ok(VisualReviewOutcome {
                entries: Vec::new(),
                findings: vec![VisualFinding {
                    path: "givn/config.yaml".to_string(),
                    message: LEGACY_VISUAL_PATH_REFUSAL.to_string(),
                }],
            });
        }
        let declared_visual = interfaces.has_visual_interface();
        if !declared_visual {
            if interfaces.contains(UserInterface::None) {
                return Ok(VisualReviewOutcome::default());
            }
            return check_cli_declared(project_root, change_dir, interfaces);
        }
        check_visual_declared(project_root, change_dir, interfaces)
    }

    /// Archive entry point: the same visual and approval gate runs before
    /// fresh archive mutation and archive resume.
    pub fn for_archive(
        project_root: &Path,
        change_dir: &Path,
        interfaces: &UserInterfaces,
    ) -> Result<VisualReviewOutcome> {
        Self::check(project_root, change_dir, interfaces)
    }

    /// The deterministic diff report entries for a declared change.
    pub fn diff_entries(
        project_root: &Path,
        change_dir: &Path,
        _interfaces: &UserInterfaces,
    ) -> Result<Vec<VisualDiffEntry>> {
        let design = read_design(change_dir)?;
        let Some(section) = VisualDesignContract::parse(&design) else {
            return Ok(Vec::new());
        };
        if section.visual_change_none {
            return Ok(Vec::new());
        }
        if section
            .interface
            .as_deref()
            .is_some_and(|interface| interface.eq_ignore_ascii_case("cli"))
        {
            return Ok(Vec::new());
        }
        let mut entries = Vec::new();
        if design_records_rebuild(&design) {
            for reference in canonical_references(project_root) {
                entries.push(VisualDiffEntry {
                    status: VisualDiffStatus::Changed,
                    canonical: reference.project_relative(),
                    evidence: Some(reference.evidence_relative()),
                });
            }
        } else {
            let scan = VisualReferenceSteps::scan(change_dir)?;
            for step in scan.steps {
                let canonical = step.reference.project_relative();
                let exists = project_root.join(&canonical).is_file();
                entries.push(VisualDiffEntry {
                    status: if exists {
                        VisualDiffStatus::Changed
                    } else {
                        VisualDiffStatus::New
                    },
                    canonical,
                    evidence: Some(step.reference.evidence_relative()),
                });
            }
            for removed in &section.removed_references {
                entries.push(VisualDiffEntry {
                    status: VisualDiffStatus::Removed,
                    canonical: removed.clone(),
                    evidence: None,
                });
            }
        }
        entries.sort_by(|left, right| {
            (
                status_rank(left.status),
                left.canonical.as_str(),
                left.evidence.as_deref().unwrap_or(""),
            )
                .cmp(&(
                    status_rank(right.status),
                    right.canonical.as_str(),
                    right.evidence.as_deref().unwrap_or(""),
                ))
        });
        entries.dedup_by(|left, right| {
            left.status == right.status
                && left.canonical == right.canonical
                && left.evidence == right.evidence
        });
        Ok(entries)
    }
}

fn status_rank(status: VisualDiffStatus) -> u8 {
    match status {
        VisualDiffStatus::New => 0,
        VisualDiffStatus::Changed => 1,
        VisualDiffStatus::Removed => 2,
    }
}

fn read_design(change_dir: &Path) -> Result<String> {
    let path = change_dir.join("design.md");
    match std::fs::read_to_string(&path) {
        Ok(design) => Ok(design),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error).with_context(|| format!("read '{}'", path.display())),
    }
}

fn check_cli_declared(
    project_root: &Path,
    change_dir: &Path,
    interfaces: &UserInterfaces,
) -> Result<VisualReviewOutcome> {
    let mut outcome = VisualReviewOutcome::default();
    let design = read_design(change_dir)?;
    let Some(section) = VisualDesignContract::parse(&design) else {
        return Ok(outcome);
    };
    if section.visual_change_none {
        return Ok(outcome);
    }
    if let Err(error) =
        VisualDesignContract::validate(project_root, change_dir, &design, interfaces)
    {
        outcome.findings.push(VisualFinding {
            path: "design.md".to_string(),
            message: error.to_string(),
        });
        return Ok(outcome);
    }
    check_cli_transcript(project_root, change_dir, &mut outcome.findings)?;
    Ok(outcome)
}

fn check_visual_declared(
    project_root: &Path,
    change_dir: &Path,
    interfaces: &UserInterfaces,
) -> Result<VisualReviewOutcome> {
    let mut outcome = VisualReviewOutcome::default();
    let design = read_design(change_dir)?;
    let parsed = VisualDesignContract::parse(&design);
    let validated = VisualDesignContract::validate(project_root, change_dir, &design, interfaces);
    let section = match validated {
        Ok(section) => Some(section),
        Err(error) => {
            outcome.findings.push(VisualFinding {
                path: "design.md".to_string(),
                message: error.to_string(),
            });
            parsed
        }
    };
    outcome.entries = VisualReviewGate::diff_entries(project_root, change_dir, interfaces)?;
    let Some(section) = section else {
        return Ok(outcome);
    };
    if section.visual_change_none {
        validate_removed_references(project_root, &section, &mut outcome.findings);
        return Ok(outcome);
    }
    let interface = section
        .interface
        .as_deref()
        .map(|value| value.trim().to_ascii_lowercase());
    if interface.as_deref() == Some("cli") {
        check_cli_transcript(project_root, change_dir, &mut outcome.findings)?;
        return Ok(outcome);
    }
    if approval_applies(project_root, change_dir, &design, &section)? {
        outcome
            .findings
            .extend(VisualApproval::gate_findings(project_root, change_dir)?);
    }
    validate_removed_references(project_root, &section, &mut outcome.findings);

    let review = std::fs::read_to_string(change_dir.join("review.md")).unwrap_or_default();
    if let Some(message) = verdict_finding(&review) {
        outcome.findings.push(VisualFinding {
            path: "review.md".to_string(),
            message,
        });
    }
    if let Some(message) = persona_finding(&review, project_root) {
        outcome.findings.push(VisualFinding {
            path: "review.md".to_string(),
            message,
        });
    }

    let scan = VisualReferenceSteps::scan(change_dir)?;
    outcome.findings.extend(scan.findings.iter().cloned());
    let tokens = VisualTokens::load(project_root).ok();
    if design_records_rebuild(&design) {
        outcome
            .findings
            .extend(RebuildVisuals::verify(project_root, change_dir)?);
    } else {
        for step in &scan.steps {
            validate_step_evidence(
                change_dir,
                step,
                interface.as_deref(),
                tokens.as_ref(),
                &mut outcome.findings,
            );
        }
        let no_behavior_change =
            crate::proof::change_verification_not_applicable(change_dir).unwrap_or(false);
        if scan.steps.is_empty()
            && !no_behavior_change
            && let Some(tokens) = tokens.as_ref()
        {
            let screens = ScreenDescriptions::load(project_root).unwrap_or_default();
            outcome
                .findings
                .extend(VisualReferenceSteps::validate_targets(
                    &section, interfaces, tokens, &screens, &scan,
                ));
        }
    }
    Ok(outcome)
}

/// Whether the approval receipt gate applies to an otherwise recognized
/// declared visual change: a `web`/`tui` contract under a frozen `required`
/// policy, except a discarded ISE rebuild while `ise` is effective for the
/// change.
fn approval_applies(
    project_root: &Path,
    change_dir: &Path,
    design: &str,
    section: &VisualContractSection,
) -> Result<bool> {
    let contract_interface = section
        .interface
        .as_deref()
        .map(|value| value.trim().to_ascii_lowercase());
    if !matches!(contract_interface.as_deref(), Some("web") | Some("tui")) {
        return Ok(false);
    }
    if !VisualApprovalPolicy::effective_for_change(change_dir)?.is_required() {
        return Ok(false);
    }
    if design_records_rebuild(design) {
        let manifest = crate::config::overlay::load_effective_at(project_root)?;
        if crate::config::lock::ise_effective_for_change(change_dir, &manifest)?
            && RebuildVisuals::outcome(change_dir)? == Some(RebuildOutcome::Discard)
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn validate_step_evidence(
    change_dir: &Path,
    step: &crate::visual::reference_steps::VisualReferenceStep,
    interface: Option<&str>,
    tokens: Option<&VisualTokens>,
    findings: &mut Vec<VisualFinding>,
) {
    let reference = &step.reference;
    let canonical = reference.project_relative();
    let evidence_relative = reference.evidence_relative();
    let evidence_path = change_dir.join(&evidence_relative);
    let metadata = match std::fs::metadata(&evidence_path) {
        Ok(metadata) if metadata.is_file() => metadata,
        _ => {
            findings.push(VisualFinding {
                path: canonical.clone(),
                message: format!(
                    "missing visual evidence for screen '{}' state '{}' at size {} (expected {})",
                    reference.screen, reference.state, reference.size, evidence_relative
                ),
            });
            return;
        }
    };
    if metadata.len() == 0 {
        findings.push(VisualFinding {
            path: canonical.clone(),
            message: format!(
                "visual evidence for screen '{}' state '{}' at size {} is empty (expected {})",
                reference.screen, reference.state, reference.size, evidence_relative
            ),
        });
        return;
    }
    let bytes = match std::fs::read(&evidence_path) {
        Ok(bytes) => bytes,
        Err(error) => {
            findings.push(VisualFinding {
                path: canonical.clone(),
                message: format!("read visual evidence '{evidence_relative}': {error}"),
            });
            return;
        }
    };
    let normalized_interface = interface.map(|value| value.trim().to_ascii_lowercase());
    let expected = match normalized_interface.as_deref() {
        Some("tui") | Some("terminal") => {
            match tokens.and_then(|tokens| tokens.pixel_size_for_tui_cells(&reference.size)) {
                Some(pixels) => Some((pixels, true)),
                None => {
                    findings.push(VisualFinding {
                        path: canonical.clone(),
                        message: format!(
                            "visual reference '{canonical}' names tui cells '{}' but {TOKENS_PATH} declares no matching pixel size",
                            reference.size
                        ),
                    });
                    None
                }
            }
        }
        Some("web") => PixelSize::parse(&reference.size).map(|pixels| (pixels, false)),
        _ => PixelSize::parse(&reference.size).map(|pixels| (pixels, false)),
    };
    match ImageHeader::parse_png(&bytes) {
        Ok(header) => {
            if let Some((expected, cells)) = expected
                && (header.width != expected.width || header.height != expected.height)
            {
                let message = if cells {
                    format!(
                        "visual evidence for '{canonical}' expected {expected} px for cells {}, got {}x{} px",
                        reference.size, header.width, header.height
                    )
                } else {
                    format!(
                        "visual evidence for '{canonical}' expected {expected} px, got {}x{} px",
                        header.width, header.height
                    )
                };
                findings.push(VisualFinding {
                    path: canonical.clone(),
                    message,
                });
            }
        }
        Err(error) => findings.push(VisualFinding {
            path: canonical.clone(),
            message: format!("visual evidence for '{canonical}' is not a valid PNG image: {error}"),
        }),
    }
}

fn validate_removed_references(
    project_root: &Path,
    section: &VisualContractSection,
    findings: &mut Vec<VisualFinding>,
) {
    let embedded = ScreenDescriptions::load(project_root)
        .map(|descriptions| descriptions.embedded_project_paths())
        .unwrap_or_default();
    for entry in &section.removed_references {
        let Ok(reference) = CanonicalReference::parse_project_relative(entry) else {
            continue;
        };
        let canonical = reference.project_relative();
        if !project_root.join(&canonical).is_file() {
            findings.push(VisualFinding {
                path: canonical.clone(),
                message: format!("removed reference '{canonical}' does not exist"),
            });
        }
        if embedded.contains(&canonical) {
            findings.push(VisualFinding {
                path: canonical.clone(),
                message: format!(
                    "removed reference '{canonical}' is still embedded by a current screen description"
                ),
            });
        }
    }
}

fn verdict_finding(review: &str) -> Option<String> {
    let values = actual_entries(review, "VISUAL-REVIEW:");
    let pass = values.iter().any(|value| value == "PASS");
    let unverified = values.iter().any(|value| value == "UNVERIFIED");
    match (pass, unverified) {
        (true, true) => Some(
            "review.md carries both VISUAL-REVIEW: PASS and VISUAL-REVIEW: UNVERIFIED — record exactly one visual verdict"
                .to_string(),
        ),
        (false, true) => Some(
            "visual review is VISUAL-REVIEW: UNVERIFIED — a human sign-off must resolve it to VISUAL-REVIEW: PASS before review can pass"
                .to_string(),
        ),
        (true, false) => None,
        (false, false) => Some(
            "review.md is missing the visual verdict — add 'VISUAL-REVIEW: PASS' for a declared visual interface"
                .to_string(),
        ),
    }
}

fn persona_finding(review: &str, project_root: &Path) -> Option<String> {
    let values = actual_entries(review, "PERSONAS:");
    let Some(value) = values.first() else {
        return Some(
            "review.md is missing the persona disposition — add 'PERSONAS: <confirmed persona>' to review.md"
                .to_string(),
        );
    };
    if value.is_empty() || value.eq_ignore_ascii_case("none") {
        return Some(format!(
            "a declared visual change requires at least one confirmed Persona — 'PERSONAS: {value}' is not a confirmed persona"
        ));
    }
    let knowledge_mode = crate::config::overlay::load_effective_at(project_root)
        .map(|manifest| manifest.addons.knowledge)
        .unwrap_or(false);
    let resolved = if knowledge_mode {
        crate::cli::knowledge::knowledge_persona_ids(project_root)
            .iter()
            .any(|id| id == value)
    } else {
        project_root
            .join("givn/personas")
            .join(format!("{value}.md"))
            .is_file()
    };
    if !resolved {
        return Some(if knowledge_mode {
            format!(
                "the persona disposition '{value}' matches no record in knowledge/personas/ — name a confirmed Persona"
            )
        } else {
            format!(
                "the persona disposition '{value}' matches no file in givn/personas/ — name a confirmed Persona"
            )
        });
    }
    None
}

fn check_cli_transcript(
    project_root: &Path,
    change_dir: &Path,
    findings: &mut Vec<VisualFinding>,
) -> Result<()> {
    let review = std::fs::read_to_string(change_dir.join("review.md")).unwrap_or_default();
    if let Some(message) = verdict_finding(&review) {
        findings.push(VisualFinding {
            path: "review.md".to_string(),
            message,
        });
    }
    if let Some(message) = persona_finding(&review, project_root) {
        findings.push(VisualFinding {
            path: "review.md".to_string(),
            message,
        });
    }
    let titles = crate::integrity_hook::collect_e2e_scenario_titles(&change_dir.join("specs"))?;
    for title in &titles {
        let slug = crate::integrity_hook::scenario_slug(title);
        let relative = format!("evidence/visual/{slug}/transcript.txt");
        let path = change_dir.join(&relative);
        let non_empty = path
            .metadata()
            .map(|metadata| metadata.is_file() && metadata.len() > 0)
            .unwrap_or(false);
        if !non_empty {
            findings.push(VisualFinding {
                path: relative.clone(),
                message: format!(
                    "visual transcript missing for scenario '{title}' (expected {relative})"
                ),
            });
        }
    }
    Ok(())
}
