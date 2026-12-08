# Proposal: ise-default-rebuild-enforcement

## Release note

When the Ise addon is enabled and `guidance.default_rebuild` is true, Givn requires every change to record a rebuild decision and its evidence, or a reviewed skip reason, before design, tasks, review, and archive can complete.

## Use-Case Context

- Use-case ID: create-change, obtain-effective-guidance, verify-change, archive-change, configure-ise, rebuild-in-working-tree
- Ideation topic: none
- Seed path: none
- Confirmed Personas: developer--primary-user, agent--technical-role, givn-maintainer--owner — the existing confirmed Personas in the affected use cases; no new Persona.

## Review Context

- Review kind: independent
- Reason: major change: the change alters public CLI output and adds blocking gates across create-change, obtain-effective-guidance, verify-change, archive-change, and configure-ise. The review rule requires one fresh reviewer context for a major change.

## Problem / Opportunity

A project can declare `ise` effective and set `guidance.default_rebuild: true` while every change still runs in place. The served guidance states that a new change is "expected to rebuild by default", but the loader and the served text also state that no gate reads the guidance. The design, design-review, tasks, review, `givn check design`, `givn check tasks`, `givn check review`, and `givn archive` surfaces therefore accept a change that records no rebuild decision, runs no `givn ise clean`, runs no `givn ise check --since`, and archives after an in-place implementation.

Concrete observation from the flugplaner project: `addons.ise: true`; `givn/ise.yaml` guidance `scope: component`, `access: working-tree`, `outcome: adopt`, `fresh_subagent: true`, `default_rebuild: true`; nine completed changes archived; 5,303 recorded Givn commands; zero `givn ise clean`, zero `givn ise check`, and zero `givn instructions ise` invocations. Every change was implemented in place, and none of the gates warned.

The project's declared default is therefore silent. An agent follows the low-friction path the gates allow, the first rebuild never starts, and the Specification is never tested as the sole source of the product. The cost is not a rejected command; it is an adoption failure that leaves no trace in the change record.

## Proposed Solution

The new enforcement applies only while the project has `ise` enabled, the change lock does not record `ise: false`, and the resolved `guidance.default_rebuild` is `true`. The project guard and the change-lock guard run before any `givn/ise.yaml` read. With the project `ise` off, the lock `ise:false`, or `default_rebuild` absent or `false`, every behavior below is unchanged. A project-off/lock-true change keeps the old locked functions but not the new function; a project-on/lock-false change keeps both off.

### A short mandatory section in the served instructions

The served instructions for `design`, `design-review`, `tasks`, the implementation step (`givn instructions implement`), and `review` append a short mandatory section. The section names the effective `scope`, `fresh_subagent`, and `default_rebuild` values and carries the exact record names:

- `Rebuild decision: rebuild` or `Rebuild decision: skip`
- `Rebuild targets: <comma-separated project-relative paths>` for a rebuild
- `Rebuild execution: fresh context` or `Rebuild execution: same context` for a rebuild
- `Rebuild skip reason: <non-empty reason>` for a skip
- `givn ise clean` and `givn ise check --since` as the two required commands

`givn instructions implement` resolves to the implementation-step guidance; it is not a new artifact. The existing generated `givn-implement` skill and the `steps` guidance keep their current references; the new id is additive.

### The design record

A rebuilding change keeps its existing three-axis `Ise rebuild decision` in the design's `## Decisions` ledger. The enforcement adds a distinct `Rebuild decision: rebuild|skip` record; a rebuild records both records, while a skip records only the enforced record and no rebuild axis. The new record is placed on dedicated lines so it is data, not an example or a comment:

- `Rebuild decision: rebuild` requires a non-empty `Rebuild targets` list. Every named target is a project-relative path under a configured `source:` entry and outside every `keep:` and `e2e:` entry. A target outside the project, outside `source:`, or inside the Specification is a refusal. A target that resolves to no tracked file is not a design-time global rule; the clean evidence records the actual removed paths, and review or archive refuses when a declared target has no matching removed path.
- A rebuild records `Rebuild execution: fresh context` when `fresh_subagent` is true and `Rebuild execution: same context` otherwise. The existing explicit human override remains available; the override never edits `givn/ise.yaml`.
- `Rebuild decision: skip` requires a non-empty `Rebuild skip reason`. The reason names why this change cannot or must not rebuild. The skip is limited to a bootstrap change whose scope cannot produce the rebuild evidence.

### Design review

