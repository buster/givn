#[cfg(test)]
use gherkin::ParseError;
use gherkin::{Feature, GherkinEnv, ParseFileError};
use std::path::Path;

/// Result of parsing a single .feature file for lint purposes.
#[derive(Debug)]
pub struct ParseResult {
    pub feature: Option<Feature>,
    pub errors: Vec<LintError>,
}

/// A lint finding from a .feature file.
#[derive(Debug)]
pub struct LintError {
    pub kind: LintKind,
    pub message: String,
    pub line: Option<usize>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LintKind {
    /// Parse error (highest severity — exit code 1).
    ParseError,
    /// @wip or PENDING (exit code 2).
    Wip,
}

/// Parse a .feature file and return lint results.
pub fn parse_file(path: &Path) -> ParseResult {
    let env = GherkinEnv::default();
    match Feature::parse_path(path, env) {
        Ok(feature) => {
            if let Err(error) = validate_supported_feature(&feature) {
                return ParseResult {
                    feature: None,
                    errors: vec![LintError {
                        kind: LintKind::ParseError,
                        message: error.to_string(),
                        line: Some(feature.position.line),
                    }],
                };
            }
            let errors = collect_wip(&feature);
            ParseResult {
                feature: Some(feature),
                errors,
            }
        }
        Err(e) => {
            let (message, line) = build_parse_error(path, &e);
            ParseResult {
                feature: None,
                errors: vec![LintError {
                    kind: LintKind::ParseError,
                    message,
                    line,
                }],
            }
        }
    }
}

pub fn validate_supported_feature(feature: &Feature) -> anyhow::Result<()> {
    let path = feature
        .path
        .as_deref()
        .unwrap_or_else(|| Path::new("<feature>"));
    if let Some(rule) = feature.rules.first() {
        anyhow::bail!(
            "unsupported Rule '{}' in {}: English Feature-level scenarios only",
            rule.name,
            path.display()
        );
    }
    if feature.keyword != "Feature" {
        anyhow::bail!(
            "unsupported non-English dialect ('{}') in {}: English Gherkin only",
            feature.keyword,
            path.display()
        );
    }
    Ok(())
}

pub fn parse_supported_source(source: &str, path: &Path) -> anyhow::Result<Feature> {
    for line in source.lines().map(str::trim) {
        if let Some(dialect) = line.strip_prefix("# language:").map(str::trim) {
            if dialect != "en" {
                anyhow::bail!(
                    "unsupported dialect '{dialect}' in {}: English Gherkin only",
                    path.display()
                );
            }
        } else if !line.is_empty() && !line.starts_with('#') {
            break;
        }
    }
    let mut feature = Feature::parse(source, GherkinEnv::default())
        .map_err(|error| anyhow::anyhow!("failed to parse {}: {error}", path.display()))?;
    feature.path = Some(path.to_path_buf());
    validate_supported_feature(&feature)?;
    Ok(feature)
}

/// Build a human-friendly parse-error message with the offending source line
/// and a hint when we can detect a common mistake.
fn build_parse_error(path: &Path, err: &ParseFileError) -> (String, Option<usize>) {
    let ParseFileError::Parsing { source, .. } = err else {
        // I/O error — nothing extra to show.
        return (format!("{err}"), None);
    };

    // ParseError::Display gives us "Error at <line>:<col>: {expected:?}".
    let inner = format!("{source}");

    // Try to extract the line number from the display string.
    let error_line = parse_error_line(&inner);

    // Try to read the offending line from the file.
    let source_line = error_line.and_then(|n| read_source_line(path, n));

    let mut msg = inner.clone();

    if let Some(ref text) = source_line {
        msg.push_str(&format!("\n       | {}", text.trim()));
    }

    // Detect common mistakes and add a targeted hint.
    if let Some(hint) = detect_hint(error_line, path) {
        msg.push_str(&format!("\n  hint: {hint}"));
    }

    (msg, error_line)
}

/// Extract the line number from a ParseError display string like
/// "Error at 11:5: {...}".
fn parse_error_line(display: &str) -> Option<usize> {
    let rest = display.strip_prefix("Error at ")?;
    let colon = rest.find(':')?;
    rest[..colon].parse().ok()
}

/// Read a single source line from a file (1-indexed).
fn read_source_line(path: &Path, line_number: usize) -> Option<String> {
    let content = std::fs::read_to_string(path).ok()?;
    content
        .lines()
        .nth(line_number.saturating_sub(1))
        .map(String::from)
}

/// Read all lines from a file, returning them 0-indexed.
fn read_all_lines(path: &Path) -> Option<Vec<String>> {
    let content = std::fs::read_to_string(path).ok()?;
    Some(content.lines().map(String::from).collect())
}

/// Detect common Gherkin mistakes and return a targeted hint.
///
/// The parser often reports the error on the line *after* the actual problem
/// (e.g. a misplaced tag causes the next step line to fail). We scan the
/// neighbourhood of the error line for patterns we recognise.
fn detect_hint(error_line: Option<usize>, path: &Path) -> Option<String> {
    let line_num = error_line?;
    let lines = read_all_lines(path)?;

    // Scan backwards from the error line to find a Scenario: keyword, looking
    // for any @-prefixed line sitting between Scenario: and the error.
    for i in (0..line_num.saturating_sub(1)).rev() {
        let trimmed = lines[i].trim();

        if trimmed.starts_with("Scenario:") || trimmed.starts_with("Scenario Outline:") {
            // We hit the Scenario line. Check if any line between it and the
            // error line starts with '@'.
            let has_misplaced_tag = lines[(i + 1)..line_num.saturating_sub(1)]
                .iter()
                .any(|l| l.trim().starts_with('@'));
            if has_misplaced_tag {
                return Some(
                    "tags must appear on the line BEFORE `Scenario:`, not after it".to_string(),
                );
            }
            break;
        }

        // If the error line itself is a @-tag right after Scenario:
        if trimmed.starts_with('@') && i > 0 {
            let prev = lines[i - 1].trim();
            if prev.starts_with("Scenario:") || prev.starts_with("Scenario Outline:") {
                return Some(
                    "tags must appear on the line BEFORE `Scenario:`, not after it".to_string(),
                );
            }
        }

        // Stop scanning if we hit another structural keyword.
        if trimmed.starts_with("Feature:")
            || trimmed.starts_with("Background:")
            || trimmed.starts_with("Rule:")
        {
            break;
        }
    }

    None
}

/// Parse a .feature string (for testing).
#[cfg(test)]
pub fn parse_str(input: &str) -> Result<Feature, ParseError> {
    let env = GherkinEnv::default();
    Feature::parse(input, env)
}

/// Collect @wip scenarios (and PENDING steps) as lint findings.
fn collect_wip(feature: &Feature) -> Vec<LintError> {
    let mut errors = Vec::new();
    for scenario in &feature.scenarios {
        if feature
            .tags
            .iter()
            .chain(&scenario.tags)
            .any(|t| t == "wip")
        {
            errors.push(LintError {
                kind: LintKind::Wip,
                message: format!("scenario '{}' is tagged @wip", scenario.name),
                line: Some(scenario.position.line),
            });
        }
        for step in &scenario.steps {
            if step.value.trim() == "PENDING" {
                errors.push(LintError {
                    kind: LintKind::Wip,
                    message: format!(
                        "scenario '{}' has a PENDING step: '{}'",
                        scenario.name, step.value
                    ),
                    line: Some(step.position.line),
                });
            }
        }
    }
    errors
}

/// Check whether any `.feature` file under `dir` contains a scenario that is
/// not tagged `@e2e` and is not a `@givn.removed` merge record. This decides
/// whether the non_e2e test level applies to the selected corpus.
pub fn has_regular_scenarios(dir: &Path) -> bool {
    for path in collect_feature_files(dir) {
        if let Ok(feature) = Feature::parse_path(&path, GherkinEnv::default()) {
            let feature_e2e = feature.tags.iter().any(|tag| tag == "e2e");
            for scenario in &feature.scenarios {
                if crate::gherkin::delta::is_removed_placeholder(scenario) {
                    continue;
                }
                if !feature_e2e && !scenario.tags.iter().any(|tag| tag == "e2e") {
                    return true;
                }
            }
        }
    }
    false
}

/// Check whether any `.feature` file under `dir` contains a scenario tagged
/// `@e2e`. Used to decide whether `verify.e2e_command` is mandatory: a
/// silent skip is only legitimate when there is genuinely no `@e2e`
/// scenario in scope, never merely because the command is unconfigured.
///
/// Mirrors `collect_wip`'s tag-matching approach. Like `collect_wip`, this
/// only walks `feature.scenarios` directly — scenarios nested under
/// `Rule:` blocks are not inspected (pre-existing scope limitation shared
/// with the @wip lint check). A `@givn.removed` merge record does not select
/// the e2e test level.
pub fn has_e2e_scenarios(dir: &Path) -> bool {
    for path in collect_feature_files(dir) {
        if let Ok(feature) = Feature::parse_path(&path, GherkinEnv::default()) {
            let has_live_scenario = feature
                .scenarios
                .iter()
                .any(|scenario| !crate::gherkin::delta::is_removed_placeholder(scenario));
            if !has_live_scenario {
                continue;
            }
            let feature_e2e = feature.tags.iter().any(|tag| tag == "e2e");
            let scenario_e2e = feature.scenarios.iter().any(|scenario| {
                !crate::gherkin::delta::is_removed_placeholder(scenario)
                    && scenario.tags.iter().any(|tag| tag == "e2e")
            });
            if feature_e2e || scenario_e2e {
                return true;
            }
        }
    }
    false
}

/// Check whether every `.feature` file under `dir` is either a
/// `@givn.retired` capability marker or contains only `@givn.removed` merge
/// records. Such a delta has no executable test level, so `givn check tasks` records
/// both scopes as `not_applicable`.
pub fn has_only_retired_or_removed_deltas(dir: &Path) -> bool {
    let files = collect_feature_files(dir);
    if files.is_empty() {
        return false;
    }
    files.iter().all(|path| {
        Feature::parse_path(path, GherkinEnv::default()).is_ok_and(|feature| {
            crate::gherkin::delta::is_retired_feature(&feature)
                || (!feature.scenarios.is_empty()
                    && feature
                        .scenarios
                        .iter()
                        .all(crate::gherkin::delta::is_removed_placeholder))
        })
    })
}

/// Collect all .feature files under a directory recursively.
pub fn collect_feature_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    if !dir.exists() {
        return files;
    }
    collect_recursive(dir, &mut files);
    files.sort();
    files
}

