# Proposal: visual-approval

## Release note

Givn projects can require human visual approval of declared visual changes and adopted ISE rebuilds through a harness-neutral approval request and digest-bound receipt enforced by review and archive.

## Use-Case Context

- Use-case ID: `verify-change`, `archive-change`, `rebuild-in-working-tree`
- Ideation topic: `visual-interface-contract`
- Seed path: `givn/ideation/visual-interface-contract/changes/visual-approval.md`
- Confirmed Personas: `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner`

## Review Context

- Review kind: self-review
- Reason: This is a major change spanning configuration and lock parsing, the visual diff report, a new visual approval command surface, review and archive gates (including archive resume), rebuild promotion semantics, and served guidance. The planning session runs autonomously in one context and supplies no independent reviewer context; design review is performed in the same context and records its sign-off.

## Problem / Opportunity

Seed 1 made visual changes reviewable and promotable, but the visual verdict `VISUAL-REVIEW: PASS` is text an agent writes. No project policy can require a human decision on the visual diff, and nothing binds that decision to the reviewed content. A human can open the generated `visual-diff.md`, but the report lists paths without embedding the before and after screenshots, so it is not self-contained for review.

Seed 1 also froze canonical Screen references for an ISE rebuild forever. During rebuild comparison the frozen baseline is correct: it exposes drift and makes a difference a `Rebuild finding`. Keeping it frozen after a successful archive of an adopted rebuild is wrong: the approved rebuild evidence never becomes the new canonical Screen reference, so every later rebuild and change compares against stale images.

The project already has a change lock, verification directory under each change, digest patterns, and a TTY operator pattern. This change uses those boundaries without tying Givn to one agent harness.

## Proposed Solution

A project configures human visual approval with the top-level `visual-approval` key in `givn/config.yaml` (never in `givn/ise.yaml`). Accepted values are `required` and `optional`; an absent key means `optional`, so existing declared projects and legacy projects remain not required by default. An invalid value is refused by name without rewriting the file. Each change freezes the resolved policy in its `config-lock.yaml` when it starts, so a mid-change edit cannot disable or enable the policy for that change. The policy and the generic approval mechanism are core visual contract; ISE-specific rebuild rules, gates, and guidance appear only while `ise` is effective for the change.

For a declared `web` or `tui` visual change (including an adopted ISE rebuild when `ise` is effective), the approval flow is harness-neutral and agent-mediated:

- `givn visual request --change <id>` refreshes the deterministic `visual-diff.md`, computes a versioned digest, and writes a pending `Visual approval request` under the change verification directory.
- `visual-diff.md` embeds the before canonical Screen reference and the after visual evidence through relative markdown image links, while keeping the status and path table.
- The agent shows `visual-diff.md` to the human in whatever harness or ACP client is used and asks for approval. Givn supplies the question rule through instructions and skills and builds no harness-specific plugin.
- The answer is recorded with `givn visual approve --change <id>` or `givn visual reject --change <id>`. The `Visual approval receipt` stores the decision, digest, request id, timestamp, `approval_channel`, and an optional note under the change verification directory. The default channel is `agent-mediated`; `tty` is available only from a human terminal command with an interactive terminal.

The digest covers the deterministic `visual-diff.md` content, `docs/design/design-system.md`, and `docs/design/screens/**/*.md`. It excludes all binary screenshot files, `tokens.json` in version 1, production source, tests, `review.md`, `design.md`, verification request and receipt files, and commit hashes. Rerunning tests with the same screenshot paths and unchanged visual Markdown keeps the receipt valid. Changing the visual diff or a visual contract Markdown file makes the request or receipt stale. The accepted version 1 limitation is explicit: an in-place screenshot pixel change with unchanged visual Markdown does not invalidate the receipt.

