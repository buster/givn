# Design Review: embed-test-quality-rules

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Do the proposal and delta scenarios cover exactly the seven instruction assets and the test-suite rules, with nothing extra? | Closed: no change |
| 2 | Tech choices | Is editing embedded instruction text the right fit without a new addon or runtime check? | Closed: no change |
| 3 | Missing scenarios | Does every new rule in the seven assets have a discriminating assertion? | Closed: all covered |
| 4 | Testability | Are strict mode, the single-scenario command, and concrete content assertions named? | Closed: no change |
| 5 | Two-test-level runner coverage | Does the runner execute the retained corpus and the delta? | Closed: no change |
| 6 | E2E fidelity | Is the existing instruction-integrity smoke evidence unchanged? | Closed: no change |
| 7 | Interaction Coverage | Do both touched inventory entries have matrix rows? | Closed: no change |
| 8 | Risk | What is the most likely implementation failure? | Closed: weak or misplaced rule text; guarded by per-rule assertions |
| 9 | Use-case and Persona context | Does the use-case contract and confirmed Persona match the change? | Closed: no change |
| 10 | Decision ledger | Does every proposal `D<n>` resolve? | Closed: none open |
| 11 | Component interfaces and Components | Is the deleted Component subsection valid under KISS precedence? | Closed: no change |
| 12 | Decision timing | Is any foundational question carried? | Closed: no change |
| 13 | Ise rebuild decision | Does the non-rebuild decision and source boundary hold? | Closed: no change |
| 14 | Visual design contract | Does `Interface: cli` hold against opposite classification? | Closed: no change |
| 15 | Deferrals | Was any mandatory check deferred? | Closed: none |
| 16 | Persona review | Are the Persona lenses recorded for the CLI text? | Closed: no change |
| 17 | Interface classification | Is a browser driver actually unnecessary? | Closed: no change |
| 18 | ADR qualification | Does the recorded route hold? | Closed: no change |
| 19 | Architecture documentation (arc42) | Are all 12 rows complete and the affected chapter list current? | Closed: no affected chapter |
| 20 | Ubiquitous language | Does the glossary hold every term the design uses? | Closed: glossary gains two entries |
| 21 | Structural model | Does the change alter structure or an explanatory view? | Closed: no change |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Scope | The proposal asks for built-in guidance rules in seven instruction assets plus content assertions; no Rust behavior, gate, runner, judge, or configuration key is requested. |
| Tech choices | The assets already embed in the binary and serve through `givn instructions`; the facet cascade and project extensions stay compatible. A separate addon would add registry, render, and manifest work for a rule set that should be default. No runtime enforcement is possible without project-specific runner knowledge, matching the proposal's non-goal. |
| Missing scenarios | Code inspection confirmed the seven assets have distinct owners: specs (language, reuse, outline), design (runner, shared module, classic unit-test boundary), design-review (rejection branches), tasks/steps/steps-python (implementation-time bindings), review (coverage and sign-off). Five delta scenarios cover each owner and assert specific new wording. |
| Testability | `tests/features_runner.rs` calls `.fail_on_skipped()`. The five delta scenarios use real content assertions under `@wip`; the first run failed on the missing guidance markers (assertion RED), and `@wip` is removed before the batch commit. The single-scenario command is named in `design.md`. |
| Two-test-level runner coverage | `verify.command` is `./run-tests.sh --non-e2e`; `verify.e2e_command` is `./run-tests.sh --e2e`. The delta adds regular scenarios inside `instruction-integrity`; both levels run on the merged corpus. |
| E2E fidelity | The capability keeps its two existing `@e2e` smoke scenarios (`An agent requests machine-readable artifact guidance`, `Author starts a session with the universal dialog obligation`). The new content scenarios are regular variants of instruction requests; no new action, `@e2e` title, or tag change is introduced. |
| Interaction Coverage | The matrix lists both inventory entries of `instruction-integrity`, each mapped to its existing `@e2e` title, the CLI interface, and the `givn` binary driving mechanism. |
| Risk | Highest likelihood: a rule lands in only one asset or with wording that does not match its owner. Mitigation: the design fixes exact text per file and each delta scenario asserts distinct phrases; existing instruction-integrity and prose-consolidation assertions still run. |
| Use-case and Persona context | `obtain-effective-guidance` owns the served instruction path; `instruction-integrity` lives in the included support fragment. The delta stays under `givn/changes/embed-test-quality-rules/specs/fragments/`. Confirmed Personas are `agent--technical-role`, `developer--primary-user`, and `givn-maintainer--owner`; none is invented or used as an actor. |
| Decision ledger | The proposal records no `D<n>` question. The design records D1 through D4, all answered; nothing is carried. |
| Component interfaces and Components | The design deletes the subsection under KISS precedence: the change edits embedded text and test assertions with no Rust module, Component interface, external boundary, or complex rule. |
| Decision timing | No carried question exists. |
| Ise rebuild decision | `givn/ise.yaml` resolves `guidance.default_rebuild: false`; the change does not rebuild. The change edits only `assets/instructions/**` (kept), `tests/steps/instruction_integrity_steps.rs` (existing test file), and docs/changelog; no path is added or moved under a new boundary. |
| Visual design contract | `Interface: cli` holds: the visible surface is served CLI text. No rendered screen, screenshot, or visual reference exists; `givn check design` passes the CLI contract form. |
| Deferrals | None. |
| Persona review | The three confirmed Personas are named with relevance and evidence in the design; no artificial `PERSONAS:` entry is recorded because the change adds no rendered screen. |
| Interface classification | The interface is the CLI. The opposite classification (Web UI) fails because no HTML, CSS, JavaScript, or rendered page is produced. |
| ADR qualification | `arc42.md` records no architectural commitment, real alternatives (built-in text versus project extensions or addon), and no durable consequence; route is `CANONICAL_ARTIFACT` to `assets/instructions/*.md` and `design.md`. Existing ADRs checked: ADR-010, ADR-048, ADR-077 keep their scope. |
| Architecture documentation (arc42) | The 12-row table carries an explicit Yes/No and reason per row. No chapter is marked Yes; the guidance mechanism and ownership are unchanged, so no chapter needs an edit. |
| Ubiquitous language | The design and delta use `Classic unit test` and `Shared step module`; `docs/glossary.md` gains entries for both, and `Step definition` keeps its single definition without duplication. |
| Structural model | `docs/domain-model.md` maps the effective guidance aggregate and its existing relationships; the change adds no boundary or relationship relation, so the model stays unchanged. |

