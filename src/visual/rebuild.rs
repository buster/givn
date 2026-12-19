//! Rebuild visual verification for declared `web` or `tui` projects.
//!
//! A rebuild re-records every canonical screen reference under
//! `docs/design/screens/` as fresh evidence even when the proposal declares
//! `Behavior change: none`. Missing, extra, or dimension-invalid evidence
//! refuses; a differing fresh reference requires a `Rebuild finding:` outcome
//! in `review.md`. Canonical references stay frozen.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::Result;

use crate::config::user_interfaces::{UserInterface, UserInterfaceDeclaration};
use crate::state::actual_markdown;
use crate::visual::VisualFinding;
use crate::visual::image::ImageHeader;
use crate::visual::paths::{CanonicalReference, canonical_references, evidence_relative_files};
use crate::visual::reference_steps::VisualReferenceSteps;
use crate::visual::tokens::{TOKENS_PATH, VisualTokens};

const REBUILD_FINDING_OUTCOMES: [&str; 4] = [
    "spec gap",
    "implementation bug",
    "e2e test bug",
    "irrelevant deviation",
];

/// Whether a design records a rebuild decision.
///
/// A rebuild is recorded by any `Rebuild scope:`, `Rebuild access:`,
/// `Rebuild outcome:` line, or an explicit `Rebuild decision: rebuild` line.
/// Fenced examples and HTML comments are ignored.
pub fn design_records_rebuild(design: &str) -> bool {
    for line in actual_markdown(design).lines() {
        let trimmed = line.trim();
        let line = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .unwrap_or(trimmed);
        let Some((raw_key, raw_value)) = line.split_once(':') else {
            continue;
        };
        let key = raw_key.trim().trim_matches(['*', '`', '_']).trim();
        let value = raw_value
            .trim()
            .trim_matches(['`', '*', '_', '.', ' '])
            .to_ascii_lowercase();
        match key {
            "Rebuild scope" | "Rebuild access" | "Rebuild outcome" => return true,
            "Rebuild decision" if value == "rebuild" => return true,
            _ => {}
        }
    }
    false
}

/// The `RebuildVisuals` Component interface.
pub struct RebuildVisuals;

impl RebuildVisuals {
    /// The design's recorded rebuild outcome, or `None` when the design
    /// records no rebuild decision.
    pub(crate) fn outcome(change_dir: &Path) -> Result<Option<crate::ise::adopt::RebuildOutcome>> {
        crate::ise::adopt::recorded_decision(change_dir)
    }

