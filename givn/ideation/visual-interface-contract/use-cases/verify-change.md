# Use case: verify-change

## Level

!

## Actors

- Developer
- Supporting: Reviewer

## Goal

Check a change for structural validity, applicable verification evidence, and
completed review without treating advisory structural matches as proof or
blockers.

## Trigger

The developer requests verification of a change, the project-health check, or
the `@e2e` suite of a visual change.

## Preconditions

- The change artifacts and active specifications are available.
- The project declares a `web` or `tui` user interface for the visual
  contract checks to apply; otherwise the legacy path applies.
- The `@e2e` package accepts the project's visual reference step
  implementation.

## Main flow

1. The `@e2e` suite runs; its visual reference steps render the current
   screen state at each declared screen capture size and write the image to
   `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.<ext>`.
2. The system checks visual reference completeness for the delta: every
   visual reference step has a valid image, its dimensions match the declared
   screen capture size, and no two steps wrote the same target in the run.
3. The system generates `visual-diff.md` with a before canonical screen
   reference (`docs/design/screens/...`) and after visual evidence
   (`evidence/visual/screens/...`) pair for every affected screen state and
   screen capture size, including new, removed, and renamed references.
4. The reviewer records the visual verdict in `review.md` after inspecting the
   diff and the screen descriptions.
5. When human visual approval is required, the developer runs
   `givn visual approve --change <id>` at a terminal; the system writes a
   `Visual approval receipt` bound to a digest of the change's visual
   evidence.
6. The completed-review check verifies the visual gate and, when required,
   the approval receipt against the current evidence digest.

## Extensions

- 1: a visual reference step is missing from the delta for a state named in
  the design → completeness refuses and names the screen state; protects the
  success guarantee.
- 1: a step writes a duplicate target in the same run or writes under
  `docs/design/` during the change → the run refuses with the target named;
  protects the minimal guarantee.
- 2: an image is zero-byte, has an invalid header, or its dimensions do not
  match the screen capture size → completeness refuses and names the file;
  protects the success guarantee.
- 3: a canonical reference has no after image, or an after image has no
  canonical before → the diff report records it as new, removed, or missing
  and completeness refuses a missing affected screen state; protects the
  success guarantee.
- 4: the verdict is `UNVERIFIED` or absent → review is blocked; protects the
  success guarantee.
- 4: the required human approval is missing, or the agent wrote `PASS`
  without the approval receipt → the system refuses; protects the success
  guarantee `(open: Q9)`.
- 5: the developer approves, then edits a visual evidence file or production
  code → the receipt digest no longer matches and the next check refuses;
  protects the success guarantee.
- 6: human approval is not required by configuration → the visual gate passes
  on the automated completeness and review verdict without a receipt;
  protects the success guarantee `(open: Q8)`.

## Rules

- Visual evidence lives under
  `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.<ext>` and
  is valid image data; terminal or TUI images are rendered by the project
  harness, not by givn.
- A visual reference step sits mid-scenario at the visible state; its target
  path is the canonical screen description path with the screen capture size
  and state placeholders resolved.
- A change never writes canonical references under `docs/design/screens/`
  during the visual reference step; promotion happens only at archive.
- Completeness checks every visual reference step of the affected delta and
  is fail-closed; duplicate targets refuse.
- `visual-diff.md` lists every affected screen state and screen capture size
  with relative valid links to before and after; it is generated, not
  hand-written.
- When human approval is configured required, `VISUAL-REVIEW: PASS` alone is
  insufficient; the receipt is issued at a terminal and binds the evidence
  digest `(open: Q9)`.
- A receipt becomes stale when any visual evidence file or production source
  changes after approval.
- The approval requirement is configured per project; its default and key are
  `(open: Q8)`.
- Removed references are listed in the diff and checked for orphan links
  `(open: Q13)`.
- Interaction and animation checks follow the screen descriptions and
  `@e2e` assertions `(open: Q14)`.

## Examples

- A change to `reader/toc-open` produces `desktop--toc-open.png` and
  `mobile--toc-open.png`; `visual-diff.md` shows the old canonical files
  beside the new evidence files.
- The developer approves after opening `visual-diff.md`; `givn visual approve`
  writes a receipt with the digest of all evidence files; a later edit to one
  PNG invalidates the receipt.
- A TUI change produces `vault/120x40--default.svg` and
  `vault/80x24--default.svg`; the completeness check validates both files.
- The harness writes the same `reader/desktop--default.png` twice in one run;
  the run refuses.
- A PNG is zero bytes or has the wrong dimensions; the check fails naming the
  file.

## Minimal guarantee

A failed visual check leaves the previous canonical references and the
existing change state unchanged and produces no passing receipt.

## Success guarantee

The review carries valid visual evidence for every affected screen state, a
generated visual diff report, a recorded verdict, and, when required, an
approval receipt matching the current visual evidence digest.

## Personas

- developer--primary-user
- agent--technical-role

## Capabilities

- `visual-review-gate` — modified
- `visual-diff-report` — new
- `visual-approval` — new

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| visual-review-gate | run an `@e2e` scenario with a visual reference step | Consumer validates evidence files and dimensions |
| visual-review-gate | omit a screen reference for an affected screen state | Consumer receives a refusal naming the screen state |
| visual-diff-report | generate the visual diff for an affected screen | Consumer sees before and after pairs in `visual-diff.md` |
| visual-approval | approve a visual diff at a terminal | Consumer writes an approval receipt bound to the evidence digest |
| visual-approval | change a reference after approval | Consumer receives a stale-receipt refusal |
| visual-review-gate | use the legacy evidence layout in a legacy project | Consumer keeps the legacy visual gate behavior |

## Includes

- none

## Extends

- none

## Out of scope

- Producing rendered images: the project's E2E harness.
- Promoting references into `docs/design/screens/`: `archive-change`.
- Durable screen descriptions and tokens: `describe-screens`.
- Re-checking a rebuild's completeness check: `rebuild-in-working-tree`.

## Diagram

```mermaid
flowchart TB
  HARNESS([E2E harness]) --> RUN["Run @e2e visual reference steps"]
  RUN --> EVIDENCE["Write visual evidence per screen capture size"]
  EVIDENCE --> CHECK{"Complete and valid?"}
  CHECK -->|no| REFUSE["Refuse naming the missing or invalid reference"]
  CHECK -->|yes| DIFF["Generate visual-diff.md before/after report"]
  DIFF --> VERDICT["Reviewer records visual verdict"]
  VERDICT --> NEED{"Human approval required?"}
  NEED -->|yes| APPROVE["Developer runs givn visual approve at TTY"]
  APPROVE --> RECEIPT["Write Visual approval receipt with evidence digest"]
  NEED -->|no| PASS["Automated visual gate passes"]
  RECEIPT --> VERIFY["Verify receipt digest on review"]
```
