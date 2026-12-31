# Design Review: integrate-kokomo-discovery-flow

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Do the delta scenarios and the design cover exactly the proposal: vault-only discovery state, planning fields, four hard gates, CLI surfaces, Kokomo skill alignment, and isolation when the knowledge addon is disabled? | Closed: no change; the design maps every proposal paragraph to a module, asset, or scenario, and the out-of-scope list stays untouched |
| 2 | Tech choices | Is extending `cli::knowledge`, adding one `cli::knowledge_flow` module, and wiring three existing CLI surfaces the right fit without a new crate, addon, or configuration key? | Closed: no change; the derivation is one read-only function over local Markdown, and `src/main.rs` only adds the `knowledge status` subcommand |
| 3 | Missing scenarios | Are error paths for the new schema fields and typed list checks observable in the delta? | Finding fixed: added `A non-integer planning order is rejected` and `A story dependency list must contain wikilinks` to `check-knowledge-base.feature`; both reuse existing step bindings |
| 4 | External contracts and test doubles | Does the change introduce an external service, protocol boundary, or schema-sensitive double? | Closed: no issue found; the optional `vaultdb` CLI keeps its existing contract, and vaults are local temporary directories |
| 5 | Testability | Can every scenario fail in RED with no production code, and does the design name strict mode, concrete non-empty step bodies, and single-scenario run commands? | Closed: no change; the delta scenarios fail on the current schema, missing subcommand, missing discovery output, missing `givn new` gate, and created `kokomo/state` |
| 6 | Test-suite shape | Does the runner keep Scenario Outlines, Background, data tables, shared steps across capabilities, and strict undefined/ambiguous/pending failure, with no duplicate classic unit tests? | Closed: no change; all delta phrases bind in existing permanent step files, and no new classic unit test duplicates CLI behavior |
| 7 | Two-test-level runner coverage | Does each runner command execute the retained `givn/specs/**` corpus and the change delta at its level? | Closed: no change; `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` stay the two commands and both receive `GIVN_FEATURES` |
| 8 | E2E fidelity | Is the interface CLI, driven by the built binary, with the new capability's one `@e2e` scenario in the delta? | Closed: no change; `Discovery status reports step progress and next story from the knowledge vault` drives `givn knowledge status` through `e2e_runner.rs` and `GIVN_BIN` |
| 9 | Interaction Coverage | Does every inventory entry in `givn/specs/govern-knowledge-base/usecase.md` have a matrix row with a concrete driver? | Closed: no change; the two entries (`check-knowledge-base` and `derive-discovery-flow`) map to their `@e2e` scenarios |
| 10 | Risk | What is the most likely way this plan fails during implementation? | Closed: the derivation status rule could mark a step in progress through an open `Feedback` even when records are reviewed, and the repo's empty `kokomo/state` directory would fail the new ban; mitigated by fixing the exact observed-type rule in the design and deleting the directory in the implementation batch |
| 11 | Use-case and Persona context | Are use-case identity, capability ownership, interaction inventory, confirmed Persona lenses, and actor/persona separation consistent? | Closed: no change; `govern-knowledge-base` owns both capabilities, no Persona is invented, and the CLI text is reviewed through the existing Persona lenses |
| 12 | Decision ledger | Does every proposal `D<n>` resolve in the design's `## Decisions` ledger or carry an owner? | Closed: no change; `D1` through `D4` each appear as a `Decides D<n>` entry with the realizing location; no carried decisions remain |
| 13 | Component interfaces and Components | Does each touched consumer use case have one Component interface with exactly one implementing Component, without implementation types leaking into the interface? | Closed: `KnowledgeVaultCheck` is implemented by `cli::knowledge` and `DiscoveryFlow` by `cli::knowledge_flow`; the initial draft listed a third interface on the same derivation unit and it was removed before sign-off |
| 14 | Decision timing | Is any foundational question carried, or any speculative abstraction introduced? | Closed: no change; all four decisions are fixed in the design and the derivation has only the current consumers |
| 15 | Ise rebuild decision | Does the non-rebuild decision and the `source:` boundary hold? | Closed: no change; `guidance.default_rebuild` is `false`, the design records no rebuild axes, and `src/**` and `tests/**` already cover the new module and reused step files |
| 16 | Visual design contract | Is `Visual change: none` with a reason valid, and does the opposite interface classification hold? | Closed: no change; the project declares `cli` and `web`, the change adds CLI text and JSON only, the durable `docs/design/` structure exists, and `givn check design` passes the visual contract |
| 17 | Deferrals | Was any mandatory check deferred? | Closed: none |
| 18 | Persona review | Are the Persona lenses recorded for the CLI text and skill guidance? | Closed: no change; `developer--primary-user`, `agent--technical-role`, and `givn-maintainer--owner` are recorded as review lenses without an artificial `PERSONAS:` entry |
| 19 | ADR qualification | Does the recorded route hold against the existing ADR register? | Closed: no change; `arc42.md` records `AMEND_ADR` to ADR-083 with the three qualification answers and the existing-decision search |
| 20 | Architecture documentation (arc42) | Are all 12 rows complete with reasons, and do the affected chapters match `design.md`? | Closed after updates; rows 02, 03, 05, 06, 08, and 09 are updated; chapter 03 now carries the `Bounded contexts` section required in knowledge-base mode and passes `givn knowledge check` |
| 21 | Ubiquitous language | Are the new technical terms consistent with the vault conventions and existing vocabulary? | Closed: no change; planning field names and discovery-state vocabulary are technical vault-contract terms documented once in the conventions and design, and no domain `Term` record is invented |
| 22 | Structural model | Does the design assess structural impact and keep the vault authoritative? | Closed: no change; the schema, conventions, templates, and embedded project copies are updated together, and `CHG-002` stays the change index record |

