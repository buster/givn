/// Cobertura XML parsing, merging, and report generation.
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::path::Path;

/// Coverage summary extracted from a Cobertura XML report.
#[derive(Debug, Clone, Default)]
pub struct CoberturaReport {
    pub line_rate: f64,
    pub branch_rate: f64,
    pub lines_covered: u64,
    pub lines_valid: u64,
    pub branches_covered: u64,
    pub branches_valid: u64,
    /// Per-source-file (lines hit, lines valid) distribution. Two runs over
    /// disjoint test subsets produce different distributions even when the
    /// aggregate totals coincide; an aggregate match alone is not evidence of
    /// a copied report.
    pub file_lines: BTreeMap<String, (u64, u64)>,
    /// Per-source-file line numbers and summed hit counts.
    pub file_line_hits: BTreeMap<String, BTreeMap<u64, u64>>,
}

/// One touched file in a scenario coverage report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TouchedFile {
    pub path: String,
    pub covered: u64,
    pub valid: u64,
    pub line_ranges: String,
}

/// Parse a Cobertura XML file and extract coverage statistics.
pub fn parse(path: &Path) -> Result<CoberturaReport> {
    let xml = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read Cobertura XML: {}", path.display()))?;

    quick_xml::de::from_str::<CoberturaXml>(&xml)
        .map(|r| CoberturaReport {
            line_rate: r.line_rate,
            branch_rate: r.branch_rate,
            lines_covered: r.lines_covered,
            lines_valid: r.lines_valid,
            branches_covered: r.branches_covered,
            branches_valid: r.branches_valid,
            file_lines: r.file_lines(),
            file_line_hits: r.file_line_hits(),
        })
        .with_context(|| format!("failed to parse Cobertura XML: {}", path.display()))
}

impl CoberturaReport {
    /// Touched files sorted by covered lines descending then path ascending;
    /// files with zero covered lines are omitted.
    pub fn touched_files(&self) -> Vec<TouchedFile> {
        let mut files: Vec<TouchedFile> = self
            .file_line_hits
            .iter()
            .filter_map(|(path, lines)| {
                let covered_lines: Vec<u64> = lines
                    .iter()
                    .filter(|(_, hits)| **hits > 0)
                    .map(|(number, _)| *number)
                    .collect();
                if covered_lines.is_empty() {
                    return None;
                }
                Some(TouchedFile {
                    path: path.clone(),
                    covered: covered_lines.len() as u64,
                    valid: lines.len() as u64,
                    line_ranges: compact_line_ranges(&covered_lines),
                })
            })
            .collect();
        files.sort_by(|a, b| b.covered.cmp(&a.covered).then_with(|| a.path.cmp(&b.path)));
        files
    }
}

/// Group sorted line numbers into consecutive runs (`L45-62, L118-130`).
fn compact_line_ranges(lines: &[u64]) -> String {
    let Some((&first, rest)) = lines.split_first() else {
        return String::new();
    };
    let mut ranges = Vec::new();
    let mut start = first;
    let mut end = first;
    for &line in rest {
        if line == end + 1 {
            end = line;
        } else {
            ranges.push(format_line_range(start, end));
            start = line;
            end = line;
        }
    }
    ranges.push(format_line_range(start, end));
    ranges.join(", ")
}

fn format_line_range(start: u64, end: u64) -> String {
    if start == end {
        format!("L{start}")
    } else {
        format!("L{start}-{end}")
    }
}

/// Validate that coverage data is genuine (non-zero files/lines measured).
pub fn validate(report: &CoberturaReport) -> Result<()> {
    if report.lines_valid == 0 {
        bail!(
            "Cobertura XML shows zero lines measured (lines-valid=0). \
             Coverage instrumentation produced no data."
        );
    }
    if report.file_line_hits.is_empty() {
        bail!(
            "Cobertura XML validation failed: reports {lines_valid} valid lines but contains \
             no per-file line data (expected <packages><package><classes><class><lines><line> \
             entries).",
            lines_valid = report.lines_valid
        );
    }
    let expected_line_rate = report.lines_covered as f64 / report.lines_valid as f64;
    if (report.line_rate - expected_line_rate).abs() > 0.01 {
        bail!(
            "Cobertura XML line-rate={} does not match lines-covered/lines-valid={}",
            report.line_rate,
            expected_line_rate
        );
    }
    if report.branches_valid > 0 {
        let expected_branch_rate = report.branches_covered as f64 / report.branches_valid as f64;
        if (report.branch_rate - expected_branch_rate).abs() > 0.01 {
            bail!(
                "Cobertura XML branch-rate={} does not match branches-covered/branches-valid={}",
                report.branch_rate,
                expected_branch_rate
            );
        }
    }
    Ok(())
}