When the frozen policy is `required`, `givn check review` and `givn archive` (fresh archive and archive resume) refuse a missing, rejected, or stale receipt; an agent-written `VISUAL-REVIEW: PASS` is insufficient. When the policy is `optional` or absent, no receipt is required. A backend-only declared change with `Visual change: none` has no visual diff and needs no receipt. Legacy projects, `none` projects, and `cli` changes keep their existing contracts. A rebuild with `Rebuild outcome: discard` may proceed with the visual diff report; `adopt` and archive promotion follow the policy.

The rebuild canonical promotion rule is corrected: during rebuild comparison canonical Screen references remain the frozen baseline and a differing fresh reference still needs one `Rebuild finding` outcome before any fix. After a successful archive of an adopted rebuild, the approved rebuild evidence is promoted to the new canonical Screen references like any normal change; a discarded rebuild leaves canonical references unchanged.

## Capability Routing

Route reported `EXTEND givn-workflow-enforcement` (use case `verify-change`, score 35.00) from shared command words (`givn archive`, `givn check`, `givn/ise.yaml`). That capability owns the workflow enforcement gate, not the approval policy or the visual report surfaces, so the first row records the route recommendation once and every row records the decision and its rationale.

| Proposed capability | Route's recommendation | Decision | Rationale (if you deviated from route) |
|---|---|---|---|
| `visual-approval` | `EXTEND givn-workflow-enforcement` (score 35.00) | `NEW in verify-change` | The approval policy, request, receipt, digest, and decision commands are change verification behavior owned by `verify-change`; the route match came only from shared command words. |
| `visual-review-gate` | none | `EXTEND visual-review-gate` | The existing review gate gains the required approval receipt check and keeps optional and legacy behavior unchanged. |
| `visual-diff-report` | none | `EXTEND visual-diff-report` | The existing report gains embedded before and after screenshot links and remains deterministic. |
| `archive-proof` | none | `EXTEND archive-proof` | The existing archive gate gains the approval receipt check for fresh archive and archive resume. |
| `screen-reference-promotion` | none | `EXTEND screen-reference-promotion` | The existing promotion component promotes an adopted ISE rebuild after archive and leaves a discarded rebuild unchanged. |
| `verify-rebuild-visuals` | none | `EXTEND verify-rebuild-visuals` | The existing rebuild visual verification owns the frozen-baseline comparison rule, discard handling, and adopt approval gate. |

## Out of Scope

- Harness-specific plugins or integrations for Maki, OpenCode, Claude Code, or any other harness; the mechanism is harness-neutral and the human question is served through instructions and skills.
- A cryptographic unforgeability claim. Approval is agent-mediated; the receipt binds the decision to the digest and records the channel, but an agent that ignores the instruction can still invoke the default channel. The optional `tty` channel records a terminal-run command.
- Changing `user-interfaces`, tokens schema, screen description schema, visual evidence layout, or the Visual Design Contract grammar.
- Including binary screenshots, `tokens.json`, production source, tests, `review.md`, `design.md`, verification files, or commit hashes in the version 1 digest; a later digest version may widen the scope.
- Pixel-level visual comparison, a browser driver, or automatic visual regression detection.
- Migration of legacy projects, the upgrade advisory, and baseline import; those stay in `migrate-visual-contract`.
- Changing rebuild decision axes, the `default_rebuild` enforcement, or archive proof reuse rules.
- Production implementation in this planning change; implementation follows the task list.

## Open Questions

### D1 (seed Q8): Where is human visual approval configured, and when is it required?

- Context: Seed 1 left the approval decision to this seed. The project needs one policy key, a safe default, and protection against disabling the policy halfway through a change.
- Question: what is the default human visual approval setting, where is it configured, and how is it frozen for a change?
- Options:
  1. **Required by default for `adopt`, optional for `discard`/dry-runs.** Gain: safe default; cost: every adopting UI change pauses; in practice: a required project blocks adopt unless the human approves.
  2. **Always required unless explicitly disabled.** Gain: simplest rule; cost: a discard-only experiment also pauses.
  3. **Never required by default (agent PASS suffices).** Gain: fully autonomous workflow; cost: subtle visual regressions can pass silently unless the project opts in.
