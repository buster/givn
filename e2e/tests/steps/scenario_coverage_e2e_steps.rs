//! E2E step definitions for the `measure-scenario-coverage` capability.
//!
//! The e2e package cannot link the product crate, so this file carries the
//! minimal fixture mirror needed by the single `@e2e` scenario.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;

use cucumber::given;

use crate::steps::GivnWorld;

const DEFAULT_TEMPLATE: &str = r#"<?xml version="1.0"?>
<coverage line-rate="0.5" branch-rate="0" lines-covered="1" lines-valid="2" branches-covered="0" branches-valid="0" timestamp="0" version="1">
  <packages><package><classes><class name="fixture" filename="src/fixture.rs"><lines><line number="1" hits="1"/></lines></class></classes></package></packages>
</coverage>
"#;

const MEASURE_SCRIPT: &str = r#"#!/bin/sh
set -eu
levels=${GIVN_COVERAGE_LEVELS:-}
write_report() {
    template=$1
    destination=$2
    mkdir -p "$(dirname "$destination")"
    cp "$template" "$destination"
}
case "$levels" in
    non-e2e)
        write_report coverage-fixture/non-e2e.xml "$GIVN_COVERAGE_NON_E2E_PATH"
        ;;
    e2e)
        write_report coverage-fixture/e2e.xml "$GIVN_COVERAGE_E2E_PATH"
        ;;
    both)
        write_report coverage-fixture/non-e2e.xml "$GIVN_COVERAGE_NON_E2E_PATH"
        write_report coverage-fixture/e2e.xml "$GIVN_COVERAGE_E2E_PATH"
        ;;
    *)
        printf 'unknown GIVN_COVERAGE_LEVELS value: %s\n' "$levels" >&2
        exit 2
        ;;
esac
"#;

const MERGE_SCRIPT: &str = r#"#!/bin/sh
set -eu
mkdir -p "$(dirname "$GIVN_COVERAGE_OUTPUT_PATH")"
cp coverage-fixture/non-e2e.xml "$GIVN_COVERAGE_OUTPUT_PATH"
"#;

const CHECKOUT_FEATURE: &str = r#"@shop
Feature: Checkout

  Background:
    Given the checkout is open

  @fast
  Scenario: apply a discount code
    Given the cart has an item
    When the developer applies a discount
    Then the total is reduced
    And the receipt shows:
      """
      discount applied
      """
    And the cart lines are:
      | item   | quantity |
      | widget | 1        |

  @slow
  Scenario: reject an expired discount code
    Given the cart has an item
    When the developer applies an expired discount
    Then the total is unchanged
"#;

const CART_FEATURE: &str = r#"Feature: Cart

  @fast
  Scenario: add an item
    Given the cart is empty
    When the developer adds an item
    Then the cart has one item

  Scenario: remove an item
    Given the cart has an item
    When the developer removes an item
    Then the cart is empty

  Scenario Outline: set the quantity to <count>
    Given the cart has an item
    When the developer sets the quantity to <count>
    Then the cart has <count> items

    Examples:
      | count |
      | 2     |
      | 3     |
"#;

const PAYMENT_FEATURE: &str = r#"Feature: Payment

  @e2e
  Scenario: pay by card
    Given the cart has an item
    When the developer pays by card
    Then the payment succeeds
"#;

#[derive(Debug, Default)]
pub struct ScenarioCoverageState {
    report_files: BTreeMap<String, ReportFilePlan>,
}

#[derive(Debug, Clone, Default)]
struct ReportFilePlan {
    covered: u64,
    valid: u64,
    ranges: Vec<(u64, u64)>,
}

fn make_executable(path: &std::path::Path) {
    let mut permissions = fs::metadata(path).expect("script metadata").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).expect("make script executable");
}

fn write_scripts(env: &crate::harness::TestEnv) {
    for (name, content) in [
        ("measure-coverage.sh", MEASURE_SCRIPT),
        ("merge-coverages.sh", MERGE_SCRIPT),
    ] {
        let path = env.path(name);
        fs::write(&path, content).expect("write coverage script");
        make_executable(&path);
    }
}

fn write_default_templates(env: &crate::harness::TestEnv) {
    let fixture_dir = env.path("coverage-fixture");
    fs::create_dir_all(&fixture_dir).expect("create coverage fixture dir");
    fs::write(fixture_dir.join("non-e2e.xml"), DEFAULT_TEMPLATE).expect("write non-e2e template");
    fs::write(fixture_dir.join("e2e.xml"), DEFAULT_TEMPLATE).expect("write e2e template");
}

fn write_commands(env: &crate::harness::TestEnv) {
    let yaml = "verify:\n  command: \"./emit-result.sh regular\"\n  e2e_command: \"\"\n  features_path: \"features\"\ncoverage:\n  measure_command: \"./measure-coverage.sh\"\n  merge_command: \"./merge-coverages.sh\"\n  non_e2e_path: \"coverage/non-e2e-cobertura.xml\"\n  e2e_path: \"coverage/e2e-cobertura.xml\"\n  output_path: \"coverage/cobertura-coverage.xml\"\n";
    crate::harness::write_commands_yaml(&env.path("givn/commands.yaml"), yaml);
}