## ARC42 Conformance

- [x] `arc42.md` contains the full 12-row assessment with explicit Yes/No and reasons.
- [x] Affected chapters (`02`, `03`, `05`, `06`, `08`, `09` register) match `design.md`.
- [x] No ASCII-art diagrams; Mermaid remains the only diagram form.
- [x] ADR-083 is amended as one record; the chapter-09 register and `adr/README.md` carry the amendment link.
- [x] No actionable unresolved downside requires a chapter-11 entry; the vault-only state tradeoff is recorded with ADR-083 and mitigated by draft records and open Feedback.

ARC42 CONFORMANCE: CLEAN

## Design updates

| Artifact | Change summary |
|---|---|
| `design.md` | Added the decisions ledger (D1 to D4), the discovery state model, the four hard gates, the CLI integration, the component table, and the coverage boundaries; removed a duplicate Component interface row |
| `docs/arc42/02-architecture-constraints.md` | Extended TC-60 context and added TC-61 for the discovery state, planning fields, hard gates, and state-directory ban |
| `docs/arc42/03-context-and-scope.md` | Extended the CLI interface row and scope; added the `Bounded contexts` section with the BC table, Mermaid context map, and record links |
| `docs/arc42/05-building-block-view.md` | Added the `cli::knowledge_flow` node and row; updated `cli::knowledge` and `cli::new` |
| `docs/arc42/06-runtime-view.md` | Added the `givn new` vault-gate step, the knowledge-mode instructions/status notes, and section 6.26 with the discovery flow |
| `docs/arc42/08-crosscutting-concepts.md` | Extended section 8.32 with planning fields, hard gates, and discovery derivation |
| `docs/arc42/09-architecture-decisions.md`, `docs/arc42/adr/README.md`, `docs/arc42/adr/ADR-083-knowledge-vault-contract.md` | Recorded the `AMEND_ADR` amendment of ADR-083 |
| `specs/govern-knowledge-base/check-knowledge-base.feature` | Added two malformed-shape scenarios for non-integer order and non-wikilink `depends_on` |

## Small technical adjustments after sign-off

- None at sign-off.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated for the missing schema boundary scenarios.
- [x] `givn lint --change integrate-kokomo-discovery-flow` exits 2 (WIP scenarios only, no parse errors).
- [x] `givn check design --change integrate-kokomo-discovery-flow` exits 0.
- [x] Architecture documentation (arc42) check completed above.

DESIGN-REVIEW: PASS
