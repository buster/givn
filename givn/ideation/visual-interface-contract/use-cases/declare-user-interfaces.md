# Use case: declare-user-interfaces

## Level

!

## Actors

- Developer
- Supporting: Givn

## Goal

Declare the user interfaces of the project so the visual contract gates apply.

## Trigger

The developer initializes the project's interface declaration or changes it
in project configuration.

## Preconditions

- An initialized Givn project exists.

## Main flow

1. The developer declares one or more user interfaces for the project; the
   system records the declaration in project configuration and validates the
   values.
2. The system resolves the effective gates for the declaration and freezes
   the declaration in the active change's configuration lock.
3. The developer or an agent reads the effective configuration; the system
   reports the active visual contract obligations for the declared user
   interfaces.

## Extensions

- 1: the declaration contains an unknown value → the system refuses it with
  a named error and keeps the previous declaration; protects the minimal
  guarantee.
- 1: the declaration is empty → the system refuses it and keeps the previous
  declaration; protects the minimal guarantee.
- 2: a change is active and the declaration is edited → the change lock holds
  the declaration from change start; the edit applies only to later changes;
  protects the success guarantee.
- 3: the project has no interface declaration → the system reports the
  legacy path and an advisory notice, activates no strict visual gate, and
  rewrites nothing; protects the minimal guarantee.
- 3: the declaration is `none` → libraries, APIs, and machine-only tools stay
  exempt from visual artifacts and visual gates; protects the success
  guarantee.
- 3: the declaration is `cli` → the CLI keeps the transcript contract and
  needs no screen references; protects the success guarantee.

## Rules

- A user interface is declared as one or more of `web`, `tui`, `cli`, `none`;
  hybrids use a list (for example `[cli, web]`).
- The declaration lives at the project level in project configuration; its
  exact key and file shape are `(open: Q10)`.
- `web` and `tui` activate the fail-closed visual contract gates; `cli`
  keeps the transcript contract; `none` exempts non-UI projects.
- An unknown value is refused and never fails open.
- The declaration is frozen in the active change's configuration lock and
  cannot be switched by a mid-change edit.
- A project without a declaration stays on the legacy path until a deliberate
  migration change; upgrade never activates strict gates silently `(open:
  Q11)`.

## Examples

- `duty2cal` declares `[cli, web]`: the CLI keeps its transcript contract and
  the browser converter gains the web visual contract gates.
- `watn` declares `[tui]`: every changed screen needs a screen description
  and a canonical screen reference per terminal size.
- A library declares `[none]`: no `docs/design/tokens.json`, no screen
  description, and no visual gate applies.
- The developer writes `[web app]`: the declaration is refused and the
  previous declaration stays effective.

## Minimal guarantee

A refused declaration leaves the previous declaration effective and no
configuration file is rewritten.

## Success guarantee

The project declares valid user interfaces, the effective gates follow the
declaration, and the active change carries the frozen declaration.

## Personas

- developer--primary-user
- givn-maintainer--owner

## Capabilities

- `user-interface-declaration` — new

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| user-interface-declaration | declare `web` or `tui` in a web or TUI project | Consumer declares user interfaces and the visual contract gates become active |
| user-interface-declaration | declare `[cli, web]` for a hybrid project | Consumer declares a hybrid and both contracts apply |
| user-interface-declaration | declare `none` for a library | Consumer declares no user interface and the project stays exempt |
| user-interface-declaration | declare an unknown value | Consumer receives a refusal and the previous declaration stays effective |

## Includes

- none

## Extends

- none

## Out of scope

- Authoring screen descriptions and tokens: `describe-screens`.
- Migrating a legacy project's visual artifacts: `migrate-visual-contract`.
- Changing `run.product_type` or command declarations.
- Any change to the `ise` addon's opt-in default.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> DECL["Declare user interfaces"]
  DECL --> VALIDATE{"Valid values?"}
  VALIDATE -->|no| REFUSE["Refuse and keep previous declaration"]
  VALIDATE -->|yes| STORE["Record in project configuration"]
  STORE --> GATES["Resolve effective gates"]
  STORE --> FREEZE["Freeze in active change config lock"]
```
