Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

# Design Review: visual-approval

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Do the delta specs cover exactly the proposal's solution, with nothing extra? | Closed: the delta covers the `visual-approval` policy key and lock freeze, the harness-neutral request/approve/reject flow, the versioned digest and staleness, review and archive (fresh and resume) gates, diff report embeds, ISE rebuild adopt/discard approval, adopted-rebuild promotion correction, ISE-gated guidance, and preserved legacy/none/cli behavior. Migration and upgrade advisories remain out of scope. |
| 2 | Tech choices | Is the existing Rust tree, locked dependencies, and CLI surface the right fit with no simpler alternative? | Closed: no new crate or runtime dependency. `sha2`, `serde_json`, and `serde_yaml_ng` are already locked; the `tty` channel reuses `std::io::IsTerminal` and the existing `script` PTY test helper. One harness-neutral `givn visual` command group is simpler than any harness-specific integration. |
| 3 | Missing scenarios | Are observable behaviours implied by the proposal absent from the spec? | Closed after review: added the backend-only request refusal and the archive resume acceptance scenario in addition to the missing/rejected/stale resume refusals, so both resume refusal and success paths are pinned. Every required refusal message and accepted scope boundary has a scenario. |
| 4 | Testability | Can every scenario fail in RED with concrete assertions? | Closed: every Then asserts an exit status, a named stderr or stdout substring, a JSON field, a file's existence or bytes, or generated Markdown content. The design records refusal-message obligations, the strict-mode mechanism, the not-implemented stub, and the single-scenario command. |
| 5 | Two-test-level runner coverage | Does each runner execute the retained component corpus and the delta? | Closed: `./run-tests.sh --non-e2e` runs `givn/specs/**` and the change delta through `tests/features_runner.rs`; `./run-tests.sh --e2e` runs the standalone `e2e` package through `GIVN_BIN`. The design names both commands and the single-scenario invocation. |
| 6 | E2E fidelity | Are interaction scope, interface type, driver, and primary assertions applied without redefinition? | Closed: the three added `@e2e` scenarios and the modified visual diff report scenario drive the compiled `givn` binary in temporary project roots. All other scenarios are regular variants of existing CLI actions. No browser driver applies because the changed product surface is a CLI and files, not a rendered screen. |
| 7 | Interaction Coverage | Does every inventory entry in the owning use-case documents appear as a matrix row? | Closed: all entries from `verify-change`, `archive-change`, and `rebuild-in-working-tree` are listed, including the three new `visual-approval` actions; the modified `visual-diff-report` row is present and unchanged in action identity. |
| 8 | Risk | What is the most likely way this plan fails during implementation? | The approval gate could diverge between `givn check review` and archive fresh/resume, or stale digest inputs could invalidate receipts unexpectedly. Mitigation: one `VisualReviewGate` path enforces the receipt on review, fresh archive, and resume; one `VisualApproval` digest covers the deterministic diff and visual Markdown only; tests cover both locations and the exclusion list. |
| 9 | Use-case and Persona context | Are use-case identity, contract, capability ownership, typed relationships, and Persona coverage consistent? | Closed: `verify-change`, `archive-change`, and `rebuild-in-working-tree` own the touched capabilities; `visual-approval` is NEW in `verify-change`; existing Includes/Extends edges stay intact. Confirmed Personas are review lenses; `Interface: none` exempts this change from the `PERSONAS:` gate and no artificial entry is recorded. |
| 10 | Decision ledger | Does every proposal question ID resolve or carry an explicit owner? | Closed: D1 resolves seed Q8, D2 resolves seed Q9, D3 resolves the digest scope and limitation, D4 resolves rebuild promotion, and D5 resolves gate scope and boundaries. All are answered with no carried or unresolved item. |
| 11 | Component interfaces and Components | Does every touched consumer use case have one consumer-shaped Component interface and one implementing Component? | Closed: `VisualApprovalPolicy`, `VisualApproval`, `VisualDiffReport`, `VisualReviewGate`, `RebuildVisuals`, and `ScreenReferencePromotion` each name one implementing module and one responsibility. No component owns two interfaces; `src/cli/visual.rs` is a thin CLI adapter and internal digest helpers stay private. |
| 12 | Decision timing | Is any foundational question carried or speculative abstraction built? | Closed: no question is carried. The request/receipt types are current requirements, not a framework abstraction; no harness plugin or multi-provider approval abstraction is designed. |
| 13 | Ise rebuild decision | Does the change record a rebuild decision when it rebuilds? | Closed: this change does not rebuild. `guidance.default_rebuild` is false and no `Ise rebuild decision`, axis, or `Rebuild execution` is recorded. New files stay under the existing `src/**`, `tests/**`, and `e2e/` roots. |
| 14 | Source boundary | Is `source:` current and are `keep:` and `e2e:` intact? | Closed: `src/config/visual_approval.rs`, `src/cli/visual.rs`, and `src/visual/approval.rs` fall under `source: ["src/**"]`; test files fall under `tests/**` and `e2e/`. No `keep:` or `e2e:` entry changes and no `e2e:`/`source:` overlap is introduced. |
| 15 | Visual design contract | Does the change itself introduce or visibly change a screen? | Closed: `design.md` records the legacy form with `Interface: none`. The change alters CLI text, files, and served instructions; no browser or terminal screen changes and this repository stays on its legacy path. |
| 16 | Deferrals and Persona review | Are mandatory checks deferred or a Persona review missing? | Closed: no deferral or operator decision is needed. Three confirmed Personas are recorded as review lenses; `Interface: none` is exempt from the `PERSONAS:` gate and no artificial `PERSONAS:` entry is added. |
| 17 | Interface classification | Does the opposite interface classification hold? | Closed: no screen renders HTML, CSS, or JavaScript in a browser and no terminal-rendered screen changes. The consumer-facing surface is the CLI and filesystem contract, so `Interface: none` is correct. |
| 18 | ADR qualification | Does the policy, lock, approval gate, and promotion correction qualify for an ADR action? | Closed: the change amends ADR-010 (configuration authority, lock field, digest boundary, and promotion correction) and ADR-028 (mandatory review and archive member). `arc42.md` records the qualification and targets; no new ADR is created. |
| 19 | arc42 documentation | Does the 12-row assessment hold and are affected chapters updated? | Closed: `arc42.md` has all 12 rows with explicit Yes/No and reasons. Chapters 01 through 11 were updated where marked Yes, chapter 12 links the updated glossary, no ASCII diagrams were introduced, and the 05 and 06 Mermaid diagrams remain valid. |
| 20 | Ubiquitous language | Does the design use the glossary terms consistently? | Closed: `docs/glossary.md` records `Visual approval policy`, `Visual approval request`, and the updated `Visual approval receipt`, `Visual diff report`, and `Config lock`; the design and specs use those terms and avoid the banned standalone `capture` term. |
| 21 | Structural model | Does the change alter the domain model's boundaries or relationships? | Closed: the Change aggregate gains visual approval request and receipt responsibility and the Project configuration aggregate gains the Visual approval policy; the existing Change -> Project configuration lock relationship covers its freeze. No new aggregate or bounded context is invented and the diagram is unchanged. |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Policy and lock path | `src/config/overlay.rs` validates top-level config keys and `OverlayDoc`; `src/config/lock.rs` owns `AddonLock` and `write_for_change`; `src/cli/new.rs` loads the project declaration before writing the change directory. The policy reader composes with those existing boundaries without a second configuration source. |
| Approval gate path | `src/integrity_hook.rs::check_visual_review` calls `VisualReviewGate::check` for declared projects; `src/cli/archive.rs::ensure_visual_review_gate` calls `VisualReviewGate::for_archive` on the fresh path and the resume branch can call the same helper on the archived candidate before applying its plan. |
| Verification directory | `src/proof.rs::is_evidence_path` and `is_documentation_or_evidence_path` already treat `givn/changes/<id>/verification/` as evidence, so request and receipt files do not stale the change verification receipt or block archive publication. |
| Diff report consumers | `src/visual/diff.rs` renders and overwrites `visual-diff.md`; the existing step helper parses the first two table cells, so keeping the status and canonical path as the first two columns preserves current assertions while adding before/after embed columns. |
| Rebuild parsing and promotion | `src/ise/adopt.rs` already parses the three-axis rebuild decision and outcome; `src/visual/archive.rs` currently returns an empty plan for any rebuild. Exposing the recorded outcome to `ScreenReferencePromotion` and removing the unconditional empty-plan branch implements adopt promotion and discard preservation. |
| Test fixtures | `tests/steps/mod.rs::user_runs` auto-refreshes the change receipt before `givn check review` and `givn archive` unless disabled; visual fixture builders already create declared projects, canonical references, evidence, review, and rebuild changes. New fixtures add policy config, request/receipt helpers, pending archive candidates, and adopted/discarded rebuild variants inside those helpers. |

