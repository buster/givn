//! Scenario coverage: select Gherkin scenarios and measure their coverage
//! through the project's configured coverage commands.
//!
//! `ScenarioCoverage` is the component interface consumed by the
//! `givn coverage` CLI adapter. Selection input stays separate from the CLI
//! adapter so a future knowledge-coverage consumer can pass resolved `@AC-*`
//! tags into the same selector input.

pub mod report;
pub mod selection;
pub mod tag_expr;

use std::path::PathBuf;

use anyhow::{Result, bail};

use crate::config::manifest::Manifest;

pub use selection::{CoverageLevel, CoverageSelector, ScenarioSelection, SelectedScenario};

/// Component interface for scenario selection, measurement, and reporting.
pub struct ScenarioCoverage {
    project_root: PathBuf,
    manifest: Manifest,
}

impl ScenarioCoverage {
    pub fn new(project_root: PathBuf, manifest: Manifest) -> Self {
        Self {
            project_root,
            manifest,
        }
    }

    /// Resolve the selector input to matched scenarios and their coverage level.
    pub fn select(&self, selector: &CoverageSelector) -> Result<ScenarioSelection> {
        selection::select(&self.project_root, &self.manifest, selector)
    }

    /// Render a selection-only result in text or JSON.
    pub fn report(&self, selection: &ScenarioSelection, json: bool) -> Result<String> {
        if json {
            Ok(report::render_selection_json(selection)?)
        } else {
            Ok(report::render_selection_text(selection))
        }
    }

    /// Run the scenario coverage command. With `dry_run`, selection and level
    /// resolution stop before validating coverage configuration or invoking a
    /// command.
    pub fn run(&self, selector: &CoverageSelector, json: bool, dry_run: bool) -> Result<String> {
        let selection = self.select(selector)?;
        if dry_run {
            return self.report(&selection, json);
        }
        bail!("coverage measurement is not implemented yet")
    }
}
