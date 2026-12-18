Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

# Design Review: migrate-visual-contract

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Do the delta specs cover exactly the proposal's solution, with nothing extra? | Closed: the delta covers the version-triggered prepared migration change, strong hint, idempotence and existing-change preservation, the honest scaffold, release migration precedence, declared-project upgrade advisories, legacy-path refusal across lint/design/review/archive/status/guidance/init, migration as a normal visual change with no baseline import, `none`/`cli` migrations, and the Givn self-migration. No import command, design-content invention, or legacy acceptance remains. |
| 2 | Tech choices | Is the existing Rust tree, locked dependencies, and CLI surface the right fit with no simpler alternative? | Closed: no new crate or runtime dependency. `cargo nextest`/`cargo test`, cucumber 0.23.0, existing `serde_yaml_ng`/`serde_json`, and the locked Playwright 1.64.1 browser tier are sufficient. The prepared change reuses the lock writer, SCM backend, embedded-assets boundary, and existing visual Components; one new visual metadata component and one CLI preparation component keep the responsibilities separate. |
| 3 | Missing scenarios | Are observable behaviours implied by the proposal absent from the spec? | Closed after review: added `Malformed visual migration metadata is refused without overwriting it` and `A historical legacy archive stays readable`, covering malformed metadata handling and read-only historical archive accessibility named in the design. Every refusal path and accepted migration path now has a scenario. |
| 4 | Testability | Can every scenario fail in RED with concrete assertions? | Closed: every Then asserts an exit status, a named stdout or stderr substring, a JSON/YAML field, file bytes, or an archive/canonical directory state. The design names the strict-mode mechanism, `unimplemented!("TODO")` stub, and single-scenario command. |
| 5 | Two-test-level runner coverage | Does each runner execute the retained component corpus and the delta? | Closed: `./run-tests.sh --non-e2e` runs `givn/specs/**` and the change delta through `tests/features_runner.rs`; `./run-tests.sh --e2e` runs the standalone `e2e` package through `GIVN_BIN`. The design names both commands and the single-scenario invocation. |
| 6 | E2E fidelity | Are interaction scope, interface type, driver, and primary assertions applied without redefinition? | Closed: the new migration action and the upgrade action drive the compiled `givn` binary in temporary project roots; the self-migration browser scenarios drive the real HTML report through the locked Playwright driver and assert rendered browser state before recording references. No HTTP/fetch substitute is used for a browser UI, and no second `@e2e` scenario is added for the same `givn upgrade` action. |
| 7 | Interaction Coverage | Does every inventory entry in the owning use-case documents appear as a matrix row? | Closed: every touched inventory entry is listed in the Interaction Coverage Matrix, including the new `visual-contract-migration` row, the updated `visual-review-gate` E2E title, the modified upgrade action with its variants, and the self-migration browser scenarios. |
| 8 | Risk | What is the most likely way this plan fails during implementation? | The self-migration browser evidence could write to the wrong change path, or the legacy refusal could diverge across lint/design/review/archive. Mitigation: one shared refusal message constant and gate helper; one state-to-anchor map and `GIVN_FEATURES`-derived evidence root; `target/visual-evidence` fallback; tests cover fresh archive, resume, status, and browser promotion. |
| 9 | Use-case and Persona context | Are use-case identity, contract, capability ownership, typed relationships, and Persona coverage consistent? | Closed: `migrate-visual-contract` owns `visual-contract-migration` as NEW; `upgrade-a-project`, `declare-user-interfaces`, `create-change`, `verify-change`, `archive-change`, `initialize-project`, and `inspect-development-history` extend existing capabilities; existing Includes/Extends stay intact. Confirmed Personas are review lenses; the declared web contract names the Persona lenses and the final review records `PERSONAS:`. |
| 10 | Decision ledger | Does every proposal question ID resolve or carry an explicit owner? | Closed: D1 resolves upgrade preparation, D2 legacy rejection, D3 normal migration/no baseline import, D4 version trigger and release precedence, D5 declared-project upgrade behavior, D6 `none`/`cli`, and D7 Givn self-migration. All are answered with no carried or unresolved item. |
| 11 | Component interfaces and Components | Does every touched consumer use case have one consumer-shaped Component interface and one implementing Component? | Closed: `VisualMigrationChange`, `VisualMigrationPreparation`, `UserInterfaceDeclaration`, `VisualDesignContract`, `VisualReviewGate`, `ScreenReferencePromotion`, `VisualRetention`, and `ProjectInitialization` each own one responsibility and one implementing file. The upgrade orchestration is the composition root; internal helpers stay private. |
| 12 | Decision timing | Is any foundational question carried or speculative abstraction built? | Closed: no question is carried. The metadata schema, components, and evidence resolver are current requirements; no speculative migration plugin or generic import framework is designed. |
| 13 | Ise rebuild decision | Does the change record a rebuild decision when it rebuilds? | Closed: this change does not rebuild. `guidance.default_rebuild` is false and no `Ise rebuild decision`, axis, or `Rebuild execution` is recorded. |
| 14 | Source boundary | Is `source:` current and are `keep:` and `e2e:` intact? | Closed: new code lives under `src/**` and `tests/**`, browser steps under `e2e/`; `source: ["src/**", "tests/**"]` already covers it, `e2e: ["e2e"]` is disjoint, and the self-migration adds `docs/design/**` to `keep:` without removing an entry. |
| 15 | Visual design contract | Does the change itself introduce or visibly change a screen? | Closed: the feature adds no new rendered screen; the self-migration establishes the declared web contract for the existing development report. `design.md` records `Interface: web` and the ten `development-report` states with the default web capture sizes; the Playwright driver covers the browser boundary. |
| 16 | Deferrals and Persona review | Are mandatory checks deferred or a Persona review missing? | Closed: no deferral or operator decision is needed. Confirmed Personas are listed as review lenses, and the declared web change requires a confirmed Persona in the final review. |
| 17 | Interface classification | Does the opposite interface classification hold? | Closed: the development report renders HTML/CSS/JS, so the self-migration is Web UI and uses the Playwright driver. The CLI surfaces remain CLI boundaries. The declared `none`/`cli` migration paths keep their documented exemptions/transcript contract. |
| 18 | ADR qualification | Does the version boundary, metadata, legacy refusal, and release precedence qualify for an ADR action? | Closed: the change amends ADR-010 (configuration, lock, legacy refusal, declared-project upgrade advisory), ADR-023 (versioned upgrade and prepared visual migration), and ADR-028 (mandatory legacy-refusal member). `arc42.md` records the qualification and targets; no new ADR is created. |
| 19 | arc42 documentation | Does the 12-row assessment hold and are affected chapters updated? | Closed: `arc42.md` has all 12 rows with explicit Yes/No and reasons. Chapters 01-11 were updated where marked Yes, chapter 12 links the updated glossary, the runtime diagrams remain Mermaid, and `docs/domain-model.md`, `docs/glossary.md`, and `docs/internals-glossary.md` match. |
| 20 | Ubiquitous language | Does the design use the glossary terms consistently? | Closed: `docs/glossary.md` gains `Visual migration change`; `docs/internals-glossary.md` records `visual-migration.yaml`; the design uses `Visual migration change`, `Screen reference`, `Screen description`, `Visual Design Contract`, `Visual approval receipt`, and `User interface` consistently and avoids the banned standalone `capture` term. |
| 21 | Structural model | Does the change alter the domain model's boundaries or relationships? | Closed: the Project configuration aggregate records the 1.1.0 cutover and upgrade-owned prepared change; the Change aggregate keeps the prepared change as a normal change with its config lock and upgrade metadata. No new aggregate or bounded context is invented. |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Upgrade orchestration | `src/cli/upgrade.rs` already resolves pending release migration first, then release catalog routes, then the managed upgrade. `src/cli/migration.rs` owns `migration.yaml`, `aggregate_migration_id`, locking, and failure reporting. Visual preparation fits after the release checks on the managed path with a separate `visual-migration.yaml` and `migrate-visual-contract-1-1-0` id, reusing the SCM backend, lock writer, and staging/rename pattern. |
| Version source | `Cargo.toml` is `1.0.0`, `env!("CARGO_PKG_VERSION")` supplies the upgrade target and `givn init` config version, and `src/cli/migration.rs` already parses semver-like versions. Bumping `Cargo.toml` to `1.1.0` and comparing the active marker against `1.1.0` gives the required target and trigger. |
| Legacy acceptance points | `src/visual/legacy.rs` owns the legacy parser/review/advisory; `src/integrity_hook.rs` dispatches to it for undeclared projects; `src/cli/lint/mod.rs` emits advisory findings; `src/cli/check.rs` emits migration advisories; `src/cli/archive.rs` skips legacy in the promotion plan. Replacing these with one shared refusal constant and deleting `legacy.rs` cleanly removes acceptance. |
| Guidance branches | `assets/instructions/{design,design-review,steps,specs,review}.md` and `assets/templates/{design,review}.md` use `{{#if user_interfaces.declared}}...{{else}}...{{/if}}`. `src/cli/instructions.rs` resolves `instruction_declared` and `src/skills/render.rs` owns the condition. Removing the condition and branches leaves one declared form; `instructions.rs` can prepend the refusal notice when undeclared. |
| Browser evidence | `e2e/tests/harness/browser.rs` hardcodes `CHANGE_DIR = "givn/changes/development-timeline"` and the legacy `evidence/visual/<scenario-slug>/` layout; `e2e/tests/steps/visual_reference_step_e2e_steps.rs` already exists for the visual-reference capability. Replacing the hardcoded resolver with `GIVN_FEATURES`-derived change resolution and a generic `record visual reference` binding matches the existing `terminal_evidence.rs` pattern. |
| Test fixtures | `tests/steps/visual_contract_support.rs` already builds declared projects, tokens, screen descriptions, canonical references, evidence, and review fixtures; `e2e/tests/steps/visual_contract_support.rs` mirrors them. The update scenarios extend these helpers and add upgrade migration fixtures in `tests/steps/run_upgrade_steps.rs`. |

