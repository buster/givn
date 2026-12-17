# Use case: rebuild-in-working-tree

## Level

!

## Actors

- Developer (the consumer-project owner; the Givn maintainer when Givn rebuilds itself)
- Supporting: Agent (writes the replacement from the Specification)
- Supporting: Independent verifier (confirms the frozen Specification after the rebuild)

## Goal

Rebuild replaceable source in the project working tree from the Specification,
and confirm that the Specification and the End-to-end tests stayed unchanged
while the source was replaced.

## Trigger

The developer starts a working-tree rebuild.

## Preconditions

- `ise` is effective in the project.
- `givn/ise.yaml` names the retained `keep:` entries, the `e2e:` package, and
  the replaceable `source:` roots; for a declared `web` or `tui` user
  interface it retains `docs/design/**`.
- The working tree is clean: no tracked modification, no untracked
  non-ignored file.
- One version-control backend owns the project: Git or Fossil.
- The project records at least one revision.

## Main flow

1. The developer records the rebuild decision; the system deletes the
   declared replaceable source and retains the Specification, including the
   visual contract (`docs/design/tokens.json`, screen descriptions, and
   canonical screen references).
2. The rebuild context reads the Specification and rebuilds the source; for a
   declared `web` or `tui` user interface it reads the visual contract and
   never the previous implementation in a clean-room rebuild.
3. The retained `@e2e` suite runs its visual reference steps and re-records
   every canonical screen reference as fresh visual evidence, even when
   `Behavior change: none`.
4. The system checks rebuild visual completeness: every canonical reference
   under `docs/design/screens/**` has a fresh reference with valid dimensions;
   missing or extra references refuse.
5. The system generates a rebuild visual diff comparing every frozen
   canonical screen reference with its fresh rebuild reference, for both
   `adopt` and `discard`.
6. When human approval is configured required, the developer approves the
   rebuild visual diff at a terminal; the receipt binds the visual evidence
   digest and `adopt` is blocked without it.
7. The developer records the rebuild outcome; canonical references stay
   frozen, `adopt` enters the replacement, `discard` leaves it outside the
   project, and any difference is handled as a `Rebuild finding`.

## Extensions

- 1: `givn ise clean` runs without a clean worktree → the refusal names the
  dirty path and deletes nothing; protects the minimal guarantee.
- 2: the rebuild context cannot read the visual contract from the
  Specification → the rebuild is blocked and names the missing Specification
  path; protects the minimal guarantee.
- 3: a canonical screen reference has no fresh rebuild reference → the
  completeness check refuses even when `Behavior change: none`; protects the
  success guarantee.
- 3: a fresh reference is zero-byte, invalid, or has wrong dimensions →
  completeness refuses naming the file; protects the success guarantee.
- 4: an extra fresh reference has no canonical target → the check reports and
  refuses it; protects the success guarantee.
- 5: a rebuild reference differs from the canonical reference → the diff
  records the pair and the difference is classified before any fix as one of
  the four `Rebuild finding` outcomes; protects the success guarantee.
- 6: the configured human approval is missing or stale → `adopt` refuses;
  `discard` may proceed with the report `(open: Q8, Q9)`; protects the minimal
  guarantee.
- 6: human approval is not configured → `adopt` proceeds on the automated
  visual completeness and review result; protects the success guarantee.
- 7: the rebuild re-recorded images differ visually → canonical references
  are not overwritten; the difference returns as a finding; protects the
  success guarantee.

## Rules

- The retained Specification includes `docs/design/**` whenever the project
  has a durable visual contract and `ise` is effective.
- A clean-room rebuild reads tokens, the design system, screen descriptions,
  and canonical references; it never reads the previous implementation.
- The retained `@e2e` suite keeps its visual reference steps unchanged; every
  canonical screen reference is re-recorded on every rebuild, including
  `Behavior change: none`.
