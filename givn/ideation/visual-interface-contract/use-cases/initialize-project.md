# Use case: initialize-project

## Level

!

## Actors

- Developer
- Supporting: Authoring agent

## Goal

Set up a Givn project and its agent integrations.

## Trigger

The developer initializes a new Givn project or runs project setup.

## Preconditions

- The target directory is available for a Givn project.

## Main flow

1. The developer runs `givn init`; the system creates the project scaffold,
   configuration, and selected agent integrations.
2. The system asks for the project's user interfaces and records the
   declaration through `declare-user-interfaces`; a library, API, or
   machine-only project may declare `none`.
3. The project configuration and managed files are written; `docs/design/**`
   remains in the Ise scaffold seed when `ise` is enabled.
4. For a project declaring `web` or `tui`, the setup guidance names the
   required durable visual contract artifacts and the first UI change
   obligation.

## Extensions

- 2: the developer skips or leaves the user interface declaration unset →
  the project stays on the legacy path with an advisory and no strict visual
  gate; protects the minimal guarantee.
- 2: the declaration contains an unknown value → the system refuses it and
  does not write a configuration with an invalid declaration; protects the
  minimal guarantee.
- 3: `ise` is not enabled → `docs/design/**` is not part of an Ise seed and
  no Ise visual boundary applies; protects the success guarantee.
- 4: the project declares `none` → no visual contract artifacts are required
  and the project stays exempt; protects the success guarantee.

## Rules

- Initialization records the user interfaces through `declare-user-interfaces`
  and does not invent a declaration the developer did not choose.
- A project declaring `web` or `tui` receives the visual contract guidance;
  a library or API declaring `none` stays exempt.
- `docs/design/**` is seeded when `ise` is effective; the seed never creates
  design tokens or screen descriptions out of nothing.
- The existing initialization behavior for addons, skills, and managed files
  remains unchanged.

## Examples

- A new web project declares `[web]` during `givn init`; its configuration
  records the declaration and the guidance names `docs/design/tokens.json`,
  `docs/design/design-system.md`, and a first screen description.
- A new Rust library declares `[none]`; no visual contract guidance or
  artifacts apply.
- A new project leaves the interface declaration unset; it stays on the
  legacy path with an advisory.
- A new project declares an unknown value; the initialization refuses the
  invalid declaration and keeps the configuration valid.

## Minimal guarantee

A refused or skipped declaration leaves a valid project configuration and
activates no strict visual gate.

## Success guarantee

The project is initialized with its selected addons and agent integrations,
its user interface declaration is recorded when chosen, and the declared
visual path is known.

## Personas

- developer--primary-user
- givn-maintainer--owner

## Capabilities

- `initialize-a-project` — modified

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| initialize-a-project | initialize a web project with a declaration | Consumer records user interfaces and receives the visual contract guidance |
| initialize-a-project | initialize a library with none | Consumer sees no visual contract requirement |
| initialize-a-project | initialize without a declaration | Consumer keeps the legacy path with an advisory |

## Includes

- none

## Extends

- none

## Out of scope

- Selecting gates and freezing the declaration: `declare-user-interfaces`.
- Creating tokens and screen descriptions: `describe-screens`.
- Migrating an existing project: `migrate-visual-contract`.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> INIT["givn init"]
  INIT --> ASK["Declare user interfaces"]
  ASK -->|web or tui| VIS["Visual contract guidance"]
  ASK -->|none| EXEMPT["Project stays exempt"]
  ASK -->|unset| LEGACY["Legacy path with advisory"]
  ASK -->|invalid| REFUSE["Refuse invalid declaration"]
```
