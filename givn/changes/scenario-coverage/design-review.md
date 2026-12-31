Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

# Design Review: scenario-coverage

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Does the spec contain exactly what the proposal asked for, nothing extra, nothing missing? | Closed: the delta covers `givn coverage` selection (path, tag expression, title), temporary filtered corpus materialization, `GIVN_COVERAGE_LEVELS` and temporary report paths with merge skipped for single levels, touched-file text/JSON reports, dry-run, refusal paths, the repository `measure-coverage.sh` level contract, and archive-file preservation. Knowledge graph queries, schema changes, runner adapters, README updates during `givn coverage`, and thresholds stay out of scope as proposed. |
| 2 | Tech choices | Is the Rust tree, locked dependencies, and CLI surface the right fit with no simpler alternative? | Closed: no new crate. `clap` 4.6, `gherkin` 0.16, `quick-xml` 0.42, `serde_json` 1, `tempfile` 3, and cucumber-rs 0.23 are already locked. Source-block splicing reuses the merge engine's block-boundary approach; reusing `coverage.measure_command`/`coverage.merge_command` over a temporary corpus is simpler than per-runner filter adapters or a commands schema change. |
| 3 | Missing scenarios | Are observable behaviours implied by the proposal absent from the spec? | Closed after arithmetic check: one Given value was inconsistent with its two covered ranges and is corrected in Design updates. Error paths, boundaries, and selector precedence otherwise have scenarios: no selector, invalid tag expression, no match, unconfigured commands, failing measure command, missing/malformed/empty report, 0-hit omission, sorting, dry-run, archive preservation, and the `measure-coverage-per-project` level outline. |
| 4 | External contracts and test doubles | Are authoritative contract sources named and are the doubles schema-faithful? | Closed: the coverage environment contract points at `docs/reference.md` and `assets/addons/coverage/instructions.md` with exact variables and operations; the Cobertura contract points at the Cobertura XML schema and existing `src/cobertura.rs` with exact elements and attributes. Fixture scripts accept only the three level values, write only the level-appropriate temporary report path, and record the environment; invalid reports are covered by the missing/invalid scenarios and parser unit tests. |
| 5 | Testability | Can every scenario fail in RED with concrete assertions, and are strict mode, the not-implemented stub, and the single-scenario command named? | Closed: every Then asserts an exit status, named stdout/stderr substring, JSON field, file bytes, recorded environment, or invocation log. Strict mode is `.fail_on_skipped()` in both runners plus the e2e zero-scenario exit; the RED stub is `unimplemented!("TODO")`; both single-scenario commands are recorded in `design.md` (features_runner `--exact` name and e2e `GIVN_CUCUMBER_TAGS='@e2e and @measure-scenario-coverage'`). |
| 6 | Test-suite shape | Does the plan support Outlines with Examples, Background, data tables, shared steps, and strict failure; are classic unit tests bounded? | Closed: the delta uses Scenario Outlines with Examples for tag expressions, titles, selector composition, level, merge outcome, and invalid reports; the corpus fixture includes `Background:`, a docstring, a data table, and an outline with Examples; shared generic steps and one shared fixture builder are reused. Classic unit tests are limited to `src/cobertura.rs` parser/range/sort invariants and `tag_expr` parse errors that the feature corpus does not enumerate, with the reason recorded in `design.md`. |
| 7 | Two-test-level runner coverage | Do both runners execute the retained component corpus and the delta? | Closed: `./run-tests.sh --non-e2e` runs `tests/features_runner.rs` over `givn/specs/**` plus the change delta selected by `GIVN_FEATURES`; `./run-tests.sh --e2e` runs the standalone `e2e` package over the same corpus through `GIVN_BIN`. Existing generic steps (`the user runs \`...\``, `the command exits 0`, `stdout contains`, `stderr contains`) already exist in both runners and are reused. |
| 8 | E2E fidelity | Are interface type, real driver, interaction scope, and primary assertions applied without redefinition? | Closed: the capability is CLI; the single added `@e2e` scenario runs the compiled `givn` binary in a temporary project and asserts exit status, report stdout lines, and the terminal transcript. No browser driver applies because no HTML, CSS, or JavaScript screen renders. |
| 9 | Interaction Coverage | Does every inventory entry of the touched use-case documents appear in the matrix? | Closed: the new `measure-scenario-coverage` inventory entry is a matrix row; the two `measure-coverage-per-project` inventory entries keep their existing `@e2e` rows. No browser, HTTP API, library SDK, or message bus row exists. |
| 10 | Risk | What is the single most likely way this plan fails during implementation? | The spec's covered/valid arithmetic and the fixture report generator could diverge from the renderer's line-range output, and the existing shared `the coverage command exits successfully but produces ...` binding could be duplicated and become ambiguous. Mitigation: the spec value is corrected to 31 of 37; the fixture step fails when range lengths do not sum to the declared covered count; `design.md` requires extending the existing binding in `tests/steps/extract_coverage_gate_steps.rs` instead of adding a second one, and the scenario coverage fixture uses a fault marker. |
| 11 | Use-case and Persona context | Are use-case identity, contract, capability ownership, typed relationships, and Persona coverage consistent? | Closed: the new use case `measure-scenario-coverage` owns the new capability; the delta fragment extends `measure-coverage-per-project`; Includes and Extends remain `none`. The proposal records no confirmed Personas for the CLI interface contract, and `Interface: cli` requires no `PERSONAS:` marker; the three stakeholder lenses are recorded as review lenses only. |
| 12 | Decision ledger | Does every proposal question ID resolve or carry an explicit owner? | Closed: the proposal records no open questions (`D<n>`). The design records D1 through D5 with realization sites; no decision is carried, and no `Ise rebuild decision` is recorded because this change does not rebuild. |
| 13 | Component interfaces and Components | Does each touched consumer use case have one consumer-shaped Component interface and one implementing Component? | Closed: `ScenarioCoverage` (`src/coverage/`) serves `measure-scenario-coverage`, `CoverageLevelEnvironment` (`measure-coverage.sh` plus the documented contract) serves `measure-coverage-per-project`, and `CoberturaReport` (`src/cobertura.rs`) serves the coverage report consumer path. Each has one implementing unit and one named responsibility; internal `tag_expr`/corpus helpers are private; the CLI adapter is thin. |
| 14 | Decision timing | Is any foundational question carried or speculative abstraction built? | Closed: no question is carried. `ScenarioCoverage` accepts the three current selector kinds; the `knowledge-coverage` extension point is a documented consumer of the same selector input, not a speculative abstraction or a new interface. |
| 15 | Ise rebuild decision | Does the change record a rebuild decision when it rebuilds? | Closed: `guidance.default_rebuild` is false and the change does not rebuild. No `Ise rebuild decision`, rebuild axis, or `Rebuild execution` value is recorded. |
| 16 | Source boundary | Is `source:` current and are `keep:` and `e2e:` intact? | Closed: new files are under `src/**` (`src/cli/coverage.rs`, `src/coverage/*`) and `tests/**` (`tests/steps/scenario_coverage_steps.rs`) and `e2e/` (`e2e/tests/steps/scenario_coverage_e2e_steps.rs`), all inside the existing `source:` and `e2e:` entries. `measure-coverage.sh` is a root script outside all three boundaries. No `keep:`, `e2e:`, or `source:` entry changes. |
| 17 | Visual design contract | Does the change introduce or visibly change a screen? | Closed: the frozen declaration includes `web`, so the declared form applies. `design.md` records `- Interface: cli` with no `Screens:`, matching the CLI text/JSON output and terminal transcript evidence; no browser or terminal screen changes. `VisualRetention::check` passes because `docs/design/**` is in `keep:`. |
| 18 | Deferrals and Persona review | Are mandatory checks deferred or is a Persona review missing? | Closed: no mandatory check is deferred, so no operator decision is needed. `Interface: cli` requires no `PERSONAS:` marker; the persona disposition table names three review lenses with evidence. |
| 19 | Interface classification | Does the opposite interface classification hold? | Closed: no screen renders HTML, CSS, or JavaScript in a browser; the product surface is CLI text and JSON. `Interface: cli` is correct and is one of the frozen declared interfaces (`cli`, `web`). |
| 20 | ADR qualification | Does the change qualify for an ADR action? | Closed: recorded once in `arc42.md` as `CANONICAL_ARTIFACT` targeting `docs/reference.md` with rationale in `design.md` and chapter 8.9. Existing decisions (ADR-010 configuration authority, ADR-028 mandatory archive checks, ADR-070 archive proof) cover the surrounding boundaries; no new or amended ADR is required. |
| 21 | Architecture documentation (arc42) | Does the 12-row assessment hold and are affected chapters updated? | Closed: `arc42.md` has all 12 rows with explicit Yes/No and reasons. Chapters 01, 02, 03, 04, 05, 06, 08, 10, 11, and 12 were updated where marked Yes; chapters 07 and 09 stay unchanged with reasons. No ASCII art was added; 05 and 06 diagrams are Mermaid. |
| 22 | Ubiquitous language | Are the design terms consistent and recorded in the authoritative glossary? | Closed: `Scenario coverage` is in `docs/glossary.md`; `Coverage level`, `Filtered feature corpus`, `Touched file`, and the updated `Coverage gate` are in `docs/internals-glossary.md`; chapter 12 links both. The `knowledge/terms/` vault stays the demo domain fixture. Terms are used consistently in specs, design, and arc42. |
| 23 | Structural model | Does the change alter domain-model boundaries or relationships? | Closed: no new aggregate, bounded context, or relationship. `docs/domain-model.md` adds the `measure-scenario-coverage` use-case link to the Permanent specification corpus aggregate, which is the real structural owner of the selected scenarios. |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| CLI dispatch | `src/main.rs:19-262` holds the clap `Commands` enum and `src/main.rs:635-816` the dispatch match. A `Commands::Coverage` variant with positional `paths`, optional `--tags`, repeated `--title`, `--json`, and `--dry-run` fits the existing derive pattern. |
| Manifest and features path | `src/config/manifest.rs:115-135` defaults `verify.features_path` to `givn/specs`; `src/config/manifest.rs:218-262` holds `Coverage` with the `givn missing-coverage` sentinel and report path defaults. `src/cli/outline.rs` and `src/cli/visual.rs` show the `crate::config::overlay::load_effective()` project-root pattern. |
| Cobertura parser | `src/cobertura.rs:6-38` defines `CoberturaReport` and `parse`; `src/cobertura.rs:175-249` deserializes `@filename`, `@hits`, and currently ignores `@number`; existing parser tests (`src/cobertura.rs:448-479`) already write `<line number="..." hits="...">`. Adding `@number` and `file_line_hits` is additive and keeps `file_lines`/`assert_distinct` unchanged. |
| Coverage gate environment | `src/cli/coverage_gate.rs:4,27-32` checks the sentinel; `src/cli/coverage_gate.rs:164-190` passes `GIVN_FEATURES` and the three coverage paths through `subprocess::sh_streamed`. `src/subprocess.rs:49-91` is the single shell execution choke point and sets env entries without clearing inherited env. Verbose mode pipes to stdout, so a stdout-to-stderr option is needed for `--json`. |
| Gherkin parsing and block boundaries | `src/gherkin/parse.rs:86-104` provides `parse_supported_source` (English only, `Rule:` refused); `src/gherkin/parse.rs:323-345` collects `.feature` files recursively and sorts. `src/gherkin/merge.rs:260-305` already defines the `scenario_start` boundary and `extract_feature_header` logic; exposing `scenario_start` to the corpus module avoids a second block algorithm. |
| Existing generic test steps | `tests/steps/mod.rs:623-640,682-738,833,855,1188` and `e2e/tests/steps/mod.rs:391-520,648` already bind `the user runs \`...\``, exit-code checks, and stdout/stderr content assertions. The phrase `the coverage command exits successfully but produces (.+)` is already bound in `tests/steps/extract_coverage_gate_steps.rs:443-471`; a second binding would be ambiguous, so the three new report values must extend that binding. |
| Existing coverage fixtures and steps | `e2e/tests/steps/coverage_script_workflow_e2e_steps.rs:10-26` binds `a Givn project with script-based coverage commands` in the e2e package; the regular `measure-coverage-per-project` steps live in `tests/steps/coverage_script_workflow_steps.rs`. The e2e scenario can reuse the existing Given and overwrite the fixture script from its own step; the regular file gains the repository-script stub fixture. |
| Repository coverage script | `measure-coverage.sh` builds `$PROFILE_DIR/debug/givn` through `cargo llvm-cov run`, resolves `GIVN_READY_FIXTURE`, runs the regular group with `cargo llvm-cov nextest` or cargo fallback, runs the e2e group through `./run-tests.sh --e2e` with `LLVM_PROFILE_FILE`, and checks report paths with inline `python3`. Stub `cargo`, `python3`, and `./run-tests.sh` executables can exercise level selection without instrumenting the repository. |
| Declared interfaces and visual contract | `givn/config.yaml` declares `user-interfaces: [cli, web]` and the change lock freezes `user-interfaces: [cli, web]` and `visual-approval: optional`. `src/visual/contract.rs:86-150` accepts `- Interface: cli` for a declared `cli` interface and returns before screen requirements; `src/visual/retention.rs:95-120` passes because `docs/design/**` is in `givn/ise.yaml` `keep:`. |
| Knowledge check | `givn check design` first runs `cli::knowledge::verify_project`; `givn knowledge check` currently reports `knowledge base valid: 33 record(s)` with no unresolved links, and this change adds no knowledge record. |
| Spec arithmetic | In `measure-scenario-coverage.feature` the Given `18 of 24 valid lines ... at lines "45-62" and "118-130"` describes 18 + 13 = 31 covered lines, so `18/24` cannot render together with `L45-62, L118-130` for per-line counts. The single-range cases (`18 of 24` at `45-62`, `5 of 12` at `31-35`) are consistent. Correcting the three two-range occurrences to `31 of 37` (6 uncovered valid lines outside the ranges) keeps the range output unchanged. |

