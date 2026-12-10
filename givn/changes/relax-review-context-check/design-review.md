# Design Review: relax-review-context-check

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Do the delta scenarios cover exactly the proposal's solution, with nothing extra? | Closed: coverage matches, no extra behaviour |
| 2 | Tech choices | Is one existing module the right fit, with no simpler alternative? | Closed: no change |
| 3 | Missing scenarios | Is the mirrored kind-consistency refusal covered? | Closed: scenario added |
| 4 | Testability | Are strict mode, the not-implemented stub pattern, and a single-scenario command named? | Closed: design updated |
| 5 | Two-test-level runner coverage | Does the runner execute the retained component corpus, not only the delta? | Closed: no change |
| 6 | E2E fidelity | Is the canonical E2E policy applied without redefinition? | Closed: no change |
| 7 | Interaction Coverage | Does every touched inventory entry have a matrix row? | Closed: no change |
| 8 | Risk | What is the most likely implementation failure? | Closed: mitigations recorded |
| 9 | Use-case and Persona context | Do the confirmed Personas match the owning use case? | Closed: proposal and design corrected |
| 10 | Decision ledger | Does every `D<n>` resolve? | Closed: no change |
| 11 | Component interfaces and Components | Is the deleted Component interface section correct? | Closed: no change |
| 12 | Decision timing | Is any foundational question carried? | Closed: no change |
| 13 | Ise rebuild decision | Do the axes, targets, and execution value hold? | Closed: one factual correction |
| 14 | Visual design contract | Does `Interface: none` hold against the opposite classification? | Closed: no change |
| 15 | Deferrals | Was any mandatory check deferred? | Closed: none |
| 16 | Persona review | Is a Persona review recorded for every confirmed Persona? | Closed: design updated |
| 17 | Interface classification | Is a browser driver really not required? | Closed: no change |
| 18 | ADR qualification | Does the recorded route hold? | Closed: no change |
| 19 | Architecture documentation (arc42) | Are the 12 rows complete and the affected chapters current? | Closed: no change |
| 20 | Ubiquitous language | Does the glossary hold every term the design uses? | Closed: no change |
| 21 | Structural model | Does the change alter structure or an explanatory view? | Closed: no change |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Scope | `proposal.md` asks for four things: keep kind consistency, keep the required record, stop comparing reviewer-context values, keep the fresh-context guidance. The delta has five added scenarios, two removal records, and one modification. The three acceptance scenarios invert the two removed refusals plus the self-review author comparison; the two regression scenarios protect both kind-consistency directions; the modified scenario covers the guidance. Nothing extra is specified. `givn archive` calls the same `crate::review_context::check` (`src/cli/archive.rs:1115`), so one scenario through `givn check review` protects both surfaces; no separate archive scenario is a distinct rule. |
| Tech choices | `src/review_context.rs` is one module with one external dependency (the files of one change directory) and no complex business rules, so KISS precedence applies and no Component interface or adapter is warranted. The marker parser, the `ReviewRecord` shape, and the marker syntax stay unchanged; no dependency is added. Verified the current code performs exactly four reviewer-context comparisons (`src/review_context.rs:183-224`), so the impact table's comparison count was corrected from three to four. |
| Missing scenarios | The mixed-kind refusal "design review records independent, final review records self-review" is enforced today (`src/review_context.rs:212-216`) and was covered by no scenario and no unit test. A refactor that unifies the two design-review branches could drop it silently. Added `A design review recording independent while the final review records self-review is refused`; it passes against the current binary (8 of 8 steps). |
| Testability | `tests/features_runner.rs:58` calls `.fail_on_skipped()`, so an undefined or pending step fails the run. Strict mode, the single-scenario command, and the stub pattern were checked. The single-scenario command was executed with `GIVN_FEATURES` pointing at the delta: `Independent review accepts a reviewer context matching the author` fails with the real refusal `Reviewer context 'agent' must differ from the author 'agent'`, and `Design review and final review may record different reviewer contexts` fails with the real refusal naming `reviewer-one` and `reviewer-two`. The stubbed single-scenario does not exist. |
| Two-test-level runner coverage | `verify.command` is `./run-tests.sh --non-e2e` (`givn/commands.yaml`). `run-tests.sh` runs one feature path per invocation from `GIVN_FEATURES`, defaulting to `givn/specs`. `givn check tasks` runs the delta level through `run_change_test_level` and the retained corpus through `run_component_test_level`, and `require_component_count` refuses when the executed count differs from the declared unit count (`src/cli/check.rs:742-784`). `retained_component_units` counts every non-`@e2e` scenario, including `@givn.removed` (`src/ise/units.rs:14-42`), which confirms Decides D6's rejection of tagging the two superseded permanent scenarios. The coupled review-record bindings all live in the declared target `tests/steps/workflow_enforcement_steps.rs:430-490`, so the rebuild boundary covers them. |
| E2E fidelity | The inventory entry for this action is `run the review check on a change with use-case schema errors`, with the permanent `@e2e` scenario `Consumer runs review and receives every use-case schema problem in one pass`. The delta scenarios are input variants of the same `givn check review --change <id>` action and assert its exit status and stderr, so the canonical rule keeps one `@e2e` scenario and no tag moved. The `e2e` level is not applicable to the delta and remains green for the permanent corpus. |
| Interaction Coverage | The matrix row names the review-check inventory action from `givn/specs/verify-change/usecase.md` §Interactions, its real interface (CLI), its driving mechanism (`givn check review --change <id>` through the built binary), and the unchanged `@e2e` scenario. The archive consumer reuses the same check; no other inventory entry's behaviour changes. No extra row was needed. |
| Risk | Highest likelihood: the branch unification silently drops the design-review-versus-final-review kind refusal, because no scenario or unit test covered one direction. Mitigation: the added regression scenario plus the existing opposite-direction scenario, both green before and after. Second risk: the pre-merge permanent-corpus adaptation diverging from the delta's merge projection, so the archive merge refuses a `@givn.removed` title that no longer exists; mitigation: keep the three titles and adapt only their bodies, and let the delta own the removal record. |
| Use-case and Persona context | `givn/specs/verify-change/usecase.md` owns `givn-workflow-enforcement`, has one-verb `## Goal`, a primary `Developer` named in `## Trigger`, typed `Includes: fragment: support`, `Extends: none`, and no scope-rejection trigger (no goal conjunction, no mechanism vocabulary, no oversized leaf, no relationship misuse). The use case records `developer--primary-user`, `agent--technical-role`, and `givn-maintainer--owner` under `## Personas`. The proposal recorded "none", contrary to the owning use case and to the precedent in `givn/archive/ise-fresh-subagent-default/proposal.md`; corrected to the three existing Personas. |
| Decision ledger | The proposal records no `D<n>` question. The design records D1 through D8; D1 carries the three Ise axes, D2 the enforced record, and D3 through D8 the plan choices. Every entry names its reason and rejected alternatives where one exists. Nothing is carried. |
| Component interfaces and Components | The design deletes the subsection and declares no Component interface. That matches the KISS precedence rule: one module, one external dependency, no complex business rules. `src/review_context.rs` is not a replaceable unit with a consumer use case beyond the module function. |
| Decision timing | No carried question exists. D3 and D4 are foundational and answered now, and no scenario depends on an open answer. |
| Ise rebuild decision | D1 records `Rebuild scope: component`, `Rebuild access: working-tree`, `Rebuild outcome: adopt`, with consumers (`givn check review` through `src/integrity_hook.rs`, `givn archive` through `src/cli/archive.rs`), persisted state (none), and the rebuild boundary. D2 records `Rebuild decision: rebuild`, the targets `src/review_context.rs` and `tests/steps/workflow_enforcement_steps.rs` (both under `source: src/**` and `source: tests/**`, matched by no `keep:` or `e2e:` entry), and `Rebuild execution: fresh context`. `givn check design` passes the enforcement. D1's claim that "the arc42 chapters" are `keep:` entries was wrong: only `docs/arc42/02-architecture-constraints.md` is; `docs/arc42/08-crosscutting-concepts.md` is outside every `source:` entry and appears as advisory outside-scope when changed. Corrected in design.md. The skip-source rule is not applicable because the change rebuilds. |
| Visual design contract | `Interface: none`, `Viewports: not applicable`, `Design system: not applicable`. The change renders no screen; the refusal text is unchanged and the served guidance is plain text. The opposite classification does not hold: no HTML, CSS, or JavaScript is produced or rendered, so a browser driver would be wrong. |
| Deferrals | None. No mandatory check was deferred. |
| Persona review | Three confirmed Personas are recorded with relevance and evidence in design.md. `Interface: none` exempts the change from the `PERSONAS:` gate, and no artificial entry is recorded. |
| Interface classification | The interface is the CLI. `givn check review` prints a refusal or exits 0, and `givn instructions` serves text. No browser surface exists, so no browser driver applies. |
| ADR qualification | `arc42.md` records the qualification once: no lasting architectural commitment, real alternatives (keep comparing values or record and stop comparing), no durable consequence (reversal is a small local edit with no migration). Existing-decision search of chapter 09 and `docs/arc42/adr/` found no review-context record. Route `CANONICAL_ARTIFACT` to TC-44, §8.26b, and `design.md`. No `NEW_ADR` is proposed, so no cheaper-home check is outstanding. |
| Architecture documentation (arc42) | The full 12-row table carries an explicit Yes/No and a reason per row. Chapters 02 and 08 were opened; both state the kind-only comparison, the required record, the replacement context, and no value comparison, matching Decides D7 and design.md. No ASCII art or pseudo-diagram was found in either chapter. The design contains no fact requiring a "No" chapter, chapter 11 gains no ADR downside, and no MADR entry is outstanding. |
| Ubiquitous language | The design introduces no term: `Review kind`, `Author`, and `Reviewer context` are existing record fields, and `design review` and `review` are in `docs/glossary.md`. No term is reused inconsistently. |
| Structural model | `docs/domain-model.md` maps the change and workflow boundaries; this change alters a validation rule inside `verify-change` and adds no context, aggregate, external system, or relationship. The no-op assessment is correct. |

