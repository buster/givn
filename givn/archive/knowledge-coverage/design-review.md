Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

# Design Review: knowledge-coverage

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Does the spec contain exactly what the proposal asked for, nothing extra, nothing missing? | Closed: the delta covers the repeatable `--knowledge <ID>` selector, the addon gate with `knowledge addon is disabled`, the canonical relation resolution table for all 14 record types, OR/AND selection composition, text `Knowledge trace:` output for dry-run and measurement, JSON `knowledge` object with omission, and the four refusal paths. New knowledge records, other record types, commands schema changes, archive/README artifacts, and thresholds stay out as proposed. |
| 2 | Tech choices | Is the existing Rust tree and in-process resolution the right fit with no simpler alternative? | Closed: no new crate. The resolver uses the already locked `serde_yaml_ng`, `serde_json`, and `clap`, mirrors `cli::knowledge` parsing in process, and avoids a `vaultdb` subprocess or a second command. Duplicating relations into the spec corpus or `givn/commands.yaml` was rejected as drift. |
| 3 | Missing scenarios | Are observable behaviours implied by the proposal absent from the spec? | Closed: all proposal bullets map to delta scenarios: resolution outline (14 record types), story scenario, OR, AND outline, dry-run trace ordering, text report ordering, JSON dry-run, JSON measurement, JSON omission, addon-disabled refusal, unknown-record refusal, empty-resolution refusal, and no-scenario refusal. Duplicate requested IDs and first-request order are structural rules protected by the design and the trace assertions. |
| 4 | External contracts and test doubles | Are authoritative contract sources named and are the doubles schema-faithful? | Closed: `design.md` names `assets/addons/knowledge/vaultdb-schema.yaml`, `knowledge/CONVENTIONS.md`, and `src/cli/knowledge.rs` as the vault contract source, lists every frontmatter field read, and defines the fixture vault in `tests/steps/scenario_coverage_steps.rs` with records for all 14 types plus `TERM-001` and helper `EV-001`/`CM-001`. Boundary cases cover wrong identity, malformed shape, empty resolution, disabled addon, and no matching scenario; malformed frontmatter is covered by a named classic unit test. |
| 5 | Testability | Can every scenario fail in RED with concrete assertions, and are strict mode, the not-implemented stub, and the single-scenario command named? | Closed: every Then asserts exit status, exact stdout/stderr substrings, output ordering, JSON fields, or the invocation log. Strict mode is `.fail_on_skipped()` in `tests/features_runner.rs`; the RED stub is `unimplemented!("TODO")`; the single-scenario command is `cargo test --test features_runner -- --name "<title>"`. |
| 6 | Test-suite shape | Does the plan support Outlines with Examples, Background, data tables, shared steps, and strict failure; are classic unit tests bounded? | Closed: the delta uses Scenario Outlines with Examples for the record resolution table and AND composition; existing shared CLI steps (`the user runs`, exit codes, stdout/stderr contains, ordering, selected scenarios, measure-not-invoked, JSON report) are reused, not copied. Classic unit tests are limited to two resolver paths Cucumber cannot reach (aliased/path-qualified wikilink stems and malformed frontmatter) and are named with reasons in `design.md`. |
| 7 | Two-test-level runner coverage | Do both runners execute the retained component corpus and the delta? | Closed: `./run-tests.sh --non-e2e` runs `tests/features_runner.rs` over `givn/specs/**` plus the change delta selected by `GIVN_FEATURES`; `./run-tests.sh --e2e` runs the standalone `e2e` package over the same corpus through `GIVN_BIN`. Existing generic steps in both runners are reused; no delta step copy is planned. |
| 8 | E2E fidelity | Are interface type, real driver, interaction scope, and primary assertions applied without redefinition? | Closed: the capability is CLI; the existing `@e2e` scenario runs the compiled `givn` binary in a temporary project and asserts exit status and report stdout. No browser driver applies because no HTML, CSS, or JavaScript screen renders. This change adds no `@e2e` scenario. |
| 9 | Interaction Coverage | Does every inventory entry of the touched use-case document appear in the matrix? | Closed: the single `measure-scenario-coverage` inventory entry appears in the matrix with the existing `@e2e` scenario title, CLI interface, and compiled-binary driving mechanism. No browser, HTTP API, library SDK, or message bus row exists. |
| 10 | Risk | What is the single most likely way this plan fails during implementation? | The resolver mirroring `cli::knowledge` could diverge on wikilink stem or alias handling, and the fixture vault could accidentally resolve an extra AC ID into one of the outline rows (for example `AC-003` into `BC-001` or `PROC-001`). Mitigation: the fixture isolates `AC-003` (story `ST-002` with no epic, milestone, or processes, and no verifies/uses links), the design fixes the exact fixture relations, and named unit tests cover aliased and path-qualified links plus malformed frontmatter. |
| 11 | Use-case and Persona context | Are use-case identity, contract, capability ownership, typed relationships, and Persona coverage consistent? | Closed: the delta use case `measure-scenario-coverage` owns the capability; Includes and Extends stay `none`; the proposal records no confirmed Persona IDs for this CLI contract, and `Interface: cli` requires no `PERSONAS:` marker. The stakeholder lenses are recorded as review lenses only. |
| 12 | Decision ledger | Does every proposal question ID resolve or carry an explicit owner? | Closed: the proposal records no open questions (`D<n>`). The design records D1 through D6 with realization sites; no decision is carried, and no `Ise rebuild decision` is recorded because this change does not rebuild. |
| 13 | Component interfaces and Components | Does each touched consumer use case have one consumer-shaped Component interface and one implementing Component? | Closed: `ScenarioCoverage` still serves `measure-scenario-coverage` with one implementation in `src/coverage/`; `coverage::knowledge` is an internal helper with no Component interface, and `cli::coverage` remains the thin consumer adapter. No consumer imports knowledge implementation details. |
| 14 | Decision timing | Is any foundational question carried or speculative abstraction built? | Closed: no question is carried. The resolver covers only the current proposal relation table and the existing `CoverageSelector`/`ScenarioSelection` contract; no speculative query engine or vaultdb dependency is added. |
| 15 | Ise rebuild decision | Does the change record a rebuild decision when it rebuilds? | Closed: `guidance.default_rebuild` is false and the change does not rebuild. No `Ise rebuild decision`, rebuild axis, or `Rebuild execution` value is recorded. |
| 16 | Source boundary | Is `source:` current and are `keep:` and `e2e:` intact? | Closed: new paths are `src/coverage/knowledge.rs` and edits under `src/**` and `tests/steps/scenario_coverage_steps.rs`, all inside the existing `source:` entries; documentation edits live under `keep:` (`docs/reference.md`, `docs/glossary.md`, `docs/internals-glossary.md`, `docs/arc42/**`). No `keep:`, `e2e:`, or `source:` entry changes and `givn/ise.yaml` is untouched. |
| 17 | Visual design contract | Does the change introduce or visibly change a screen? | Closed: the frozen declaration includes `web`, so the declared form applies. `design.md` records `- Interface: cli` with no `Screens:`, matching the CLI text/JSON output. No browser or terminal screen changes; `docs/design/**` stays in `keep:`. |
| 18 | Deferrals and Persona review | Are mandatory checks deferred or is a Persona review missing? | Closed: no mandatory check is deferred, so no operator decision is needed. `Interface: cli` requires no `PERSONAS:` marker; the persona disposition records three review lenses with evidence and no confirmed Persona exists to review. |
| 19 | Interface classification | Does the opposite interface classification hold? | Closed: no screen renders HTML, CSS, or JavaScript in a browser; the product surface is CLI text and JSON. `Interface: cli` is correct and is one of the frozen declared interfaces (`cli`, `web`). |
| 20 | ADR qualification | Does the change qualify for an ADR action? | Closed: recorded once in `arc42.md` as `CANONICAL_ARTIFACT` targeting `docs/reference.md` and chapters 6.27/8.9 with rationale in `design.md`. Existing decisions (ADR-083 vault contract, ADR-010 configuration authority, ADR-070 archive proof) cover the boundaries; no new or amended ADR is required. |
| 21 | Architecture documentation (arc42) | Does the 12-row assessment hold and are affected chapters updated? | Closed: `arc42.md` has all 12 rows with explicit Yes/No and reasons. Chapters 01, 02, 03, 04, 05, 06, 08, 10, 11, and 12 were updated where marked Yes; chapters 07 and 09 stay unchanged with reasons. No ASCII art was added; chapter 6 keeps a Mermaid flowchart. |
| 22 | Ubiquitous language | Are the design terms consistent and recorded in the authoritative glossary? | Closed: `Scenario coverage` is in `docs/glossary.md`; `Knowledge selector`, `Knowledge trace`, `Coverage level`, `Filtered feature corpus`, and `Touched file` are in `docs/internals-glossary.md`; chapter 12 links both. The `knowledge/terms/` vault stays the demo domain fixture because the proposal places new knowledge records out of scope; terms are used consistently in specs, design, and arc42. |
| 23 | Structural model | Does the change alter domain-model boundaries or relationships? | Closed: no aggregate, bounded context, context relationship, or vault schema changes. The resolver reads existing records and copies no model boundary; `docs/domain-model.md` needs no change. |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| CLI dispatch | `src/main.rs:189-205` declares `Commands::Coverage` and `src/main.rs:767-773` dispatches to `cli::coverage::run`; adding `knowledge: Vec<String>` with `#[arg(long)]` fits the derive pattern. |
| CLI adapter | `src/cli/coverage.rs:11-34` validates the selector, loads the effective manifest, and delegates to `ScenarioCoverage`; no knowledge handling belongs there. |
| Coverage component | `src/coverage/mod.rs:24-81` owns `ScenarioCoverage`; `src/coverage/selection.rs:61-98` holds `CoverageSelector` with `validate` and `describe`; `src/coverage/selection.rs:100-165` performs selection and level detection; `src/coverage/report.rs:8-84` renders both text and JSON shapes. |
| Knowledge helpers | `src/cli/knowledge.rs:2366-2390` provides `parse_frontmatter` and `string_field`; `src/cli/knowledge.rs:2392-2439` extracts wikilinks; `src/cli/knowledge.rs:1981-2022` resolves targets through `id_by_stem`. They are `pub(crate)` or private in the CLI module; mirroring them keeps `coverage` independent of the CLI adapter. |
| Vault reading | `src/cli/knowledge.rs:2346-2364` walks `.md` files, skipping hidden directories, and `src/cli/knowledge.rs:376-627` indexes `id_by_stem` and `records_by_id` from frontmatter `id`. The resolver mirrors this indexing. |
| Manifest addon switch | `Manifest` exposes `addons.knowledge`; `src/cli/check.rs:32-36` already reads it before vault work. The gate message follows the existing `knowledge addon is disabled` refusal used by `src/cli/knowledge_flow.rs:481`. |
| Existing scenario coverage steps | `tests/steps/scenario_coverage_steps.rs:209-241` builds the script project and corpus; `tests/steps/scenario_coverage_steps.rs:251-301` binds the Givens; `447-555` and `847-936` bind the report, JSON, refusal, and ordering assertions; `tests/steps/mod.rs:798-870` binds `stdout contains`, `stderr contains`, and exit checks. |
| Fixture builder hook | `tests/common/mod.rs:135-160` provides `common::set_addon(&env, name, enabled)`; the knowledge-enabled Given can enable the addon without a subprocess. |
| Vault fixture reference | `tests/steps/knowledge_vault_steps.rs:11-170` writes a valid temporary vault; the coverage fixture is a smaller dedicated vault under the same `knowledge/` layout, with the coverage relations required by the outline. |
| Permanent `@e2e` scenario | `givn/specs/measure-scenario-coverage/measure-scenario-coverage.feature:4-5` carries `@e2e @measure-scenario-coverage` scenario `A developer measures coverage for selected scenarios and sees the touched files`, matching the delta use-case interaction inventory. |
| Declared interfaces and visual contract | `givn/config.yaml` declares `user-interfaces: [cli, web]`; the change lock freezes the same list. `src/visual/contract.rs:83-153` accepts `- Interface: cli` and returns before screen requirements. |
| Lint baseline | `givn lint --change knowledge-coverage` exits 0 with advisory shape findings only; the delta feature carries no `@AC-*` tags, so the knowledge vault check stays green. |

