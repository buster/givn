//! The retained component execution-unit counter.
//!
//! An adopted rebuild must execute every non-`@e2e` plain scenario and
//! Scenario Outline example row under the configured `verify.features_path`
//! (default `givn/specs`). This module owns that count; the
//! `Rebuild outcome: adopt` gate in `super::adopt` and the change receipt
//! consume it.

use std::path::Path;

use anyhow::{Context, Result};

/// The retained component execution units in the project working tree.
pub(crate) fn retained_component_units(project_root: &Path) -> Result<usize> {
    let manifest = crate::config::overlay::load_effective_at(project_root)?;
    let specs = project_root.join(&manifest.verify.features_path);
    let mut units = 0;
    for path in crate::gherkin::parse::collect_feature_files(&specs) {
        let source = std::fs::read_to_string(&path)
            .with_context(|| format!("read the retained feature '{}'", path.display()))?;
        units += component_units(&source, &path)?;
    }
    Ok(units)
}

/// Count one retained feature's non-`@e2e` execution units. The supported
/// parser is the same one the change gates use, so a `Rule:` block or an
/// explicit non-English dialect is refused here too instead of being counted
/// through a permissive parse.
fn component_units(source: &str, path: &Path) -> Result<usize> {
    let feature = crate::gherkin::parse::parse_supported_source(source, path)
        .with_context(|| format!("parse the feature at '{}'", path.display()))?;
    let feature_e2e = feature.tags.iter().any(|tag| tag == "e2e");
    let mut units = 0;
    for scenario in &feature.scenarios {
        if feature_e2e || scenario.tags.iter().any(|tag| tag == "e2e") {
            continue;
        }
        units += scenario_execution_units(scenario);
    }
    Ok(units)
}

/// One scenario's expanded execution units: a plain scenario is one unit, and
/// an outline is one unit per example row.
fn scenario_execution_units(scenario: &gherkin::Scenario) -> usize {
    if scenario.examples.is_empty() {
        return 1;
    }
    scenario
        .examples
        .iter()
        .map(|examples| {
            examples
                .table
                .as_ref()
                .map_or(0, |table| table.rows.len().saturating_sub(1))
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scenario(source: &str) -> gherkin::Scenario {
        let feature = gherkin::Feature::parse(source, gherkin::GherkinEnv::default()).unwrap();
        feature.scenarios[0].clone()
    }

    #[test]
    fn a_plain_scenario_is_one_execution_unit() {
        let scenario = scenario("Feature: demo\n  Scenario: one\n    Given nothing\n");
        assert_eq!(scenario_execution_units(&scenario), 1);
    }

    #[test]
    fn an_outline_counts_each_example_row() {
        let scenario = scenario(
            "Feature: demo\n  Scenario Outline: one\n    Given <value>\n    Examples:\n      | value |\n      | a     |\n      | b     |\n",
        );
        assert_eq!(scenario_execution_units(&scenario), 2);
    }

    #[test]
    fn an_outline_with_two_example_blocks_sums_their_rows() {
        let scenario = scenario(
            "Feature: demo\n  Scenario Outline: one\n    Given <value>\n    Examples:\n      | value |\n      | a     |\n    Examples:\n      | value |\n      | b     |\n      | c     |\n",
        );
        assert_eq!(scenario_execution_units(&scenario), 3);
    }

    #[test]
    fn a_rule_block_is_refused_like_the_supported_parser() {
        let error = format!(
            "{:#}",
            component_units(
                "Feature: Catalog\n  Rule: Restricted\n    Scenario: Read\n      Then visible\n",
                Path::new("specs/catalog.feature"),
            )
            .unwrap_err()
        );
        assert!(error.contains("Rule 'Restricted'"), "{error}");
    }
}