Design review checks the recorded decision. A missing decision, a rebuild without valid targets, a rebuild without `Rebuild execution`, or a skip without a reason is a finding. A skip passes only when `design-review.md` and `review.md` each record the explicit exception confirmation with the same reason, for example `Rebuild skip confirmed: <reason>`. The design review is the authority that confirms the exception; a skip reason alone is not enough.

### The checks and the archive gate

- `givn check design` runs the strict Ise-configuration preflight and refuses an active-enforcement change with a missing decision, a rebuild without valid targets or `Rebuild execution`, or a skip without a non-empty reason. A malformed or absent Ise configuration is a named refusal, not an inactive gate.
- `givn check tasks` applies the same decision preflight before it runs the change verification.
- `givn check review` refuses a rebuild whose change record lacks successful Givn-recorded `givn ise clean` evidence for the declared targets or a later successful `givn ise check --since` evidence with the same base revision. It refuses a skip unless both `design-review.md` and `review.md` carry the matching `Rebuild skip confirmed: <reason>` exception and a non-empty reason.
- `givn archive` applies the same review gate before any mutation and exits non-zero with the same clear errors when the decision or evidence is missing.
- With `fresh_subagent: true`, a rebuild records the same `Rebuild execution` value in `design.md` and `review.md`, plus a session or subagent reference that matches a recorded session or subagent event for the change. A fresh-context claim without that matching reference is a failure. This is recorded evidence of the context, not a promise of technical isolation or non-tampering.
- The evidence source is the change's development record. The `ise clean` and `ise check` commands record one targeted evidence entry each: source `givn`, the change scope, the declared command targets, the actual removed paths, the base revision, the removed count, and the check match states. The gate requires per-target matching removal and selects the latest clean before its check. The gate requires the command entry and the targeted entry; a dry run, an agent-reported entry, a truncated or incomplete record, a check before the clean, or a mismatched revision is a named refusal, never a pass.

### Documentation

The change adds the new rules and refusal texts to the create-change, obtain-effective-guidance, verify-change, archive-change, and configure-ise specifications and to `givn instructions ise`. The Ise guide, reference, glossary, internals glossary, structural model, and the generated `givn/ise.yaml` guidance comment are updated so no document still claims that no gate reads `default_rebuild`. The command reference gains the `givn instructions implement` id.

## Capability Routing

Route reported `EXTEND serve-extended-rules` (score 39.50) because the proposal names `givn instructions` and `givn check tasks`. The served section and the gate belong to different capabilities, so the table records the recommendation once and the decisions for every touched capability.

| Proposed capability | Route's recommendation | Decision | Rationale (if you deviated from route) |
|---|---|---|---|
| serve-extended-rules | EXTEND serve-extended-rules | `EXTEND serve-extended-rules` | obtain-effective-guidance owns the served mandatory section. |
| ise-rebuild-decision | none | `EXTEND ise-rebuild-decision` | create-change owns the design record and the design-review finding. |
| instruction-integrity | none | `EXTEND instruction-integrity` | the reference check proves the served section and refusal text stay present. |
| givn-workflow-enforcement | none | `EXTEND givn-workflow-enforcement` | verify-change owns `givn check design`, `check tasks`, and `check review`. |
| archive-proof | none | `EXTEND archive-proof` | archive-change owns the pre-mutation archive gate; the new refusal is another archive gate, not the Ise retained-path rule. |
| ise-config | none | `EXTEND ise-config` | configure-ise owns the `default_rebuild` activation semantics. |
| prose-consolidation | none | `EXTEND prose-consolidation` | the served Ise sequence and guidance text change together. |
| clean-replaceable-source | none | `EXTEND clean-replaceable-source` | rebuild-in-working-tree owns the command evidence; the new scenario pins the clean and check records the gate reads. |
| check-frozen-specification | none | `EXTEND check-frozen-specification` | rebuild-in-working-tree owns the check command; the new scenario proves its existing invalid-base-configuration error is unchanged. |
| development-record | none | `EXTEND development-record` | the targeted ISE evidence is read from the development record; no new event kind, general schema change, or workflow change. |

## Out of Scope