## Open questions

None. No branch required user input; every question was answered by the existing codebase and the proposal contract.

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `measure-scenario-coverage` owns the same capability; the delta extends the trigger, preconditions, main flow, extensions, rules, examples, and success guarantee for knowledge selection. | Closed |
| Typed Includes / Extends relationships | Both remain `none`; no include or extend edge is invented. | Closed |
| Confirmed Persona coverage | The proposal records no confirmed Personas for the CLI interface contract; `Interface: cli` requires no `PERSONAS:` marker. | Closed |
| Actor and Persona distinction | The actor is `Developer`; the review lenses use stakeholder roles, not Gherkin actors. | Closed |

### Persona review

| Persona | Relevance | Evidence |
|---|---|---|
| Developer | Selects a knowledge record and reads the trace, scenarios, and touched files. | D4, D5; resolution outline and report scenarios. |
| Agent | Uses `--dry-run --json` and relies on diagnostics naming the record, AC ID, or disabled addon. | D1, D3, D4, D5; refusal and JSON scenarios. |
| Givn maintainer | Maintains the mirrored vault parsing and the fixture vault. | D2, D3, D6; boundary cases and unit tests. |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 01 introduction-and-goals | `docs/arc42/01-introduction-and-goals.md` | Yes: the Scenario coverage row names the knowledge selector and trace output. | None |
| 02 architecture-constraints | `docs/arc42/02-architecture-constraints.md` | Yes: TC-62 names the knowledge selector, addon gate, resolution, refusals, and trace output. | None |
| 03 context-and-scope | `docs/arc42/03-context-and-scope.md` | Yes: CLI synopsis, scope bullet, and out-of-scope wording match the design. | None |
| 04 solution-strategy | `docs/arc42/04-solution-strategy.md` | Yes: the scenario coverage paragraph names knowledge record resolution in Givn. | None |
| 05 building-block-view | `docs/arc42/05-building-block-view.md` | Yes: the coverage row names `coverage::knowledge` and the trace report. | None |
| 06 runtime-view | `docs/arc42/06-runtime-view.md` | Yes: §6.27 flowchart, selector, knowledge resolution, and report rows match the design. | None |
| 08 crosscutting-concepts | `docs/arc42/08-crosscutting-concepts.md` | Yes: §8.9 selection rules, refusals, and trace output match the design. | None |
| 10 quality-requirements | `docs/arc42/10-quality-requirements.md` | Yes: QC-23 covers resolution, refusals, and trace output. | None |
| 11 risks-and-technical-debt | `docs/arc42/11-risks-and-technical-debt.md` | Yes: R-187 records the mirrored parsing boundary. | None |
| 12 glossary | `docs/arc42/12-glossary.md`, `docs/glossary.md`, `docs/internals-glossary.md` | Yes: chapter 12 links both glossaries, which carry `Knowledge selector` and `Knowledge trace`. | None |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches `design.md`, not placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked "No"; chapters 07 and 09 record reasons and need no confirmation.
- [x] Every qualified ADR candidate in `design.md` has its recorded route in `arc42.md`; the route is `CANONICAL_ARTIFACT` with no ADR file and no chapter 09 change.
- [x] Every actionable, unresolved downside of a decision is reflected in chapter 11 (R-187); no new ADR exists to carry further risk.
- [x] No ASCII art diagrams were added; the chapter 6 flowchart is Mermaid and the chapter 5 diagram remains Mermaid.
- [x] The repository already establishes all twelve chapters; this change verifies only its affected chapters and the two unchanged chapters with recorded reasons.

