Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

# Design Review: visual-interface-contract

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Do the delta specs cover exactly the proposal's solution, with nothing extra? | Closed: the 102 delta scenarios cover the declared interface key and lock, the first-change structure trigger including the `none` to `web` transition, the durable `docs/design/` contract, the fail-closed Visual Design Contract, reference steps, evidence and diff review, archive promotion and removal, Ise retention, rebuild visual verification, and init. The approval policy and receipt and the migration and upgrade work stay out of scope as recorded. |
| 2 | Tech choices | Is the existing Rust tree, locked dependencies, and CLI surface the right fit with no simpler alternative? | Closed: no new crate, command, or runtime dependency. The change reuses `serde_json`, `serde_yaml_ng`, `quick-xml`, the existing `givn` binary, and the existing `e2e` package. PNG and SVG headers are read internally because the binary has no image dependency and the check needs only header dimensions. |
| 3 | Missing scenarios | Are observable behaviours implied by the proposal absent from the spec? | Closed after review: the declaration key is `user-interfaces` everywhere; the bare `interfaces` key has a refusal example; the library `none` to `web` transition has a design and gate scenario; the first-change refusal names all four structure items including the visual reference step; removed references, rename, orphan, rebuild extra/missing/dimension/finding, legacy preservation, and `cli` transcript behavior all have scenarios. |
| 4 | Testability | Can every scenario fail in RED with concrete assertions? | Closed: every Then asserts exit status, stdout or stderr content, a file's bytes or existence, or a generated report's text. The runner uses `.fail_on_skipped()` in `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs`; the not-implemented stub is `unimplemented!("TODO")`; the single-scenario command is recorded in `design.md`. |
| 5 | Two-test-level runner coverage | Does each runner execute the retained component corpus and the delta? | Closed: `./run-tests.sh --non-e2e` executes `givn/specs/**` and the change `specs/**` through `tests/features_runner.rs`; `./run-tests.sh --e2e` executes the standalone `e2e` package through `GIVN_BIN`. The design names both commands and the single-scenario invocation. |
| 6 | E2E fidelity | Are interaction scope, interface type, driver, and primary assertions applied without redefinition? | Closed: all 7 added `@e2e` scenarios drive the compiled CLI binary in a temporary project root. The Interaction Coverage Matrix gives every added action a non-empty driving mechanism. No scenario substitutes an internal call for the CLI boundary. |
| 7 | Interaction Coverage | Does every inventory entry in the owning use-case documents appear as a matrix row? | Closed: all inventory rows from the eight owning use-case documents are listed in the matrix, including the new declared visual, token, screen, reference-step, diff, promotion, rebuild, retention, and init actions. |
| 8 | Risk | What is the most likely way this plan fails during implementation? | The declared and legacy paths could diverge, or a pending reference could be refused before archive promotion. Mitigation: one declaration reader, one durable contract validator with explicit pending and removed allowances, one dispatch table in `design.md`, and shared fixture builders for declared projects. The Risks and Limits section names the remaining limits. |
| 9 | Use-case and Persona context | Are use-case identity, contract, capability ownership, typed relationships, and Persona coverage consistent? | Closed: eight use cases own the touched capabilities; the new use cases have distinct primary actors and capabilities; the existing use cases preserve their typed relationships. `Interface: none` records no artificial `PERSONAS:` entry; the four confirmed Personas are review lenses with relevance and evidence in `design.md` and below. |
| 10 | Decision ledger | Does every proposal question ID resolve or carry an explicit owner? | Closed: D1 resolves seed Q10, D2 resolves seed Q12, D3 resolves seed Q13, D4 resolves seed Q14, D5 resolves seed Q8/Q9 as out of scope with the `visual-approval` owner and archive extension point, D6 resolves seed Q11 with the `migrate-visual-contract` owner, and D7 records the command ownership map. No `D<n>` is unresolved. |
| 11 | Component interfaces and Components | Does every touched consumer use case have one consumer-shaped Component interface and one implementing Component? | Closed: `UserInterfaceDeclaration`, `VisualTokens`, `ScreenDescriptions`, `VisualDesignContract`, `VisualReferenceSteps`, `VisualReviewGate`, `VisualDiffReport`, `RebuildVisuals`, `ScreenReferencePromotion`, and `VisualRetention` each name one implementing module. Each module owns one responsibility; no module implements two interfaces or two capabilities. Consumers use interfaces, including the cross-component consumers `ScreenDescriptions` and `VisualDesignContract`; only `integrity_hook.rs` remains the legacy adapter. |
| 12 | Decision timing | Is any foundational question carried or speculative abstraction built? | Closed: no question is carried; all are resolved from the binding decisions and repository architecture. No speculative abstraction is built for the `visual-approval` or `migrate-visual-contract` seeds; the archive extension point is one named predicate. |
| 13 | Ise rebuild decision | Does the change record a rebuild decision when it rebuilds? | Closed: this change does not rebuild. `guidance.default_rebuild` is false in `givn/ise.yaml`; no `Ise rebuild decision`, rebuild axis, or `Rebuild execution` is recorded. New source and tests stay under the existing `src/**` and `tests/**` `source:` roots. |
| 14 | Source boundary | Is `source:` current and are `keep:` and `e2e:` intact? | Closed: `src/visual/**` and the updated CLI modules fall under `source: ["src/**"]`; the new step files fall under `tests/**` and `e2e/` as before. No destructive root, `keep:` removal, `e2e:` removal, or `e2e:`/`source:` overlap is introduced. The existing `docs/design/**` seed stays. |
| 15 | Visual design contract | Does the change itself introduce or visibly change a screen? | Closed: `design.md` records `Interface: none`. The change alters CLI text, files, and served instructions; no browser-rendered screen changes. The existing `docs/design/design-system.md` screen is untouched and the repository remains on the legacy path because it does not declare `user-interfaces`. |
| 16 | Deferrals and Persona review | Are mandatory checks deferred or a Persona review missing? | Closed: no deferral and no operator decision is needed. The four confirmed Personas are recorded as review lenses; `Interface: none` is exempt from the `PERSONAS:` gate and no artificial `PERSONAS:` entry is added. No approval receipt is required in this change. |
| 17 | Interface classification | Does the opposite interface classification hold? | Closed: no screen renders HTML, CSS, or JavaScript in a browser; no terminal-rendered screen is changed. The consumer-facing surface is the CLI command output and filesystem contract, so `Interface: none` is correct. |
| 18 | ADR qualification | Does the durable configuration and gate boundary qualify for an ADR action? | Closed: the change amends ADR-010 for the `user-interfaces` policy key, lock field, durable `docs/design/` contract, and legacy preservation, and amends ADR-028's mandatory-member list for the declared visual gate. `arc42.md` records the qualification and the two existing records; no new ADR is needed. |
| 19 | arc42 documentation | Does the 12-row assessment hold and are affected chapters updated? | Closed: `arc42.md` has all 12 rows with explicit Yes/No and reasons. Chapters 01 through 11 were updated and chapter 12 links the updated glossary; the chapter 05 and 06 Mermaid diagrams are valid; no ASCII diagrams were introduced. |
| 20 | Ubiquitous language | Does the design use the glossary terms consistently? | Closed: `docs/glossary.md` now contains `Visual Design Contract` and `Visual evidence` beside the existing `User interface`, `Screen`, `Screen description`, `Screen reference`, `Screen state`, `Screen capture size`, `Visual diff report`, `Visual reference step`, and `Visual approval receipt`. The design uses those terms and avoids the rejected `capture`, `Capture step`, and `Screen contract` names. |
| 21 | Structural model | Does the change alter the domain model's boundaries or relationships? | Closed: the Project configuration aggregate now names the User interface declaration and durable visual contract; the Change aggregate names the Visual Design Contract and visual evidence; a Change -> Project configuration relationship records the frozen declaration. The existing bounded contexts and aggregates remain; no new aggregate is invented. |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Declaration path | `givn/config.yaml` is parsed by `src/config/overlay.rs` (`OverlayDoc`), and `givn/changes/<id>/config-lock.yaml` is owned by `src/config/lock.rs`; the design adds the strict reader there and refuses the bare key in the policy parser. |
| Legacy visual gate | `src/integrity_hook.rs` owns `parse_visual_contract`, `scenario_slug`, `check_visual_review`, `check_visual_evidence`, and the `PERSONAS:` and `VISUAL-REVIEW` checks; existing permanent scenarios pin the legacy evidence paths, so the design preserves those functions and dispatches only declared projects to the new gate. |
| Archive flow | `src/cli/archive.rs` computes static review gates before the move, moves and merges the candidate, and publishes `givn/specs`, `givn/archive/<id>`, and dirty `givn/changes/<id>` paths; the design adds the deterministic promotion plan, resume allowlist, and `docs/design` candidate path to that flow. |
| Ise seed and keep | `src/ise/scaffold.rs` already seeds `docs/design/**` when a file exists and `src/ise/check.rs` compares every `keep:` match; no new command or scaffold change is required beyond the retention advisory and check-design refusal. |
| Init prompt and flags | `src/main.rs` and `src/cli/init.rs` own the init flags and piped or TTY prompts; existing scenarios pipe one line or drive a PTY, so the new interface prompt reads a second line and treats EOF as an undeclared legacy project, preserving existing flows. |
| Instruction and template cascade | `src/config/cascade.rs` and `src/cli/instructions.rs` resolve embedded instructions and templates; the declared rules are core, so static asset edits serve them without a new instruction id or runtime branch. |
| Visual terms | `docs/glossary.md` already contains the nine confirmed ideation terms; the design adds `Visual Design Contract` and `Visual evidence` and records the structural impact in `docs/domain-model.md`. |

