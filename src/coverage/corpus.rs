//! Temporary filtered feature corpus materialization by source-block splice.
//!
//! The corpus preserves the feature header (tags, `Feature:` line,
//! description, `Background:` and its steps, docstrings, tables, comments)
//! verbatim and copies each matched `Scenario` / `Scenario Outline` block
//! verbatim in source order. Unmatched scenario blocks are omitted.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::coverage::selection::ScenarioSelection;

/// Write the selected scenarios under `corpus_root`, preserving each
/// feature's relative path.
pub(crate) fn materialize(
    project_root: &Path,
    selection: &ScenarioSelection,
    corpus_root: &Path,
) -> Result<()> {
    let mut selected_by_feature: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for scenario in &selection.scenarios {
        selected_by_feature
            .entry(scenario.feature.as_str())
            .or_default()
            .push(scenario.title.as_str());
    }
    for (relative, titles) in selected_by_feature {
        let source_path = project_root.join(relative);
        let source = fs::read_to_string(&source_path)
            .with_context(|| format!("read feature file {}", source_path.display()))?;
        let filtered = splice_feature(&source, &source_path, &titles)?;
        let destination = corpus_root.join(relative);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("create corpus directory {}", parent.display()))?;
        }
        fs::write(&destination, filtered)
            .with_context(|| format!("write filtered feature {}", destination.display()))?;
    }
    Ok(())
}

/// Splice the header and matched scenario blocks out of one feature source.
fn splice_feature(source: &str, path: &Path, titles: &[&str]) -> Result<String> {
    let feature = crate::gherkin::parse::parse_supported_source(source, path)?;
    let lines: Vec<&str> = source.lines().collect();
    let starts: Vec<usize> = feature
        .scenarios
        .iter()
        .map(|scenario| crate::gherkin::merge::scenario_start(&lines, scenario))
        .collect();
    let header_end = starts.first().copied().unwrap_or(lines.len());
    let header = trim_blank_edges(&lines[..header_end]);
    let mut output = header.join("\n");
    for (index, scenario) in feature.scenarios.iter().enumerate() {
        if !titles.contains(&scenario.name.as_str()) {
            continue;
        }
        let start = starts[index];
        let end = starts.get(index + 1).copied().unwrap_or(lines.len());
        let block = trim_blank_edges(&lines[start..end]);
        if !output.is_empty() {
            output.push('\n');
        }
        output.push('\n');
        output.push_str(&block.join("\n"));
        output.push('\n');
    }
    if !output.ends_with('\n') {
        output.push('\n');
    }
    Ok(output)
}

fn trim_blank_edges<'a>(lines: &'a [&'a str]) -> &'a [&'a str] {
    let start = lines
        .iter()
        .position(|line| !line.trim().is_empty())
        .unwrap_or(lines.len());
    let end = lines
        .iter()
        .rposition(|line| !line.trim().is_empty())
        .map_or(start, |index| index + 1);
    &lines[start..end]
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    const SOURCE: &str = "@shop\nFeature: Checkout\n\n  Background:\n    Given the checkout is open\n\n  @fast\n  Scenario: apply a discount code\n    Given a cart\n\n  Scenario Outline: set the quantity to <count>\n    Given a cart\n    Examples:\n      | count |\n      | 2     |\n";

    #[test]
    fn splice_keeps_header_and_selected_blocks() {
        let path = Path::new("checkout.feature");
        let output = splice_feature(SOURCE, path, &["set the quantity to <count>"]).unwrap();
        assert!(output.starts_with("@shop\nFeature: Checkout\n\n  Background:\n"));
        assert!(output.contains("Scenario Outline: set the quantity to <count>"));
        assert!(output.contains("| 2     |"));
        assert!(!output.contains("apply a discount code"));
    }

    #[test]
    fn splice_keeps_multiple_blocks_in_source_order() {
        let path = Path::new("checkout.feature");
        let output = splice_feature(
            SOURCE,
            path,
            &["set the quantity to <count>", "apply a discount code"],
        )
        .unwrap();
        let first = output.find("apply a discount code").unwrap();
        let second = output.find("set the quantity to <count>").unwrap();
        assert!(first < second);
        assert!(output.ends_with("\n"));
    }
}
