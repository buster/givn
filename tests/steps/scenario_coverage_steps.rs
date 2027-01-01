//! Fixtures and assertions for the `measure-scenario-coverage` capability.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;

use cucumber::{given, then};

use crate::common;
use crate::steps::GivnWorld;

const DEFAULT_TEMPLATE: &str = r#"<?xml version="1.0"?>
<coverage line-rate="0.5" branch-rate="0" lines-covered="1" lines-valid="2" branches-covered="0" branches-valid="0" timestamp="0" version="1">
  <packages><package><classes><class name="fixture" filename="src/fixture.rs"><lines><line number="1" hits="1"/></lines></class></classes></package></packages>
</coverage>
"#;

const README_WITH_COVERAGE_BLOCKS: &str = r#"# Scenario Coverage Fixture

<!-- givn:begin:coverage-badge -->
<!-- givn:end:coverage-badge -->

<!-- givn:begin:coverage -->
## Coverage

Merged report: [coverage/cobertura-coverage.xml](coverage/cobertura-coverage.xml)

Line coverage: 50% (1/2)
Branch coverage: n/a (0/0)
<!-- givn:end:coverage -->
"#;

const MEASURE_SCRIPT: &str = r#"#!/bin/sh
set -eu
log=coverage-invocations.log
is_dir=no
if [ -d "${GIVN_FEATURES:-}" ]; then
    is_dir=yes
fi
{
    printf 'MEASURE\n'
    printf 'GIVN_FEATURES=%s\n' "${GIVN_FEATURES:-}"
    printf 'GIVN_FEATURES_WAS_DIRECTORY=%s\n' "$is_dir"
    printf 'GIVN_COVERAGE_LEVELS=%s\n' "${GIVN_COVERAGE_LEVELS:-}"
    printf 'GIVN_COVERAGE_NON_E2E_PATH=%s\n' "${GIVN_COVERAGE_NON_E2E_PATH:-}"
    printf 'GIVN_COVERAGE_E2E_PATH=%s\n' "${GIVN_COVERAGE_E2E_PATH:-}"
    printf 'GIVN_COVERAGE_OUTPUT_PATH=%s\n' "${GIVN_COVERAGE_OUTPUT_PATH:-}"
} >> "$log"
if [ "$is_dir" = yes ]; then
    mkdir -p recorded-corpus
    cp -R "$GIVN_FEATURES"/. recorded-corpus/
fi
marker=
if [ -f coverage-fixture/fault ]; then
    marker=$(cat coverage-fixture/fault)
fi
if [ "$marker" = failure ]; then
    exit 7
fi
write_report() {
    template=$1
    destination=$2
    mkdir -p "$(dirname "$destination")"
    case "$marker" in
        missing)
            rm -f "$destination"
            ;;
        malformed)
            printf '<coverage line-rate="oops"' > "$destination"
            ;;
        empty)
            : > "$destination"
            ;;
        *)
            cp "$template" "$destination"
            ;;
    esac
}
levels=${GIVN_COVERAGE_LEVELS:-}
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
printf 'MERGE\n' >> coverage-invocations.log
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

const KNOWLEDGE_BOOKING_FEATURE: &str = r#"Feature: Booking

  @AC-001
  Scenario: book an appointment
    Given a free slot
    When the customer books the slot
    Then the booking is confirmed

  @AC-002 @e2e
  Scenario: confirm a booking
    Given a booked slot
    When the customer confirms the booking
    Then the confirmation is sent
"#;

const KNOWLEDGE_REBOOKING_FEATURE: &str = r#"Feature: Rebooking

  @AC-001
  Scenario: reschedule an appointment
    Given a booked slot
    When the customer reschedules the booking
    Then the booking moves to the new slot
"#;

const KNOWLEDGE_CART_FEATURE: &str = r#"Feature: Cart

  Scenario: add an item
    Given the cart is empty
    When the customer adds an item
    Then the cart has one item
"#;

const KNOWLEDGE_FOLLOWUP_FEATURE: &str = r#"Feature: Follow-up

  @AC-004
  Scenario: plan a follow-up appointment
    Given a booked slot
    When the customer plans the follow-up
    Then the follow-up is scheduled

  @AC-005
  Scenario: confirm the follow-up appointment
    Given a planned follow-up
    When the customer confirms the follow-up
    Then the follow-up is confirmed
"#;