/// Check that two coverage reports are structurally different — i.e. not the
/// same instrumentation run copied to both paths. E2e coverage must come from
/// running the instrumented server, not from duplicating the non-e2e output.
/// Two reports are considered identical when all four aggregate counters match
/// AND the per-file line distribution matches. Aggregate counters alone are
/// insufficient: two genuine runs over disjoint test subsets can coincide on
/// totals while covering different lines, so a totals-only comparison would
/// reject honest runs.
pub fn assert_distinct(a: &CoberturaReport, b: &CoberturaReport) -> Result<()> {
    if a.lines_covered == b.lines_covered
        && a.lines_valid == b.lines_valid
        && a.branches_covered == b.branches_covered
        && a.branches_valid == b.branches_valid
        && a.file_lines == b.file_lines
    {
        bail!(
            "e2e and non-e2e coverage reports are identical (lines_covered={}, \
             lines_valid={}, branches_covered={}, branches_valid={}, identical \
             per-file line distribution). \
             E2e coverage must come from an instrumented server run, not from \
             copying the non-e2e coverage output. Configure \
             coverage.measure_command to run both test subsets against instrumented \
             production processes and collect their outputs.",
            a.lines_covered,
            a.lines_valid,
            a.branches_covered,
            a.branches_valid,
        );
    }
    Ok(())
}

/// Render a CoberturaReport as a short markdown summary for the README fence.
pub fn render_markdown(report: &CoberturaReport) -> String {
    let line_pct = percentage(report.line_rate, report.lines_valid);
    let branch_pct = percentage(report.branch_rate, report.branches_valid);

    format!(
        "Line coverage: {line_pct} ({lines_cov}/{lines_val})\n\
         Branch coverage: {branch_pct} ({branches_cov}/{branches_val})",
        line_pct = line_pct,
        lines_cov = report.lines_covered,
        lines_val = report.lines_valid,
        branch_pct = branch_pct,
        branches_cov = report.branches_covered,
        branches_val = report.branches_valid,
    )
}

/// Render the two README badges from the authoritative merged report.
pub fn render_badges(report: &CoberturaReport, report_path: &str) -> String {
    let line_pct = percentage(report.line_rate, report.lines_valid);
    let branch_pct = percentage(report.branch_rate, report.branches_valid);
    let line_badge = badge_value(&line_pct);
    let branch_badge = badge_value(&branch_pct);

    format!(
        "[![Line Coverage: {line_pct}](https://img.shields.io/badge/line%20coverage-{line_badge}-brightgreen)]({report_path})\n\
         [![Branch Coverage: {branch_pct}](https://img.shields.io/badge/branch%20coverage-{branch_badge}-brightgreen)]({report_path})",
        line_pct = line_pct,
        branch_pct = branch_pct,
        line_badge = line_badge,
        branch_badge = branch_badge,
        report_path = report_path,
    )
}

/// Render the managed README coverage section from the merged report and the
/// exact commands that produced it.
pub fn render_readme_summary(
    report: &CoberturaReport,
    report_path: &str,
    measure_command: &str,
    merge_command: &str,
) -> String {
    format!(
        "## Coverage\n\nMerged report: [{report_path}]({report_path})\n\n{summary}\n\n\
         Reproduce the result:\n\n```sh\n{measure_command}\n{merge_command}\n```",
        report_path = report_path,
        summary = render_markdown(report),
        measure_command = measure_command,
        merge_command = merge_command,
    )
}

fn percentage(rate: f64, denominator: u64) -> String {
    if denominator == 0 {
        "n/a".to_string()
    } else {
        format!("{}%", (rate * 100.0).round() as u64)
    }
}