## Open questions

| # | Question |
|---|---|
| none | No question remained unresolved after codebase exploration. |

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `verify-change` owns `givn-workflow-enforcement`; the delta stays under `givn/changes/relax-review-context-check/specs/verify-change/` and extends no new use case | Closed |
| Typed Includes / Extends relationships | `Includes: fragment: support`; `Extends: none`; unchanged by this change | Closed |
| Confirmed Persona coverage | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner`; proposal corrected from "none" | Closed |
| Actor and Persona distinction | Gherkin actors stay the developer and agent roles; no Persona biography enters a scenario | Closed |

### Persona review

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | No longer refused when the reviewer context matches the author or differs between records | Three acceptance scenarios and the changed check |
| `agent--technical-role` | Performs the review and follows the replacement-context guidance | Decides D3 and D5; the delta instruction scenario |
| `givn-maintainer--owner` | Keeps the gate and its durable constraints consistent | TC-44 and §8.26b |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 02 architecture-constraints | `docs/arc42/02-architecture-constraints.md` | Yes: TC-44 states the mandatory record when a review names a kind and the kind-only comparison | None |
| 08 crosscutting-concepts | `docs/arc42/08-crosscutting-concepts.md` | Yes: the independent row requires the recorded context with no value comparison; the prose names the replacement context and the kind-only comparison | None |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches design.md, not placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked "No"; an omission is a finding.
- [x] Every qualified ADR candidate in design.md has a corresponding MADR entry in chapter 09; non-qualifying decisions name exactly one canonical target.
- [x] Every actionable, unresolved MADR downside has a counterpart entry in chapter 11 (not applicable: no new ADR).
- [x] Every ADR candidate uses the concise qualification recorded once in the change assessment and names its route-specific target; `Must be shared` is supporting evidence only.
- [x] The first change that introduces arc42 established all twelve chapters; this change checks only its affected chapters.

ARC42 CONFORMANCE: CLEAN

## Design updates

| Artifact | Change summary |
|---|---|
| `design.md` | Comparison count corrected to four; D1 keep-entry claim corrected for chapter 08; D4 refusal wording clarified as "records no kind"; D5 subagent constraint aligned to the enforced guidance scan; D8 records the added mirrored-refusal scenario; Test Strategy names strict mode, `@wip`, and `unimplemented!("TODO")`, and counts the five behavioral scenarios; persona disposition replaced with the three confirmed Personas; traceability row names both kind refusals |
| `specs/verify-change/givn-workflow-enforcement.feature` | Added the regression scenario `A design review recording independent while the final review records self-review is refused` |
| `proposal.md` | Confirmed Personas corrected from "none" to the owning use case's three existing Personas; no scope change |

## Small technical adjustments after sign-off

A small technical detail that leaves observable behavior, external contracts,
and Component interfaces unchanged is recorded in `design.md` and checked by the
final review. A substantive plan change requires this review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified.
- [x] `givn lint --change relax-review-context-check` exits 0 or 2 (no parse errors); the only finding is the declared `@wip`.
- [x] Architecture documentation (arc42) check completed above.

DESIGN-REVIEW: PASS
