# Design: cobertura-empty-lines

## Overview

The shared Cobertura reader in `src/cobertura.rs` gains serde defaults for the
collection fields of the Cobertura XML shape. An empty `<lines>` element, an
empty `<classes>` element, and an empty `<packages>` element each deserialize
to an empty collection, so a class without executable lines contributes zero
lines to `file_lines` and `file_line_hits` instead of failing the whole report.

The shared Cobertura validator refuses a report that declares positive valid
lines but has no per-file line data in `file_line_hits`. This makes a report
without a `<packages>` wrapper an explicit validation failure instead of a
successful measurement with no touched files. The `givn coverage` touched-file
report and the archive coverage gate both use
`crate::cobertura::parse` and `crate::cobertura::validate`; fixing the shared
reader and validator fixes both callers without a new code path.

```mermaid
flowchart LR
    XML["Cobertura XML report"] --> P["cobertura::parse"]
    P --> R["CoberturaReport<br/>aggregates + file_line_hits"]
    R --> C["givn coverage report<br/>touched files / line ranges"]
    R --> G["archive coverage gate<br/>validate + distinct check"]
    E["empty class &lt;lines&gt;&lt;/lines&gt;"] --> P
```

## Visual Design Contract

- Visual change: none
- Visual change reason: no rendered screen changes; the change only accepts an additional valid Cobertura report shape and keeps the existing CLI text report unchanged.

## Use-Case Traceability

> Owning use-case ID: measure-scenario-coverage
> Ideation source: none
> Confirmed Persona IDs: none (developer CLI reporting, no rendered interface)

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| Capability `measure-scenario-coverage`, routed `EXTEND measure-scenario-coverage` | `src/cobertura.rs` reads an empty Cobertura collection as empty | Delta `specs/measure-scenario-coverage/measure-scenario-coverage.feature` |
| Rule: touched files carry covered/valid line counts and compact line ranges; files with no covered lines are omitted | Empty classes contribute zero lines and are omitted by `touched_files`; other classes keep their line ranges | Scenario "A Cobertura report with a class without executable lines still lists the other touched files"; classic parser unit test |
| Extension: a missing or invalid Cobertura report fails the measurement | Truly malformed, missing, and empty reports still fail parse or validation; an aggregate-only report with positive valid lines but no per-file line data fails validation; only valid empty containers are tolerated | Existing permanent scenarios "A missing or invalid Cobertura report fails the measurement"; delta scenario "A Cobertura report without per-file line data is refused"; classic tests in `src/cobertura.rs` |
| Interaction inventory: `measure-scenario-coverage` / measure coverage for selected scenarios (`givn/specs/measure-scenario-coverage/usecase.md` §Interactions) | Existing CLI scenario unchanged; no new interaction is introduced | Permanent @e2e scenario "A developer measures coverage for selected scenarios and sees the touched files" |
| Persona impact: none confirmed | CLI text output unchanged for accepted reports; no rendered interface | `Visual change: none` |

## Technology Decisions

No new language, runtime, library, dependency, or Cargo feature. The change
uses the existing Rust crate, `serde`, and `quick-xml` deserialization already
configured on `CoberturaXml` in `src/cobertura.rs`.

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain and crate dependencies | unchanged from this checkout's `rust-toolchain.toml` and `Cargo.lock` | no new version-bearing choice |
| cucumber-rs component runner | locked in `Cargo.lock`; unchanged | existing runner, no version change |

Decisions:

- **Default the collection fields, not the class.** `CoberturaLines.line` gains
  `#[serde(default, rename = "line")]`, `CoberturaClasses.class` gains
  `#[serde(default, rename = "class")]`, `CoberturaPackage.classes` gains
  `#[serde(default, rename = "classes")]` with `Default` derived on the two
  container structs, and `CoberturaClass.lines` gains
  `#[serde(default, rename = "lines")]`. A class element still requires its
  `filename`; a line still requires its `number` and `hits`.
- **Empty classes add no lines.** `file_lines` iterates an empty `line` vector
  and produces no entry for the class; `file_line_hits` joins no lines for it;
  `touched_files` therefore omits it naturally.
- **Validation requires per-file line data.** `validate` adds a guard after the
  zero-lines guard: when `lines_valid > 0` and `file_line_hits.is_empty()`, it
  bails with `Cobertura XML validation failed: reports {n} valid lines but
  contains no per-file line data ...`. Reports with zero valid lines keep the
  existing zero-lines error, so existing empty-report refusals stay unchanged.
