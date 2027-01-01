# Design Review: rename-knowledge-addon-to-kokomo

Review kind: self-review
Author: agent
Reviewer context: agent

## Design review log

No plan-review question required user input: every branch below was walked
against the change artifacts and the existing codebase, and every finding is
recorded in the branch table and the exploration table. The proposal declares
no open questions, so no per-question decision block is needed.

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Does the delta spec contain exactly the proposal's behavior, with unambiguous completion? | closed — no issue found |
| 2 | Tech choices | Is a `src/kokomo/` module move the right fit, or is a simpler plan possible? | closed — no issue found |
| 3 | Missing scenarios | Are any proposal-implied observable behaviors missing from the spec? | closed — no issue found |
| 4 | External contracts and test doubles | Are the two touched boundaries schema-faithful, with adversarial coverage? | closed — no issue found |
| 5 | Testability | Can every scenario fail in RED without production code; are strict mode, stub, and single-scenario commands named? | closed — no issue found |
| 6 | Test-suite shape | Are outlines, background, tables, shared steps, and strict failure available; are classic tests justified? | closed — no issue found |
| 7 | Two-test-level runner coverage | Do both runner commands execute the retained component corpus and the delta? | closed — no issue found |
| 8 | E2E fidelity | Is the canonical specs policy applied without redefinition? | closed — no issue found |
| 9 | Interaction Coverage | Does every inventory entry have a matrix row and a matching `@e2e` scenario? | closed — no issue found |
| 10 | Risk | What is the most likely implementation failure and its mitigation? | closed — mitigation recorded |
| 11 | Use-case and Persona context | Is capability ownership, typed relationship, and Persona coverage honest? | closed — no issue found |
| 12 | Decision ledger | Does every proposal question `D<n>` resolve or carry a named owner? | closed — no `D<n>` exists |
| 13 | Component interfaces and Components | Is a Component interface required, or does KISS precedence apply? | closed — one `Kokomo` interface recorded |
| 14 | Decision timing | Any foundational question left to usage, or any carried question missing default/trigger/cost/owner? | closed — one carried decision with all four fields |
| 15 | Ise rebuild decision | Does the change rebuild, and is `source:` current? | closed — no rebuild, no `source:` change |
| 16 | Visual design contract | Is the declared contract form valid and is the interface classification sound? | closed — no issue found |
| 17 | Deferrals | Is any mandatory check deferred? | closed — none deferred |
| 18 | Persona review | Is a Persona required or relevant? | closed — `Visual change: none`, no Persona gate |
| 19 | Interface classification | Could the opposite (browser) classification hold? | closed — no browser surface |
| 20 | ADR qualification | Does the decision qualify and what is the existing-decision route? | closed — `AMEND_ADR` to ADR-083 and ADR-084 |
| 21 | Architecture documentation (arc42) | Does `arc42.md` record all 12 rows and do the Yes chapters match `design.md`? | closed — no issue found |
| 22 | Ubiquitous language | Is any new term introduced or reused inconsistently? | closed — no new term |
| 23 | Structural model | Does `docs/domain-model.md` need a structural change? | closed — no issue found |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Scope | The eight delta feature files carry 61 live scenarios plus six `@givn.removed` merge records: 3 `enable-optional-addons`, 1 `@e2e` `initialize-a-project`, 28 `@e2e`-free `check-knowledge-base` plus its `@e2e` scenario, 5 `@e2e`-free `derive-discovery-flow` plus its `@e2e` scenario, 3 `instruction-integrity`, 2 `check-specification-health`, 2 `visual-review-gate`, and 15 `measure-scenario-coverage`. Every proposal statement maps to at least one of them: the retired key refusal, the fresh-init posture, the scaffold, the two CLI verbs and the hidden command surface, the refused `sync`, the instruction and skill ids with the retirement of `givn-knowledge`, the 42 conditionals, and the `--knowledge` gate. The out-of-scope list (no standalone binary, no vault move, no flag rename, no alias, no rename refusal for `givn instructions knowledge`, no change to vault wording) is respected: no scenario asks for behaviour the design adds. |
| Tech choices | The addon rename needs one module move and one gate, not new infrastructure: `src/cli/knowledge.rs` (4394 lines) and `src/cli/knowledge_flow.rs` (960 lines) already contain all vault behaviour and only four `cli::addons` functions touch the vault on disk (`:244-346`). Making the asset directory and both asset files follow the id keeps the embedded path list a rename rather than a second name. A separate `crates/kokomo` workspace member or a CLI feature flag would add build structure for no observable behaviour; the design rejects both, matching the proposal's out-of-scope item. |
| Missing scenarios | The proposal's remaining statements are already observable through existing permanent scenarios: the opt-in default and the `--no-addons` posture are covered by `givn/specs/initialize-project/enable-optional-addons.feature`, the skill-set restoration by `givn/specs/fragments/instruction-integrity.feature`, and the retirement reconciliation by the permanent `givn-explore`/`givn-dev-principles` scenarios. The three checks that the renamed identifiers could break are all pinned by delta scenarios: the hidden command tree, the refused `sync`, and the retired key refusal. |
| External contracts and test doubles | No new external service or protocol appears. Two existing boundaries are touched and both keep their contract: the `knowledge/` vault (`assets/addons/kokomo/vaultdb-schema.yaml` plus `vaultdb-core` in `Cargo.lock`) and the process' own clap tree (`clap` 4.6.7, read from `Cargo.lock`). `design.md` names the authoritative contract source for each, records that no field, folder, or relation changes, and lists the adversarial cases: stale `addons.knowledge`, an untouched project, both addons disabled, a target that already carries `givn-knowledge`, and `givn kokomo sync`. Both doubles are absent: the vault fixture is real markdown on disk read by the real checker, and the command tree is asserted through the real built binary. |
| Testability | Every delta scenario fails in RED without production code: the renamed `Given` phrases (`a kokomo-enabled project with a valid knowledge vault`, `the project has a valid knowledge vault with the kokomo addon enabled`, `a Givn project with the kokomo addon enabled and every agent target selected`) are unbound until the step edits land, and the new `@then` phrases (`every selected target holds the kokomo skill …`, `no selected target holds the kokomo skill …`) are unbound too. `When the user runs \`givn kokomo check\`` is already bound (`tests/steps/mod.rs:632`), so those scenarios fail on `givn` returning `unrecognized subcommand` until the command exists. Assertions are concrete: stderr substrings (`unrecognized subcommand 'kokomo'`, `kokomo addon is disabled`, `retired addon setting 'addons.knowledge'`), stdout substrings (`knowledge base valid`, `process-modelling`, `ST-001`, `FB-001`), file and directory presence, and addon-key equality. Strict mode is named: `.fail_on_skipped()` at `tests/features_runner.rs:58` with the exit rule at `:78-80`, `.fail_on_skipped()` at `e2e/tests/e2e_runner.rs:47` with the exit rule at `:68-70`; the stub is `todo!()`/`unimplemented!()`; single-scenario commands are named under Step Definitions. |
| Test-suite shape | Both runners are cucumber-rs and already support `Scenario Outline` with `Examples` (the `measure-scenario-coverage` record table), `Background:`, data tables, shared step modules (`tests/steps/mod.rs`, `e2e/tests/steps/mod.rs`), and strict undefined/ambiguous/pending failure. No new step file is created: every new phrase edits a durable binding in the file that already owns the capability. No classic unit test is added; the existing ones are only updated, because every renamed behaviour is reachable through the CLI. `design.md` states that reason. |
| Two-test-level runner coverage | `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` both take `GIVN_FEATURES`, so the same selected corpus (retained `givn/specs` or the change's `specs`) feeds both levels. No `source:` root is replaced; the retained component corpus keeps its runner. |
| E2E fidelity | The three `@e2e` scenarios each cover one distinct consumer action: `givn init` in a real PTY with target selection, `givn kokomo check`, and `givn kokomo status`. All three are driven through the real built binary (`GIVN_BIN`) and assert the real interface output plus files written in the temporary project root. No HTTP client, browser driver, or library call is introduced; the canonical specs policy is applied unchanged. |
| Interaction Coverage | The three owning use-case documents carry exactly these inventory entries: `check-knowledge-base` / validate the shared knowledge vault, `derive-discovery-flow` / inspect Kokomo discovery progress from the knowledge vault (`givn/specs/govern-knowledge-base/usecase.md`), and `initialize-a-project` / select agent targets in the interactive terminal (`givn/specs/initialize-project/usecase.md`). `design.md` has one matrix row per entry with the exact `@e2e` scenario title and a CLI driving mechanism. |
| Risk | The most likely failure is a missed reference to the old id in a fixture or asset, which shows up as a green build with one stale name. The `design.md` inventory names every site: 47 `"knowledge"` literals across 11 `src/` files, 42 `{{#if addons.knowledge}}` lines in 16 asset files, 3 `givn instructions knowledge` directions, five test files, and fifteen documentation files under `docs/`. Mitigation: the rename is split into four batches whose first batch is the registry plus config key, so the compiler and the permanent suite surface every remaining site before the later batches build on it. A second likely failure is the double `without_subcommand` call losing root metadata; the existing unit test at `src/main.rs:851-862` plus the new hidden-command scenario pin it. |
| Use-case and Persona context | The proposal routes seven capabilities, all `EXTEND` of existing ones; each owning `usecase.md` is named in `design.md`'s traceability table and none of the use-case contracts changes (the rename edits identifiers inside existing rules, not the rules). No Persona is confirmed (`proposal.md`: none) and the change has no rendered interface; the actors are the developer running CLI commands, distinct from Personas. |
| Decision ledger | `proposal.md` records "Open Questions: None", so there is no `D<n>` to resolve or carry. `design.md` records that fact, records no Ise rebuild decision (`guidance.default_rebuild` is false), records no `source:` change (`src/**` and `tests/**` already cover the moves), and carries one non-`D` decision (the coverage JSON `knowledge` key) with its default, trigger, switching cost, and owner. |
| Component interfaces and Components | One Component interface is recorded because the change creates a named boundary with consumers outside it: `Kokomo`, implemented by `src/kokomo/`, consumed by `src/main.rs`, `cli::check`, `cli::archive`, `cli::new`, `cli::status`, `cli::instructions`, `cli::addons`, `cli::lint`, `visual::review`, and `skills::targets`. It owns one responsibility (the vault contract, its validation, the discovery-state derivation, and the vault scaffold) and no external adapter. The façade is consumer-shaped: `check`/`status`/`validate_vault`/`persona_ids`/`discovery_state`/`scaffold_vault`/`sync_suite`/`refresh_contract_assets` plus the re-exported discovery types and folder/template lists, and no caller imports `kokomo::check`, `kokomo::flow`, or `kokomo::vault` directly. Two units explicitly stay outside the boundary with a stated reason: `cli::addon_report::observe_knowledge` consumes the report's `Observed` type, and `skills::targets::sync_kokomo_skills` writes agent targets (ADR-013). Split trigger recorded: a standalone Kokomo binary, or `check` and `flow` gaining separate owners. |
| Decision timing | The one carried decision is not needed by any scenario, so carrying it is correct; every scenario-dependent question (the CLI verb names, the hidden-command mechanism, the retirement path, the asset naming, the façade shape) is answered now in `design.md`. No speculative abstraction is introduced. |
| Ise rebuild decision | `guidance.default_rebuild` is false and the change records no rebuild; no axis lines are declared and the design contains no `Rebuild scope:`/`Rebuild access:`/`Rebuild outcome:` line, so `design_records_rebuild` stays false. `givn/ise.yaml` `source:` already covers `src/**` and `tests/**`, which include the moved modules and the edited step files; the new `src/kokomo/` directory sits inside `src/**`, and `assets/` stays outside both `source:` and `e2e:`. |
| Visual design contract | `design.md` records `Visual change: none` with a non-empty reason. The durable visual structure exists in this checkout (`docs/design/tokens.json`, `docs/design/design-system.md`, `docs/design/screens/development-report.md`, and visual reference steps in `givn/specs/`), so `durable_structure_exists` holds and the declared form validates. The change is not an ISE rebuild, so `Visual change: none` is not refused. |
| Interface classification | No HTML, CSS, or JavaScript is rendered: the observable output is CLI text, config YAML, and Markdown guidance. The `web` classification does not hold, so no browser driver is required and the `web` half of the declared `user-interfaces` is not exercised. |
| ADR qualification | `arc42.md` records the qualification once in its Notes block: architectural commitment (one named boundary owning the vault contract, check, derivation, and scaffold, and one addon id naming the key, command, instruction, and skill), real alternatives (keep the `knowledge` id and rename only the command; rename the id without moving the code; rename and group behind one `src/kokomo/` façade), durable consequence (reversal spans the registry, manifest key, retired-key refusal, command tree gate, instruction id, addon skill, 42 conditionals, coverage gate, and every project's config), existing-decision search finding ADR-083 (vault contract, `addons.knowledge`, `cli::knowledge_flow`) and ADR-084 (coverage gate message), and route `AMEND_ADR` to both. Both amendments are applied in the ADR files and the chapter-09 register; no new ADR is created. |
| Architecture documentation (arc42) | `arc42.md` walks all 12 rows with an explicit Yes/No and a reason on every row. Chapters 02, 03, 05, 06, 08, 09, 10, and 11 are updated to match `design.md` and none is byte-identical to its embedded template; chapters 01, 04, 07, and 12 are marked No and touched nowhere. The amended ADRs' actionable downside is recorded as R-190 in chapter 11. |
| Ubiquitous language | No new domain term. `knowledge` keeps its documented meaning (the `knowledge/` vault, the `--knowledge` selector, the `knowledge` coverage-report object), and `kokomo` names the addon, its command, its instruction, and its skill. Both words already exist in `docs/internals-glossary.md` and `docs/reference.md`; the rename removes the third, ambiguous meaning that `knowledge` carried. |
| Structural model | `docs/domain-model.md` models the Project configuration record with addon flags and each addon's declared materialization; the rename changes a flag name inside that record, not an aggregate, invariant, or relationship, so no structural edit is made. |

## Open questions

None.

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | Seven capabilities are `EXTEND`ed under three use cases plus the `fragments` support fragment; each delta feature sits under its owning `specs/<usecase-id>/` directory and `design.md` names the owning contract per cluster | resolved by exploration |
| Typed Includes / Extends relationships | No new use case and no new capability is created; `initialize-project` includes the `support` fragment, `govern-knowledge-base` includes none, and both relationships stay as they are | resolved by exploration |
| Confirmed Persona coverage | `proposal.md` records `Confirmed Personas: none`; no rendered interface exists, so no Persona review gate applies | resolved by exploration |
| Actor and Persona distinction | Gherkin actors are the developer and the consumer running CLI commands; the fixture records `owner: kokomo` in vault frontmatter, which is a record owner, not a Gherkin actor or a Persona biography | resolved by exploration |

### Persona review

`Visual change: none` — no rendered screen is introduced or changed; the CLI
text output, the configuration key, and the generated Markdown guidance are
not a declared visual contract, so no `PERSONAS:` entry is recorded.

| Persona | Relevance | Evidence |
|---|---|---|
| none confirmed | No rendered interface; CLI identifiers and configuration keys only | `proposal.md` Use-Case Context; `design.md` Visual Design Contract |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 02 architecture-constraints | `docs/arc42/02-architecture-constraints.md` | Yes: TC-60 to TC-63 name the `kokomo` addon, `givn kokomo check`, `src/kokomo/check.rs`, `src/kokomo/flow.rs`, and `assets/addons/kokomo/` | none |
| 03 context-and-scope | `docs/arc42/03-context-and-scope.md` | Yes: the CLI row names `givn kokomo check\|status`, the hidden command surface, the `--knowledge` refusal naming the `kokomo` addon, and the `kokomo` addon state | none |
| 05 building-block-view | `docs/arc42/05-building-block-view.md` | Yes: the diagram and the building-block table replace `cli::knowledge`/`cli::knowledge_flow` with `kokomo::check`, `kokomo::flow`, and `kokomo::vault` behind the façade | none |
| 06 runtime-view | `docs/arc42/06-runtime-view.md` | Yes: 6.26 names `kokomo::flow`, `givn kokomo check\|status`, the hidden command rule, and the library guard; 6.27 names `coverage::knowledge::resolve` | none |
| 08 crosscutting-concepts | `docs/arc42/08-crosscutting-concepts.md` | Yes: §8.32 names the `kokomo` addon, `assets/addons/kokomo/`, the `src/kokomo/` boundary, the retirement of `givn-knowledge`, the refused `addons.knowledge` key, and the `--knowledge` gate | none |
| 09 architecture-decisions | `docs/arc42/09-architecture-decisions.md`, `docs/arc42/adr/ADR-083-knowledge-vault-contract.md`, `docs/arc42/adr/ADR-084-vaultdb-core-knowledge-graph.md` | Yes: both register rows and both amendment sections match the design; the chapter lists the amendment | none |
| 10 quality-requirements | `docs/arc42/10-quality-requirements.md` | Yes: QC-23 names the `kokomo` addon state and the refusal naming the disabled `kokomo` addon | none |
| 11 risks-and-technical-debt | `docs/arc42/11-risks-and-technical-debt.md` | Yes: R-187 names `givn kokomo check`, and R-190 records the stale-key and stale-skill downside with its remediation | none |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no
      "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches design.md, not
      placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked
      "No"; an omission is a finding.
- [x] Every qualified ADR candidate in design.md has a corresponding MADR entry
      in chapter 09; non-qualifying decisions name exactly one canonical target.
- [x] Every actionable, unresolved MADR downside has a counterpart entry in
      chapter 11 (risks-and-technical-debt).
- [x] Every ADR candidate uses the concise qualification recorded once in the
      change assessment and names its route-specific target; `Must be shared`
      is supporting evidence only. The ADR and this review do not repeat the
      assessment as another qualification worksheet.
- [x] The first change that introduces arc42 established all twelve chapters;
      this change checks only its affected chapters.

## Design updates

No design changes were required by this review; the plan stands as written in
`design.md`.

| Artifact | Change summary |
|---|---|
| none | no design or spec update needed |

## Small technical adjustments after sign-off

None yet. During implementation, a small technical detail adjustment (a changed
step-definition file path, a renamed internal helper, an equivalent command
flag) is recorded directly in `design.md` and checked by the final review; a
substantive plan change requires design-review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified.
- [x] `givn lint --change rename-knowledge-addon-to-kokomo` exits 0 or 2 (no parse errors).
- [x] Architecture documentation (arc42) check completed above (or marked
      N/A because the addon is not enabled) — never left blank.

**DESIGN-REVIEW: PASS**
