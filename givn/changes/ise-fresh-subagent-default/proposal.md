# Proposal: ise-fresh-subagent-default

## Release note

Clarify that Ise `fresh_subagent` sets the default rebuild context, which an explicit human request overrides without editing the configuration.

## Use-Case Context

- Use-case ID: create-change, obtain-effective-guidance, configure-ise, verify-change
- Ideation topic: none
- Seed path: none
- Confirmed Personas: developer--primary-user, agent--technical-role — the existing confirmed Personas in the affected use cases; no new Persona.

## Review Context

- Review kind: self-review
- Reason: served guidance and configuration wording change only; no architecture boundary, dependency, data, or runtime model changes.

## Problem / Opportunity

The served Ise guidance treats a fresh context as the unconditional rebuild context. The working-tree sequence says to start a fresh context, while `guidance.fresh_subagent: false` merely omits an extra instruction and `true` adds one. The guidance never states that the setting is a default or that an explicit human request can override it.

An operator asked for a fresh-subagent rebuild while the setting was `false`. The agent had no guidance path for that request: it searched for the Givn source, then changed `guidance.fresh_subagent` to `true`. That records a one-off request as project configuration and silently changes the default for later changes.

## Proposed Solution

- State that `guidance.fresh_subagent` is the default rebuild context, not a permission: `false` rebuilds in the current context by default, and `true` rebuilds in a fresh subagent with no prior implementation context by default.
- State that an explicit human request overrides the default in either direction. The agent honors the request, records it as `Rebuild execution`, and never edits `givn/ise.yaml` to carry a one-off request.
- Serve the resolved default and the override rule with `givn instructions design`, `givn instructions ise`, and `givn instructions steps` whether the value is `true` or `false`.
- Keep the fresh-context handover rule: pass only the change id, the Specification paths, the test commands, and the instruction reference; exclude the deleted code, design notes about the previous implementation, and the producing conversation. A harness that cannot start a requested fresh context records `Rebuild execution: same context` with the reason.
- Require every rebuilding change to record `Rebuild execution` in its Ise rebuild decision, following the configured default unless the human requests otherwise; design review reports a missing value as a finding.
- Update the generated `givn/ise.yaml` guidance comment, the durable docs, and the guidance subagent-vocabulary rule so the rebuild context may be named in the Ise instruction without reopening step-delegation guidance.

## Capability Routing

Route reported one recommendation from the current proposal template: `EXTEND givn-workflow-enforcement` (score 17.00). The remaining capabilities report no signal.

| Proposed capability | Route's recommendation | Decision | Rationale (if you deviated from route) |
|---|---|---|---|
| serve-extended-rules (obtain-effective-guidance) | none | `EXTEND serve-extended-rules` | Configured guidance serving changes for `true` and `false`. |
| ise-rebuild-decision (create-change) | none | `EXTEND ise-rebuild-decision` | The design and design-review guidance change the `Rebuild execution` rule and the override. |
| prose-consolidation (create-change) | none | `EXTEND prose-consolidation` | The served Ise working-tree sequence and subagent wording change. |
| instruction-integrity (fragments) | none | `EXTEND instruction-integrity` | The Ise instruction obligations pin the rebuild execution rule. |
| givn-workflow-enforcement (verify-change) | EXTEND givn-workflow-enforcement | `EXTEND givn-workflow-enforcement` | The guidance scan must permit the rebuild subagent in the Ise instruction. |

## Out of Scope

- No new configuration key and no change to `default_rebuild`.
- No change to `givn ise clean` or `givn ise check` behavior.
- No automated gate that reads `Rebuild execution`.
- No change to review independence or to how review contexts are counted.
- No prescribed step delegation: only the rebuild context is named.

## Open Questions

### D1 — Does every rebuilding change record `Rebuild execution`?

- Question: Should `Rebuild execution` become mandatory for every rebuilding change, or remain required only when a fresh context is selected?
- Options:
  1. **Record for every rebuild** — the design states `fresh context` or `same context`, following the configured default unless the human requests otherwise; gain: the override is visible in the artifact and review can check it; cost: one extra line in every rebuild design; in practice: a `fresh_subagent: false` rebuild records `Rebuild execution: same context` unless the human requested a fresh subagent.
  2. **Record only for a fresh context** — the existing conditional recording stays; gain: no line for the default same-context rebuild; cost: an explicit request against the default is invisible when the default is `true` and requests same context, and the guidance cannot distinguish default from override; in practice: a `fresh_subagent: true` rebuild requested in the current context records nothing.
- Question status: answered — the operator states that `fresh_subagent` configures the default for the decision whether a rebuild uses fresh context, so the decision records the selected execution on every rebuild.

### D2 — May the served Ise guidance name a rebuild subagent?

- Question: Should the Ise instruction name a rebuild subagent explicitly, and thereby become a second guidance asset allowed to use subagent vocabulary?
- Options:
  1. **Name the rebuild subagent** — the Ise instruction states that a fresh-subagent rebuild runs in a fresh context; gain: the operator's request and the configuration key share one word, and the agent has an explicit request path; cost: the guidance scan must allow rebuild vocabulary in `assets/instructions/ise.md`; in practice: the agent reads “start a fresh subagent only when the human explicitly requests one”.
  2. **Use only “fresh context”** — no subagent vocabulary outside review; gain: the existing scan stays unchanged; cost: the request path remains ambiguous and caused the observed configuration edit; in practice: the agent must infer that a fresh context is a subagent.
- Question status: answered — the operator names a subagent rebuild explicitly; the Ise instruction becomes the one rebuild-context asset allowed to use subagent vocabulary.