/// The temporary knowledge vault: one record for every record type the
/// relation table names, plus the helper records the relations need.
const KNOWLEDGE_VAULT: [(&str, &str); 30] = [
    (
        "acceptance-criteria/AC-001.md",
        "---\nid: AC-001\ntype: AcceptanceCriterion\ntitle: Termin buchen\n\
         description: Die Kundin bucht einen freien Termin.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\nstory: \"[[ST-001]]\"\nverifies: [\"[[RULE-001]]\"]\n\
         uses: [\"[[CMD-001]]\"]\n---\nBuchung eines freien Termins.\n",
    ),
    (
        "acceptance-criteria/AC-002.md",
        "---\nid: AC-002\ntype: AcceptanceCriterion\ntitle: Buchung bestätigen\n\
         description: Die Kundin bestätigt eine Buchung.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\nstory: \"[[ST-002]]\"\nverifies: [\"[[RULE-002]]\"]\n\
         uses: [\"[[POL-001]]\", \"[[RM-001]]\", \"[[IF-001]]\"]\n---\nBestätigung einer Buchung.\n",
    ),
    (
        "acceptance-criteria/AC-003.md",
        "---\nid: AC-003\ntype: AcceptanceCriterion\ntitle: Buchung ablehnen\n\
         description: Eine Buchung ohne freien Termin wird abgelehnt.\nowner: kokomo\n\
         status: reviewed\nconfidence: confirmed\nstory: \"[[ST-002]]\"\n---\n\
         Ablehnung ohne freien Termin.\n",
    ),
    (
        "acceptance-criteria/AC-004.md",
        "---\nid: AC-004\ntype: AcceptanceCriterion\ntitle: Folgetermin planen\n\
         description: Die Kundin plant einen Folgetermin.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\nstory: \"[[ST-003#Acceptance|Booking story]]\"\n\
         verifies: [\"[[rules/RULE-003#Invariante|Einmalige Buchung]]\"]\n---\n\
         Plant einen Folgetermin. Der Hinweis auf [[ST-001]] steht nur im Text.\n",
    ),
    (
        "acceptance-criteria/AC-005.md",
        "---\nid: AC-005\ntype: AcceptanceCriterion\ntitle: Folgetermin bestätigen\n\
         description: Die Kundin bestätigt den Folgetermin.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\nstory: \"[[ST-004]]\"\n---\nBestätigung eines Folgetermins.\n",
    ),
    (
        "stories/ST-001.md",
        "---\nid: ST-001\ntype: Story\ntitle: Termin buchen\n\
         description: Erste Story der Terminbuchung.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\nepic: \"[[EP-001]]\"\nmilestone: \"[[MS-001]]\"\n\
         processes: [\"[[PROC-001]]\"]\n---\nBuchung eines freien Termins.\n",
    ),
    (
        "stories/ST-002.md",
        "---\nid: ST-002\ntype: Story\ntitle: Buchung bestätigen\n\
         description: Zweite Story der Terminbuchung.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\n---\nBestätigung einer Buchung.\n",
    ),
    (
        "stories/ST-003.md",
        "---\nid: ST-003\ntype: Story\ntitle: Folgetermin planen\n\
         description: Die Kundin plant einen Folgetermin.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\n---\nPlant einen Folgetermin. Der Hinweis auf [[ST-001]]\n\
         steht nur im Text.\n",
    ),
    (
        "stories/ST-004.md",
        "---\nid: ST-004\ntype: Story\ntitle: Folgetermin bestätigen\n\
         description: Die Kundin bestätigt den Folgetermin.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\nepic: \"[[EP-002]]\"\n---\nBestätigt einen Folgetermin.\n",
    ),
    (
        "epics/EP-001.md",
        "---\nid: EP-001\ntype: Epic\ntitle: Terminbuchung\n\
         description: Kundinnen buchen freie Termine.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\ncontext: \"[[BC-001]]\"\n---\nBuchung und Bestätigung.\n",
    ),
    (
        "epics/EP-002.md",
        "---\nid: EP-002\ntype: Epic\ntitle: Folgetermine\n\
         description: Kundinnen planen und bestätigen Folgetermine.\nowner: kokomo\n\
         status: reviewed\nconfidence: confirmed\ncontext: \"[[BC-002]]\"\n---\n\
         Folgetermineplanung.\n",
    ),
    (
        "milestones/MS-001.md",
        "---\nid: MS-001\ntype: Milestone\ntitle: MVP Terminbuchung\n\
         description: Erste durchgängige Buchung.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\ngoals: []\n---\nDer MVP umfasst die Buchung.\n",
    ),
    (
        "rules/RULE-001.md",
        "---\nid: RULE-001\ntype: Rule\ntitle: Termin nur einmal buchen\n\
         description: Ein Termin kann nicht doppelt gebucht werden.\nowner: kokomo\n\
         status: reviewed\nconfidence: confirmed\ncontext: \"[[BC-001]]\"\n\
         constrains: [\"[[AGG-001]]\"]\n---\nEin gebuchter Termin lehnt eine weitere Buchung ab.\n",
    ),
    (
        "rules/RULE-002.md",
        "---\nid: RULE-002\ntype: Rule\ntitle: Buchung bestätigen\n\
         description: Jede Buchung erzeugt eine Bestätigung.\nowner: kokomo\n\
         status: reviewed\nconfidence: confirmed\ncontext: \"[[BC-001]]\"\n---\n\
         Jede Buchung wird bestätigt.\n",
    ),
    (
        "rules/RULE-003.md",
        "---\nid: RULE-003\ntype: Rule\ntitle: Nur ein Folgetermin\n\
         description: Je Buchung entsteht höchstens ein Folgetermin.\nowner: kokomo\n\
         status: reviewed\nconfidence: confirmed\n---\n\
         Eine Buchung führt zu höchstens einem Folgetermin.\n",
    ),
    (
        "commands/CMD-001.md",
        "---\nid: CMD-001\ntype: Command\ntitle: Termin buchen\n\
         description: Kundin reserviert einen freien Termin.\nowner: kokomo\n\
         status: reviewed\nconfidence: confirmed\nprocess: \"[[PROC-001]]\"\n---\n\
         Der Befehl wird von der Kundin ausgelöst.\n",
    ),
    (
        "policies/POL-001.md",
        "---\nid: POL-001\ntype: Policy\ntitle: Buchung bestätigen\n\
         description: Nach der Buchung wird eine Bestätigung erzeugt.\nowner: kokomo\n\
         status: reviewed\nconfidence: confirmed\nprocess: \"[[PROC-001]]\"\n---\n\
         Die Policy reagiert auf das Event Termin gebucht.\n",
    ),
    (
        "read-models/RM-001.md",
        "---\nid: RM-001\ntype: ReadModel\ntitle: Terminübersicht\n\
         description: Liste der Termine einer Kundin.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\nsource_events: [\"[[EV-001]]\"]\n---\n\
         Die Übersicht zeigt gebuchte Termine.\n",
    ),
    (
        "interfaces/IF-001.md",
        "---\nid: IF-001\ntype: ContextInterface\ntitle: Zahlungsstatus melden\n\
         description: Schnittstelle zwischen Terminverwaltung und Zahlungsanbieter.\n\
         owner: kokomo\nstatus: reviewed\nconfidence: confirmed\n\
         relationship: \"[[CM-001]]\"\n---\nDie Schnittstelle überträgt Zahlungsstatus.\n",
    ),
    (
        "aggregates/AGG-001.md",
        "---\nid: AGG-001\ntype: Aggregate\ntitle: Termin\n\
         description: Konsistenzgrenze der Buchung.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\ncontext: \"[[BC-001]]\"\n---\n\
         Der Termin hält Zeitfenster und Buchungen konsistent.\n",
    ),
    (
        "processes/PROC-001.md",
        "---\nid: PROC-001\ntype: Process\ntitle: Termin buchen\n\
         description: Ablauf von der Auswahl bis zur Bestätigung.\nowner: kokomo\n\
         status: reviewed\nconfidence: confirmed\ncontext: \"[[BC-001]]\"\n---\n\
         Der Prozess beschreibt die Buchung eines freien Termins.\n",
    ),
    (
        "bounded-contexts/BC-001.md",
        "---\nid: BC-001\ntype: BoundedContext\ntitle: Terminverwaltung\n\
         description: Verwaltet Termine und Buchungen.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\nkind: internal\nsubdomain: \"[[SD-001]]\"\n---\n\
         Die Terminverwaltung ist der Kernkontext der Anwendung.\n",
    ),
    (
        "bounded-contexts/BC-002.md",
        "---\nid: BC-002\ntype: BoundedContext\ntitle: Folgetermine\n\
         description: Verwaltet Folgetermine zu bestehenden Buchungen.\nowner: kokomo\n\
         status: reviewed\nconfidence: confirmed\nkind: internal\n\
         subdomain: \"[[SD-002]]\"\n---\n\nDie Folgetermine ergänzen die Terminverwaltung.\n",
    ),
    (
        "subdomains/SD-001.md",
        "---\nid: SD-001\ntype: Subdomain\ntitle: Terminbuchung\n\
         description: Kernbereich des Beispiels.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\nkind: core\n---\nDer Kernbereich wird selbst entwickelt.\n",
    ),
    (
        "subdomains/SD-002.md",
        "---\nid: SD-002\ntype: Subdomain\ntitle: Folgetermine\n\
         description: Ergänzender Bereich des Beispiels.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\nkind: supporting\n---\n\nFolgetermine werden zugekauft.\n",
    ),
    (
        "changes/CHG-001.md",
        "---\nid: CHG-001\ntype: Change\ntitle: Terminbuchung umsetzen\n\
         description: Setzt die Terminbuchung um.\nowner: givn\nstatus: reviewed\n\
         confidence: confirmed\nimplements: [\"[[ST-001]]\"]\n---\n\
         Setzt die Story um.\n",
    ),
    (
        "terms/TERM-001.md",
        "---\nid: TERM-001\ntype: Term\ntitle: Termin\n\
         description: Ein Zeitfenster für eine Leistung.\nowner: shared\nstatus: reviewed\n\
         confidence: confirmed\n---\nEin Termin ist ein reservierbares Zeitfenster.\n",
    ),
    (
        "feedback/FB-001.md",
        "---\nid: FB-001\ntype: Feedback\ntitle: Folgetermin fehlt\n\
         description: Nach der Buchung fehlt die Möglichkeit eines Folgetermins.\n\
         owner: kokomo\nstatus: reviewed\nconfidence: confirmed\n\
         targets: \"[[ST-001]]\"\n---\n\nRückmeldung aus der Nutzung.\n",
    ),
    (
        "events/EV-001.md",
        "---\nid: EV-001\ntype: Event\ntitle: Termin gebucht\n\
         description: Ein Termin wurde reserviert.\nowner: kokomo\nstatus: reviewed\n\
         confidence: confirmed\nprocess: \"[[PROC-001]]\"\n---\n\
         Das Ereignis dokumentiert die erfolgreiche Buchung.\n",
    ),
    (
        "context-relationships/CM-001.md",
        "---\nid: CM-001\ntype: ContextRelationship\ntitle: Terminverwaltung meldet Status\n\
         description: Asynchrone Benachrichtigung über Zahlungsstatus.\nowner: kokomo\n\
         status: reviewed\nconfidence: confirmed\nupstream: \"[[BC-001]]\"\n---\n\
         Die Terminverwaltung bietet die stabile Schnittstelle an.\n",
    ),
];

