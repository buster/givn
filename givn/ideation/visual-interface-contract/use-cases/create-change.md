# Use case: create-change

## Level

!

## Actors

- Developer
- Supporting: Authoring agent

## Goal

Create a change ready to carry from intent to executable specification.

## Trigger

The developer starts a new change.

## Preconditions

- The project is initialized as a Givn project.
- For a corrective change, an observed difference between the frozen
  End-to-end test result and the declared Specification exists and is
  available for classification.

## Main flow

1. The developer starts a change; the system writes the scaffold with a
   stable identity and records the effective add-on set and declared user
   interfaces with the change.
2. The developer writes the change's design; for a declared `web` or `tui`
   user interface the design carries a parseable `Visual Design Contract`
   naming the affected screens and states.
3. The developer or authoring agent adds a `Visual reference step` at each
   affected screen state in an `@e2e` scenario:
   `Then record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.<ext>"`.
4. The system checks the visual design contract, the screen descriptions it
   names, and the visual reference steps; design review requires them before
   sign-off.
5. For a rebuilding change, the system enforces the rebuild decision and the
   visual verification obligation; a visual difference is recorded as a
   `Rebuild finding` outcome before any fix.

## Extensions

- 1: the requested identity is invalid → the system rejects it and leaves the
  project unchanged; protects the minimal guarantee.
- 2: the declared user interface is `web` or `tui` and the design omits the
  Visual Design Contract, declares `Interface: none`, or names a mismatched
  interface → the system refuses with the missing or mismatched field named;
  protects the success guarantee.
- 2: a backend-only change in a `web` or `tui` project → the design records
  `Visual change: none` with a reason; no screen description is required;
  protects the success guarantee.
- 2: an ISE rebuild records `Visual change: none` → the system refuses it;
  protects the success guarantee.
- 3: an affected screen state has no visual reference step → the system
  refuses the check and names the screen state; protects the success
  guarantee.
- 3: a screen state is recorded by two scenarios to the same canonical path
  → the system refuses the duplicate; protects the minimal guarantee.
- 4: the project is a fresh `web` or `tui` project with an empty visual
  contract structure → the first UI change must establish tokens, the design
  system, at least one screen description, and at least one visual reference
  step; a visual-none change is refused `(open: Q12)`; protects the success
  guarantee.
- 2: the project has no declared user interface → the legacy path applies and
  the strict visual contract gate is inactive until migration; protects the
  minimal guarantee.

## Rules

- A Visual Design Contract is required for a declared `web` or `tui` user
  interface and is fail-closed against the declaration; omission, `Interface:
  none`, and unknown values refuse.
- The contract names the affected screens and screen states; the design is
  parsed before checks rely on it.
- A `Visual reference step` sits at the exact point in an `@e2e` scenario
  where the screen state is visible; it names the canonical path with screen,
  screen capture size, and state; no Gherkin tag carries a path.
- Every affected screen state named in the design has at least one visual
  reference step; a fresh UI change has at least one; the check is
  fail-closed.
- An ISE rebuild never records `Visual change: none`; it carries the visual
  verification obligation.
- A visual difference found during a rebuild is classified with exactly one
  of the existing four `Rebuild finding` outcomes before any fix.
- A project without declared user interfaces stays on the legacy path.

## Examples

- A web change adds a table-of-contents overlay; the design names `reader`
  and `toc-open`, and the scenario adds
  `Then record visual reference "docs/design/screens/reader/<screen-capture-size>--toc-open.png"`
  after opening the table of contents.
- The same project adds a backend cache fix; the design records `Visual
  change: none` with the reason "no rendered screen changes".
- A TUI rebuild changes the vault layout; design records `Rebuild decision:
  rebuild` and the visual verification obligation, and no `Visual change:
  none` is accepted.
- The developer forgets to add a visual reference step for `reader/toc-open`;
  `givn check specs` fails naming `reader` and `toc-open`.

## Minimal guarantee

A refused change leaves the project's existing visual contract and
configuration unchanged and does not create a partial change or duplicate
obligation.

## Success guarantee

A web or TUI change carries a fail-closed Visual Design Contract, a screen
description and visual reference steps for every affected screen state, and,
when rebuilding, the required visual verification obligation and finding
classification.

## Personas

- developer--primary-user
- agent--technical-role
- givn-maintainer--owner

## Capabilities

- `visual-design-contract` — modified
- `visual-reference-step` — new
- `ise-rebuild-decision` — modified
- `rebuild-finding` — modified

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| visual-design-contract | author a web or TUI change design | Consumer receives the fail-closed visual design contract check |
| visual-design-contract | omit the contract or declare Interface: none | Consumer receives a named refusal |
| visual-reference-step | add a visual reference step mid-scenario | Consumer validates the canonical path and affected screen states |
| visual-reference-step | omit a step for an affected screen state | Consumer receives a refusal naming the screen state |
| ise-rebuild-decision | design a TUI rebuild with visual-none | Consumer receives a refusal and the visual verification obligation is required |
| rebuild-finding | classify a visual rebuild difference | Consumer records one of the four finding outcomes before any fix |

## Includes

- none

## Extends

- none

## Out of scope

- Running the `@e2e` suite and writing visual evidence: `verify-change` and
  the project harness.
- Reviewing and approving the visual diff: `verify-change`.
- Promoting references: `archive-change`.
- The durable screen descriptions and tokens: `describe-screens`.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> DESIGN["Write design with Visual Design Contract"]
  DESIGN --> CHECK{"Declared interface is web or tui?"}
  CHECK -->|no| LEGACY["Legacy path or visual-none with reason"]
  CHECK -->|yes| STEP["Add visual reference steps for affected screen states"]
  STEP --> VALIDATE["Check design contract, descriptions, and steps"]
  VALIDATE -->|missing| REFUSE["Refuse naming the missing contract or screen state"]
  VALIDATE -->|ok| REVIEW["Design review sign-off"]
  REVIEW --> REBUILD{"Rebuild?"}
  REBUILD -->|yes| OBLIG["Visual verification obligation and finding classification"]
  REBUILD -->|no| READY["Change ready for implementation"]
```