## Open questions

None. The arithmetic finding above was settled by calculation and applied in Design updates; no user confirmation is required by this self-review.

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `measure-scenario-coverage` owns the new `measure-scenario-coverage` capability; the delta fragment extends `measure-coverage-per-project`; the `@e2e` scenario title matches the use-case interaction row. | Closed |
| Typed Includes / Extends relationships | Both are `none`; no include or extend edge is invented. | Closed |
| Confirmed Persona coverage | The proposal records no confirmed Personas for the CLI interface contract; `Interface: cli` requires no `PERSONAS:` marker. | Closed |
| Actor and Persona distinction | The actor is `Developer`; the persona table uses stakeholder review lenses only. | Closed |

### Persona review

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Selects scenarios and reads the text or JSON report; previews with `--dry-run`. | D1, D2, D4; selection, report, JSON, and dry-run scenarios. |
| `agent--technical-role` | Uses `--dry-run` and JSON output and relies on actionable refusal messages. | D1, D4; refusal, JSON, and dry-run scenarios. |
| `givn-maintainer--owner` | Maintains selector semantics, corpus materialization, Cobertura extension, and the coverage script level contract. | D2, D3, D4, D5; component table, parser tests, and script scenarios. |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 01 introduction-and-goals | `docs/arc42/01-introduction-and-goals.md` | Yes: the capability table names scenario coverage and its flags and outputs. | None |
| 02 architecture-constraints | `docs/arc42/02-architecture-constraints.md` | Yes: TC-62 matches selection, corpus, level, temporary paths, archive preservation, and the script contract. | None |
| 03 context-and-scope | `docs/arc42/03-context-and-scope.md` | Yes: the CLI row, coverage command contract row, scope bullet, and out-of-scope split match the design. | None |
| 04 solution-strategy | `docs/arc42/04-solution-strategy.md` | Yes: the strategic-choice row and paragraph match the runner-independent filtered-corpus approach and canonical contract. | None |
| 05 building-block-view | `docs/arc42/05-building-block-view.md` | Yes: the layer diagram node and the `cli::coverage`/`coverage` and `cobertura` module rows match the module table. | None |
| 06 runtime-view | `docs/arc42/06-runtime-view.md` | Yes: §6.27 flowchart and table match selection, level, corpus, environment, single/both behavior, and output rules. | None |
| 07 deployment-view | `docs/arc42/07-deployment-view.md` | No: no persisted file, config key, or deployment artifact is added; the temporary directory is removed at exit. | None |
| 08 crosscutting-concepts | `docs/arc42/08-crosscutting-concepts.md` | Yes: §8.9 environment table, scenario coverage pipeline, Cobertura extension, and script level behavior match the design. | None |
| 09 architecture-decisions | `docs/arc42/09-architecture-decisions.md` | No: no ADR action; the `CANONICAL_ARTIFACT` route is recorded in `arc42.md`. | None |
| 10 quality-requirements | `docs/arc42/10-quality-requirements.md` | Yes: QC-22 matches selection, level, reports, refusals, and archive preservation. | None |
| 11 risks-and-technical-debt | `docs/arc42/11-risks-and-technical-debt.md` | Yes: R-186 states the script/temporary-path and runner-honoring boundary. | None |
| 12 glossary | `docs/arc42/12-glossary.md`, `docs/glossary.md`, `docs/internals-glossary.md` | Yes: chapter 12 links the glossaries, which gain the scenario coverage terms. | None |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches `design.md`, not placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked "No"; an omission is a finding.
- [x] Every qualified ADR candidate in `design.md` has its recorded route in `arc42.md`; the route is `CANONICAL_ARTIFACT` with no ADR file and no chapter 09 change.
- [x] Every actionable, unresolved downside of a decision is reflected in chapter 11 (R-186); no new ADR exists to carry further risk.
- [x] No ASCII art diagrams were added; the new 06 flowchart is Mermaid and the 05 layer diagram remains Mermaid.
- [x] The repository already establishes all twelve chapters; this change verifies only its affected chapters (and the two unchanged chapters with recorded reasons).

