# Design Review: status-changed-scenario-verification

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Do the proposal and delta scenarios cover exactly the renamed block, phases, states, and JSON shape, with nothing extra? | Closed: no change |
| 2 | Tech choices | Does a typed state projection in `src/state.rs` fit without a simpler alternative? | Closed: no change |
| 3 | Missing scenarios | Are pending, current detail, documentation-only reuse, stale reasons, unreadable, not applicable, and JSON covered? | Closed: all added |
| 4 | Testability | Are strict mode, single-scenario command, and concrete assertions named? | Closed: no change |
| 5 | Two-test-level runner coverage | Does the runner execute the retained component corpus and the delta? | Closed: no change |
| 6 | E2E fidelity | Is the existing status `@e2e` action the right evidence, modified in place? | Closed: no change |
| 7 | Interaction Coverage | Does the touched inventory entry have a matrix row? | Closed: no change |
| 8 | Risk | What is the most likely implementation failure? | Closed: branches and state distinctions covered by scenarios |
| 9 | Use-case and Persona context | Does the use-case contract and confirmed Persona match the change? | Closed: no change |
| 10 | Decision ledger | Does every proposal `D<n>` resolve? | Closed: none open |
| 11 | Component interfaces and Components | Is the deleted Component subsection valid under KISS precedence? | Closed: no change |
| 12 | Decision timing | Is any foundational question carried? | Closed: no change |
| 13 | Ise rebuild decision | Does the non-rebuild decision and source boundary hold? | Closed: no change |
| 14 | Visual design contract | Does `Visual change: none` hold against opposite classification? | Closed: no change |
| 15 | Deferrals | Was any mandatory check deferred? | Closed: none |
| 16 | Persona review | Is the Persona lens recorded for the CLI text? | Closed: no change |
| 17 | Interface classification | Is a browser driver actually unnecessary? | Closed: no change |
| 18 | ADR qualification | Does the recorded route hold? | Closed: no change |
| 19 | Architecture documentation (arc42) | Are all 12 rows complete and the affected chapter current? | Closed: chapter 06 updated |
| 20 | Ubiquitous language | Does the glossary hold every term the design uses? | Closed: glossary entry updated |
| 21 | Structural model | Does the change alter structure or an explanatory view? | Closed: no change |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Scope | `proposal.md` asks for a renamed, phase-aware changed-scenario verification block in text and a structured JSON object; receipt creation, gates, and stage labels stay unchanged. |
| Tech choices | `src/state.rs` already computes the status state and calls `ChangeReceipt::freshness`; returning a typed enum there keeps text and JSON from diverging. `src/cli/status.rs` already owns both output projections. No Component interface is warranted: one CLI adapter and one state projection with one external dependency. |
| Missing scenarios | Code inspection found the `tasks` artifact is the phase boundary, `Err(_)` previously collapsed malformed receipts into `not checked`, and JSON shared the string. Added scenarios for pending, current detail, documentation-only revisions, stale reasons, unreadable receipt, no-behavior-change, and JSON state fields. |
| Testability | `tests/features_runner.rs` calls `.fail_on_skipped()`, so undefined or pending steps fail. The new state step parses the text block or JSON object; other assertions use existing exact stdout steps. Single-scenario command is named. |
| Two-test-level runner coverage | `verify.command` is `./run-tests.sh --non-e2e`; `verify.e2e_command` is `./run-tests.sh --e2e`. The delta modifies one `@e2e` scenario and adds regular scenarios; archive still runs both levels on the merged corpus. |
| E2E fidelity | The inventory entry is `inspect-change-state` / `report-change-status`, whose permanent `@e2e` scenario is `Detail mode — active change with all required done (text)`. The delta modifies that scenario in place to assert the new block; no new `@e2e` title or inventory row is added. |
| Interaction Coverage | The matrix names the unchanged action, the modified `@e2e` scenario, the CLI interface, and `GIVN_BIN` driving `givn status --change done`. |
| Risk | Highest likelihood: one output branch misses the new field or a state maps to a misleading label. Mitigation: typed state plus scenarios across all states and JSON/text. |
| Use-case and Persona context | `inspect-change-state` owns `report-change-status`; the delta stays under `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/`. The use case keeps its goal, actor, guarantees, and interaction inventory; `developer--primary-user` is named as the CLI text review lens. |
| Decision ledger | The proposal records no `D<n>` question. The design records D1 through D6, all answered; nothing is carried. |
| Component interfaces and Components | The design deletes the subsection under KISS precedence: one state projection file, one CLI file, one external dependency, no complex business rules. |
| Decision timing | No carried question exists. |
| Ise rebuild decision | `givn/ise.yaml` resolves `guidance.default_rebuild: false`; the change does not rebuild. `src/**` is already `source: src/**`; no path is added or moved. |
| Visual design contract | `Visual change: none` holds; output is CLI text and JSON, not a rendered screen. |
| Deferrals | None. |
| Persona review | `developer--primary-user` is named with relevance and evidence; no artificial `PERSONAS:` entry is recorded because there is no rendered screen. |
| Interface classification | The interface is the CLI. No browser surface exists. |
| ADR qualification | `arc42.md` records no architectural commitment, real local alternative (renamed block versus bare line), and no durable consequence; route is `CANONICAL_ARTIFACT` to the `docs/reference.md` `givn status` row with rationale in `design.md`. |
| Architecture documentation (arc42) | The 12-row table carries an explicit Yes/No and reason per row. Chapter 06 was opened; §6.5 and §6.7.1 state the block, states, gates, and phase, matching D1-D6. |
| Ubiquitous language | `docs/glossary.md` names `changed-scenario verification` within the `Change verification receipt` entry; no competing term is introduced. |
| Structural model | `docs/domain-model.md` already maps the change and receipt boundaries; the change only alters the status projection. |