## Design updates

Edits applied as a result of this review:

| Artifact | Change summary |
|---|---|
| `givn/changes/knowledge-coverage/design.md` | Fixed the typo in the overview, recorded the fixture relation choices that keep `AC-003` out of `BC-001` and `PROC-001`, named the two classic unit tests and their reasons, and clarified the declarative `Knowledge trace:` and JSON omission contract. |
| `givn/changes/knowledge-coverage/arc42.md`, `docs/arc42/01`, `02`, `03`, `04`, `05`, `06`, `08`, `10`, `11`, `12`, `docs/reference.md`, `docs/glossary.md`, `docs/internals-glossary.md` | Recorded the full 12-row assessment, updated the affected chapters, extended the coverage command reference, and added the `Knowledge selector` and `Knowledge trace` vocabulary. |

## Small technical adjustments after sign-off

A small technical detail adjustment during implementation (a changed
step-definition file path, a renamed internal helper, an equivalent command
flag) that leaves observable behavior, external contracts, and component
interfaces unchanged is recorded directly in `design.md` and checked by the
final review; it does not un-gate design-review. A substantive plan change
requires design-review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner (the proposal has none; D1 through D6 are decided).
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified (none were missing; the delta spec stays unchanged).
- [x] `givn lint --change knowledge-coverage` exits 0 (advisory findings only, no parse errors).
- [x] Architecture documentation (arc42) check completed above.

**DESIGN-REVIEW: PASS**