## Design updates

Edits applied as a result of this review:

| Artifact | Change summary |
|---|---|
| `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature` | Corrected the two-range fixture value from `18 of 24 valid lines` to `31 of 37 valid lines` in the `@e2e` scenario, the text-report scenario, and the JSON scenario; updated the asserted covered counts from `18/24` to `31/37` while keeping the `L45-62, L118-130` range assertions. |
| `givn/changes/scenario-coverage/design.md` | Documented the corrected fixture value, the fixture step's range-length check, the stdout-to-stderr requirement for `--json`, the shared fault-marker extension of the existing `coverage command ... produces` binding, and the `knowledge-coverage` extension point. |
| `givn/changes/scenario-coverage/arc42.md`, `docs/arc42/`, `docs/reference.md`, `docs/glossary.md`, `docs/internals-glossary.md`, `docs/domain-model.md` | Recorded the full 12-row assessment, updated the affected chapters and vocabulary terms, and documented the coverage command and environment contract. |

## Small technical adjustments after sign-off

A small technical detail adjustment during implementation (a changed
step-definition file path, a renamed internal helper, an equivalent command
flag) that leaves observable behavior, external contracts, and component
interfaces unchanged is recorded directly in `design.md` and checked by the
final review; it does not un-gate design-review. A substantive plan change
requires design-review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner (the proposal has none; D1 through D5 are decided).
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated for the corrected fixture values.
- [x] `givn lint --change scenario-coverage` exits 0 (clean).
- [x] Architecture documentation (arc42) check completed above.

**DESIGN-REVIEW: PASS**