## Open questions

| # | Question |
|---|---|
| none | No question remained unresolved after codebase exploration. |

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `inspect-change-state` owns `report-change-status`; the delta extends that capability | Closed |
| Typed Includes / Extends relationships | `Includes: fragment: support`; `Extends: none`; unchanged | Closed |
| Confirmed Persona coverage | `developer--primary-user`; named as the CLI text review lens | Closed |
| Actor and Persona distinction | Gherkin actor is the developer; no Persona biography enters a scenario | Closed |

### Persona review

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Reads `givn status` to understand changed-scenario verification state, missing work, and gates | Delta scenarios across pending, current, documentation-only reuse, stale, unreadable, not applicable, and JSON output |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 06 runtime-view | `docs/arc42/06-runtime-view.md` | Yes: §6.5 and §6.7.1 state the block, states, gates, and phase lifecycle | None |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches design.md, not placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked "No"; an omission is a finding.
- [x] Every qualified ADR candidate in design.md has a corresponding MADR entry in chapter 09; non-qualifying decisions name exactly one canonical target.
- [x] Every actionable, unresolved MADR downside has a counterpart entry in chapter 11 (not applicable: no new ADR).
- [x] Every ADR candidate uses the concise qualification recorded once in the change assessment and names its route-specific target.
- [x] The first change that introduces arc42 established all twelve chapters; this change checks only its affected chapters.

ARC42 CONFORMANCE: CLEAN

## Design updates

| Artifact | Change summary |
|---|---|
| `design.md` | Initial design recorded with D1-D6 and full scenario coverage |
| `specs/inspect-change-state/report-change-status.feature` | Delta scenarios written before design review |
| `proposal.md` | No change; scope matches the review |

## Small technical adjustments after sign-off

A small technical detail that leaves observable behavior, external contracts, and Component interfaces unchanged is recorded in `design.md` and checked by the final review. A substantive plan change requires this review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified.
- [x] `givn lint --change status-changed-scenario-verification` exits 0 or 2 (no parse errors).
- [x] Architecture documentation (arc42) check completed above.

DESIGN-REVIEW: PASS