- Changing `givn ise clean` or `givn ise check --since` command behavior, output, or exit codes.
- Enforcing `scope`, `access`, `outcome`, or `fresh_subagent` as independent gates. Only the rebuild decision, its targets, its execution record, and its clean/check evidence are enforced.
- Backfilling, revalidating, or changing any of the nine already archived changes.
- Running a rebuild automatically or starting a subagent automatically.
- Changing the `default_rebuild` default from `false`.
- Changing the development-record schema or making recording mandatory. The two ISE commands record one targeted evidence entry each; this is not a blanket recording expansion.
- Changing review independence or the existing `Rebuild finding` outcomes.
- Changing any surface when `ise` is off, when the change lock has `ise` off, or when a present `givn/ise.yaml` has `default_rebuild` false or absent. A leftover valid or invalid file is ignored in the disabled case; `check design`, the instruction output, the unknown-id list, the gate, and the history keep their current behavior. Missing or invalid configuration cannot establish opt-in.
- Changing the `check tasks`, `check review`, `archive`, or `ise` command error paths for a missing or malformed configuration. Those existing errors remain; the new `check design` error path exists only when opt-in is active.
- General history or workflow changes. The change-instance token and the two targeted ISE evidence entries exist only for active enforcement.

## Open Questions

### D1 — Does this bootstrap change rebuild itself or record a skip?

- Question: The Givn project already has `ise` enabled and `guidance.default_rebuild: true`. Should the change that introduces the gate rebuild its own affected Source code, or record `Rebuild decision: skip` with a reason?
- Options:
  1. **Record a skip for this bootstrap change** — the design records `Rebuild decision: skip` and a reason naming that the gate does not exist until this change is implemented, so the enforcer's own source cannot produce the new evidence before the enforcer exists; gain: the change can introduce the gate without deleting its own implementation and test harness; cost: the first enforced rebuild is deferred to the next change; in practice: design-review confirms `Rebuild skip confirmed: <reason>` and the archive gate accepts the reviewed exception.
  2. **Rebuild this change's affected Source code** — the design records `Rebuild decision: rebuild` with targets under `src/**` and `tests/**`, runs `givn ise clean` for those targets, and rebuilds the implementation from the delta; gain: the gate's first use is the change that introduces it; cost: the implementation and its regression tests are deleted before the new gate can verify them, and the rebuild depends on a Specification that is not yet archived; in practice: the change must reconstruct the new CLI behavior and its tests from the delta alone.
- Question status: answered — the operator chose `skip` exclusively for this bootstrap change on 2026-12-08. Resolution: Option 1 — skip. The existing CLI components are not rebuilt for this change; it adds the gate and proves the rebuild and skip paths in isolated test projects. Rejected: Option 2 — rebuild; deleting the existing CLI components and their tests before this change adds the gate would remove the implementation under test and does not match the requested bootstrap scope.

### D2 — Which exact marker confirms a reviewed skip?

- Question: Should the review confirmation reuse `Rebuild finding: skipped (<reason>)`, or use a separate `Rebuild skip confirmed: <reason>` line?
- Options:
  1. **Separate `Rebuild skip confirmed` line** — keeps the four existing `Rebuild finding` outcomes (`spec gap`, `implementation bug`, `e2e test bug`, `irrelevant deviation`) and adds one clearly named review record; gain: no overloaded outcome word and no change to the corrective-change contract; cost: one more marker to learn; in practice: `Rebuild skip confirmed: the gate is being introduced by this change`.
  2. **Reuse `Rebuild finding: skipped`** — one marker family; gain: one less term; cost: `skipped` is not one of the four `Rebuild finding` outcomes and would create a fifth outcome by implication; in practice: a reader cannot tell whether the change is corrective or merely exempt.
- Question status: answered — the design and the specifications use the separate `Rebuild skip confirmed: <reason>` line; the four `Rebuild finding` outcomes are unchanged.

### D3 — When is an absent rebuild target refused?

- Question: Should `givn check design` refuse a rebuild target that resolves to no tracked file, or may it accept the target and let `givn check review` and archive refuse when the clean evidence does not resolve it?
- Options:
  1. **Design-time existence refusal** — `check design` inspects the current tracked tree; gain: early failure; cost: couples the design check to a mutable working-tree state and adds a second target-existence rule; in practice: `Rebuild targets: src/missing` exits non-zero at design time.
  2. **Evidence-phase refusal** — `check design` validates the declaration and target scope; the clean records the actual removed paths, and `check review`/archive refuse `ise rebuild target not removed` when a declared target has no matching removal; gain: one authority, the clean evidence; cost: the failure appears after the rebuild attempt; in practice: the design check exits 0 and the review fails after a no-op clean.
- Question status: answered — the operator chose the evidence-phase refusal on 2026-12-08. Resolution: Option 2 — `check design` validates declaration and scope only; review and archive refuse missing clean evidence for each declared target. Rejected: Option 1 — design-time existence check; it ties the design check to a mutable file state.