fn collect_recursive(dir: &Path, acc: &mut Vec<std::path::PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_recursive(&path, acc);
            } else if path.extension().map(|e| e == "feature").unwrap_or(false) {
                acc.push(path);
            }
        }
    }
}

#[cfg(test)]
mod e2e_detection_tests {
    use super::{has_e2e_scenarios, has_regular_scenarios};

    #[test]
    fn supported_source_refuses_named_dialect_and_rule_with_path() {
        let path = std::path::Path::new("specs/catalog.feature");
        let error =
            super::parse_supported_source("# language: fr\nFonctionnalité: Catalogue\n", path)
                .unwrap_err()
                .to_string();
        assert!(error.contains("fr"));
        assert!(error.contains("specs/catalog.feature"));
        let error = super::parse_supported_source(
            "Feature: Catalog\n  Rule: Restricted\n    Scenario: Read\n      Then visible\n",
            path,
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("Rule 'Restricted'"));
        assert!(error.contains("specs/catalog.feature"));
        assert!(
            super::parse_supported_source(
                "# language: en\nFeature: Catalog\n  Scenario: Read\n    Then visible\n",
                path
            )
            .is_ok()
        );
    }
    use std::fs;

    #[test]
    fn detects_e2e_tagged_scenario() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(
            dir.path().join("thing.feature"),
            "Feature: thing\n\n  @e2e\n  Scenario: real interaction\n    Given a browser\n",
        )
        .unwrap();