## Open questions

None. The binding user decisions and repository architecture settle every decision; no user confirmation is required by this self-review.

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `verify-change` owns the new `visual-approval` capability and the extended `visual-review-gate` and `visual-diff-report` capabilities; `archive-change` owns `archive-proof` and `screen-reference-promotion`; `rebuild-in-working-tree` owns `verify-rebuild-visuals`. | Closed |
| Typed Includes / Extends relationships | Existing Includes and Extends edges are preserved; the delta use-case documents keep the `support` include and add no new typed edge. | Closed |
| Confirmed Persona coverage | `developer--primary-user`, `agent--technical-role`, and `givn-maintainer--owner` are named in the proposal and design; `Interface: none` is exempt from the `PERSONAS:` gate. | Closed |
| Actor and Persona distinction | Actors remain Developer and Supporting roles; Personas remain stakeholder review lenses only. | Closed |

### Persona review

| Persona | Relevance | Evidence |
|---|---|---|
| developer--primary-user | Sets the approval policy, views the embedded diff, approves or rejects, and archives declared visual changes and adopted rebuilds. | D1, D2, D5; policy, request/approve/reject, review, archive, and rebuild scenarios. |
| agent--technical-role | Follows served guidance, asks the human in the harness or ACP client, and records the answer without self-approving. | D2, D3; guidance and decision scenarios. |
| givn-maintainer--owner | Maintains policy parsing, lock freeze, digest versioning, core/ISE separation, and rebuild promotion. | D1, D3, D4; component table, unit tests, and archive/rebuild scenarios. |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 01 introduction-and-goals | `docs/arc42/01-introduction-and-goals.md` | Yes: the visual contract capability row names approval and adopted-rebuild promotion. | None |
| 02 architecture-constraints | `docs/arc42/02-architecture-constraints.md` | Yes: TC-57 and TC-58 match the policy, digest, gates, and promotion correction. | None |
| 03 context-and-scope | `docs/arc42/03-context-and-scope.md` | Yes: approval is in scope and only migration remains out of scope. | None |
| 04 solution-strategy | `docs/arc42/04-solution-strategy.md` | Yes: the strategic-choice row and paragraph match the approval and rebuild boundary. | None |
| 05 building-block-view | `docs/arc42/05-building-block-view.md` | Yes: `config::visual_approval`, `cli::visual`, and `visual::approval` match the module table. | None |
| 06 runtime-view | `docs/arc42/06-runtime-view.md` | Yes: 6.23 diagram, command table, and rebuild paragraph match request, decision, gates, resume, and promotion. | None |
| 07 deployment-view | `docs/arc42/07-deployment-view.md` | Yes: the `visual-approval` writer and approval files rows match the design. | None |
| 08 crosscutting-concepts | `docs/arc42/08-crosscutting-concepts.md` | Yes: 8.2, 8.11a, and 8.17 match the policy, lock, digest, gate, and promotion rules. | None |
| 09 architecture-decisions | `docs/arc42/09-architecture-decisions.md` and ADR files | Yes: ADR-010 and ADR-028 carry the `visual-approval` amendments. | None |
| 10 quality-requirements | `docs/arc42/10-quality-requirements.md` | Yes: QC-18 matches the approval gate and digest boundary. | None |
| 11 risks-and-technical-debt | `docs/arc42/11-risks-and-technical-debt.md` | Yes: R-179, R-180, and R-181 state the agent-mediated, digest-version 1, and interrupted-promotion limits. | None |
| 12 glossary | `docs/glossary.md` | Yes: approval policy, request, receipt, diff report, and config lock definitions are updated. | None |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches `design.md`, not placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked "No"; an omission is a finding.
- [x] Every qualified ADR candidate in `design.md` has its recorded route in `arc42.md`; the ADR-010 and ADR-028 amendments are present in chapter 09 and the ADR files; no non-qualifying decision created a new ADR.
- [x] Every actionable, unresolved downside of a new ADR is reflected in chapter 11; the amendments add the agent-mediated and digest-version 1 limits.
- [x] Every ADR candidate uses the concise qualification recorded once in `arc42.md` and names its route target; no second qualification worksheet was duplicated.
- [x] The repository already establishes all twelve chapters; this change verifies only its affected chapters.

## Design updates

Edits applied as a result of this review:

| Artifact | Change summary |
|---|---|
| `specs/verify-change/visual-approval.feature` | Added the backend-only request refusal scenario so the design's request applicability rule is pinned. |
| `specs/archive-change/archive-proof.feature` | Added the archive resume acceptance scenario alongside the missing/stale/rejected resume refusals. |
| `design.md` | Added refusal-message obligations, unified the digest input change step phrase, named exact ISE guidance phrases, and recorded the lock only fallback and effective-ISE rebuild gate detail. |

## Small technical adjustments after sign-off

A small technical detail adjustment during implementation (a changed step-definition file path, a renamed internal helper, an equivalent command flag) that leaves observable behavior, external contracts, and component interfaces unchanged is recorded directly in `design.md` and checked by the final review; it does not un-gate design-review. A substantive plan change requires design-review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified.
- [x] `givn lint --change visual-approval` exits 0 or 2 (no parse errors).
- [x] Architecture documentation (arc42) check completed above.

**DESIGN-REVIEW: PASS**