- Question status: answered: binding user decision for `visual-approval` (seed Q8).
- Resolution: **option 3**: the default is not required. The top-level policy key is `visual-approval` in `givn/config.yaml` (never `givn/ise.yaml`) with values `required` and `optional`; an absent key resolves `optional`, so existing declared projects and legacy projects remain not required. The resolved policy is frozen in each change's `config-lock.yaml` at change start, so a mid-change edit cannot disable or enable it for that change. The policy and generic approval mechanism are core visual contract; ISE-specific rebuild approval rules, gates, and guidance appear only while `ise` is effective. Rejected: option 1 and option 2 because the user chose never required by default; an `ise.yaml`-only key because the policy is project core configuration, not ISE configuration.

### D2 (seed Q9): How is human visual approval requested, recorded, and verified?

- Context: `VISUAL-REVIEW: PASS` is a line an agent writes. The approval must work across harnesses and ACP clients without Givn building a plugin for any of them.
- Question: how does a human approve or reject the visual diff, what binds the decision to the reviewed content, and when does it become stale?
- Options:
  1. **Harness-neutral agent-mediated request and receipt.** In practice: `givn visual request --change <id>` writes a pending request and digest; the agent shows `visual-diff.md` and asks the human in the harness or ACP client; `givn visual approve --change <id>` or `givn visual reject --change <id>` writes a receipt with decision, digest, request id, timestamp, approval channel, and optional note. Gain: works in every harness and keeps Givn neutral; cost: relies on instructions and skills for the human question and does not claim cryptographic proof.
  2. **TTY-only command over the evidence files.** Gain: the agent cannot produce a terminal approval; cost: every approval requires a human terminal command and a digest over binary evidence makes reruns stale.
  3. **Markdown verdict line only or unbound operator flag.** Gain: no new command; cost: the agent can write it, so the policy is advisory only.
- Question status: answered: binding user decision for `visual-approval` (seed Q9).
- Resolution: **option 1**: harness-neutral, agent-mediated approval through `givn visual request`, `givn visual approve`, and `givn visual reject`. The request and receipt live under the change `verification/` directory so writing them does not invalidate change verification. The receipt records decision, digest, request id, timestamp, `approval_channel` (`agent-mediated` by default; optionally `tty` only from an interactive terminal command), and an optional note. Instructions and skills require the agent to show `visual-diff.md` with embedded before and after screenshots, ask the human in the harness or ACP client, and record the answer. No cryptographic unforgeability is claimed. Rejected: TTY-only because it blocks harness-neutral agent-mediated review across clients; Markdown-only and unbound operator flags because an agent can forge them.

### D3: What is the approval digest scope and versioning for version 1?

- Context: The digest must bind the reviewed visual report and visual contract text while surviving harmless reruns and avoiding self-invalidation from verification files and screenshots promoted at archive.
- Question: which files belong to the version 1 digest, and what limitation is accepted?
- Options:
  1. **Visual diff and visual contract Markdown only, versioned.** Include deterministic `visual-diff.md`, `docs/design/design-system.md`, and `docs/design/screens/**/*.md`; exclude binary screenshots, `tokens.json`, production source, tests, `review.md`, `design.md`, verification files, and commit hashes. Gain: rerunning tests with the same paths keeps the receipt valid and archive promotion does not invalidate it; cost: in-place pixel changes with unchanged Markdown are not detected in version 1.
  2. **Include binary screenshots and `tokens.json`.** Gain: catches pixel changes; cost: a test rerun or archive promotion that rewrites bytes invalidates the receipt, and unrelated token edits invalidate it.
  3. **Include production source and tests.** Gain: binds implementation; cost: unrelated refactors invalidate an approval of the visual diff.
