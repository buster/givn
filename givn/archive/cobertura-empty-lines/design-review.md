# Design Review: cobertura-empty-lines

Review kind: self-review
Author: agent
Reviewer context: agent

## Design review log

No plan-review question required user input: every branch below was walked
against the change artifacts and the existing codebase. The proposal declares
no open questions.

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Does the delta spec contain exactly the proposal's behavior, with unambiguous completion? | closed — two scenarios cover a valid report with an empty class and refusal of an aggregate-only report without per-file line data |
| 2 | Tech choices | Is the existing Cobertura parser the right fit, or is a simpler plan possible? | closed — serde defaults on the existing structs are the smallest change |
| 3 | Missing scenarios | Are observable behaviors implied by the proposal absent from the spec? | closed — empty container shapes beyond `<lines>` are classic parser tests; the delta scenarios cover the valid report and the aggregate-only refusal |
| 4 | External contracts and test doubles | Is the Cobertura boundary schema-faithful with malformed-shape coverage? | closed — existing malformed, empty, and missing report scenarios remain; new test doubles add an empty class and an aggregate-only refusal fixture; all positive-counter fixtures now carry per-file line data |
| 5 | Testability | Can the scenario fail in RED without production code; are strict mode, stub, and single-scenario command named? | closed — new Given step is unbound in RED, step body uses `unimplemented!()`, strict mode and single-scenario command named in design.md |
| 6 | Test-suite shape | Are outlines, background, tables, shared steps, and strict failure available; are classic tests justified? | closed — existing cucumber-rs runner provides these; classic tests cover parser container shapes not reachable through the single CLI scenario |
| 7 | Two-test-level runner coverage | Do both runner commands execute the retained component corpus and the delta? | closed — `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` unchanged; delta adds a non-@e2e scenario only |
| 8 | E2E fidelity | Is the canonical specs policy applied without redefinition? | closed — no new interaction or @e2e scenario; existing inventory row unchanged |
| 9 | Interaction Coverage | Does every inventory entry have a matrix row and a matching `@e2e` scenario? | closed — existing measure-scenario-coverage row maps to the existing @e2e scenario |
| 10 | Risk | What is the most likely implementation failure and its mitigation? | closed — missing a default on one nested collection causes another `missing field` failure, and existing aggregate-only test fixtures would fail the new validation; the design names every container default and the fixture update, and tests cover both validation and the fixture shape |
| 11 | Use-case and Persona context | Is capability ownership, typed relationships, and Persona coverage honest? | closed — `measure-scenario-coverage` existing capability; no confirmed Persona, no rendered interface |
| 12 | Decision ledger | Does every proposal question `D<n>` resolve or carry a named owner? | closed — no `D<n>` exists |
| 13 | Component interfaces and Components | Is a Component interface required, or does KISS precedence apply? | closed — existing `cobertura::parse` API; no new boundary or component |
| 14 | Decision timing | Any foundational question left to usage, or any carried question missing default/trigger/cost/owner? | closed — no carried questions; parser tolerance is decided now |
| 15 | Ise rebuild decision | Does the change rebuild, and is `source:` current? | closed — no rebuild; touched paths remain under existing `src/**` and `tests/**` |
| 16 | Visual design contract | Is the declared contract form valid and is the interface classification sound? | closed — `Visual change: none` with reason |
| 17 | Deferrals | Is any mandatory check deferred? | closed — none deferred; aggregate-only hardening is explicitly out of scope |
| 18 | Persona review | Is a Persona required or relevant? | closed — CLI text output only, no rendered interface, no Persona gate |
| 19 | Interface classification | Could the opposite (browser) classification hold? | closed — no browser surface |
| 20 | ADR qualification | Does the decision qualify and what is the existing-decision route? | closed — does not qualify; canonical target is parser tests and the capability specification |
| 21 | Architecture documentation (arc42) | Does `arc42.md` record all 12 rows and do the Yes chapters match `design.md`? | closed — all 12 rows recorded No with reasons; no chapter update needed |
| 22 | Ubiquitous language | Is any new term introduced or reused inconsistently? | closed — no new term; Cobertura and coverage terms unchanged |
| 23 | Structural model | Does `docs/domain-model.md` need a structural change? | closed — no boundary or relationship change |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Scope | The delta feature adds two `@givn.added` scenarios at `givn/changes/cobertura-empty-lines/specs/measure-scenario-coverage/measure-scenario-coverage.feature`: the accepted empty-class report asserts exit 0, the touched file `src/checkout/pricing.rs` with `31/37` and `L45-62, L118-130`, and omission of the empty class; the aggregate-only report asserts non-zero exit and the invalid coverage output diagnostic. The proposal's other empty-container shapes are parser-level and covered by classic tests in `src/cobertura.rs`. |
| Tech choices | `CoberturaLines`, `CoberturaClasses`, `CoberturaClass`, and `CoberturaPackage` are private deserialization structs in `src/cobertura.rs`; adding serde defaults and `Default` derives leaves the public `CoberturaReport` and both callers unchanged. |
| Missing scenarios | The existing permanent `Scenario Outline: A missing or invalid Cobertura report fails the measurement` keeps malformed, missing, and empty files failing; only a structurally valid report with an empty class is accepted. The delta scenarios test the CLI report path and the aggregate-only refusal. |
| External contracts and test doubles | The report fixture `render_report_xml` in `tests/steps/scenario_coverage_steps.rs` generates the Cobertura shape already consumed by `src/cobertura.rs`; adding an empty `<lines>` class uses the standard Cobertura shape, and the aggregate-only Given writes a counters-only report for refusal. Existing malformed/empty/missing fault markers remain unchanged; positive-counter fixtures in `tests/steps/` and `e2e/tests/steps/` include a per-file class line. |
| Testability | The new Given steps are bound to real fixtures; the first scenario failed in RED before the parser default and the second fails in RED before the validation guard; then steps assert concrete stdout/stderr values. Strict mode is enabled by `.fail_on_skipped()` in `tests/features_runner.rs`; the stub is `unimplemented!()`. Single-scenario command is named in `design.md`. |
| Test-suite shape | Shared step module and capability steps stay in `tests/steps/scenario_coverage_steps.rs`; the new step is a Given fixture extension. Classic unit tests in `src/cobertura.rs` cover parser container combinations that a single CLI scenario cannot isolate. |
| Two-test-level runner coverage | `verify.command` is `./run-tests.sh --non-e2e` and `verify.e2e_command` is `./run-tests.sh --e2e`; the delta adds no @e2e scenario and both commands still run the retained corpus and delta path. |
| E2E fidelity | `givn instructions specs --change cobertura-empty-lines` policy is unchanged: no new interaction or @e2e scenario; the existing measure-scenario-coverage E2E scenario continues to cover the interaction. |
| Interaction Coverage | `givn/specs/measure-scenario-coverage/usecase.md` §Interactions has one row for `measure-scenario-coverage`; the design matrix repeats that row with the existing CLI driver. |
| Risk | The most likely failures are forgetting `#[serde(default)]` on a nested collection and leaving aggregate-only positive-counter fixtures rejected by the new validation; the design names every default plus the fixture update, and tests cover both. |
| Use-case and Persona context | Capability `measure-scenario-coverage` is extended in its owning use-case document; no typed relationship changes and no Persona is confirmed. |
| Decision ledger | `proposal.md` has no open questions; `design.md` records no rebuild decision and no `source:` change. |
| Component interfaces and Components | KISS precedence: the change modifies the existing `cobertura::parse` reader; no new component or interface. |
| Decision timing | No decision is carried; the empty-container tolerance is stated as a requirement now. |
| Ise rebuild decision | `guidance.default_rebuild` is false; no rebuild axes; `source:` already covers `src/**` and `tests/**`. |
| Visual design contract | `design.md` states `Visual change: none` and the CLI text output shape is unchanged for accepted reports. |
| Interface classification | No HTML, CSS, or JavaScript is rendered; the interface is CLI text and Cobertura XML input. |
| ADR qualification | No architectural commitment, real alternative set, or durable consequence qualifies; canonical artifact is `src/cobertura.rs` tests and the capability specification. |
| Architecture documentation (arc42) | `arc42.md` walks all 12 rows with explicit No and reasons; validation hardening stays in the existing parser boundary, so no chapter file needs an update. |
| Ubiquitous language | Existing terms Cobertura, coverage report, and touched file are reused without change. |
| Structural model | No bounded context, aggregate, or relationship changes. |