## Open questions

None. All decisions follow from the binding planning decisions and the existing repository architecture; no user confirmation is required by this self-review.

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | Eight use cases own the touched capabilities; the three new capabilities are placed under `declare-user-interfaces` and `describe-screens`, `visual-reference-step` and `visual-diff-report` and `screen-reference-promotion` are placed under their owning create, verify, and archive use cases. | Closed |
| Typed Includes / Extends relationships | Existing Includes and Extends relationships are preserved; the delta use-case documents keep their included support fragment and no new typed edge is added. | Closed |
| Confirmed Persona coverage | The four confirmed Personas are named in the proposal and design; `Interface: none` is exempt from the `PERSONAS:` gate; no Persona is invented or promoted. | Closed |
| Actor and Persona distinction | Actors in the use cases and Gherkin remain Developer, Supporting: Givn, Reviewer, and Agent; Personas remain review lenses only. | Closed |

### Persona review

| Persona | Relevance | Evidence |
|---|---|---|
| developer--primary-user | Declares interfaces, writes the durable visual contract, reads status, lint, design, review, and archive results. | D1, D2, D3; declaration, token, screen, design, review, and archive scenarios. |
| agent--technical-role | Implements from the served design, steps, and review guidance and records the change contract and reference steps. | D2, D3, D4; guidance and reference-step scenarios. |
| givn-maintainer--owner | Maintains the declaration reader, durable contract shape, gate ownership, and legacy path. | D1-D7; component table, constraints, and unit tests. |
| external-contributor--open-source-consumer | Maintains declared projects with `docs/design/` and relies on the legacy path until migration. | D6; legacy advisory and legacy archive scenarios. |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 01 introduction-and-goals | `docs/arc42/01-introduction-and-goals.md` | Yes: the Visual interface contract capability is added. | None |
| 02 architecture-constraints | `docs/arc42/02-architecture-constraints.md` | Yes: TC-56 and TC-57 match the declaration, lock, durable contract, and legacy boundaries. | None |
| 03 context-and-scope | `docs/arc42/03-context-and-scope.md` | Yes: configuration and project file rows and the scope boundary match. | None |
| 04 solution-strategy | `docs/arc42/04-solution-strategy.md` | Yes: the strategic-choice row and paragraph match the declared and legacy paths. | None |
| 05 building-block-view | `docs/arc42/05-building-block-view.md` | Yes: the Visual contract layer and module rows match the module table. | None |
| 06 runtime-view | `docs/arc42/06-runtime-view.md` | Yes: 6.23 matches the declared flow and 6.6 names the legacy path. | None |
| 07 deployment-view | `docs/arc42/07-deployment-view.md` | Yes: the `docs/design/` footprint row and `user-interfaces` writer note match. | None |
| 08 crosscutting-concepts | `docs/arc42/08-crosscutting-concepts.md` | Yes: 8.17, 8.2, 8.11a, and 8.29 match the declaration, lock, contract, and retention rules. | None |
| 09 architecture-decisions | `docs/arc42/09-architecture-decisions.md` and the ADR files | Yes: ADR-010 and ADR-028 carry the `visual-interface-contract` amendments. | None |
| 10 quality-requirements | `docs/arc42/10-quality-requirements.md` | Yes: QC-17 matches the verifiable visual contract boundary. | None |
| 11 risks-and-technical-debt | `docs/arc42/11-risks-and-technical-debt.md` | Yes: the extended visual-evidence row and R-146 to R-148 match the design limits. | None |
| 12 glossary | `docs/glossary.md` | Yes: `Visual Design Contract` and `Visual evidence` are recorded. | None |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches `design.md`, not placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked "No"; an omission is a finding.
- [x] Every qualified ADR candidate in `design.md` has its recorded route in `arc42.md`; the ADR-010 and ADR-028 amendments are present in chapter 09 and the ADR files; no non-qualifying decision created a new ADR.
- [x] Every actionable, unresolved downside of a new ADR is reflected in chapter 11; the two amendments add no unreported actionable downside.
- [x] Every ADR candidate uses the concise qualification recorded once in `arc42.md` and names its route target; no second qualification worksheet was duplicated.
- [x] The repository already establishes all twelve chapters; this change verifies only its affected chapters.

## Design updates

Edits applied as a result of this review:

| Artifact | Change summary |
|---|---|
| `design.md` | Corrected the `VisualTokens` and `ScreenDescriptions` consumer cells to name consumer Component interfaces rather than implementation file paths; no behavior change. |

## Small technical adjustments after sign-off

A small technical detail adjustment during implementation (a changed step-definition file path, a renamed internal helper, an equivalent command flag) that leaves observable behavior, external contracts, and component interfaces unchanged is recorded directly in `design.md` and checked by the final review; it does not un-gate design-review. A substantive plan change requires design-review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified.
- [x] `givn lint --change visual-interface-contract` exits 0 or 2 (no parse errors).
- [x] Architecture documentation (arc42) check completed above.

**DESIGN-REVIEW: PASS**