- **Classic unit tests in `src/cobertura.rs`** cover the parser shapes that are
  not all reachable through one CLI scenario: a report with a normal class and
  an empty `<lines>` class parses, `file_lines` and `file_line_hits` exclude
  the empty class, and empty `<classes>`/`<packages>` containers parse as empty
  collections. A classic validation test uses an aggregate-only report with
  `packages` empty and positive valid lines and asserts the per-file error. The
  delta scenarios protect the observable CLI report and refusal paths.
- **Delta fixture extension.** `tests/steps/scenario_coverage_steps.rs` adds
  `empty_report_classes` to `ScenarioCoverageState`; `render_report_xml`
  appends one `<class filename="..."><lines></lines></class>` per entry; the
  Given step `the coverage report contains a class "<path>" without executable
  lines` records the path and regenerates the fixture templates. The Given step
  `the coverage report has counters but no per-file line data` writes the
  aggregate-only fixture templates.
- **Existing Cobertura fixtures carry per-file line data.** The test doubles in
  `tests/steps/` and `e2e/tests/steps/` that previously emitted `<packages />`
  with positive counters now emit a package with one class and line; fixtures
  whose zero-line failure is under test stay unchanged.

## Decisions

- **Proposal open questions: none.** No `D<n>` exists to resolve or carry.
- **Ise rebuild decision: not recorded.** This change does not rebuild
  (`guidance.default_rebuild` is false); no rebuild axes are declared.
- **Ise `source:` maintenance: no change.** Modified files stay inside the
  existing `src/**` and `tests/**` source entries in `givn/ise.yaml`.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| measure-scenario-coverage | `tests/steps/scenario_coverage_steps.rs` | permanent home (existing file) |

- New Given bindings in `tests/steps/scenario_coverage_steps.rs`:
  `the coverage report contains a class "<path>" without executable lines`
  (reuses `regenerate_report_templates`) and
  `the coverage report has counters but no per-file line data` (writes the
  aggregate-only fixture templates).
- Runner command: `./run-tests.sh --non-e2e` (configured in `givn/commands.yaml`);
  the component runner executes `givn/specs/**` and the change's `specs/**`.
- Single-scenario command:
  `GIVN_FEATURES=givn/changes/cobertura-empty-lines/specs cargo test --locked --test features_runner -- --name "A Cobertura report with a class without executable lines still lists the other touched files"`
- Strict-mode mechanism: cucumber-rs `.fail_on_skipped()` in
  `tests/features_runner.rs`; undefined, ambiguous, and pending steps fail the
  scenario and the runner exits non-zero on failure or skip.
- Not-implemented stub during RED: `unimplemented!("strict-mode probe")`; step
  bodies are never empty.

## Internal Primitives

- `CoberturaLines`, `CoberturaClasses`, and `CoberturaPackage` derive `Default`
  and default their collection fields during deserialization.
- `render_report_xml(files, empty_classes)` in
  `tests/steps/scenario_coverage_steps.rs` renders empty classes into the
  fixture XML; `ScenarioCoverageState.empty_report_classes` stores them.
- No production helper functions are introduced.

## Strict Mode (mandatory)

- Component runner (`tests/features_runner.rs`): cucumber-rs with
  `.fail_on_skipped()` and non-zero exit on failed or skipped scenarios; it
  writes the four-count `GIVN_RESULT_FILE` JSON.
- E2E runner (`e2e/tests/e2e_runner.rs`): unchanged; `.fail_on_skipped()` and
  non-zero exit on failure, skip, or zero scenarios.
- Not-implemented stub for Rust: `unimplemented!()` / `todo!()`; no empty step
  bodies. Mechanical check before the batch commit:
  `grep -rnE 'fn [a-zA-Z0-9_]+\([^)]*\)\s*\{\s*\}' tests/steps`.

## External contracts and test doubles (mandatory)

The external boundary is a Cobertura XML report written by the project's
configured coverage command. Its authoritative shape is the Cobertura XML
`coverage`/`packages`/`package`/`classes`/`class`/`lines`/`line` structure with
the aggregate counters already consumed by `CoberturaXml`.

| Boundary | Contract source | Operations and fields | Domain mapping | Test-double enforcement |
|---|---|---|---|---|
| Cobertura XML report | Existing Cobertura reader in `src/cobertura.rs` and fixture writer `render_report_xml` | Root counters `line-rate`, `branch-rate`, `lines-covered`, `lines-valid`, `branches-covered`, `branches-valid`; class `filename`; line `number` and `hits`; empty `lines`, `classes`, and `packages` collections | Root counters validate the report; per-file lines produce touched files, covered/valid counts, and line ranges | Fixture writes a normal class and an empty `<lines>` class; unit tests use minimal XML with empty containers and assert exact `file_lines` and `file_line_hits` results |