fn badge_value(percentage: &str) -> String {
    let value = percentage.strip_suffix('%').unwrap_or(percentage);
    if value == "n/a" {
        "n--a".to_string()
    } else {
        format!("{}%25", value.replace('/', "%2F"))
    }
}

// ---------------------------------------------------------------------------
// XML deserialization types — mirrors the subset we care about
// ---------------------------------------------------------------------------

#[derive(Debug, serde::Deserialize)]
#[serde(rename = "coverage")]
struct CoberturaXml {
    #[serde(rename = "@line-rate")]
    line_rate: f64,
    #[serde(rename = "@branch-rate")]
    branch_rate: f64,
    #[serde(rename = "@lines-covered")]
    lines_covered: u64,
    #[serde(rename = "@lines-valid")]
    lines_valid: u64,
    #[serde(rename = "@branches-covered")]
    branches_covered: u64,
    #[serde(rename = "@branches-valid")]
    branches_valid: u64,
    #[serde(default, rename = "packages")]
    packages: CoberturaPackages,
}

#[derive(Debug, Default, serde::Deserialize)]
struct CoberturaPackages {
    #[serde(default, rename = "package")]
    package: Vec<CoberturaPackage>,
}

#[derive(Debug, Default, serde::Deserialize)]
struct CoberturaPackage {
    #[serde(default, rename = "classes")]
    classes: CoberturaClasses,
}

#[derive(Debug, Default, serde::Deserialize)]
struct CoberturaClasses {
    #[serde(default, rename = "class")]
    class: Vec<CoberturaClass>,
}

#[derive(Debug, serde::Deserialize)]
struct CoberturaClass {
    #[serde(rename = "@filename")]
    filename: String,
    #[serde(default, rename = "lines")]
    lines: CoberturaLines,
}

#[derive(Debug, Default, serde::Deserialize)]
struct CoberturaLines {
    #[serde(default, rename = "line")]
    line: Vec<CoberturaLine>,
}

#[derive(Debug, serde::Deserialize)]
struct CoberturaLine {
    #[serde(rename = "@number")]
    number: u64,
    #[serde(rename = "@hits")]
    hits: u64,
}

impl CoberturaXml {
    /// Aggregate per-file (lines hit, lines valid) across all classes.
    fn file_lines(&self) -> std::collections::BTreeMap<String, (u64, u64)> {
        let mut map = std::collections::BTreeMap::new();
        for package in &self.packages.package {
            for class in &package.classes.class {
                if class.lines.line.is_empty() {
                    continue;
                }
                let entry = map.entry(class.filename.clone()).or_insert((0, 0));
                for line in &class.lines.line {
                    entry.1 += 1;
                    if line.hits > 0 {
                        entry.0 += 1;
                    }
                }
            }
        }
        map
    }

