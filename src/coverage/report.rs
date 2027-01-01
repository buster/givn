//! Text and JSON rendering for scenario coverage results.

use serde::Serialize;

use crate::cobertura::TouchedFile;
use crate::coverage::knowledge::KnowledgeTrace;
use crate::coverage::selection::{CoverageLevel, ScenarioSelection, SelectedScenario};

#[derive(Debug, Serialize)]
struct SelectionJson<'a> {
    level: CoverageLevel,
    scenarios: &'a [SelectedScenario],
    #[serde(skip_serializing_if = "Option::is_none")]
    knowledge: Option<&'a KnowledgeTrace>,
}

#[derive(Debug, Serialize)]
struct FileJson {
    path: String,
    covered: u64,
    valid: u64,
    covered_lines: String,
    line_ranges: String,
}

#[derive(Debug, Serialize)]
struct ReportJson<'a> {
    level: CoverageLevel,
    scenarios: &'a [SelectedScenario],
    #[serde(skip_serializing_if = "Option::is_none")]
    knowledge: Option<&'a KnowledgeTrace>,
    files: Vec<FileJson>,
}

/// Render the knowledge trace line and the selected scenarios block printed by
/// `--dry-run`.
pub fn render_selection_text(selection: &ScenarioSelection) -> String {
    let mut output = String::new();
    if let Some(knowledge) = &selection.knowledge {
        output.push_str(&format!(
            "Knowledge trace: {} -> {}\n",
            knowledge.records.join(", "),
            knowledge.acceptance_criteria.join(", ")
        ));
    }
    output.push_str(&format!(
        "Selected scenarios ({}, level: {}):\n",
        selection.scenarios.len(),
        selection.level
    ));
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
        knowledge: selection.knowledge.as_ref(),
    })
}

/// Render the selected scenarios and touched-files blocks for a measurement.
pub fn render_report_text(selection: &ScenarioSelection, touched: &[TouchedFile]) -> String {
    let mut output = render_selection_text(selection);
    output.push_str("\nTouched files (covered/valid lines):\n");
    for file in touched {
        output.push_str(&format!(
            "  {}  {}/{}  {}\n",
            file.path, file.covered, file.valid, file.line_ranges
        ));
    }
    output
}

/// Render the JSON report for a measurement.
pub fn render_report_json(
    selection: &ScenarioSelection,
    touched: &[TouchedFile],
) -> serde_json::Result<String> {
    let files = touched
        .iter()
        .map(|file| FileJson {
            path: file.path.clone(),
            covered: file.covered,
            valid: file.valid,
            covered_lines: format!("{}/{}", file.covered, file.valid),
            line_ranges: file.line_ranges.clone(),
        })
        .collect();
    serde_json::to_string_pretty(&ReportJson {
        level: selection.level,
        scenarios: &selection.scenarios,
        knowledge: selection.knowledge.as_ref(),
        files,
    })
}