Adversarial cases:

| Case | Handling | Covering test |
|---|---|---|
| Class with empty `<lines>` | Parsed as zero lines; class omitted from touched files | Delta scenario; unit test `parse_tolerates_empty_line_and_class_containers` |
| Empty `<classes>` or `<packages>` | Parsed as empty collection | Classic unit tests in `src/cobertura.rs` |
| Aggregate-only report with positive valid lines and empty file data | Refused by validation naming missing per-file line data | Delta scenario "A Cobertura report without per-file line data is refused"; unit test `validate_rejects_aggregate_only_report_without_file_line_data` |
| Malformed XML, empty file, missing report | Still rejected by parse or validation | Existing permanent scenarios "A missing or invalid Cobertura report fails the measurement"; existing classic tests |

## Local Runnability & Digital Twins (mandatory)

- **Local run command:** the product is the CLI binary; run
  `cargo run -- instructions` (matching `run.command` in `givn/commands.yaml`).
  Verification is `./run-tests.sh --non-e2e` or `./run-tests.sh --e2e`.
- **Isolated network:** not applicable; every scenario runs in a temporary
  project root with local script fixtures and the locally built binary.
- **Digital twin per external dependency:**

| External dependency | Digital twin | Runs where |
|---|---|---|
| none | none: the coverage command is a local shell fixture writing XML reports into the temporary project | not applicable |

## E2E Smoke Test Infrastructure

- **E2E runner command:** `./run-tests.sh --e2e`; the existing standalone
  package links no production crate and drives the built `GIVN_BIN`.
- **E2E step location:** existing `e2e/tests/steps/scenario_coverage_e2e_steps.rs`;
  this change adds no new @e2e scenario or step binding.
- **Local test infrastructure:** temporary project root plus local coverage
  scripts; no server, database, container, or browser.
- **E2E framework choice:** cucumber-rs in `e2e/Cargo.lock`; unchanged.
- **E2E strict-mode proof:** existing `.fail_on_skipped()` and non-zero exit
  rules in `e2e/tests/e2e_runner.rs`; unchanged.

### Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `measure-scenario-coverage`: measure coverage for selected scenarios (`givn/specs/measure-scenario-coverage/usecase.md` §Interactions) | A developer measures coverage for selected scenarios and sees the touched files | CLI | Existing standalone e2e harness runs the built `GIVN_BIN` with a scripted coverage fixture and asserts the CLI report and captured transcript; no new interaction is introduced by this change |

## Architecture Impact

Existing module changed; no new module or building block:

- `src/cobertura.rs`: serde defaults and `Default` derives on the Cobertura
  container structs; `validate` rejects positive valid lines without per-file
  line data; classic unit tests added.
- `tests/steps/scenario_coverage_steps.rs`: empty class fixture state and two
  Given steps.
- `tests/steps/` and `e2e/tests/steps/` coverage fixtures that declared
  positive counters with `<packages />` now include a per-file class and line.
- Delta feature: `givn/changes/cobertura-empty-lines/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

**Component interfaces and Components:** none declared. The change modifies
the existing parser behind the existing `crate::cobertura::parse` API; KISS
precedence applies, with no external service and no new consumer boundary.

## Data Model Changes

No persistent data model change. In-memory deserialization structs in
`src/cobertura.rs` gain `Default` implementations and `#[serde(default)]` on
their collection fields; the public `CoberturaReport` shape is unchanged.

## Coverage process boundaries (coverage addon enabled)

Measured: production source under `src/`.
Excluded: `tests/`, `e2e/`, generated assets, fixtures, and test doubles.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` component test process | `./measure-coverage.sh` -> instrumented `features_runner` with `GIVN_FEATURES` | test binary linking `src/` | per-level profraw set | `coverage/non-e2e-cobertura.xml` and `coverage/e2e-cobertura.xml`, then `./merge-coverages.sh` | Delta scenario parses a Cobertura report through `src/cobertura.rs::parse` |
| `givn` product binary launched by the e2e package | `./measure-coverage.sh` -> `./run-tests.sh --e2e` with `GIVN_BIN` | instrumented `givn` binary | per-level profraw set | same merge step | Existing @e2e scenario exercises the CLI; no new e2e scenario is added |

## Open Technical Questions

None.