#[derive(Debug, Default)]
pub struct ScenarioCoverageState {
    pub(crate) coverage_configured: bool,
    pub(crate) features_path: Option<String>,
    pub(crate) report_files: BTreeMap<String, ReportFilePlan>,
    pub(crate) empty_report_classes: Vec<String>,
    pub(crate) archive_snapshot: Option<Vec<(String, Vec<u8>)>>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ReportFilePlan {
    covered: u64,
    valid: u64,
    ranges: Vec<(u64, u64)>,
}

fn make_executable(path: &std::path::Path) {
    let mut permissions = fs::metadata(path).expect("script metadata").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).expect("make script executable");
}

fn write_commands(env: &common::TestEnv, features_path: Option<&str>, coverage_configured: bool) {
    let mut yaml = String::from(
        "verify:\n  command: \"./run-tests.sh --non-e2e\"\n  e2e_command: \"./run-tests.sh --e2e\"\n",
    );
    if let Some(path) = features_path {
        yaml.push_str(&format!("  features_path: \"{path}\"\n"));
    }
    if coverage_configured {
        yaml.push_str(
            "coverage:\n  measure_command: \"./measure-coverage.sh\"\n  \
             merge_command: \"./merge-coverages.sh\"\n  \
             non_e2e_path: \"coverage/non-e2e-cobertura.xml\"\n  \
             e2e_path: \"coverage/e2e-cobertura.xml\"\n  \
             output_path: \"coverage/cobertura-coverage.xml\"\n",
        );
    } else {
        yaml.push_str(
            "coverage:\n  measure_command: \"givn missing-coverage\"\n  \
             merge_command: \"givn missing-coverage\"\n",
        );
    }
    common::write_commands_yaml(&env.path("givn/commands.yaml"), &yaml);
}