- Question status: answered: binding user decision for `visual-approval`.
- Resolution: **option 1**: digest version 1 is SHA-256 over a canonical, length-delimited byte stream with a version prefix covering the deterministic `visual-diff.md` content, `docs/design/design-system.md`, and sorted `docs/design/screens/**/*.md` paths. It excludes all binary screenshot files, `tokens.json`, production source, tests, `review.md`, `design.md`, verification receipts and requests, and commit hashes. The request and receipt carry `digest_version: 1` and `digest_algorithm: sha256`; an unsupported version is refused. An unsupported or mismatching digest makes the receipt stale. The accepted limitation is explicit: an in-place screenshot pixel change with unchanged visual Markdown does not invalidate a version 1 receipt. Rejected: including binary screenshots or tokens because archive promotion and reruns would make valid approvals stale and because the user deferred `tokens.json`; including source and tests because unrelated edits would invalidate visual approval.

### D4: Do canonical Screen references stay frozen after an adopted ISE rebuild?

- Context: Seed 1 froze canonical references for rebuilds to protect the Specification during comparison. That rule also prevented approved rebuild evidence from becoming canonical after archive.
- Question: when are canonical Screen references frozen, and when are they replaced by rebuild evidence?
- Options:
  1. **Frozen during comparison, promoted on archive of an adopted rebuild.** Gain: drift stays visible during the rebuild and the new canonical target matches the accepted rebuild; cost: archive gains rebuild promotion and resume handling.
  2. **Frozen forever.** Gain: no archive change; cost: canonical references stay stale after an adopted rebuild.
  3. **Promoted during comparison.** Gain: newest images always canonical; cost: mutates `keep:` during the rebuild and hides drift.
- Question status: answered: binding user decision for `visual-approval`.
- Resolution: **option 1**: during rebuild comparison canonical Screen references remain the frozen baseline and a differing fresh reference still requires one `Rebuild finding` outcome before any fix. After a successful archive of an adopted rebuild, approved rebuild evidence is promoted to the new canonical Screen references like a normal change; a discarded rebuild leaves canonical references unchanged. Rejected: frozen forever because accepted rebuild evidence never becomes canonical; promotion during comparison because it mutates the retained Specification and hides drift.

### D5: Where do the approval gates apply, and what are the scope boundaries?

- Context: Approval must protect declared visual changes without breaking legacy projects, `none`, `cli`, backend-only changes, or autonomous discard experiments. Archive resume must enforce the same gate as fresh archive.
- Question: which commands and changes require a receipt, and what does the visual diff report show?
- Options:
  1. **Gate declared visual changes and adopted rebuilds on review and archive.** Required policy blocks `givn check review` and `givn archive` (fresh and resume) on missing, rejected, or stale receipts; optional or absent policy needs no receipt; backend-only `Visual change: none` needs no receipt; legacy, `none`, and `cli` stay unchanged; a rebuild `discard` may proceed with the diff report; adopt and archive promotion follow the policy; `visual-diff.md` embeds before and after screenshots.
  2. **Gate only archive.** Gain: no review change; cost: review passes green without the required human decision.
  3. **Gate every change including legacy, `none`, `cli`, and discard.** Gain: uniform rule; cost: breaks existing projects and blocks dry runs.
- Question status: answered: binding user decision for `visual-approval`.
- Resolution: **option 1**: the required policy blocks `givn check review` and `givn archive` including archive resume for declared `web`/`tui` visual changes and adopted ISE rebuilds; an agent `VISUAL-REVIEW: PASS` is insufficient when required. Optional or absent policy requires no receipt. A `Visual change: none` change needs no receipt. Legacy projects stay on the legacy path; `none` and `cli` keep their existing contracts. A rebuild with `Rebuild outcome: discard` may proceed with the diff report and no receipt; `adopt` and archive promotion follow the policy. `visual-diff.md` embeds before and after screenshots for human review. Rejected: archive-only gating because review would pass without required approval; universal gating because it breaks legacy, non-visual, and discard flows.
