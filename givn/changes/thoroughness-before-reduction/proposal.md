# Proposal: thoroughness-before-reduction

## Release note

Add thoroughness-before-reduction guidance at the top of AGENTS.md, fold unique coding rules into step instructions, and retire the unused dev-principles instruction and skill.

## Use-Case Context

- Use-case ID: initialize-project, obtain-effective-guidance, create-change, fragments, upgrade-a-project
- Ideation topic: none
- Seed path: none
- Confirmed Personas: developer--primary-user, agent--technical-role (the existing confirmed Personas in the affected use cases); no new Persona.

## Review Context

- Review kind: independent
- Reason: major change. It retires a served instruction ID and a generated skill, and updates startup guidance across several capabilities.

## Problem / Opportunity

- **Effort shortcuts and unnecessary output.** Agents either take effort shortcuts, avoiding the right fix because it is more work, or generate unnecessary code, structure, and documentation. Neither habit is named where the work starts.
- **Buried startup guidance.** Newly initialized projects append the managed project startup block at the bottom of `AGENTS.md` instead of placing it prominently at the top under the main heading. Core session guidance sits below project notes and is easy to miss.
- **Unrouted engineering guidance.** The `dev-principles` instruction and the `givn-dev-principles` skill are not routed by any implementation workflow, while most of their rules are already duplicated in `challenge`, `steps`, `tasks`, `design`, and `review`. The remaining unique rules reach no workflow step.

## Proposed Solution

### 1. Thoroughness-before-reduction guidance

- Place the Saint-Exupéry quote, "Perfection is achieved, not when there is nothing more to add, but when there is nothing left to take away.", and three concise rules in the managed project startup block, directly after the two-line intro: think thoroughly before cutting, take no shortcuts on effort, and keep only the essential.
- Add concise, phase-specific rules and examples, without prose bloat, to the served guidance:
  - `architecture-principles`: do not reject a sound solution because the refactor costs effort; cut unnecessary layers and interfaces after the full analysis.
  - `steps`: take no effort shortcuts or workarounds; remove superfluous code during the refactor; absorb the unique coding rules from `dev-principles`.
  - `review` and `challenge`: check for effort shortcuts and for code or documentation that can be removed.
  - `communication-policy`: one Documentation bullet stating that documentation which can be omitted without losing needed information is not created.

### 2. Startup block placement in `AGENTS.md`

- When the managed project startup block is inserted for the first time, place it directly below a leading H1 heading, or at the top of the file when no leading H1 exists.
- When the block already exists, update it in place so any developer-chosen position and any text above it is preserved.

### 3. Retire `dev-principles`

- Fold the non-redundant coding rules into `steps`: no hypothetical providers or registries, no leftover aliases, re-exports, or commented-out scaffolding, no warning suppression or special-casing instead of fixing causes, and collaborative code ownership.
- Remove the duplicate dev-principles list from `challenge`.
- Retire the `dev-principles` instruction ID. A request for it is refused with a pointer to `givn instructions steps`.
- Retire the `givn-dev-principles` generated skill. `givn skills sync` cleans up unmodified generated copies and preserves custom copies.
- Retain legacy `dev_principles` configuration-key acceptance and upgrade behavior.

## Capability Routing

Route reported `recommendation: no signal` (the exact output reads "the top candidates tie at 24.00"). No ranked list is printed without signal; the decisions below record each touched capability with its rationale.

| Proposed capability | Route's recommendation | Decision | Rationale |
|---|---|---|---|
| initialize-a-project | none | `EXTEND initialize-a-project` | initialize-project: the first insertion of the managed startup block is placed under a leading H1, and an existing block is refreshed in place. |
| enable-optional-addons | none | `EXTEND enable-optional-addons` | initialize-project: the communication policy block gains one Documentation bullet, and the sync report no longer names the retired dev-principles skill. |
| serve-extended-rules | none | `EXTEND serve-extended-rules` | obtain-effective-guidance: the architecture-principles, steps, review, and challenge instructions carry the new phase rules. |
| prose-consolidation | none | `EXTEND prose-consolidation` | create-change: the instruction prose changes across steps, review, challenge, and the startup block. |
| instruction-integrity | none | `EXTEND instruction-integrity` | fragments: served instruction IDs and generated guidance references must resolve after the retirement, and the refusal points to `givn instructions steps`. |
| refresh-generated-guidance | none | `EXTEND refresh-generated-guidance` | fragments: synchronization removes unmodified generated dev-principles copies and preserves custom copies. |
| apply-a-managed-upgrade | none | `EXTEND apply-a-managed-upgrade` | upgrade-a-project: the legacy `dev_principles` configuration key remains accepted during upgrade. |

## Out of Scope

- Moving an existing `givn-project` block when a project already has one in `AGENTS.md`.
- Removing legacy `dev_principles` configuration-key handling for 1.0 upgrades.
- Changing the coverage badge placement behavior in `README.md`.

## Open Questions

### D1: Where should the managed startup block be placed in `AGENTS.md`?

- Question: Should the managed project startup block be inserted at the top of `AGENTS.md` or appended at the bottom?
- Options:
  1. **Top under a leading H1**: insert the block directly below the main heading; gain: session guidance is read first; cost: the first insertion moves existing human text below the block; in practice: a file starting with `# My Project` receives the block before its project notes.
  2. **Bottom append**: keep the current placement at the end of the file; gain: existing top content is untouched; cost: the guidance is buried under project notes; in practice: the block lands after an existing architecture section.
- Question status: answered (user decision): D1 places the block in `givn-project` under a leading H1.

### D2: Should `dev-principles` remain a standalone instruction?

- Question: Should the `dev-principles` instruction and the `givn-dev-principles` skill stay as they are, or should their unique rules fold into `steps` and the instruction and skill retire?
- Options:
  1. **Fold into `steps` and retire**: move the non-redundant coding rules to `steps`, remove the duplicate list from `challenge`, retire the instruction ID with a pointer to `givn instructions steps`, and retire the generated skill; gain: one routed source for coding rules; cost: existing references and generated copies must migrate; in practice: `givn instructions dev-principles` refuses and names `givn instructions steps`.
  2. **Keep standalone**: retain the instruction and skill unchanged; gain: no migration; cost: unreachable guidance remains and duplicated rules drift; in practice: an agent still has no workflow step that routes it to `dev-principles`.
- Question status: answered (user decision): D2 retires `dev-principles` and folds the unique rules into `steps`.

### D3: Which language version of the quote should the startup block carry?

- Question: Should the startup block carry the English version of the Saint-Exupéry quote or its original French wording?
- Options:
  1. **English**: quote the sentence in English; gain: it matches the served English guidance and reads consistently; cost: the original French wording is not shown; in practice: the block reads "Perfection is achieved, not when there is nothing more to add, but when there is nothing left to take away."
  2. **French original**: quote the original sentence; gain: fidelity to the source; cost: mixed language in an English block and extra prose; in practice: the block carries the French line, possibly beside the English one.
- Question status: answered (user decision): D3 uses the English quote.