    /// Sum line hits per filename and line number across duplicate classes
    /// and duplicate line entries.
    fn file_line_hits(
        &self,
    ) -> std::collections::BTreeMap<String, std::collections::BTreeMap<u64, u64>> {
        let mut map: std::collections::BTreeMap<String, std::collections::BTreeMap<u64, u64>> =
            std::collections::BTreeMap::new();
        for package in &self.packages.package {
            for class in &package.classes.class {
                if class.lines.line.is_empty() {
                    continue;
                }
                let lines = map.entry(class.filename.clone()).or_default();
                for line in &class.lines.line {
                    *lines.entry(line.number).or_insert(0) += line.hits;
                }
            }
        }
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_cobertura(
        path: &Path,
        line_rate: f64,
        branch_rate: f64,
        lc: u64,
        lv: u64,
        bc: u64,
        bv: u64,
    ) {
        let xml = format!(
            r#"<?xml version="1.0"?>
<coverage line-rate="{lr}" branch-rate="{br}" lines-covered="{lc}" lines-valid="{lv}" branches-covered="{bc}" branches-valid="{bv}" timestamp="0" version="1">
  <packages />
</coverage>"#,
            lr = line_rate,
            br = branch_rate,
            lc = lc,
            lv = lv,
            bc = bc,
            bv = bv
        );
        let mut f = std::fs::File::create(path).unwrap();
        f.write_all(xml.as_bytes()).unwrap();
    }

    #[test]
    fn parse_valid_cobertura() {
        let dir = std::env::temp_dir().join("givn_cobertura_test1");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cobertura.xml");
        write_cobertura(&path, 0.85, 0.72, 340, 400, 36, 50);

        let report = parse(&path).unwrap();
        assert!((report.line_rate - 0.85).abs() < 0.001);
        assert!((report.branch_rate - 0.72).abs() < 0.001);
        assert_eq!(report.lines_covered, 340);
        assert_eq!(report.lines_valid, 400);
    }

    #[test]
    fn parse_empty_cobertura_fails_validation() {
        let dir = std::env::temp_dir().join("givn_cobertura_test2");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cobertura.xml");
        write_cobertura(&path, 0.0, 0.0, 0, 0, 0, 0);

        let report = parse(&path).unwrap();
        assert!(validate(&report).is_err());
    }

    #[test]
    fn validate_rejects_rates_that_disagree_with_counters() {
        let report = CoberturaReport {
            line_rate: 0.1,
            branch_rate: 0.5,
            lines_covered: 9,
            lines_valid: 10,
            branches_covered: 1,
            branches_valid: 2,
            ..Default::default()
        };
        assert!(validate(&report).is_err());
    }

    #[test]
    fn assert_distinct_rejects_identical_reports() {
        let a = CoberturaReport {
            line_rate: 0.85,
            branch_rate: 0.72,
            lines_covered: 340,
            lines_valid: 400,
            branches_covered: 36,
            branches_valid: 50,
            ..Default::default()
        };
        let b = CoberturaReport {
            line_rate: 0.85,
            branch_rate: 0.72,
            lines_covered: 340,
            lines_valid: 400,
            branches_covered: 36,
            branches_valid: 50,
            ..Default::default()
        };
        assert!(assert_distinct(&a, &b).is_err());
    }

    #[test]
    fn assert_distinct_passes_when_counters_differ() {
        let a = CoberturaReport {
            line_rate: 0.85,
            branch_rate: 0.72,
            lines_covered: 340,
            lines_valid: 400,
            branches_covered: 36,
            branches_valid: 50,
            ..Default::default()
        };
        let b = CoberturaReport {
            line_rate: 0.9,
            branch_rate: 0.8,
            lines_covered: 360,
            lines_valid: 400,
            branches_covered: 40,
            branches_valid: 50,
            ..Default::default()
        };
        assert!(assert_distinct(&a, &b).is_ok());
    }

    #[test]
    fn assert_distinct_passes_when_only_lines_differ() {
        let a = CoberturaReport {
            line_rate: 0.85,
            branch_rate: 0.72,
            lines_covered: 340,
            lines_valid: 400,
            branches_covered: 36,
            branches_valid: 50,
            ..Default::default()
        };
        let b = CoberturaReport {
            line_rate: 0.0,
            branch_rate: 0.0,
            lines_covered: 0,
            lines_valid: 0,
            branches_covered: 36,
            branches_valid: 50,
            ..Default::default()
        };
        assert!(assert_distinct(&a, &b).is_ok());
    }

    #[test]
    fn assert_distinct_passes_when_aggregates_match_but_distribution_differs() {
        // Two genuine runs over disjoint test subsets can coincide on all four
        // aggregate counters while covering different lines — this must pass.
        let a = CoberturaReport {
            lines_covered: 596,
            lines_valid: 856,
            branches_covered: 0,
            branches_valid: 0,
            file_lines: [
                ("src/main.rs".to_string(), (0, 88)),
                ("src/git.rs".to_string(), (86, 90)),
            ]
            .into_iter()
            .collect(),
            ..Default::default()
        };
        let b = CoberturaReport {
            lines_covered: 596,
            lines_valid: 856,
            branches_covered: 0,
            branches_valid: 0,
            file_lines: [
                ("src/main.rs".to_string(), (64, 88)),
                ("src/git.rs".to_string(), (83, 90)),
            ]
            .into_iter()
            .collect(),
            ..Default::default()
        };
        assert!(assert_distinct(&a, &b).is_ok());
    }

    #[test]
    fn assert_distinct_rejects_copied_reports_with_identical_distribution() {
        // A copied report matches on counters AND per-file distribution.
        let file_lines: std::collections::BTreeMap<String, (u64, u64)> =
            [("src/agent.rs".to_string(), (41, 51))]
                .into_iter()
                .collect();
        let a = CoberturaReport {
            lines_covered: 596,
            lines_valid: 856,
            branches_covered: 0,
            branches_valid: 0,
            file_lines: file_lines.clone(),
            ..Default::default()
        };
        let b = CoberturaReport {
            lines_covered: 596,
            lines_valid: 856,
            branches_covered: 0,
            branches_valid: 0,
            file_lines,
            ..Default::default()
        };
        assert!(assert_distinct(&a, &b).is_err());
    }

    #[test]
    fn parse_extracts_per_file_distribution() {
        let dir = std::env::temp_dir().join("givn_cobertura_test_files");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cobertura.xml");
        let xml = r#"<?xml version="1.0"?>
<coverage line-rate="0.8" branch-rate="0.0" lines-covered="4" lines-valid="5" branches-covered="0" branches-valid="0" timestamp="0" version="1">
  <packages>
    <package name="pkg">
      <classes>
        <class name="A" filename="src/agent.rs">
          <lines>
            <line number="1" hits="3" branch="false"/>
            <line number="2" hits="0" branch="false"/>
            <line number="3" hits="1" branch="false"/>
          </lines>
        </class>
        <class name="B" filename="src/git.rs">
          <lines>
            <line number="10" hits="0" branch="false"/>
            <line number="11" hits="2" branch="false"/>
          </lines>
        </class>
      </classes>
    </package>
  </packages>
</coverage>"#;
        std::fs::write(&path, xml).unwrap();
        let report = parse(&path).unwrap();
        assert_eq!(report.file_lines.get("src/agent.rs"), Some(&(2, 3)));
        assert_eq!(report.file_lines.get("src/git.rs"), Some(&(1, 2)));
    }

    #[test]
    fn parse_tolerates_packages_without_classes() {
        let dir = std::env::temp_dir().join("givn_cobertura_test_empty");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cobertura.xml");
        write_cobertura(&path, 0.85, 0.72, 340, 400, 36, 50);
        let report = parse(&path).unwrap();
        assert!(report.file_lines.is_empty());
    }

    #[test]
    fn parse_tolerates_empty_line_and_class_containers() {
        let dir = std::env::temp_dir().join("givn_cobertura_empty_containers");
        let classes = r#"        <class name="A" filename="src/agent.rs">
          <lines>
            <line number="1" hits="1"/>
            <line number="2" hits="0"/>
          </lines>
        </class>
        <class name="Empty" filename="src/empty.rs">
          <lines></lines>
        </class>"#;
        let path = write_xml(&dir, "empty-lines.xml", &line_report(classes, 1, 2));
        let report = parse(&path).unwrap();
        assert_eq!(report.file_lines.get("src/agent.rs"), Some(&(1, 2)));
        assert!(!report.file_lines.contains_key("src/empty.rs"));
        assert!(!report.file_line_hits.contains_key("src/empty.rs"));
        assert_eq!(report.touched_files().len(), 1);

        let empty_classes = r#"<?xml version="1.0"?>
<coverage line-rate="0.0" branch-rate="0.0" lines-covered="0" lines-valid="0" branches-covered="0" branches-valid="0">
  <packages><package><classes></classes></package></packages>
</coverage>"#;
        let path = write_xml(&dir, "empty-classes.xml", empty_classes);
        let report = parse(&path).unwrap();
        assert!(report.file_lines.is_empty());

        let empty_packages = r#"<?xml version="1.0"?>
<coverage line-rate="0.0" branch-rate="0.0" lines-covered="0" lines-valid="0" branches-covered="0" branches-valid="0">
  <packages></packages>
</coverage>"#;
        let path = write_xml(&dir, "empty-packages.xml", empty_packages);
        let report = parse(&path).unwrap();
        assert!(report.file_lines.is_empty());
    }

    #[test]
    fn render_markdown_produces_summary() {
        let report = CoberturaReport {
            line_rate: 0.852,
            branch_rate: 0.723,
            lines_covered: 340,
            lines_valid: 400,
            branches_covered: 36,
            branches_valid: 50,
            ..Default::default()
        };
        let md = render_markdown(&report);
        assert!(md.contains("85%"));
        assert!(md.contains("72%"));
        assert!(md.contains("340/400"));
        assert!(md.contains("36/50"));
    }

    #[test]
    fn render_markdown_does_not_claim_zero_percent_for_unmeasured_branches() {
        let report = CoberturaReport {
            line_rate: 0.5,
            branch_rate: 0.0,
            lines_covered: 1,
            lines_valid: 2,
            branches_covered: 0,
            branches_valid: 0,
            ..Default::default()
        };
        let md = render_markdown(&report);
        assert!(md.contains("Branch coverage: n/a (0/0)"));
    }

    #[test]
    fn render_badges_use_both_metrics_and_the_merged_report() {
        let report = CoberturaReport {
            line_rate: 0.95,
            branch_rate: 0.9,
            lines_covered: 95,
            lines_valid: 100,
            branches_covered: 9,
            branches_valid: 10,
            ..Default::default()
        };
        let badges = render_badges(&report, "coverage/cobertura-coverage.xml");
        assert!(badges.contains("Line Coverage: 95%"));
        assert!(badges.contains("Branch Coverage: 90%"));
        assert_eq!(badges.matches("coverage/cobertura-coverage.xml").count(), 2);
    }

    #[test]
    fn render_readme_summary_contains_merged_report_and_scripts() {
        let report = CoberturaReport {
            line_rate: 0.95,
            branch_rate: 0.9,
            lines_covered: 95,
            lines_valid: 100,
            branches_covered: 9,
            branches_valid: 10,
            ..Default::default()
        };
        let summary = render_readme_summary(
            &report,
            "coverage/cobertura-coverage.xml",
            "./measure-coverage.sh",
            "./merge-coverages.sh",
        );
        assert!(summary.contains("Line coverage: 95% (95/100)"));
        assert!(summary.contains("Branch coverage: 90% (9/10)"));
        assert!(summary.contains("./measure-coverage.sh"));
        assert!(summary.contains("./merge-coverages.sh"));
    }
    fn write_xml(dir: &std::path::Path, name: &str, xml: &str) -> std::path::PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, xml).unwrap();
        path
    }

    fn line_report(classes: &str, lc: u64, lv: u64) -> String {
        format!(
            r#"<?xml version="1.0"?>
<coverage line-rate="{}" branch-rate="0.0" lines-covered="{lc}" lines-valid="{lv}" branches-covered="0" branches-valid="0" timestamp="0" version="1">
  <packages>
    <package name="pkg">
      <classes>
{classes}
      </classes>
    </package>
  </packages>
</coverage>"#,
            lc as f64 / lv as f64
        )
    }

    #[test]
    fn parse_sums_hits_across_duplicate_classes_and_line_numbers() {
        let dir = std::env::temp_dir().join("givn_cobertura_duplicate_hits");
        let classes = r#"        <class name="A1" filename="src/agent.rs">
          <lines>
            <line number="1" hits="0"/>
            <line number="2" hits="0"/>
          </lines>
        </class>
        <class name="A2" filename="src/agent.rs">
          <lines>
            <line number="1" hits="2"/>
            <line number="2" hits="0"/>
          </lines>
        </class>
        <class name="B" filename="src/git.rs">
          <lines>
            <line number="10" hits="3"/>
          </lines>
        </class>"#;
        let path = write_xml(&dir, "cobertura.xml", &line_report(classes, 2, 3));
        let report = parse(&path).unwrap();
        let agent = report.file_line_hits.get("src/agent.rs").unwrap();
        assert_eq!(agent.get(&1), Some(&2));
        assert_eq!(agent.get(&2), Some(&0));
        assert_eq!(agent.len(), 2);
        let touched = report.touched_files();
        assert_eq!(touched.len(), 2);
        let agent = touched
            .iter()
            .find(|file| file.path == "src/agent.rs")
            .unwrap();
        assert_eq!(agent.covered, 1);
        assert_eq!(agent.valid, 2);
        assert_eq!(agent.line_ranges, "L1");
    }

    #[test]
    fn parse_rejects_missing_line_number() {
        let dir = std::env::temp_dir().join("givn_cobertura_missing_number");
        let classes = r#"        <class name="A" filename="src/agent.rs">
          <lines>
            <line hits="1"/>
          </lines>
        </class>"#;
        let path = write_xml(&dir, "cobertura.xml", &line_report(classes, 1, 1));
        assert!(parse(&path).is_err());
    }

    #[test]
    fn touched_files_compact_single_and_multiple_ranges() {
        let dir = std::env::temp_dir().join("givn_cobertura_ranges");
        let classes = r#"        <class name="A" filename="src/checkout/pricing.rs">
          <lines>
            <line number="45" hits="1"/>
            <line number="46" hits="1"/>
            <line number="47" hits="1"/>
            <line number="118" hits="1"/>
            <line number="119" hits="1"/>
          </lines>
        </class>
        <class name="B" filename="src/checkout/order.rs">
          <lines>
            <line number="31" hits="1"/>
          </lines>
        </class>"#;
        let path = write_xml(&dir, "cobertura.xml", &line_report(classes, 6, 6));
        let report = parse(&path).unwrap();
        let touched = report.touched_files();
        let pricing = touched
            .iter()
            .find(|file| file.path == "src/checkout/pricing.rs")
            .unwrap();
        assert_eq!(pricing.covered, 5);
        assert_eq!(pricing.valid, 5);
        assert_eq!(pricing.line_ranges, "L45-47, L118-119");
        let order = touched
            .iter()
            .find(|file| file.path == "src/checkout/order.rs")
            .unwrap();
        assert_eq!(order.line_ranges, "L31");
    }

    #[test]
    fn touched_files_omit_zero_hit_files() {
        let dir = std::env::temp_dir().join("givn_cobertura_zero_hits");
        let classes = r#"        <class name="A" filename="src/checkout/legacy.rs">
          <lines>
            <line number="1" hits="0"/>
            <line number="2" hits="0"/>
          </lines>
        </class>"#;
        let path = write_xml(&dir, "cobertura.xml", &line_report(classes, 0, 2));
        let report = parse(&path).unwrap();
        assert!(report.touched_files().is_empty());
    }

    #[test]
    fn touched_files_sort_by_covered_descending_then_path_ascending() {
        let dir = std::env::temp_dir().join("givn_cobertura_sort");
        let classes = r#"        <class name="B" filename="src/zeta.rs">
          <lines>
            <line number="1" hits="1"/>
            <line number="2" hits="1"/>
          </lines>
        </class>
        <class name="A" filename="src/alpha.rs">
          <lines>
            <line number="1" hits="1"/>
            <line number="2" hits="1"/>
          </lines>
        </class>
        <class name="C" filename="src/middle.rs">
          <lines>
            <line number="1" hits="1"/>
            <line number="2" hits="1"/>
            <line number="3" hits="1"/>
          </lines>
        </class>"#;
        let path = write_xml(&dir, "cobertura.xml", &line_report(classes, 7, 7));
        let report = parse(&path).unwrap();
        let paths: Vec<String> = report
            .touched_files()
            .into_iter()
            .map(|file| file.path)
            .collect();
        assert_eq!(paths, vec!["src/middle.rs", "src/alpha.rs", "src/zeta.rs"]);
    }

    #[test]
    fn validate_rejects_aggregate_only_report_without_file_line_data() {
        let dir = std::env::temp_dir().join("givn_cobertura_aggregate_only");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cobertura.xml");
        write_cobertura(&path, 0.5, 0.0, 1, 2, 0, 0);
        let report = parse(&path).unwrap();
        let error = validate(&report).unwrap_err().to_string();
        assert!(error.contains("per-file line data"), "{error}");
    }

    #[test]
    fn parse_line_rate_mismatch_remains_a_validation_failure() {
        let dir = std::env::temp_dir().join("givn_cobertura_rate_mismatch");
        let xml = r#"<?xml version="1.0"?>
<coverage line-rate="0.1" branch-rate="0.0" lines-covered="1" lines-valid="1" branches-covered="0" branches-valid="0" timestamp="0" version="1">
  <packages>
    <package name="pkg">
      <classes>
        <class name="A" filename="src/agent.rs">
          <lines>
            <line number="1" hits="1"/>
          </lines>
        </class>
      </classes>
    </package>
  </packages>
</coverage>"#;
        let path = write_xml(&dir, "cobertura.xml", xml);
        let report = parse(&path).unwrap();
        assert!(validate(&report).is_err());
    }
}