fn build_script_project(world: &mut GivnWorld) {
    world.env = Some(common::make_init_root());
    world.scenario_coverage = ScenarioCoverageState {
        coverage_configured: true,
        ..Default::default()
    };
    let env = world.env.as_ref().expect("environment is set");
    write_commands(env, None, true);
    for (name, content) in [
        ("measure-coverage.sh", MEASURE_SCRIPT),
        ("merge-coverages.sh", MERGE_SCRIPT),
    ] {
        let path = env.path(name);
        fs::write(&path, content).expect("write coverage script");
        make_executable(&path);
    }
    let fixture_dir = env.path("coverage-fixture");
    fs::create_dir_all(&fixture_dir).expect("create coverage fixture dir");
    fs::write(fixture_dir.join("non-e2e.xml"), DEFAULT_TEMPLATE).expect("write non-e2e template");
    fs::write(fixture_dir.join("e2e.xml"), DEFAULT_TEMPLATE).expect("write e2e template");
}

fn write_corpus(env: &common::TestEnv, root: &str) {
    let directory = env.path(root);
    fs::create_dir_all(&directory).expect("create corpus directory");
    for (name, content) in [
        ("checkout.feature", CHECKOUT_FEATURE),
        ("cart.feature", CART_FEATURE),
        ("payment.feature", PAYMENT_FEATURE),
    ] {
        fs::write(directory.join(name), content).expect("write corpus feature");
    }
}

fn write_corpus_at_configured_path(world: &mut GivnWorld, root: &str) {
    let env = world.env.as_ref().expect("environment is set");
    write_corpus(env, root);
    let configured = world.scenario_coverage.coverage_configured;
    write_commands(env, Some(root), configured);
    world.scenario_coverage.features_path = Some(root.to_string());
}

#[given("a Givn project with script-based coverage commands")]
fn script_based_project(world: &mut GivnWorld) {
    build_script_project(world);
}

#[given("a Givn project with script-based coverage commands that record every invocation")]
fn script_based_project_recording_invocations(world: &mut GivnWorld) {
    build_script_project(world);
}

#[given(
    "a Givn project with script-based coverage commands that record the feature corpus they receive"
)]
fn script_based_project_recording_corpus(world: &mut GivnWorld) {
    build_script_project(world);
}

#[given("a Givn project with script-based coverage commands that record the coverage environment")]
fn script_based_project_recording_environment(world: &mut GivnWorld) {
    build_script_project(world);
}

#[given("a Givn project with unconfigured coverage commands")]
fn unconfigured_coverage_project(world: &mut GivnWorld) {
    world.env = Some(common::make_init_root());
    world.scenario_coverage = ScenarioCoverageState {
        coverage_configured: false,
        ..Default::default()
    };
    let env = world.env.as_ref().expect("environment is set");
    write_commands(env, None, false);
}

#[given("a Givn project whose coverage measure command fails")]
fn failing_measure_project(world: &mut GivnWorld) {
    build_script_project(world);
    let env = world.env.as_ref().expect("environment is set");
    let fixture_dir = env.path("coverage-fixture");
    fs::create_dir_all(&fixture_dir).expect("create coverage fixture dir");
    fs::write(fixture_dir.join("fault"), "failure").expect("write failure marker");
}

#[given("a scenario coverage corpus")]
fn scenario_coverage_corpus(world: &mut GivnWorld) {
    write_corpus_at_configured_path(world, "features");
}

#[given("the coverage report has counters but no per-file line data")]
fn coverage_report_aggregate_only(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("environment is set");
    let xml = r#"<?xml version="1.0"?>
<coverage line-rate="0.5" branch-rate="0" lines-covered="1" lines-valid="2" branches-covered="0" branches-valid="0" timestamp="0" version="1">
  <packages />
</coverage>
"#;
    let fixture_dir = env.path("coverage-fixture");
    fs::write(fixture_dir.join("non-e2e.xml"), xml).expect("write aggregate-only non-e2e template");
    fs::write(fixture_dir.join("e2e.xml"), xml).expect("write aggregate-only e2e template");
}

#[given("a Givn project with script-based coverage commands and the kokomo addon enabled")]
fn script_based_project_with_knowledge(world: &mut GivnWorld) {
    build_script_project(world);
    let env = world.env.as_ref().expect("environment is set");
    common::set_addon(env, "kokomo", true);
}

