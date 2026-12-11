# Proposal: fix-readonly-dirty-check

## Release note

Givn's read-only Git checks no longer rewrite the index, so read-only and sandboxed checkouts can run its workflow commands safely.

## Use-Case Context

- Use-case ID: rebuild-in-working-tree (`clean-replaceable-source`)
- Ideation topic: none
- Seed path: none
- Confirmed Personas: developer--primary-user, agent--technical-role, givn-maintainer--owner

## Review Context

- Review kind: self-review
- Reason: localized read-only behavior in the shared clean-state check plus one regression scenario; no architecture boundary, dependency, data model, runtime interface, or screen changes.

## Problem / Opportunity

The clean-state check is a precondition for `givn ise clean`, `givn check tasks`, `givn archive`, and `givn upgrade`. It tells the developer whether the checkout holds tracked modifications or untracked files. On Git the read-only checks can refresh version-control bookkeeping and rewrite `.git/index`, even when the checkout is clean.

That write is invisible on an ordinary checkout. In a sandbox or a checkout whose index is owned by another user it becomes a failure: the check cannot complete, or a snapshot taken after a supposedly read-only command sees a changed index. The commands above then refuse or leave the checkout changed before they perform their real work.

Concrete example: a clean checkout with a tracked file whose modification time changed. `givn ise check --since <base>` only reads the tree and should report `Specification: match`. Its revision comparison runs `git diff`, which refreshes the index stat cache and rewrites `.git/index`; on a restricted mount the same optional write fails the read-only command. In a harness, the frozen checkout shows a changed `.git/index` even though the command only inspected the tree.

The original report suspected `git stash` and `git read-tree`. Neither exists in givn 1.0.0. The only write on this path is the clean-state check itself, which is therefore the behavior to fix.

## Proposed Solution

The read-only Git checks become strictly read-only. Status runs with optional locks disabled. The revision comparison runs against a temporary copy of the index, because the working-tree diff refreshes the index even when optional locks are disabled. Both report the same dirty paths and revision differences as before, leave the real Git index byte-identical, and complete on a checkout whose index cannot be written.

Observable outcome:

- After `givn ise clean --dry-run` and `givn ise check --since <base>`, `.git/index` has the same bytes, `git status` reports the same state, and `git ls-files` returns the same paths.
- A checkout with a read-only index still reaches the dry-run report instead of failing in the precondition.
- `givn check tasks`, `givn archive`, and `givn upgrade` inherit the same read-only witness.
- Archive staging and finalization remain write operations; only the witness before them is read-only.
- Fossil has no index and keeps its current behavior.

## Capability Routing

Route reported `EXTEND givn-workflow-enforcement (verify-change)` at 17.00, driven by the generic `givn check` wording in this proposal. The observable behavior is the dry-run clean-state check, owned by `rebuild-in-working-tree` under `clean-replaceable-source`.

| Proposed capability | Route's recommendation | Decision | Rationale (if you deviated from route) |
|---|---|---|---|
| clean-replaceable-source | `EXTEND givn-workflow-enforcement (verify-change)`, 17.00 | `EXTEND clean-replaceable-source` | The scenario observes `givn ise clean --dry-run` leaving the checkout unchanged. `verify-change` and `archive-change` keep their user actions; they only inherit the read-only witness from the shared backend. The route score comes from the proposal's mention of `givn check`, not from this action. |

## Out of Scope

- Repairing an index that is already truncated or empty.
- Sandbox user, ownership, or mount setup, and any guard wrapper around givn.
- Changing archive staging, commit creation, or the read-only rules transition.
- Changing Fossil behavior.
- Controlling writes performed by the project's own test command during `givn check tasks`.
- Changing which paths count as dirty or the existing refusal messages.
- Adding an end-to-end scenario: the capability already has its `@e2e` smoke test. The new scenario is a component-level variant of the same dry-run action.

## Open Questions

None. The problem, scope, and observable outcome are settled; no decision blocks the specs.
