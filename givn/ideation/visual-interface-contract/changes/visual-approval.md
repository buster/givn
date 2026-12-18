# Change seed: visual-approval

Status: implemented in visual-approval

- Use-case IDs: `verify-change`, `archive-change`, `rebuild-in-working-tree`
- Topic: `visual-interface-contract`
- Personas: `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner`
- Suggested start: second; depends on `visual-interface-contract`
- Handoff: ready for `/givn-propose`

## Accepted decisions

### Human visual approval is configurable and reviews the visual diff report

- Context: an agent-written `VISUAL-REVIEW: PASS` can be forged and cannot
  prove human inspection. The user wants approval configurable in `ise.yaml`;
  when required, the developer opens the before/after Markdown locally or on
  GitHub, compares screenshots, and approves or rejects after the agent's
  preliminary check.
- Options:
  1. **Configurable human approval using the generated `visual-diff.md`.**
     In practice: a required policy makes `adopt` block until the human
     approves; the review report shows old and new references side by side;
     `discard` or dry-runs can be configured not to require a human.
     Gain: human control where wanted; autonomous dry-runs remain possible.
     Cost: one extra human action and a proof mechanism to specify.
  2. **Agent-only PASS verdict.**
     Gain: no human action.
     Cost: agent can write the verdict; no proof of human inspection.
  3. **Always require human approval.**
     Gain: simplest policy.
     Cost: autonomous dry-runs pause too.
- Chosen: **configurable human approval using `visual-diff.md`**. Rejected:
  agent-only PASS because it is forgeable; always-required because it blocks
  dry-runs.

## Open questions

### Q8 — When is human visual approval required, and where is it configured?

- Blocks: `ise.yaml` schema, the review/archive gate, and the rebuild flow's
  default behavior.
- Context: the user wants human approval configurable in `ise.yaml`. What
  remains open is the default (e.g. required for `adopt`, optional for
  autonomous dry-runs) and the exact key name.
- Question: what is the default human-approval setting for a visual review
  and an ISE rebuild, and how is it configured in `ise.yaml`?
- Options:
  1. **Required by default for `adopt`, optional for `discard`/dry-runs.**
     In practice: `adopt` of a visual change or rebuild blocks on human
     approval unless the project sets the policy off; a discard-only dry run
     can finish unattended.
     Gain: safe default; autonomous dry-runs stay possible.
     Cost: every adopting UI change/rebuild pauses for a human action.
  2. **Always required unless explicitly disabled.**
     Gain: simplest rule.
     Cost: a discard-only experiment also pauses.
  3. **Never required by default (agent PASS suffices).**
     Gain: fully autonomous workflow.
     Cost: subtle visual regressions can pass silently.
- Resolution: open.

### Q9 — How is human visual approval made un-forgeable?

- Blocks: the approval command, the receipt schema, and the archive gate.
- Context: today `VISUAL-REVIEW: PASS` is a line the agent writes; replacing
  `UNVERIFIED` with `PASS` is a one-line edit. The project already has a
  TTY-bound operator pattern for addon changes.
- Question: how does `givn` prove that a human actually approved the visual
  diff, and what binds the approval to the files that were reviewed?
- Options:
  1. **TTY command `givn visual approve --change <id>` writes a digest
     receipt over the evidence files; any later change invalidates it.**
     In practice: the human opens `visual-diff.md`, runs the command; the
     receipt stores the digest; archive recomputes and refuses on mismatch.
     Gain: agent cannot produce a TTY approval; stale approvals fail closed.
     Cost: one extra command and a receipt format to specify/test.
  2. **Keep a Markdown verdict line only.**
     Gain: no new command.
     Cost: agent can forge it; the policy is advisory only.
  3. **Operator override flag with reason, no TTY binding.**
     Gain: scriptable in CI.
     Cost: an agent can invoke it; does not prove human involvement.
- Resolution: open.
