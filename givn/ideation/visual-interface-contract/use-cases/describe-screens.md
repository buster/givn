# Use case: describe-screens

## Level

!

## Actors

- Developer

## Goal

Describe the project's visual interface through durable screen descriptions and
tokens.

## Trigger

The developer establishes the visual contract of a fresh UI project or adds,
changes, or removes a screen, state, or token in a UI project.

## Preconditions

- The project declares a user interface containing `web` or `tui`
  (`declare-user-interfaces`), or the change that makes it effective is in
  progress.
- The developer owns the visual design of the project.

## Main flow

1. The developer records machine-readable design values in
   `docs/design/tokens.json`; the system validates the token schema, contrast,
   reduced motion, and declared screen capture sizes.
2. The developer writes or updates `docs/design/screens/<screen>.md` with the
   screen's visual hierarchy, layout per screen capture size, overlays, focus
   flow/keymap, motion, and embedded links to its screen references; the
   system checks that every referenced screen description resolves and that
   every canonical screen reference is embedded.
3. The developer records a fresh visual contract structure for a new UI
   project: tokens, global design rules, at least one screen description, and
   at least one visual reference step with a reference.
4. The developer removes or renames a screen, state, or reference; the system
   records the removal and refuses a dead link or orphan reference.
5. The system reports the validated visual contract set to the phases that
   read it: change design, review, archive, and rebuild.

## Extensions

- 1: a token value is malformed, a colour pair fails contrast, a
  reduced-motion definition is missing, or a screen capture size is invalid →
  the system refuses with a named finding and keeps the previous valid state;
  protects the minimal guarantee.
- 2: a screen description is missing required sections, embeds no reference,
  or links to a missing file → the system refuses with the screen and the
  missing item named; protects the minimal guarantee.
- 3: the first UI change records `Visual change: none` while the visual
  contract structure is empty → the system refuses it and names the missing
  artifacts `(open: Q12)`; protects the success guarantee.
- 4: a removed screen leaves an unembedded canonical file in
  `docs/design/screens/` → the system refuses the orphan or requires explicit
  removal `(open: Q13)`; protects the success guarantee.
- 5: the declared user interfaces are `none` or `cli` → no visual contract
  set is required; the project remains exempt or keeps transcripts; protects
  the success guarantee.

## Rules

- Durable visual artifacts are exactly `docs/design/tokens.json`,
  `docs/design/design-system.md`, and `docs/design/screens/<screen>.md` with
  embedded references under `docs/design/screens/<screen>/`; no separate
  handbook and no mapping manifest exist.
- `design-system.md` carries global rules and an index without copying token
  values from `tokens.json`.
- A screen description states hierarchy, layout per screen capture size,
  overlays, focus/keymap, and motion; it embeds every canonical screen
  reference of the screen.
- A screen reference belongs to exactly one screen state and screen capture
  size; file names follow `<screen>/<screen-capture-size>--<state>.<ext>`.
- Interaction and animation requirements live in the screen description plus
  `@e2e` assertions and reduced-motion checks; whether additional recorded
  animation evidence is required is `(open: Q14)`.
- A fresh web or TUI project must establish tokens, a design system, at least
  one screen description, and at least one visual reference step before a
  visual-none change can pass `(open: Q12)`.
- Removal or rename of a screen, state, or reference leaves no orphan file and
  no dead link `(open: Q13)`.
- A library, API, or machine-only project with declared `none` carries none of
  these artifacts and stays exempt.

## Examples

- A reading application records `docs/design/tokens.json` with text, spacing,
  colour, and motion tokens, and `docs/design/screens/reader.md` embedding
  `reader/desktop--default.png`, `reader/mobile--default.png`, and
  `reader/desktop--toc-open.png`.
- A TUI project records `docs/design/screens/vault.md` with the 120x40
  two-pane layout, the 80x24 single-pane fallback, and embedded renders
  `vault/120x40--default.svg` and `vault/80x24--default.svg`.
- A fresh web project's first change adds `tokens.json`, `design-system.md`,
  `screens/plan-form.md`, and a visual reference step in an `@e2e` scenario.
- A developer removes the `toc-open` state from `reader.md` and forgets its
  two image files; the orphan check names both files.

## Minimal guarantee

A refused token or screen description leaves the previous valid visual
contract intact and no file is silently deleted.

## Success guarantee

Every declared screen has a validated description with embedded canonical
references, `tokens.json` passes its checks, and the visual contract set is
available to design, review, archive, and rebuild.

## Personas

- developer--primary-user
- external-contributor--open-source-consumer
- givn-maintainer--owner

## Capabilities

- `visual-tokens` — new
- `screen-descriptions` — new

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| visual-tokens | record design tokens | Consumer validates the design system token set |
| visual-tokens | record invalid contrast or motion | Consumer receives a named refusal and the previous tokens stay |
| screen-descriptions | describe a screen with embedded references | Consumer validates the screen description and embedded references |
| screen-descriptions | remove a screen state and leave orphan references | Consumer receives a refusal naming the orphan references |
| screen-descriptions | start a fresh web project with a visual-none first change | Consumer receives a refusal naming the missing visual contract structure |

## Includes

- none

## Extends

- none

## Out of scope

- Running `@e2e` and producing change-scoped visual evidence:
  `verify-change`, `create-change`.
- Promoting references into `docs/design/screens/`: `archive-change`.
- Rendering terminal frames: the project's E2E harness.
- Approving visual differences: `verify-change`.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> TOK["Record design tokens"]
  TOK --> VTOK["Validate token schema, contrast, motion, sizes"]
  DEV --> DESC["Write screen description and embed references"]
  DESC --> VDESC["Validate description, links, and embedded references"]
  VTOK --> OK{"Valid?"}
  VDESC --> OK
  OK -->|no| REFUSE["Name the missing or invalid item; keep previous state"]
  OK -->|yes| AVAILABLE["Visual contract set available to design, review, archive, rebuild"]
```