        assert!(has_e2e_scenarios(dir.path()));
    }

    #[test]
    fn inherited_e2e_tag_is_detected() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("catalog.feature"),
            "@e2e\nFeature: Catalog\n  Scenario: Read\n    Then visible\n",
        )
        .unwrap();
        assert!(has_e2e_scenarios(dir.path()));
    }

    #[test]
    fn no_e2e_tag_means_false() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(
            dir.path().join("thing.feature"),
            "Feature: thing\n\n  Scenario: plain\n    Given a thing\n",
        )
        .unwrap();

        assert!(!has_e2e_scenarios(dir.path()));
    }

    #[test]
    fn missing_directory_means_false() {
        let dir = tempfile::tempdir().expect("tempdir");
        let missing = dir.path().join("does-not-exist");

        assert!(!has_e2e_scenarios(&missing));
    }

    #[test]
    fn empty_directory_means_false() {
        let dir = tempfile::tempdir().expect("tempdir");

        assert!(!has_e2e_scenarios(dir.path()));
    }

    #[test]
    fn e2e_tag_among_other_tags_is_still_detected() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(
            dir.path().join("thing.feature"),
            "Feature: thing\n\n  @givn.added @e2e @wip\n  Scenario: real interaction\n    Given a browser\n",
        )
        .unwrap();

        assert!(has_e2e_scenarios(dir.path()));
    }

    #[test]
    fn regular_detection_ignores_e2e_and_removed_scenarios() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(
            dir.path().join("thing.feature"),
            "Feature: thing\n\n  @e2e\n  Scenario: real interaction\n    Given a browser\n\n  @givn.removed\n  Scenario: removed scenario\n    Given a thing\n",
        )
        .unwrap();

        assert!(!has_regular_scenarios(dir.path()));
        assert!(has_e2e_scenarios(dir.path()));
    }

    #[test]
    fn regular_detection_finds_a_plain_scenario_beside_an_e2e_scenario() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(
            dir.path().join("thing.feature"),
            "Feature: thing\n\n  @e2e\n  Scenario: real interaction\n    Given a browser\n\n  Scenario: plain\n    Given a thing\n",
        )
        .unwrap();

        assert!(has_regular_scenarios(dir.path()));
        assert!(has_e2e_scenarios(dir.path()));
    }

    #[test]
    fn removed_e2e_record_does_not_select_the_e2e_tier_alone() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(
            dir.path().join("thing.feature"),
            "Feature: thing\n\n  @givn.removed @e2e\n  Scenario: removed interaction\n    Given a browser\n",
        )
        .unwrap();

        assert!(!has_e2e_scenarios(dir.path()));
        assert!(!has_regular_scenarios(dir.path()));
    }
}