## Open questions

| # | Question |
|---|---|
| none | No question remained unresolved after codebase exploration. |

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `obtain-effective-guidance` owns served instructions; `instruction-integrity` is in the included support fragment and owns content assertions | Closed |
| Typed Includes / Extends relationships | `Includes: fragment: support`; `Extends: none`; unchanged | Closed |
| Confirmed Persona coverage | `agent--technical-role`, `developer--primary-user`, `givn-maintainer--owner`; named as review lenses | Closed |
| Actor and Persona distinction | Gherkin actors are maintainers/readers; no Persona biography enters a scenario | Closed |

### Persona review

| Persona | Relevance | Evidence |
|---|---|---|
| `agent--technical-role` | Follows the new specs, design, tasks, steps, and review rules while authoring and implementing | Delta scenarios for all seven assets |
| `developer--primary-user` | Receives the rules without project configuration and checks the review boundary | Review, design, and specs assertions |
| `givn-maintainer--owner` | Maintains the instruction corpus and its regression assertions | Delta instruction-integrity scenarios |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| none | n/a | All 12 rows are No with reasons; the change edits instruction text and tests only | None |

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
| `design.md` | Initial design recorded with D1-D4, exact per-asset text, and five scenario bindings |
| `specs/fragments/instruction-integrity.feature` | Five delta scenarios written before design review |
| `proposal.md` | No change; scope matches the review |

## Small technical adjustments after sign-off

A small technical detail that leaves observable behavior, external contracts, and Component interfaces unchanged is recorded in `design.md` and checked by the final review. A substantive plan change requires this review again.

- **Test helper adjustment:** `served_review_instruction_omits_outline` in `tests/steps/template_conditional_rendering_steps.rs` now checks for the addon-specific `## Advisory outline evidence` heading instead of the bare word `outline`. The review guidance legitimately names Gherkin `Scenario Outline` independently of the outline addon; the `match-guidance-to-enabled-addons` behavior and scenarios are unchanged. Recorded in `design.md` under Architecture Impact and Step Definitions.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified.
- [x] `givn lint --change embed-test-quality-rules` exits 0 or 2 (no parse errors).
- [x] Architecture documentation (arc42) check completed above.

DESIGN-REVIEW: PASS
