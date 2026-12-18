//! Archive promotion and removal of canonical screen references.
//!
//! `ScreenReferencePromotion` computes a deterministic `VisualArchivePlan`
//! before archive mutation and applies it idempotently after the change has
//! moved into the archive. An adopted rebuild promotes its fresh rebuild
//! evidence like a normal change; a non-adopted rebuild keeps the plan empty so
//! canonical references stay frozen.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result, bail};

use crate::config::user_interfaces::{UserInterface, UserInterfaces};
use crate::ise::adopt::RebuildOutcome;
use crate::visual::VisualFinding;
use crate::visual::contract::VisualDesignContract;
use crate::visual::paths::{CANONICAL_PATTERN_HINT, CANONICAL_SCREEN_PREFIX, CanonicalReference};
use crate::visual::rebuild::{RebuildVisuals, design_records_rebuild};
use crate::visual::reference_steps::VisualReferenceSteps;
use crate::visual::screens::{ScreenDescriptions, ScreenValidationContext};
use crate::visual::tokens::VisualTokens;

/// One canonical screen reference promoted from change evidence.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct VisualPromotion {
    /// Project-relative canonical screen reference path.
    pub canonical: String,
    /// Change-relative evidence path the bytes are read from.
    pub evidence: String,
}

/// The deterministic archive promotion and removal plan.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VisualArchivePlan {
    pub promotions: Vec<VisualPromotion>,
    pub removals: Vec<String>,
    pub findings: Vec<VisualFinding>,
}

impl VisualArchivePlan {
    /// Every project-relative path the plan changes.
    pub fn touched_paths(&self) -> Vec<String> {
        let mut paths: Vec<String> = self
            .promotions
            .iter()
            .map(|promotion| promotion.canonical.clone())
            .chain(self.removals.iter().cloned())
            .collect();
        paths.sort();
        paths.dedup();
        paths
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlanPhase {
    Fresh,
    Resume,
}

/// The `ScreenReferencePromotion` Component interface.
pub struct ScreenReferencePromotion;

impl ScreenReferencePromotion {
    /// Compute the plan for a fresh archive before any mutation.
    pub fn plan(
        project_root: &Path,
        change_dir: &Path,
        interfaces: &UserInterfaces,
    ) -> Result<VisualArchivePlan> {
        Self::compute(project_root, change_dir, interfaces, PlanPhase::Fresh)
    }

    /// Recompute the deterministic plan for a resumed candidate, tolerating
    /// removals that a previous attempt already applied.
    pub fn resume_plan(
        project_root: &Path,
        change_dir: &Path,
        interfaces: &UserInterfaces,
    ) -> Result<VisualArchivePlan> {
        Self::compute(project_root, change_dir, interfaces, PlanPhase::Resume)
    }

    /// Apply the plan idempotently and revalidate the durable contract.
    pub fn apply(
        project_root: &Path,
        change_dir: &Path,
        interfaces: &UserInterfaces,
        plan: &VisualArchivePlan,
    ) -> Result<()> {
        if !interfaces.has_visual_interface() {
            return Ok(());
        }
        for promotion in &plan.promotions {
            let source = change_dir.join(&promotion.evidence);
            let bytes = std::fs::read(&source).with_context(|| {
                format!(
                    "read visual evidence '{}' for canonical reference '{}'",
                    source.display(),
                    promotion.canonical
                )
            })?;
            let destination = project_root.join(&promotion.canonical);
            if let Some(parent) = destination.parent() {
                std::fs::create_dir_all(parent).with_context(|| {
                    format!(
                        "create canonical screen reference directory '{}'",
                        parent.display()
                    )
                })?;
            }
            std::fs::write(&destination, &bytes).with_context(|| {
                format!(
                    "write canonical screen reference '{}'",
                    destination.display()
                )
            })?;
        }

        let mut removed_screens: BTreeSet<String> = BTreeSet::new();
        for removal in &plan.removals {
            let path = project_root.join(removal);
            match std::fs::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(error).with_context(|| {
                        format!("remove canonical screen reference '{}'", path.display())
                    });
                }
            }
            if let Ok(reference) = CanonicalReference::parse_project_relative(removal) {
                removed_screens.insert(reference.screen);
            }
        }
        for screen in removed_screens {
            let directory = project_root.join("docs/design/screens").join(&screen);
            if directory.is_dir()
                && std::fs::read_dir(&directory)
                    .map(|mut entries| entries.next().is_none())
                    .unwrap_or(false)
            {
                std::fs::remove_dir(&directory).with_context(|| {
                    format!("remove empty screen directory '{}'", directory.display())
                })?;
            }
        }

        let findings = crate::visual::validate_durable_contract(
            project_root,
            interfaces,
            &ScreenValidationContext::default(),
        );
        if !findings.is_empty() {
            let messages = findings
                .iter()
                .map(|finding| format!("{}: {}", finding.path, finding.message))
                .collect::<Vec<_>>()
                .join("\n  ");
            bail!("visual archive promotion left an invalid durable contract:\n  {messages}");
        }
        Ok(())
    }