#[given("a knowledge coverage corpus")]
fn knowledge_coverage_corpus(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("environment is set");
    let directory = env.path("features");
    fs::create_dir_all(&directory).expect("create knowledge corpus directory");
    for (name, content) in [
        ("booking.feature", KNOWLEDGE_BOOKING_FEATURE),
        ("rebooking.feature", KNOWLEDGE_REBOOKING_FEATURE),
        ("cart.feature", KNOWLEDGE_CART_FEATURE),
        ("followup.feature", KNOWLEDGE_FOLLOWUP_FEATURE),
    ] {
        fs::write(directory.join(name), content).expect("write knowledge corpus feature");
    }
    let configured = world.scenario_coverage.coverage_configured;
    write_commands(env, Some("features"), configured);
    world.scenario_coverage.features_path = Some("features".to_string());
    let vault = env.path("knowledge");
    for (relative, content) in KNOWLEDGE_VAULT {
        let path = vault.join(relative);
        fs::create_dir_all(path.parent().expect("record folder")).expect("create vault folder");
        fs::write(&path, content).expect("write knowledge record");
    }
}

#[given("a scenario coverage corpus at the configured features path")]
fn scenario_coverage_corpus_at_configured_path(world: &mut GivnWorld) {
    write_corpus_at_configured_path(world, "specs");
}