fn write_corpus(env: &crate::harness::TestEnv) {
    let directory = env.path("features");
    fs::create_dir_all(&directory).expect("create corpus directory");
    for (name, content) in [
        ("checkout.feature", CHECKOUT_FEATURE),
        ("cart.feature", CART_FEATURE),
        ("payment.feature", PAYMENT_FEATURE),
    ] {
        fs::write(directory.join(name), content).expect("write corpus feature");
    }
}

fn parse_ranges(ranges: &str) -> Vec<(u64, u64)> {
    ranges
        .split(" and ")
        .map(|raw| {
            let range = raw.trim().trim_matches('"');
            match range.split_once('-') {
                Some((start, end)) => (
                    start.trim().parse().expect("range start"),
                    end.trim().parse().expect("range end"),
                ),
                None => {
                    let line: u64 = range.parse().expect("range line");
                    (line, line)
                }
            }
        })
        .collect()
}

fn render_report_xml(files: &BTreeMap<String, ReportFilePlan>) -> String {
    let total_covered: u64 = files.values().map(|plan| plan.covered).sum();
    let total_valid: u64 = files.values().map(|plan| plan.valid).sum();
    let line_rate = if total_valid == 0 {
        0.0
    } else {
        total_covered as f64 / total_valid as f64
    };
    let mut xml = format!(
        "<?xml version=\"1.0\"?>\n<coverage line-rate=\"{line_rate:.6}\" branch-rate=\"0\" \
         lines-covered=\"{total_covered}\" lines-valid=\"{total_valid}\" branches-covered=\"0\" \
         branches-valid=\"0\" timestamp=\"0\" version=\"1\">\n  <packages>\n    \
         <package name=\"scenario\">\n      <classes>\n"
    );
    for (path, plan) in files {
        let mut covered_lines = BTreeSet::new();
        for (start, end) in &plan.ranges {
            for line in *start..=*end {
                covered_lines.insert(line);
            }
        }
        let uncovered_count = plan.valid.saturating_sub(plan.covered);
        let mut uncovered_lines = Vec::new();
        let mut candidate = 1u64;
        while (uncovered_lines.len() as u64) < uncovered_count {
            if !covered_lines.contains(&candidate) {
                uncovered_lines.push(candidate);
            }
            candidate += 1;
        }
        let mut lines: Vec<(u64, u64)> = covered_lines.iter().map(|line| (*line, 1)).collect();
        lines.extend(uncovered_lines.into_iter().map(|line| (line, 0)));
        lines.sort();
        xml.push_str(&format!(
            "        <class name=\"{path}\" filename=\"{path}\">\n          <lines>\n"
        ));
        for (number, hits) in lines {
            xml.push_str(&format!(
                "            <line number=\"{number}\" hits=\"{hits}\"/>\n"
            ));
        }
        xml.push_str("          </lines>\n        </class>\n");
    }
    xml.push_str("      </classes>\n    </package>\n  </packages>\n</coverage>\n");
    xml
}

fn regenerate_report_templates(
    env: &crate::harness::TestEnv,
    files: &BTreeMap<String, ReportFilePlan>,
) {
    let xml = render_report_xml(files);
    fs::write(env.path("coverage-fixture/non-e2e.xml"), &xml)
        .expect("write non-e2e report template");
    fs::write(env.path("coverage-fixture/e2e.xml"), &xml).expect("write e2e report template");
}

#[given("a Givn project with script-based coverage commands")]
fn script_based_project(world: &mut GivnWorld) {
    world.env = Some(crate::harness::make_init_root());
    let env = world.env.as_ref().expect("environment is set");
    crate::steps::archive_proof_support::write_result_runner(env, "pass");
    write_scripts(env);
    write_default_templates(env);
    write_commands(env);
    crate::harness::replace_config_addons(env, "addons:\n  readme: true\n  coverage: true\n");
}

#[given("a scenario coverage corpus")]
fn scenario_coverage_corpus(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("environment is set");
    write_corpus(env);
    write_scripts(env);
    write_default_templates(env);
    write_commands(env);
    world.scenario_coverage = ScenarioCoverageState::default();
}

#[given(
    regex = r#"^the coverage report covers (\d+) of (\d+) valid lines of "([^"]+)" at lines (.+)$"#
)]
fn coverage_report_covers(
    world: &mut GivnWorld,
    covered: u64,
    valid: u64,
    path: String,
    ranges: String,
) {
    let parsed = parse_ranges(&ranges);
    let total: u64 = parsed.iter().map(|(start, end)| end - start + 1).sum();
    assert_eq!(
        total, covered,
        "covered ranges {ranges:?} span {total} lines, not {covered}"
    );
    assert!(valid >= covered, "covered {covered} exceeds valid {valid}");
    world.scenario_coverage.report_files.insert(
        path,
        ReportFilePlan {
            covered,
            valid,
            ranges: parsed,
        },
    );
    let env = world.env.as_ref().expect("environment is set");
    regenerate_report_templates(env, &world.scenario_coverage.report_files);
}
