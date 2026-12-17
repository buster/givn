//! Explicit visual reference step scanning and affected-target validation.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result};
use gherkin::GherkinEnv;

use crate::config::user_interfaces::{UserInterface, UserInterfaces};
use crate::gherkin::parse::collect_feature_files;
use crate::visual::VisualFinding;
use crate::visual::contract::VisualContractSection;
use crate::visual::paths::{CANONICAL_PATTERN_HINT, CanonicalReference, screen_description_path};
use crate::visual::screens::ScreenDescriptions;
use crate::visual::tokens::VisualTokens;

/// One explicit `record visual reference` step found in the delta specs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualReferenceStep {
    pub canonical: String,
    pub reference: CanonicalReference,
    pub scenario: String,
    pub is_e2e: bool,
}

/// The result of scanning a change's delta specs.
#[derive(Debug, Clone, Default)]
pub struct VisualReferenceScan {
    pub steps: Vec<VisualReferenceStep>,
    pub findings: Vec<VisualFinding>,
}

impl VisualReferenceScan {
    /// The canonical targets of valid `@e2e` steps, used for pending-reference
    /// allowances while the change is active.
    pub fn pending_targets(&self) -> BTreeSet<String> {
        self.steps
            .iter()
            .filter(|step| step.is_e2e)
            .map(|step| step.canonical.clone())
            .collect()
    }
}

/// The `VisualReferenceSteps` Component interface.
pub struct VisualReferenceSteps;

impl VisualReferenceSteps {
    /// Scan a change's delta `.feature` scenarios for visual reference steps.
    pub fn scan(change_dir: &Path) -> Result<VisualReferenceScan> {
        let mut scan = VisualReferenceScan::default();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for path in collect_feature_files(&change_dir.join("specs")) {
            let feature = gherkin::Feature::parse_path(&path, GherkinEnv::default())
                .with_context(|| format!("parse '{}'", path.display()))?;
            let feature_e2e = feature.tags.iter().any(|tag| tag == "e2e");
            for scenario in &feature.scenarios {
                let scenario_e2e = feature_e2e || scenario.tags.iter().any(|tag| tag == "e2e");
                for step in &scenario.steps {
                    let Some(raw) = reference_step_target(&step.value) else {
                        continue;
                    };
                    let reference = match CanonicalReference::parse_project_relative(raw) {
                        Ok(reference) => reference,
                        Err(_) => {
                            scan.findings.push(VisualFinding {
                                path: raw.to_string(),
                                message: format!(
                                    "visual reference step target '{raw}' does not match {CANONICAL_PATTERN_HINT}"
                                ),
                            });
                            continue;
                        }
                    };
                    let canonical = reference.project_relative();
                    if !scenario_e2e {
                        scan.findings.push(VisualFinding {
                            path: canonical.clone(),
                            message: format!(
                                "visual reference step target '{canonical}' must appear in an @e2e scenario"
                            ),
                        });
                    }
                    if !seen.insert(canonical.clone()) {
                        scan.findings.push(VisualFinding {
                            path: canonical.clone(),
                            message: format!(
                                "duplicate visual reference step target '{canonical}' across the change"
                            ),
                        });
                    }
                    scan.steps.push(VisualReferenceStep {
                        canonical,
                        reference,
                        scenario: scenario.name.clone(),
                        is_e2e: scenario_e2e,
                    });
                }
            }
        }
        Ok(scan)
    }

    /// Whether any feature below `dir` contains a `record visual reference`
    /// step, used by the fresh-structure predicate.
    pub fn has_reference_step_in_dir(dir: &Path) -> bool {
        for path in collect_feature_files(dir) {
            let Ok(feature) = gherkin::Feature::parse_path(&path, GherkinEnv::default()) else {
                continue;
            };
            if feature.scenarios.iter().any(|scenario| {
                scenario
                    .steps
                    .iter()
                    .any(|step| reference_step_target(&step.value).is_some())
            }) {
                return true;
            }
        }
        false
    }

    /// Compare the affected screen states and declared capture sizes with the
    /// scanned reference steps.
    pub fn validate_targets(
        contract: &VisualContractSection,
        interfaces: &UserInterfaces,
        tokens: &VisualTokens,
        screens: &ScreenDescriptions,
        scan: &VisualReferenceScan,
    ) -> Vec<VisualFinding> {
        if contract.visual_change_none {
            return Vec::new();
        }
        if contract
            .interface
            .as_deref()
            .is_some_and(|interface| interface.eq_ignore_ascii_case("cli"))
        {
            return Vec::new();
        }
        let mut findings = Vec::new();
        let mut required_sizes: Vec<(UserInterface, crate::visual::paths::ScreenCaptureSize)> =
            Vec::new();
        for (interface, size) in tokens.declared_sizes(interfaces) {
            if matches!(interface, UserInterface::Web | UserInterface::Tui)
                && !required_sizes.iter().any(|(existing, existing_size)| {
                    *existing == interface && *existing_size == size
                })
            {
                required_sizes.push((interface, size));
            }
        }
        let step_targets: BTreeSet<&str> = scan
            .steps
            .iter()
            .map(|step| step.canonical.as_str())
            .collect();
        for screen in &contract.screens {
            if !screens.has_screen(&screen.screen) {
                findings.push(VisualFinding {
                    path: screen_description_path(&screen.screen),
                    message: format!(
                        "affected screen '{}' has no screen description under docs/design/screens/",
                        screen.screen
                    ),
                });
            }
            for state in &screen.states {
                for (interface, size) in &required_sizes {
                    let extension = match interface {
                        UserInterface::Web => "png",
                        UserInterface::Tui => "svg",
                        _ => continue,
                    };
                    let canonical = format!(
                        "docs/design/screens/{}/{}--{}.{}",
                        screen.screen, size, state, extension
                    );
                    if !step_targets.contains(canonical.as_str()) {
                        findings.push(VisualFinding {
                            path: canonical,
                            message: format!(
                                "visual reference step missing for screen '{}' state '{}' at size {}",
                                screen.screen, state, size
                            ),
                        });
                    }
                }
            }
        }
        for step in &scan.steps {
            let declared = contract.screens.iter().any(|screen| {
                screen.screen == step.reference.screen
                    && screen
                        .states
                        .iter()
                        .any(|state| state == &step.reference.state)
            });
            if !declared {
                findings.push(VisualFinding {
                    path: step.canonical.clone(),
                    message: format!(
                        "visual reference step target '{}' names screen '{}' state '{}' that is absent from the design Screens line",
                        step.canonical, step.reference.screen, step.reference.state
                    ),
                });
            }
        }
        findings
    }
}

fn reference_step_target(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    let rest = trimmed.strip_prefix("record visual reference")?.trim();
    rest.strip_prefix('"')?.strip_suffix('"')
}