#[given("the project has archive coverage files and a README coverage summary")]
fn archive_coverage_files(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("environment is set");
    let mut snapshot = Vec::new();
    for (relative, content) in [
        ("coverage/non-e2e-cobertura.xml", DEFAULT_TEMPLATE),
        ("coverage/e2e-cobertura.xml", DEFAULT_TEMPLATE),
        ("coverage/cobertura-coverage.xml", DEFAULT_TEMPLATE),
        ("README.md", README_WITH_COVERAGE_BLOCKS),
    ] {
        let path = env.path(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create archive coverage directory");
        }
        fs::write(&path, content).expect("write archive coverage fixture");
        snapshot.push((
            relative.to_string(),
            fs::read(&path).expect("record archive fixture bytes"),
        ));
    }
    world.scenario_coverage.archive_snapshot = Some(snapshot);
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

fn render_report_xml(files: &BTreeMap<String, ReportFilePlan>, empty_classes: &[String]) -> String {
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
    for path in empty_classes {
        xml.push_str(&format!(
            "        <class name=\"{path}\" filename=\"{path}\"><lines></lines></class>\n"
        ));
    }
    xml.push_str("      </classes>\n    </package>\n  </packages>\n</coverage>\n");
    xml
}

fn regenerate_report_templates(
    env: &common::TestEnv,
    files: &BTreeMap<String, ReportFilePlan>,
    empty_classes: &[String],
) {
    let xml = render_report_xml(files, empty_classes);
    fs::write(env.path("coverage-fixture/non-e2e.xml"), &xml)
        .expect("write non-e2e report template");
    fs::write(env.path("coverage-fixture/e2e.xml"), &xml).expect("write e2e report template");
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
    record_report_file(world, covered, valid, path, &ranges);
}

#[given(regex = r#"^the coverage report covers (\d+) of (\d+) valid lines of "([^"]+)"$"#)]
fn coverage_report_covers_no_lines(world: &mut GivnWorld, covered: u64, valid: u64, path: String) {
    record_report_file(world, covered, valid, path, "");
}

fn record_report_file(world: &mut GivnWorld, covered: u64, valid: u64, path: String, ranges: &str) {
    let parsed = if ranges.trim().is_empty() {
        Vec::new()
    } else {
        parse_ranges(ranges)
    };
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
    regenerate_report_templates(
        env,
        &world.scenario_coverage.report_files,
        &world.scenario_coverage.empty_report_classes,
    );
}

#[given(regex = r#"^the coverage report contains a class "([^"]+)" without executable lines$"#)]
fn coverage_report_empty_class(world: &mut GivnWorld, path: String) {
    world.scenario_coverage.empty_report_classes.push(path);
    let env = world.env.as_ref().expect("environment is set");
    regenerate_report_templates(
        env,
        &world.scenario_coverage.report_files,
        &world.scenario_coverage.empty_report_classes,
    );
}

fn selected_entries(world: &GivnWorld) -> Vec<String> {
    let out = crate::steps::stdout(world);
    let mut entries = Vec::new();
    let mut in_block = false;
    for line in out.lines() {
        if line.starts_with("Selected scenarios (") {
            in_block = true;
            continue;
        }
        if in_block {
            let Some(entry) = line.strip_prefix("  ") else {
                break;
            };
            if !entry.trim().is_empty() {
                entries.push(entry.trim().to_string());
            }
        }
    }
    entries
}

#[then(regex = r#"^the selected scenarios include "([^"]+)"$"#)]
fn selected_scenarios_include(world: &mut GivnWorld, entry: String) {
    let entries = selected_entries(world);
    assert!(
        entries.iter().any(|candidate| candidate.contains(&entry)),
        "selected scenarios {entries:?} do not include {entry:?}: {}",
        crate::steps::stdout(world)
    );
}

#[then(regex = r#"^the selected scenarios do not include "([^"]+)"$"#)]
fn selected_scenarios_do_not_include(world: &mut GivnWorld, entry: String) {
    let entries = selected_entries(world);
    assert!(
        !entries.iter().any(|candidate| candidate.contains(&entry)),
        "selected scenarios {entries:?} unexpectedly include {entry:?}: {}",
        crate::steps::stdout(world)
    );
}

#[then(regex = r#"^the selected scenarios exclude "([^"]+)"$"#)]
fn selected_scenarios_exclude(world: &mut GivnWorld, entry: String) {
    selected_scenarios_do_not_include(world, entry);
}

#[then(regex = r#"^the scenario "([^"]+)" is not selected$"#)]
fn scenario_is_not_selected(world: &mut GivnWorld, entry: String) {
    selected_scenarios_do_not_include(world, entry);
}

#[then(regex = r#"^the selected scenario titles include "([^"]+)"$"#)]
fn selected_titles_include(world: &mut GivnWorld, text: String) {
    let entries = selected_entries(world);
    assert!(
        entries.iter().any(|candidate| candidate.contains(&text))
            || entries.iter().any(|candidate| {
                candidate
                    .split_once(" :: ")
                    .is_some_and(|(_, title)| title.contains(&text))
            }),
        "selected scenario titles {entries:?} do not include {text:?}: {}",
        crate::steps::stdout(world)
    );
}

#[then(regex = r#"^the selected scenario titles exclude "([^"]+)"$"#)]
fn selected_titles_exclude(world: &mut GivnWorld, text: String) {
    let entries = selected_entries(world);
    assert!(
        !entries.iter().any(|candidate| candidate.contains(&text))
            && !entries.iter().any(|candidate| {
                candidate
                    .split_once(" :: ")
                    .is_some_and(|(_, title)| title.contains(&text))
            }),
        "selected scenario titles {entries:?} unexpectedly include {text:?}: {}",
        crate::steps::stdout(world)
    );
}

#[then("the selected scenarios resolve under the configured features path")]
fn selected_scenarios_resolve_under_configured_path(world: &mut GivnWorld) {
    let entries = selected_entries(world);
    assert!(
        !entries.is_empty(),
        "no selected scenarios to resolve: {}",
        crate::steps::stdout(world)
    );
    let configured = world
        .scenario_coverage
        .features_path
        .clone()
        .expect("the scenario coverage corpus records the configured features path");
    for entry in &entries {
        let feature = entry
            .split_once(" :: ")
            .map(|(feature, _)| feature)
            .expect("selected entry has a feature path and title");
        assert!(
            feature.starts_with(&format!("{configured}/")),
            "selected entry {entry:?} does not resolve under the configured features path {configured:?}"
        );
    }
}

#[then("the coverage measure command was not invoked")]
fn coverage_measure_not_invoked(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("environment is set");
    let log = fs::read_to_string(env.path("coverage-invocations.log")).unwrap_or_default();
    assert!(
        !log.lines().any(|line| line.trim() == "MEASURE"),
        "coverage measure command was invoked: {log}"
    );
}

#[then("the archive coverage files and README.md are byte-for-byte unchanged")]
fn archive_coverage_unchanged(world: &mut GivnWorld) {
    let snapshot = world
        .scenario_coverage
        .archive_snapshot
        .clone()
        .expect("the archive coverage snapshot is recorded");
    let env = world.env.as_ref().expect("environment is set");
    for (relative, before) in snapshot {
        let after = fs::read(env.path(&relative))
            .unwrap_or_else(|error| panic!("read {relative}: {error}"));
        assert_eq!(after, before, "{relative} changed");
    }
}

#[then("stderr names the missing selector")]
fn stderr_names_missing_selector(world: &mut GivnWorld) {
    let error = crate::steps::stderr(world);
    assert!(
        error.contains("missing selector"),
        "stderr does not name the missing selector: {error}"
    );
    for accepted in ["PATH", "--tags", "--title"] {
        assert!(
            error.contains(accepted),
            "stderr does not name the accepted selector {accepted}: {error}"
        );
    }
}

#[then(regex = r#"^stderr names the invalid tag expression "([^"]*)"$"#)]
fn stderr_names_invalid_tag_expression(world: &mut GivnWorld, expression: String) {
    let error = crate::steps::stderr(world);
    let marker = format!("invalid tag expression \"{expression}\": ");
    let Some(rest) = error.split_once(&marker).map(|(_, rest)| rest) else {
        panic!("stderr does not name the invalid tag expression {expression:?}: {error}");
    };
    assert!(
        !rest.trim().is_empty(),
        "stderr does not name the parser reason: {error}"
    );
}

#[then(regex = r#"^stderr names the unmatched selector "([^"]+)"$"#)]
fn stderr_names_unmatched_selector(world: &mut GivnWorld, selector: String) {
    let error = crate::steps::stderr(world);
    assert!(
        error.contains("no scenarios matched"),
        "stderr does not report a no-match refusal: {error}"
    );
    assert!(
        error.contains(&selector),
        "stderr does not name the unmatched selector {selector:?}: {error}"
    );
}

#[then("stderr names the selectors that matched no scenario")]
fn stderr_names_unmatched_selectors(world: &mut GivnWorld) {
    let error = crate::steps::stderr(world);
    for expected in ["no scenarios matched", "features", "no such scenario"] {
        assert!(
            error.contains(expected),
            "stderr does not name {expected:?}: {error}"
        );
    }
}

fn invocation_log(world: &GivnWorld) -> String {
    let env = world.env.as_ref().expect("environment is set");
    fs::read_to_string(env.path("coverage-invocations.log")).unwrap_or_default()
}

fn logged_value(log: &str, key: &str) -> String {
    let prefix = format!("{key}=");
    log.lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .unwrap_or_else(|| panic!("coverage invocation log lacks {key}: {log}"))
        .to_string()
}

fn recorded_corpus_files(world: &GivnWorld) -> Vec<(String, String)> {
    let env = world.env.as_ref().expect("environment is set");
    let root = env.path("recorded-corpus");
    let mut files = Vec::new();
    collect_feature_files(&root, &root, &mut files);
    files
}

fn collect_feature_files(
    root: &std::path::Path,
    directory: &std::path::Path,
    files: &mut Vec<(String, String)>,
) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_feature_files(root, &path, files);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "feature")
        {
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let content = fs::read_to_string(&path).expect("read recorded corpus feature");
            files.push((relative, content));
        }
    }
}