- Rebuild visual completeness is fail-closed and checks every canonical
  reference, its dimensions, and absence of extra references.
- A rebuild visual diff covers all canonical references and is generated for
  both `adopt` and `discard`.
- When human approval is configured required, `adopt` requires a fresh
  `Visual approval receipt`; its default and key are `(open: Q8, Q9)`.
- Canonical references stay frozen in `keep:`; a rebuild never promotes
  re-recorded images over them; any difference is classified as a `Rebuild
  finding`.
- Interaction and animation requirements follow the screen descriptions and
  `@e2e` assertions `(open: Q14)`.
- `givn ise check --since <base>` continues to report Specification drift for
  changed or missing retained visual files.
- The rebuild outcome (`adopt` / `discard`) is recorded with the rebuild
  evidence; `discard` keeps the result outside the project.

## Examples

- A `passuff` rebuild deletes the Ratatui source, retains
  `docs/design/screens/vault.md` and its `120x40`/`80x24` references, re-runs
  the E2E suite, and records fresh SVGs for every canonical state at both
  sizes.
- The rebuilt TUI drops the 80x24 help bar; the rebuild visual diff shows the
  missing bar and the completeness or diff review blocks `adopt` until the
  difference is classified as an implementation bug.
- A rebuild has `Behavior change: none` and only a single canonical reference;
  the gate still requires its fresh re-recorded reference.
- The canonical reference remains byte-identical after `adopt`; the archive
  holds the rebuild evidence and the finding record.

## Minimal guarantee

A refused or aborted rebuild leaves the retained Specification and canonical
screen references unchanged, the working tree unchanged where the refusal
occurs, and no unapproved `adopt` outcome.

## Success guarantee

The rebuilt source passes the retained E2E suite, every canonical screen
reference has a fresh valid rebuild reference, a rebuild visual diff exists,
configured approval is verified, the Specification stayed frozen, and the
chosen outcome is recorded.

## Personas

- developer--primary-user
- agent--technical-role
- givn-maintainer--owner

## Capabilities

- `verify-rebuild-visuals` — new
- `check-frozen-specification` — modified (includes retained visual contract)

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| verify-rebuild-visuals | rebuild a TUI with canonical references | Consumer re-records every canonical reference and compares it |
| verify-rebuild-visuals | rebuild with a missing canonical reference | Consumer receives a refusal even when Behavior change is none |
| verify-rebuild-visuals | adopt without configured human approval | Consumer is blocked until a valid approval receipt exists |
| check-frozen-specification | modify a retained screen description or reference during rebuild | Consumer receives a Specification drift finding naming the path |
| verify-rebuild-visuals | discard a rebuild with visual differences | Consumer records the diff and discards without overwriting canonical references |

## Includes

- none

## Extends

- none

## Out of scope

- Deciding whether to rebuild: `create-change` (`ise-rebuild-decision`).
- Classifying a visual difference as a `Rebuild finding`: `create-change`
  (`rebuild-finding`).
- Generating the normal change diff and approval: `verify-change`.
- Authoring the visual contract: `describe-screens`.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> CLEAN["givn ise clean deletes source, keeps Specification"]
  CLEAN --> READ["Rebuild context reads visual contract"]
  READ --> BUILD["Rebuild source"]
  BUILD --> RUN["Retained @e2e suite re-records all canonical references"]
  RUN --> COMPLETE{"Every canonical reference present and valid?"}
  COMPLETE -->|no| REFUSE["Refuse naming the missing or invalid reference"]
  COMPLETE -->|yes| DIFF["Generate rebuild visual diff"]
  DIFF --> APPROVE{"Configured human approval?"}
  APPROVE -->|yes| RECEIPT["Require Visual approval receipt for adopt"]
  APPROVE -->|no| OUTCOME["Record adopt or discard"]
  RECEIPT --> OUTCOME
  OUTCOME --> FIND["Difference becomes a Rebuild finding; canonical references stay frozen"]
```
