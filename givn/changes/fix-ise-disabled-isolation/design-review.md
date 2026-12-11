# Design Review: fix-ise-disabled-isolation

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Do the delta scenarios cover exactly the proposal's solution, with nothing extra? | Closed: the four delta files cover help and instruction discovery, the three unguarded guidance passages, the design success line, old-lock dominance, drift suppression, another addon's drift, and the lock output. No out-of-scope deletion or other addon change is specified. |
| 2 | Tech choices | Is the existing Rust/clap tree the right fit, with no simpler alternative? | Closed: no dependency change. clap 4 has no remove-subcommand API, so the off root is rebuilt from its own metadata and the surviving subcommand trees; this is smaller than a second enum and leaves no reachable placeholder. |
| 3 | Missing scenarios | Are observerable behaviours from the proposal absent? | Closed after adding the off-project help, unknown-id, three-passage, old-lock, drift, other-addon-drift, lock-shape, and later-enable opt-out scenarios. |
| 4 | Testability | Can every scenario fail in RED with concrete assertions? | Closed: every Then asserts output, exit status, served text, or lock content. Strict mode is `.fail_on_skipped()`; no empty step body is planned. The single-scenario command is recorded in `design.md`. |
| 5 | Two-test-level runner coverage | Does the runner execute the retained component corpus? | Closed: `./run-tests.sh --non-e2e` executes `givn/specs/**` and the delta; `./run-tests.sh --e2e` executes the `e2e` package. The delta adds no `@e2e` scenario, so no new E2E file is required. |
| 6 | E2E fidelity | Are the interaction scope, interface type, driver, and assertion rules applied without redefinition? | Closed: the interface is the CLI process; the existing `e2e` package drives `GIVN_BIN`. The design adds no duplicate action and no repository-only assertion. |
| 7 | Interaction Coverage | Does every inventory entry touched by the change have a matrix row? | Closed: the two touched interaction entries (`request effective instructions by id`, `archive a change whose declared retained paths survive the move`) keep their existing rows and `@e2e` scenarios. No inventory entry is added or removed. |
| 8 | Risk | What is the most likely implementation failure? | The dynamic tree could remove `ise` in an on project or leave a secondary name reachable. Mitigation: the tree reads the effective manifest per process, the off root omits the command entirely, and scenarios assert the on direction, the absent `ise` help, the absent completion entry, and the former placeholder name as unrecognized. |
| 9 | Use-case and Persona context | Is use-case identity, capability ownership, Persona coverage, and reviewer relevance consistent? | Closed: serve-extended-rules, givn-workflow-enforcement, require-durable-retained-paths, and create-a-change own the behavior. developer--primary-user, agent--technical-role, and givn-maintainer--owner are the relevant review lenses; no Persona is promoted or invented. |
| 10 | Decision ledger | Does every `D<n>` resolve or carry an owner? | Closed: D1-D9 are resolved in `design.md`; no carried question exists. |
| 11 | Component interfaces and Components | Does every touched consumer use case have one Component interface and one implementing Component? | Closed: `ChangeAddonLock`, `EffectiveGuidance`, `ChangeChecks`, and `ArchiveGuard` each map to one implementing Component. The change adds no new external boundary, and no consumer imports an implementation. |
| 12 | Decision timing | Is any foundational question answered by usage, or any speculative abstraction built? | Closed: no carried or speculative decision; each D entry names its realization. |
| 13 | Ise rebuild decision | Does the rebuilding change record one three-axis decision and the enforced record? | Closed: the project configuration resolves `guidance.default_rebuild` to false, so the change is not a rebuilding change and records no `Rebuild decision` and no rebuild axis. No clean/check evidence is claimed. |
| 14 | Skip source policy | Would a skip be valid? | Closed: no skip is recorded and no rebuild decision exists. The source-maintenance batch keeps `source:` current without widening or removing a `keep:` or `e2e:` entry. |
| 15 | Rebuild evidence risk | The earlier draft recorded a working-tree rebuild but the task order is a direct implementation without a clean. | Closed: the draft contradicted the configured `default_rebuild: false`. The design now records no rebuild decision and no rebuild evidence, so no deviation remains. |
| 16 | Visual design contract | Is a screen or visual contract introduced? | Closed: `Interface: none`; the change alters CLI text only. |
| 17 | Source boundary | Does the change maintain `source:`? | Closed: `src/**` and `tests/**` already cover every touched source and test path; no new destructive root is added, no `keep:` or `e2e:` entry is removed, and no `e2e:`/`source:` overlap is introduced. |
| 18 | Deferrals and Persona review | Are mandatory checks deferred or a Persona review missing? | Closed: no deferral. The three named Personas are review lenses; `Interface: none` records no artificial `PERSONAS:` entry. |
| 19 | ADR qualification | Does a durable architectural decision need an ADR? | Closed: no new ADR qualifies. ADR-010's current amendment already owns the ISE lock behavior; the assessment routes to `AMEND_ADR: docs/arc42/adr/ADR-010-manifest-overlay.md`, and its amendment now records project-wide off dominance. |
| 20 | arc42 documentation | Does the 12-row assessment hold, and are the affected chapters updated? | Closed: chapter 03 and chapter 08 are marked Yes and are updated in place for the command surface and the lock semantics; the remaining rows are No with reasons. |
| 21 | Ubiquitous language | Does the design use glossary terms consistently? | Closed: `Ise`, `Opt-in addon`, `Change`, and `Add-on configuration lock` are already in `docs/glossary.md`; no new term is introduced. |
| 22 | Structural model | Does the change alter the model's boundaries or relationships? | Closed: no structural change. `docs/domain-model.md` needs no edit; a no-op edit would not be evidence. |

## Outcome

All plan-review branches are walked and resolved. No user question remains: the
scope and acceptance criteria were supplied by the operator, and every other
question was answerable from the repository. The design is updated for the
recorded decisions; no scenario is added with `@wip` because the delta's
scenarios are implemented in the same batch.

DESIGN-REVIEW: PASS