fn recorded_corpus_text(world: &GivnWorld, relative: &str) -> String {
    let env = world.env.as_ref().expect("environment is set");
    fs::read_to_string(env.path(&format!("recorded-corpus/{relative}")))
        .unwrap_or_else(|error| panic!("read recorded corpus {relative}: {error}"))
}

#[then("the measure command received `GIVN_FEATURES` pointing at a temporary feature corpus")]
fn measure_received_temporary_corpus(world: &mut GivnWorld) {
    let log = invocation_log(world);
    assert!(
        log.lines().any(|line| line.trim() == "MEASURE"),
        "coverage measure command was not invoked: {log}"
    );
    let corpus = logged_value(&log, "GIVN_FEATURES");
    assert!(
        std::path::Path::new(&corpus).is_absolute(),
        "GIVN_FEATURES is not absolute: {corpus}"
    );
    assert_eq!(
        logged_value(&log, "GIVN_FEATURES_WAS_DIRECTORY"),
        "yes",
        "GIVN_FEATURES was not a directory: {corpus}"
    );
    let env = world.env.as_ref().expect("environment is set");
    let root = env.root().canonicalize().unwrap_or_else(|_| env.root());
    let corpus_path = std::path::Path::new(&corpus);
    let canonical = corpus_path
        .canonicalize()
        .unwrap_or_else(|_| corpus_path.to_path_buf());
    assert!(
        !canonical.starts_with(&root),
        "GIVN_FEATURES points inside the project root: {corpus}"
    );
    let files = recorded_corpus_files(world);
    assert!(
        !files.is_empty(),
        "recorded corpus holds no filtered feature files"
    );
}

#[then(
    regex = r#"^the temporary feature corpus keeps the feature header and `@shop` tag of "([^"]+)"$"#
)]
fn corpus_keeps_feature_header(world: &mut GivnWorld, relative: String) {
    let corpus = recorded_corpus_text(world, &relative);
    let first = corpus
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("");
    assert_eq!(
        first.trim(),
        "@shop",
        "corpus does not start with the @shop tag: {corpus}"
    );
    assert!(
        corpus
            .lines()
            .any(|line| line.trim_start().starts_with("Feature:")),
        "corpus lacks the feature header: {corpus}"
    );
}

#[then(regex = r#"^the temporary feature corpus keeps the background of "([^"]+)"$"#)]
fn corpus_keeps_background(world: &mut GivnWorld, relative: String) {
    let corpus = recorded_corpus_text(world, &relative);
    assert!(
        corpus.contains("Background:"),
        "corpus lacks Background: {corpus}"
    );
    assert!(
        corpus.contains("Given the checkout is open"),
        "corpus lacks the background steps: {corpus}"
    );
}

#[then(
    regex = r#"^the temporary feature corpus keeps the scenario outline "([^"]+)" with its examples$"#
)]
fn corpus_keeps_outline_with_examples(world: &mut GivnWorld, title: String) {
    let files = recorded_corpus_files(world);
    let marker = format!("Scenario Outline: {title}");
    let Some((_, corpus)) = files.iter().find(|(_, content)| content.contains(&marker)) else {
        panic!("no recorded corpus file contains {marker:?}: {files:?}");
    };
    assert!(
        corpus.contains("Examples:"),
        "corpus outline lacks Examples: {corpus}"
    );
    assert!(
        corpus.contains("| 2") && corpus.contains("| 3"),
        "corpus outline lacks its example rows: {corpus}"
    );
}

#[then(regex = r#"^the temporary feature corpus omits the scenario "([^"]+)"$"#)]
fn corpus_omits_scenario(world: &mut GivnWorld, title: String) {
    let files = recorded_corpus_files(world);
    assert!(!files.is_empty(), "recorded corpus is empty");
    for (relative, content) in &files {
        assert!(
            !content.contains(&title),
            "corpus file {relative} contains omitted scenario {title:?}: {content}"
        );
    }
}

#[then(regex = r#"^the measure command received `GIVN_COVERAGE_LEVELS` set to "([^"]+)"$"#)]
fn measure_received_coverage_level(world: &mut GivnWorld, level: String) {
    let log = invocation_log(world);
    assert!(
        log.lines().any(|line| line.trim() == "MEASURE"),
        "coverage measure command was not invoked: {log}"
    );
    assert_eq!(logged_value(&log, "GIVN_COVERAGE_LEVELS"), level);
}

#[then(regex = r#"^the coverage merge command (was not invoked|was invoked)$"#)]
fn coverage_merge_command_outcome(world: &mut GivnWorld, outcome: String) {
    let log = invocation_log(world);
    let invoked = log.lines().any(|line| line.trim() == "MERGE");
    match outcome.as_str() {
        "was invoked" => assert!(invoked, "coverage merge command was not invoked: {log}"),
        "was not invoked" => assert!(!invoked, "coverage merge command was invoked: {log}"),
        other => panic!("unknown coverage merge outcome {other:?}"),
    }
}

#[then("stderr names the unconfigured coverage commands")]
fn stderr_names_unconfigured_coverage(world: &mut GivnWorld) {
    let error = crate::steps::stderr(world);
    for expected in [
        "coverage is not configured",
        "coverage.measure_command",
        "coverage.merge_command",
        "givn missing-coverage",
    ] {
        assert!(
            error.contains(expected),
            "stderr does not name {expected:?}: {error}"
        );
    }
}