    /// Verify the rebuild's canonical reference set, fresh evidence images,
    /// byte comparison, and `Rebuild finding` classification.
    pub fn verify(project_root: &Path, change_dir: &Path) -> Result<Vec<VisualFinding>> {
        let mut findings = Vec::new();
        let interfaces = UserInterfaceDeclaration::effective_for_change(project_root, change_dir)?;
        let tokens = VisualTokens::load(project_root).ok();
        let canonicals = canonical_references(project_root);
        let canonical_relative: BTreeSet<String> = canonicals
            .iter()
            .map(CanonicalReference::relative)
            .collect();
        let mut differing = Vec::new();

        for reference in &canonicals {
            let canonical = reference.project_relative();
            let canonical_path = reference.project_path(project_root);
            let evidence_path = reference.evidence_path(change_dir);
            let evidence_relative = reference.evidence_relative();
            let metadata = match std::fs::metadata(&evidence_path) {
                Ok(metadata) if metadata.is_file() => metadata,
                _ => {
                    findings.push(VisualFinding {
                        path: canonical.clone(),
                        message: format!(
                            "rebuild requires fresh evidence for canonical screen reference '{canonical}' (expected {evidence_relative})"
                        ),
                    });
                    continue;
                }
            };
            if metadata.len() == 0 {
                findings.push(VisualFinding {
                    path: canonical.clone(),
                    message: format!(
                        "rebuild evidence for canonical screen reference '{canonical}' is empty (expected {evidence_relative})"
                    ),
                });
                continue;
            }
            let evidence_bytes = match std::fs::read(&evidence_path) {
                Ok(bytes) => bytes,
                Err(error) => {
                    findings.push(VisualFinding {
                        path: canonical.clone(),
                        message: format!("read rebuild evidence '{evidence_relative}': {error}"),
                    });
                    continue;
                }
            };
            let declared = tokens
                .as_ref()
                .and_then(|tokens| tokens.resolve_declared(&interfaces, &reference.size));
            match ImageHeader::parse_png(&evidence_bytes) {
                Ok(header) => match declared {
                    Some(declared) => {
                        if header.width != declared.pixels.width
                            || header.height != declared.pixels.height
                        {
                            let message = if declared.interface == UserInterface::Tui {
                                format!(
                                    "rebuild evidence for '{canonical}' expected {} px for cells {}, got {}x{} px",
                                    declared.pixels, reference.size, header.width, header.height
                                )
                            } else {
                                format!(
                                    "rebuild evidence for '{canonical}' expected {} px, got {}x{} px",
                                    declared.pixels, header.width, header.height
                                )
                            };
                            findings.push(VisualFinding {
                                path: canonical.clone(),
                                message,
                            });
                        }
                    }
                    None => findings.push(VisualFinding {
                        path: canonical.clone(),
                        message: format!(
                            "canonical screen reference '{canonical}' has no declared pixel size for screen capture size '{}' in {TOKENS_PATH}",
                            reference.size
                        ),
                    }),
                },
                Err(error) => findings.push(VisualFinding {
                    path: canonical.clone(),
                    message: format!(
                        "rebuild evidence for '{canonical}' is not a valid PNG image: {error}"
                    ),
                }),
            }
            let canonical_bytes = match std::fs::read(&canonical_path) {
                Ok(bytes) => bytes,
                Err(error) => {
                    findings.push(VisualFinding {
                        path: canonical.clone(),
                        message: format!("read frozen canonical reference '{canonical}': {error}"),
                    });
                    continue;
                }
            };
            if evidence_bytes != canonical_bytes {
                differing.push(canonical);
            }
        }

        let mut reported_extra: BTreeSet<String> = BTreeSet::new();
        for relative in evidence_relative_files(change_dir) {
            let extra = match CanonicalReference::parse_relative(&relative) {
                Ok(reference) if canonical_relative.contains(&reference.relative()) => continue,
                Ok(reference) => reference.relative(),
                Err(_) => relative.clone(),
            };
            if reported_extra.insert(extra.clone()) {
                findings.push(VisualFinding {
                    path: extra.clone(),
                    message: format!(
                        "extra rebuild reference '{extra}' has no canonical target under docs/design/screens/"
                    ),
                });
            }
        }
        for step in VisualReferenceSteps::scan(change_dir)?.steps {
            let relative = step.reference.relative();
            if canonical_relative.contains(&relative) {
                continue;
            }
            if reported_extra.insert(relative.clone()) {
                findings.push(VisualFinding {
                    path: relative.clone(),
                    message: format!(
                        "extra rebuild reference '{relative}' has no canonical target under docs/design/screens/"
                    ),
                });
            }
        }

        if !differing.is_empty() {
            let review = std::fs::read_to_string(change_dir.join("review.md")).unwrap_or_default();
            if !classifies_rebuild_difference(&review) {
                findings.push(VisualFinding {
                    path: "review.md".to_string(),
                    message: format!(
                        "fresh rebuild evidence differs from frozen canonical screen references ({}); record a 'Rebuild finding:' line with one of {}",
                        differing.join(", "),
                        REBUILD_FINDING_OUTCOMES
                            .iter()
                            .map(|outcome| format!("'{outcome}'"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                });
            }
        }
        Ok(findings)
    }
}

fn classifies_rebuild_difference(review: &str) -> bool {
    let actual = actual_markdown(review);
    let mut found = false;
    for line in actual.lines() {
        let line = line
            .trim()
            .trim_start_matches(['-', '*', ' '])
            .trim_matches(['*', '`', '_']);
        let Some(value) = line.strip_prefix("Rebuild finding:") else {
            continue;
        };
        let value = value
            .trim()
            .trim_matches(['`', '*', '_', '.', ' '])
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase();
        if !REBUILD_FINDING_OUTCOMES.contains(&value.as_str()) {
            return false;
        }
        found = true;
    }
    found
}
