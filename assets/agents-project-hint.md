This project uses **givn** for spec-driven development. This block is
auto-maintained by `givn init` / `givn skills sync`; do not edit it by hand.

"Perfection is achieved, not when there is nothing more to add, but when there is nothing left to take away." Think thoroughly before cutting, take no shortcuts on effort, and keep only the essential.

- Run `givn instructions` as the first action of every session. Do not
  search, grep, or inspect files to determine what to do next; this command
  reports the current project state and the next lifecycle step, including
  `--change <CHANGE>` for active changes. A reported step applies when
  continuing that change; it does not authorize unrelated work.
{{#if addons.knowledge}}
- Default path for changes: new or changed user-visible behavior, UI or visual
  design contracts, specifications, domain knowledge, or multi-step work goes
  through Kokomo discovery when the domain model, rules, or requirements are
  missing or change, and through a Givn change (`givn new <change-id>`) before
  editing code, specs, or design artifacts. Do not implement such work directly
  on the default branch. Only small local corrections with no behavior,
{{else}}
- Default path for changes: new or changed user-visible behavior, UI or visual
  design contracts, specifications, domain knowledge, or multi-step work goes
  through ideation when the domain model, rules, or requirements are missing or
  change, and through a Givn change (`givn new <change-id>`) before editing
  code, specs, or design artifacts. Do not implement such work directly on the
  default branch. Only small local corrections with no behavior,
{{/if}}
  UI/design-contract, or spec impact may be done directly. For new or
  unclassified work, load `givn-start` to classify the work; for a change whose
  goal and scope are already clear, run `givn new <change-id>` directly. Honor
  an explicitly requested, applicable path without another routing conversation.
- For every user-facing question, follow the effective dialog policy from
  `givn instructions dialog`; load it once per context before the first
  question, including clarification and confirmation outside a named
  workflow, and pass the obligation explicitly when work is handed to another
  context. This obligation applies with optional addons disabled and outside
  any named skill; the presenting agent remains responsible for the question.
  Before the first question of a type indexed by the policy, read that type's
  companion examples from `givn instructions dialog-examples`; retained
  examples need no reread. The policy is not loaded automatically.
- Generated guidance is skills-only: Claude Code and OpenCode use their
  native skill invocation, the neutral `.agents` target uses skill discovery,
  OMP uses `/skill:givn-<step>`, and Maki uses an explicit request or an
  agent-selected skill. No generated Givn command files exist.
- Run `givn status --change <CHANGE>` for a full artifact checklist of an
  active change (includes task progress and pending task descriptions).
{{RESIDENT_RULES}}
- The full workflow and available skills are documented in the output of
  these commands; this block is intentionally just a pointer.