    fn compute(
        project_root: &Path,
        change_dir: &Path,
        interfaces: &UserInterfaces,
        phase: PlanPhase,
    ) -> Result<VisualArchivePlan> {
        let mut plan = VisualArchivePlan::default();
        if !interfaces.has_visual_interface() {
            return Ok(plan);
        }
        let design_path = change_dir.join("design.md");
        let design = match std::fs::read_to_string(&design_path) {
            Ok(design) => design,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(plan),
            Err(error) => {
                return Err(error).with_context(|| format!("read '{}'", design_path.display()));
            }
        };
        if design_records_rebuild(&design)
            && RebuildVisuals::outcome(change_dir)? != Some(RebuildOutcome::Adopt)
        {
            return Ok(plan);
        }
        let Some(section) = VisualDesignContract::parse(&design) else {
            return Ok(plan);
        };
        if section.visual_change_none
            || section
                .interface
                .as_deref()
                .is_some_and(|interface| interface.trim().eq_ignore_ascii_case("cli"))
        {
            return Ok(plan);
        }

        let scan = VisualReferenceSteps::scan(change_dir)?;
        plan.findings.extend(scan.findings.iter().cloned());
        let mut targets: BTreeMap<String, CanonicalReference> = BTreeMap::new();
        for step in &scan.steps {
            targets.insert(step.canonical.clone(), step.reference.clone());
        }
        if let Ok(tokens) = VisualTokens::load(project_root) {
            let sizes = tokens.declared_sizes(interfaces);
            for screen in &section.screens {
                for state in &screen.states {
                    for (interface, size) in &sizes {
                        let extension = if *interface == UserInterface::Web {
                            "png"
                        } else {
                            "svg"
                        };
                        let canonical = format!(
                            "{CANONICAL_SCREEN_PREFIX}{}/{}--{}.{}",
                            screen.screen, size, state, extension
                        );
                        let reference = CanonicalReference::parse_project_relative(&canonical)
                            .expect("canonical path built from validated parts");
                        targets.entry(canonical).or_insert(reference);
                    }
                }
            }
        }

        let descriptions = ScreenDescriptions::load(project_root).unwrap_or_default();
        let embedded = descriptions.embedded_project_paths();

        for (canonical, reference) in &targets {
            let evidence = reference.evidence_relative();
            if change_dir.join(&evidence).is_file() {
                plan.promotions.push(VisualPromotion {
                    canonical: canonical.clone(),
                    evidence,
                });
            } else {
                plan.findings.push(VisualFinding {
                    path: canonical.clone(),
                    message: format!(
                        "missing visual evidence for canonical screen reference '{canonical}' (expected {evidence})"
                    ),
                });
            }
            if !embedded.contains(canonical) {
                plan.findings.push(VisualFinding {
                    path: canonical.clone(),
                    message: format!(
                        "promoted screen reference '{canonical}' is not embedded by a current screen description"
                    ),
                });
            }
        }

        let mut removals = BTreeSet::new();
        for entry in &section.removed_references {
            let reference = match CanonicalReference::parse_project_relative(entry) {
                Ok(reference) => reference,
                Err(_) => {
                    plan.findings.push(VisualFinding {
                        path: entry.clone(),
                        message: format!(
                            "removed reference '{entry}' is not a canonical screen reference; expected {CANONICAL_PATTERN_HINT}"
                        ),
                    });
                    continue;
                }
            };
            let canonical = reference.project_relative();
            if embedded.contains(&canonical) {
                plan.findings.push(VisualFinding {
                    path: canonical.clone(),
                    message: format!(
                        "removed reference '{canonical}' is still embedded by a current screen description"
                    ),
                });
            }
            if phase == PlanPhase::Fresh && !project_root.join(&canonical).is_file() {
                plan.findings.push(VisualFinding {
                    path: canonical.clone(),
                    message: format!("removed reference '{canonical}' does not exist"),
                });
            }
            removals.insert(canonical);
        }
        plan.removals = removals.into_iter().collect();

        let context = ScreenValidationContext {
            pending_targets: targets.keys().cloned().collect(),
            removed_references: plan.removals.iter().cloned().collect(),
        };
        plan.findings
            .extend(crate::visual::validate_durable_contract(
                project_root,
                interfaces,
                &context,
            ));
        Ok(plan)
    }
}
