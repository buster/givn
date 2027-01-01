# 4. Solution Strategy

Current implementation strategy. Decision rationale lives in the
[ADR register](adr/README.md); mechanics live in
[chapter 8](08-crosscutting-concepts.md).

## 4.1 Strategic Choices

| Decision | Why | ADR |
|---|---|---|
| Rust CLI, one feature-free binary, embedded defaults | No runtime prerequisite; installability is the product boundary. | ADR-002, ADR-004, ADR-069 |
| Facet cascade and manifest overlay | A project changes templates, instructions, and graph nodes without forking. | ADR-005, ADR-010 |
| `.feature` is the specification; `@givn.*` deltas merge on archive | One executable source of truth, no parallel spec format. | ADR-011, ADR-020 |
| Filesystem-derived lifecycle state | State is visible and diffable; there is no database to reconcile. | ADR-014 |
| Standard artifact graph declared in YAML | Lifecycle topology changes without a rebuild. | ADR-009, ADR-024 |
| Skills-only guidance for five targets | The harness owns invocation; `AGENTS.md` stays user-owned. | ADR-013 |
| Binary-owned mandatory checks beside additive post hooks | Configuration cannot deactivate a gate. | ADR-028 |
| Forward-only, witness-bounded archive publication | A failed run stays repairable and history never rolls back. | ADR-070, ADR-072 |
| One SCM interface for Git and Fossil | One publication contract, two backends; branch resolution and creation use the same seam. | ADR-071, ADR-082 |
| Clean default branch through a default-enabled addon | A new change starts on the default branch on `givn/<slug>` and archives there; the agent owns rebase and fast-forward merge. | ADR-082 |
| Working-tree rebuild with a frozen Specification | Rebuild the source while the contract stays fixed. | ADR-081 |
| Declared user interfaces, durable visual contract, and visual approval | Fail-closed visual evidence and configurable digest-bound human approval for declared `web`/`tui` projects, with Givn 1.1.0 rejecting the undeclared legacy path and preparing a normal visual migration change for projects below 1.1.0. | ADR-010, ADR-028, ADR-023 |
| Standalone `e2e` workspace package | Black-box acceptance is a separate build and dependency authority. | ADR-079 |
| Runner-independent scenario coverage through a temporary filtered feature corpus | One environment contract works across BDD frameworks; no per-runner filter adapters or commands schema change. | Canonical contract in `docs/reference.md` and chapter 8.9 |

## 4.2 Quality Goals to Mechanisms

```mermaid
flowchart LR
    QG1[Configurability] --> C1[Facet cascade<br/>manifest overlay<br/>commands schema]
    QG2[Installability] --> C2[Feature-free binary<br/>embedded defaults]
    QG3[Upgradeability] --> C3[Versioned scaffold<br/>allowlist-only revision]
    QG4[Reliable evidence] --> C4[Forward-only archive<br/>fresh receipts<br/>unavailable metrics]
    QG5[Contract clarity] --> C5[Projected interaction gate<br/>selective ADR register]
    C1 --> A1[ADR-005, ADR-010]
    C2 --> A2[ADR-004, ADR-069]
    C3 --> A3[ADR-023]
    C4 --> A4[ADR-070, ADR-072]
    C5 --> A5[ADR-048, ADR-075]
```

Scenario coverage resolves selectors in Givn (paths, boolean tag expressions,
case-insensitive title substrings, and knowledge records resolved to linked
`@AC-*` acceptance criteria through the `vaultdb-core` link graph over
relation-only record projections), materializes a temporary filtered feature
corpus by source-block splice, and drives the existing
`coverage.measure_command` and `coverage.merge_command` contract with
`GIVN_COVERAGE_LEVELS` and temporary report paths. Selection stays
runner-independent and reuses the Gherkin parser; the archive coverage gate
keeps its configured project paths and distinctness rule.

One merge-text implementation (`spec::merge_plan`) serves projection and
publication. Review, change-scoped lint, and archive run the same projection
before mutation, so an inventory defect blocks the change while it is still
active.

The visual contract has one declaration reader, one durable artifact shape under `docs/design/`, and one set of shared Components behind the existing lint, design, review, archive, status, new, init, and instruction surfaces. Declared `web`/`tui` projects fail closed: the first UI change establishes tokens, a design system, a screen description, and a reference step; a change lists affected states and removed canonical references; review regenerates `visual-diff.md` with embedded before/after screenshots and validates evidence headers and dimensions; archive promotes evidence and removes listed references; a rebuild re-records every canonical reference, keeps canonical references frozen during comparison, and promotes approved adopted rebuild evidence on archive while a discarded rebuild leaves them unchanged. The top-level `visual-approval` policy is frozen per change; a required policy gates review and archive (including resume) on a harness-neutral agent-mediated `Visual approval request` and `Visual approval receipt` whose version 1 digest covers the visual diff and visual contract Markdown. Givn 1.1.0 rejects the undeclared legacy path and keeps historical archives readable; on the migration-free managed upgrade path a project below 1.1.0 receives one prepared normal visual migration change (`visual-migration.yaml`, strong hint, no `docs/design/` content), while release migration routes keep precedence. Migration is a normal visual change with no baseline import.

The rebuild values have different owners. `givn/ise.yaml` `guidance.outcome`
defaults to `adopt` and supplies the served instruction's recommended default;
it executes nothing and reads no change. `guidance.default_rebuild` is
different: when `ise` is effective and the value is `true`, it activates the
change gate, and `givn check design`, `givn check tasks`, `givn check review`,
and `givn archive` read the design decision. A rebuild supplies the recorded
`givn ise clean` and `givn ise check --since` commands; a skip supplies the
matching reviewed confirmation. The change's `design.md` records the
decision that applies: `Rebuild outcome: adopt` requires component evidence
(TC-53), while `Rebuild outcome: discard` stays outside that rule. The one
historical clean-room rebuild used `discard`; the current model rebuilds in the
working tree and proves the frozen Specification with
`givn ise check --since <revision>`.

*[Architecture documentation index](README.md)*
