# Proposal: strengthen-fresh-context-rebuild-guidance

## Release note

Make the configured fresh-context rebuild an operative part of the change artifacts: the rebuild sequence names it as a step, the design records a `Rebuild execution` value, and a harness that cannot start one must declare `same context`.

## Use-Case Context

- Use-case ID: `create-change`, `obtain-effective-guidance`
- Ideation topic: none
- Seed path: none
- Confirmed Personas: `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` (recorded in the owning use-case contracts)

## Review Context

- Review kind: self-review
- Reason: Instruction-text and guidance-contract change on an already modelled capability, with no runtime state, no gate, and no migration; no independent review requested.

## Problem / Opportunity

A project that sets `guidance.fresh_subagent: true` receives one appended paragraph in `givn instructions design`, `ise`, and `steps`:

> Run the rebuild in a fresh subagent with no prior implementation context, so the rebuild relies on the frozen Specification and tests.

Nothing else carries the requirement. The numbered working-tree sequence in `givn instructions ise` starts the base commit, removes the source, rebuilds, tests, confirms the freeze, and adopts, with no step that starts a fresh context. The design's `Ise rebuild decision` records three axes and no execution mode, and `tasks.md` carries no task for it. A field report shows two of three rebuilds honoring the setting: the instruction is read, but the artifacts a later agent actually follows do not repeat it.

Three defects follow. The requirement has no position in the procedure it governs. It does not survive into the change's own records. And it never says what a fresh context receives, so a context seeded with implementation notes satisfies the letter and defeats the purpose. A harness that cannot start a fresh context has no stated obligation, so a silent skip is indistinguishable from compliance.

## Proposed Solution

1. **The rebuild sequence carries the step.**
   `givn instructions ise` gains one step in `## The working-tree rebuild`, placed before the rebuild step: start a context that holds no prior implementation detail; pass only the change id, the Specification paths, the test commands, and the reference to `givn instructions ise`; pass neither the deleted code, nor design notes about the previous implementation, nor the conversation that produced it. A harness that cannot start a fresh context records `Rebuild execution: same context` and the reason, then continues.

2. **The design records the execution mode.**
   A rebuilding change whose served guidance states the fresh-context requirement records `Rebuild execution: fresh context`, or `Rebuild execution: same context` with the reason, in its `Ise rebuild decision` entry. The value is not a rebuild axis and no gate reads it.

3. **Design review and review keep it honest.**
   Design review treats a missing `Rebuild execution` value as a finding while the guidance requires one. Review treats a `fresh context` claim with no fresh-context start task as a finding.

4. **The tasks list starts with it.**
   When the design records `Rebuild execution: fresh context`, the first task of the rebuild batch is starting the fresh context with the same handover rule.

5. **The served guidance states the handover and the fallback.**
   The configured-guidance paragraph served by `givn instructions design`, `ise`, and `steps` names what a fresh context receives and what it must not receive, and names `same context` plus the reason as the honest fallback.

## Capability Routing

| Proposed capability | Route's recommendation | Decision | Rationale (if you deviated from route) |
|---|---|---|---|
| `ise-rebuild-decision` | `EXTEND givn-workflow-enforcement` (top candidate, score 26.00) | `EXTEND ise-rebuild-decision` | `create-change/ise-rebuild-decision` owns the served design and review guidance for the rebuild decision. |
| `serve-extended-rules` | `EXTEND serve-extended-rules` (score 25.50) | `EXTEND serve-extended-rules` | Matches route: owns the configured-guidance block served by `givn instructions ise`. |
| `prose-consolidation` | `EXTEND serve-extended-rules` (top candidate) | `EXTEND prose-consolidation` | Owns the canonical served `ise` wording, including the working-tree sequence. |
| `instruction-integrity` | `EXTEND givn-workflow-enforcement` (top candidate) | `EXTEND instruction-integrity` | The fragment owns the served `ise` instruction's content obligations, which gain the execution rule. |

## Out of Scope

- Enforcing the mode in `givn check` or `givn archive`: no gate, no receipt field.
- Changing the `fresh_subagent` key, its default, or the three rebuild axes.
- Requiring a fresh context when the project leaves `fresh_subagent` at `false`.
- Migrating archived changes that record no `Rebuild execution` value.
- Verifying that an agent actually started a fresh context.

## Open Questions

### D1: Where the execution value lives

- Question: Should the execution mode be a fourth value inside the `Ise rebuild decision`, a separate design section, or a task-list entry only?
- Options:
  1. **A recorded value inside the existing decision entry**: one line `Rebuild execution: fresh context | same context`, explicitly not an axis; gain: the value sits where the rebuild decision is already read and survives in the design; cost: the decision entry gains a conditional field.
  2. **A separate design section**: gain: the three-axis decision stays untouched; cost: a second place to read, and the value can drift away from the decision.
  3. **Only a task-list entry**: gain: no design change; cost: a later agent reading the design sees no mode.
- Question status: carried (owner: `design.md`; default: option 1).

### D2: What the fresh context receives

- Question: Which inputs should the handover rule allow?
- Options:
  1. **Change id, Specification paths, test commands, and the `ise` instruction reference only**: gain: the rebuild depends on the frozen Specification; cost: the fresh context must rediscover project conventions from the retained files.
  2. **Also the design's decisions and tasks**: gain: the fresh context knows the intended decomposition; cost: design notes can carry previous-implementation detail, which defeats the purpose.
- Question status: carried (owner: `design.md`; default: option 1).

### D3: Whether `givn instructions steps` repeats the handover rule

- Question: Should the `steps` instruction carry the handover and fallback rule as well as `ise`?
- Options:
  1. **`ise` names the rule, `steps` keeps only the fresh-context requirement**: gain: one canonical owner; cost: an implementer reading only `steps` sees the requirement without the handover detail.
  2. **Both carry the rule**: gain: the rule is visible in the implementation phase; cost: two wordings that can drift.
- Question status: carried (owner: `design.md`; default: option 1, matching the one-owner rule in `instruction-integrity`).