## Open questions

None.

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `measure-scenario-coverage` is an existing capability in `givn/specs/measure-scenario-coverage/usecase.md`; proposal route is `EXTEND measure-scenario-coverage`; delta feature is at `specs/measure-scenario-coverage/measure-scenario-coverage.feature` | resolved by exploration |
| Typed Includes / Extends relationships | No new use case; existing relationships unchanged | resolved by exploration |
| Confirmed Persona coverage | `proposal.md` records `Confirmed Personas: none`; no rendered interface exists | resolved by exploration |
| Actor and Persona distinction | Gherkin actor is the developer running the coverage CLI; no Persona biography is used | resolved by exploration |

### Persona review

`Visual change: none` — no rendered screen is introduced or changed; the CLI
text report is not a declared visual contract, so no `PERSONAS:` entry is
recorded.

| Persona | Relevance | Evidence |
|---|---|---|
| none confirmed | No rendered interface; developer CLI behavior only | `proposal.md` Use-Case Context; `design.md` Visual Design Contract |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| none | none | all 12 rows are No with reasons; no chapter file changes | none |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked Yes was opened once and matches design.md.
- [x] The design contains no architecture fact that requires a chapter marked No.
- [x] Every qualified ADR candidate in design.md has a corresponding MADR entry or canonical artifact; none qualifies here.
- [x] The first change that introduces arc42 established all twelve chapters; this change checks only its affected chapters.

## Design updates

No design changes were required by this review; the plan stands as written in
`design.md`.

| Artifact | Change summary |
|---|---|
| none | no design or spec update needed |

## Small technical adjustments after sign-off

None yet. During implementation, a small technical detail adjustment is
recorded directly in `design.md` and checked by the final review; a substantive
plan change requires design-review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified.
- [x] `givn lint --change cobertura-empty-lines` exits 0 or 2 (no parse errors).
- [x] Architecture documentation (arc42) check completed above.

**DESIGN-REVIEW: PASS**