## Open questions

None. The binding user decisions and the repository architecture settle every
decision; no user confirmation is required by this self-review.

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `migrate-visual-contract` owns new `visual-contract-migration`; `upgrade-a-project` owns extended `apply-a-managed-upgrade`; `declare-user-interfaces`, `create-change`, `verify-change`, `archive-change`, `initialize-project`, and `inspect-development-history` own their extended capabilities. | Closed |
| Typed Includes / Extends relationships | Existing Includes and Extends edges are preserved; no new typed edge is added. | Closed |
| Confirmed Persona coverage | `developer--primary-user`, `givn-maintainer--owner`, and `agent--technical-role` are named; the self-migration's web contract records the confirmed Persona review. | Closed |
| Actor and Persona distinction | Actors remain Developer / Supporting roles; Personas remain stakeholder review lenses only. | Closed |

### Persona review

| Persona | Relevance | Evidence |
|---|---|---|
| developer--primary-user | Receives the upgrade hint, completes or abandons the migration, and reviews the migrated development report. | D1, D3, D7; upgrade, migration, and archive scenarios. |
| agent--technical-role | Uses declared-only guidance, derives project-specific migration tasks, and records reference steps. | D2, D3; guidance, honesty, and migration scenarios. |
| givn-maintainer--owner | Maintains the 1.1.0 boundary, metadata separation, legacy removal, self-migration, and normal promotion. | D1, D2, D4, D7; component table and architecture constraints. |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 01 introduction-and-goals | `docs/arc42/01-introduction-and-goals.md` | Yes: the visual interface contract row records the 1.1.0 prepared migration and legacy rejection. | None |
| 02 architecture-constraints | `docs/arc42/02-architecture-constraints.md` | Yes: TC-56, TC-57, and TC-58 match the trigger, refusal, and approval rules. | None |
| 03 context-and-scope | `docs/arc42/03-context-and-scope.md` | Yes: configuration row and scope bullet record the cutover. | None |
| 04 solution-strategy | `docs/arc42/04-solution-strategy.md` | Yes: strategy row and paragraph record normal migration and legacy rejection. | None |
| 05 building-block-view | `docs/arc42/05-building-block-view.md` | Yes: `cli::visual_migration` and `visual::migration` match the module table. | None |
| 06 runtime-view | `docs/arc42/06-runtime-view.md` | Yes: 6.6, 6.23, and 6.24 match the refusal and upgrade preparation flows. | None |
| 07 deployment-view | `docs/arc42/07-deployment-view.md` | Yes: version, prepared metadata, and 7.5 match the design. | None |
| 08 crosscutting-concepts | `docs/arc42/08-crosscutting-concepts.md` | Yes: 8.11a, 8.17, and the declaration/evidence/legacy paragraphs match. | None |
| 09 architecture-decisions | `docs/arc42/09-architecture-decisions.md` and ADR files | Yes: ADR-010, ADR-023, and ADR-028 carry the amendments. | None |
| 10 quality-requirements | `docs/arc42/10-quality-requirements.md` | Yes: QC-17/QC-18 updated and QC-19 added. | None |
| 11 risks-and-technical-debt | `docs/arc42/11-risks-and-technical-debt.md` | Yes: R-146-R-148 updated and R-182-R-183 added. | None |
| 12 glossary | `docs/glossary.md` | Yes: `Visual migration change` added; domain model and internals glossary updated; chapter 12 links the glossary. | None |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches `design.md`, not placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked "No"; an omission is a finding.
- [x] Every qualified ADR candidate in `design.md` has its recorded route in `arc42.md`; the ADR-010, ADR-023, and ADR-028 amendments are present in chapter 09 and the ADR files; no non-qualifying decision created a new ADR.
- [x] Every actionable, unresolved downside of a new ADR is reflected in chapter 11; the amendments add the ignored-migration, precedence, and self-migration evidence risks.
- [x] Every ADR candidate uses the concise qualification recorded once in `arc42.md` and names its route target; no second qualification worksheet was duplicated.
- [x] The repository already establishes all twelve chapters; this change verifies only its affected chapters.

## Design updates

Edits applied as a result of this review:

| Artifact | Change summary |
|---|---|
| `specs/upgrade-a-project/apply-a-managed-upgrade.feature` | Added the malformed visual migration metadata refusal scenario. |
| `specs/archive-change/screen-reference-promotion.feature` | Added the historical legacy archive readability scenario. |
| `design.md` | Recorded the single shared refusal message, the self-migration state-to-anchor resolution, the release precedence boundary, and the prepared-change partial failure state. |

## Small technical adjustments after sign-off

A small technical detail adjustment during implementation (a changed
step-definition file path, a renamed internal helper, an equivalent command
flag) that leaves observable behavior, external contracts, and component
interfaces unchanged is recorded directly in `design.md` and checked by the
final review; it does not un-gate design-review. A substantive plan change
requires design-review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified.
- [x] `givn lint --change migrate-visual-contract` exits 0 or 2 (no parse errors).
- [x] Architecture documentation (arc42) check completed above.

**DESIGN-REVIEW: PASS**
