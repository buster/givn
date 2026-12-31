//! Text and JSON rendering for scenario coverage results.

use serde::Serialize;

use crate::coverage::selection::{CoverageLevel, ScenarioSelection, SelectedScenario};

#[derive(Debug, Serialize)]
struct SelectionJson<'a> {
    level: CoverageLevel,
    scenarios: &'a [SelectedScenario],
}

/// Render the selected scenarios block printed by `--dry-run`.
pub fn render_selection_text(selection: &ScenarioSelection) -> String {
    let mut output = format!(
        "Selected scenarios ({}, level: {}):\n",
        selection.scenarios.len(),
        selection.level
    );
    for scenario in &selection.scenarios {
        output.push_str(&format!("  {} :: {}\n", scenario.feature, scenario.title));
    }
    output
}

/// Render the JSON report for a selection-only (`--dry-run`) result.
pub fn render_selection_json(selection: &ScenarioSelection) -> serde_json::Result<String> {
    serde_json::to_string_pretty(&SelectionJson {
        level: selection.level,
        scenarios: &selection.scenarios,
    })
}
