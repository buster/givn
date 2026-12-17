# Use case: migrate-visual-contract

## Level

!

## Actors

- Developer

## Goal

Migrate an existing project to declared user interfaces and a durable visual
contract.

## Trigger

The developer starts a migration change for a legacy project that has no
declared user interfaces or no durable visual contract.

## Preconditions

- An existing Givn project exists on the legacy path.
- The project has existing visual evidence, screenshots, or design-system
  notes that can seed baseline references.

## Main flow

1. The developer starts one migration change and declares the project's user
   interfaces; the system freezes the declaration in the migration change's
   configuration lock.
2. The developer adds design tokens, a design system, at least one screen
   description, and visual reference steps; the system validates the visual
   contract set.
3. The developer imports existing archived screenshots or `docs/screenshots/`
   as baseline screen references; the system checks the imported files against
   the declared screen capture sizes and embeds them in the screen
   descriptions.
4. The migration change passes the normal visual review and archive flow; the
   system promotes the approved references into `docs/design/screens/`.
5. The project leaves the legacy path; later changes use the declared
   interfaces and the durable visual contract.

## Extensions

- 1: the migration change declares an invalid user interface or no user
  interface → the declaration is refused with a named error; protects the
  minimal guarantee.
- 3: no usable baseline reference exists for a declared screen → the developer
  starts without a baseline for that screen and the first normal screen reference
  becomes the canonical reference; protects the success guarantee.
- 3: an imported baseline has unexpected dimensions or type → the import is
  refused with the file and expected screen capture size named; protects the
  minimal guarantee.
- 4: the migration change is abandoned before archive → the project stays on
  the legacy path and the declaration is never activated; protects the minimal
  guarantee.

## Rules

- One migration change declares the user interfaces, introduces tokens,
  screen descriptions, and visual reference steps, and freezes the declaration
  in its config lock.
- Existing archived screenshots or `docs/screenshots/` seed canonical
  references once; the import is reviewed and approved like any visual change.
- The legacy evidence layout and transcript contract remain accepted until the
  migration change is archived; upgrade never forces the migration `(open:
  Q11)`.
- The migration follows the same review and approval rules as any visual
  change `(open: Q8, Q9)`.
- A project with `none` or `cli` migration needs no screen references; a plain
  CLI keeps the transcript contract.

## Examples

- `flugplaner` starts a migration change declaring `[web]`, moves its 21
  `docs/screenshots/*.png` into baseline screen references for the listed
  screens, and adds visual reference steps to its Playwright scenarios.
- `duty2cal` starts a migration change for `[cli, web]`: its CLI stays on
  transcripts and its web screens gain a screen description and references.
- `watn` migrates later from `[cli]` to `[tui]` when its `portable-pty`
  harness can render 80x24 and 120x40 frames.
- A project starts a migration change without valid tokens; the change cannot
  pass design review until the tokens are valid.

## Minimal guarantee

An aborted or refused migration leaves the project on the legacy path with
its previous visual evidence layout and no activated strict gates.

## Success guarantee

The project declares its user interfaces, the visual contract artifacts are
validated and archived, approved baseline references are promoted, and later
changes use the durable visual contract.

## Personas

- developer--primary-user
- givn-maintainer--owner

## Capabilities

- `visual-contract-migration` — new

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| visual-contract-migration | start a migration change for a legacy web project | Consumer migrates a web project and the first canonical references are promoted |
| visual-contract-migration | import existing screenshots as baselines | Consumer imports baselines with matching screen capture sizes |
| visual-contract-migration | abandon a migration change | Consumer keeps the legacy path unchanged |

## Includes

- none

## Extends

- none

## Out of scope

- Forcing migration during `givn upgrade`: `upgrade-a-project`.
- Promoting the declaration before archive: `declare-user-interfaces`,
  `archive-change`.
- Writing new screen content from old evidence automatically.
- Migrating a project that already declares its user interfaces.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> START["Start migration change"]
  START --> DECL["Declare user interfaces"]
  DECL --> ART["Add tokens, screen descriptions, visual reference steps"]
  ART --> IMPORT["Import baseline screen references"]
  IMPORT --> REVIEW["Normal visual review and archive"]
  REVIEW -->|archived| LIVE["Project uses the durable visual contract"]
  REVIEW -->|abandoned| LEGACY["Project stays on the legacy path"]
```