#[then("stderr names the failed coverage command")]
fn stderr_names_failed_coverage_command(world: &mut GivnWorld) {
    let error = crate::steps::stderr(world);
    for expected in [
        "coverage measure command failed",
        "(exit code 7)",
        "./measure-coverage.sh",
    ] {
        assert!(
            error.contains(expected),
            "stderr does not name {expected:?}: {error}"
        );
    }
}

#[then("stderr names the invalid coverage output")]
fn stderr_names_invalid_coverage_output(world: &mut GivnWorld) {
    let error = crate::steps::stderr(world);
    for expected in ["invalid coverage output", "non-e2e", "Cobertura report"] {
        assert!(
            error.contains(expected),
            "stderr does not name {expected:?}: {error}"
        );
    }
    assert!(
        error.contains("failed to read")
            || error.contains("failed to parse")
            || error.contains("validation"),
        "stderr lacks a parse or validation reason: {error}"
    );
}

fn stdout_json(world: &GivnWorld) -> serde_json::Value {
    let out = crate::steps::stdout(world);
    serde_json::from_str(&out)
        .unwrap_or_else(|error| panic!("stdout is not valid JSON: {error}: {out}"))
}

#[then(
    regex = r#"^the JSON report carries the selected scenarios and the detected coverage level "([^"]+)"$"#
)]
fn json_report_carries_selection(world: &mut GivnWorld, level: String) {
    let value = stdout_json(world);
    assert_eq!(
        value["level"],
        serde_json::json!(level),
        "unexpected level in JSON report: {value}"
    );
    let scenarios = value["scenarios"]
        .as_array()
        .unwrap_or_else(|| panic!("scenarios is not an array: {value}"));
    assert!(
        !scenarios.is_empty(),
        "JSON report carries no selected scenarios: {value}"
    );
    for scenario in scenarios {
        let feature = scenario["feature"].as_str().unwrap_or_default();
        let title = scenario["title"].as_str().unwrap_or_default();
        assert!(
            !feature.is_empty() && !title.is_empty(),
            "scenario entry lacks feature or title: {scenario}"
        );
        assert_eq!(
            scenario["level"],
            serde_json::json!(level),
            "scenario entry has unexpected level: {scenario}"
        );
    }
}

#[then(
    regex = r#"^the JSON report carries the touched file "([^"]+)" with covered lines "([^"]+)" and the covered line ranges "([^"]+)"$"#
)]
fn json_report_carries_touched_file(
    world: &mut GivnWorld,
    path: String,
    covered_lines: String,
    line_ranges: String,
) {
    let value = stdout_json(world);
    let files = value["files"]
        .as_array()
        .unwrap_or_else(|| panic!("files is not an array: {value}"));
    let entry = files
        .iter()
        .find(|file| file["path"] == serde_json::json!(path))
        .unwrap_or_else(|| panic!("JSON report lacks touched file {path:?}: {value}"));
    assert_eq!(
        entry["covered_lines"],
        serde_json::json!(covered_lines),
        "unexpected covered lines for {path}: {entry}"
    );
    assert_eq!(
        entry["line_ranges"],
        serde_json::json!(line_ranges),
        "unexpected line ranges for {path}: {entry}"
    );
}

#[then("the JSON report omits the touched files")]
fn json_report_omits_touched_files(world: &mut GivnWorld) {
    let value = stdout_json(world);
    assert!(
        value.get("files").is_none(),
        "JSON report carries touched files without a measurement: {value}"
    );
}

#[then(
    regex = r#"^the JSON report carries the knowledge record "([^"]+)" with acceptance criterion "([^"]+)"$"#
)]
fn json_report_carries_knowledge(world: &mut GivnWorld, record: String, criterion: String) {
    let value = stdout_json(world);
    let knowledge = value
        .get("knowledge")
        .unwrap_or_else(|| panic!("JSON report lacks the knowledge object: {value}"));
    let records = knowledge["records"]
        .as_array()
        .unwrap_or_else(|| panic!("knowledge.records is not an array: {value}"));
    assert!(
        records
            .iter()
            .any(|entry| *entry == serde_json::json!(record)),
        "knowledge.records lacks {record:?}: {value}"
    );
    let criteria = knowledge["acceptance_criteria"]
        .as_array()
        .unwrap_or_else(|| panic!("knowledge.acceptance_criteria is not an array: {value}"));
    assert!(
        criteria
            .iter()
            .any(|entry| *entry == serde_json::json!(criterion)),
        "knowledge.acceptance_criteria lacks {criterion:?}: {value}"
    );
}

#[then("the JSON report omits the knowledge trace")]
fn json_report_omits_knowledge(world: &mut GivnWorld) {
    let value = stdout_json(world);
    assert!(
        value.get("knowledge").is_none(),
        "JSON report carries a knowledge trace without a knowledge selector: {value}"
    );
}

#[then(regex = r#"^stdout lists "([^"]+)" before "([^"]+)"$"#)]
fn stdout_lists_before(world: &mut GivnWorld, first: String, second: String) {
    let out = crate::steps::stdout(world);
    let first_position = out
        .find(&first)
        .unwrap_or_else(|| panic!("stdout lacks {first:?}: {out}"));
    let second_position = out
        .find(&second)
        .unwrap_or_else(|| panic!("stdout lacks {second:?}: {out}"));
    assert!(
        first_position < second_position,
        "stdout lists {second:?} before {first:?}: {out}"
    );
}
