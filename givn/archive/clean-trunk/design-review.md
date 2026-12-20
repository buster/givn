# Design Review: clean-trunk

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Design review log

| # | Branch | Finding / question | Outcome |
|---|---|---|---|
| 1 | Scope | Does the proposal cover the new-change gate, branch creation, archive branch gate, Git and Fossil, default-enabled posture, disabled no-change behavior, and 1.2.0 version without adding rebase or merge automation? | Closed: no change. Proposal routes create-a-change and archive-proof extensions plus initialize-project addon posture; merge remains agent-owned. |
| 2 | Tech choices | Does the plan use the simplest fit for the scenarios? | Closed: no change to the SCM seam approach. `src/clean_trunk.rs` consumes the existing `scm::Backend` seam; no new crate or VCS abstraction. |
| 3 | Missing scenarios | Are detached HEAD, existing-branch collision on both backends, dirty checkout, active change, unproven archive, no SCM, proven/legacy archives, disabled behavior, archive on default/other branch, and archive on change branch covered? | Closed: added detached-HEAD scenarios for start and archive and extended the existing-branch refusal to Git and Fossil outlines. |
| 4 | Testability | Are strict mode, concrete observable assertions, single-scenario command, and a pending-step stub pattern named? | Closed: design now names the `panic!("not implemented: <phrase>")` stub pattern and `@wip` removal in the implementation batch; strict mode and single-scenario command were already present. |
| 5 | Two-test-level runner coverage | Do both commands execute the retained component corpus and delta? | Closed: no change. `./run-tests.sh --non-e2e` runs retained `givn/specs/**` plus delta through `tests/features_runner.rs`; `./run-tests.sh --e2e` runs the standalone package. |
| 6 | E2E fidelity | Is the `@e2e` happy path driven through the real CLI on Git and Fossil, with regular refusal variants? | Closed: no change. The outline invokes `givn new branch-demo` through `GIVN_BIN`; refusal cases are regular variants, not duplicate `@e2e` actions. |
| 7 | Interaction Coverage | Does every normalized inventory entry have a matrix row? | Closed: no change. `create-a-change` start is the new `@e2e` entry; `archive-proof` and `enable-optional-addons` reuse existing actions and rows. |
| 8 | Risk | What is the most likely implementation failure? | Closed: fixture leakage into unrelated scenarios and the new default-on addon blocking this change's own archive. Mitigation recorded: shared fixtures opt out, dedicated fixtures enable, and archive runs on `givn/clean-trunk`. |
| 9 | Use-case and Persona context | Do the use cases, capability ownership, typed relationships, and Personas hold? | Closed: no change. The change extends `create-a-change`, `archive-proof`, `enable-optional-addons`, and `initialize-a-project`; existing confirmed Personas review CLI/workflow behavior. |
| 10 | Decision ledger | Does every proposal question D1-D6 resolve in the design ledger? | Closed: all D1-D6 are recorded with realized locations; no carried or unresolved decisions. |
| 11 | Component interfaces and Components | Does every touched consumer use case have a consumer-shaped Component interface and one implementing Component? | Closed: updated the component table to separate `CleanTrunkStart` (create-change), `CleanTrunkArchive` (archive-change), `ScmBranches`, and the existing `AddonRegistry` (initialize-project). |
| 12 | Decision timing | Are any foundational questions carried to usage or speculative abstractions built? | Closed: no carried questions; no speculative abstraction. |
| 13 | Ise rebuild decision | Does the change maintain `source:` and avoid an unrecorded rebuild? | Closed: no change. `src/clean_trunk.rs` is under existing `source: src/**`; `default_rebuild` is false and the change records no rebuild axes. |
| 14 | Visual design contract | Does the change record `Visual change: none` with a reason? | Closed: no change. CLI text/branch behavior only; Persona disposition recorded without a `PERSONAS:` gate entry. |
| 15 | Deferrals | Are any mandatory checks deferred without an operator decision? | Closed: none. |
| 16 | Persona review | Are relevance and evidence recorded per Persona? | Closed: no change. Developer, agent, and maintainer rows map to delta scenarios and version metadata. |
| 17 | Interface classification | Does the opposite classification change the result? | Closed: no change. The interface is CLI, not a rendered web/tui screen. |
| 18 | ADR qualification | Is ADR-082 qualified with real alternatives, durable consequence, and a named cheaper home? | Closed: added the cheaper-home rationale to `arc42.md`; ADR-082 records the default-enabled addon, SCM seam extension, and agent-owned merge tradeoffs. |
| 19 | Architecture documentation (arc42) | Does the assessment cover all 12 rows, and do affected chapters match the design without diagrams violating policy? | Closed: all 12 rows carry Yes/No with reasons; affected chapters were updated; chapter 9 links ADR-082 and chapter 11 records R-184. |
| 20 | Ubiquitous language | Are default branch, change branch, unarchived change, and clean-trunk addon recorded in the glossary and used consistently? | Closed: terms added to `docs/glossary.md` and `docs/internals-glossary.md`; specs and design use them consistently. |
| 21 | Structural model | Does `docs/domain-model.md` reflect the branch boundary and configuration boundary? | Closed: updated the Change and Project configuration responsibilities and the Change-to-SCM relationship. |

## Design updates applied

- Added detached-HEAD refusal scenarios to `specs/create-change/create-a-change.feature` and `specs/archive-change/archive-proof.feature`.
- Extended the existing-branch refusal to a Git/Fossil Scenario Outline.
- Split the Component interfaces table into consumer-shaped `CleanTrunkStart`, `CleanTrunkArchive`, `ScmBranches`, and existing `AddonRegistry` rows.
- Named the pending-step stub pattern and the self-dogfood `givn/clean-trunk` archive branch in `design.md`.
- Added the cheaper-home rationale for ADR-082 to `arc42.md`.

## Sign-off

DESIGN-REVIEW: PASS
