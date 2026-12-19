<!-- givn:base-sha256:2733a29473e063752b4d88e3368b16db2ef698b07983ec8ee6823a7342621b98 -->
# Use case: declare-user-interfaces

## Level

!

## Actors

- Developer
- Supporting: Givn

## Goal

Declare the user interfaces of the project so the visual contract gates apply.

The delta: an absent declaration is refused by every visual gate in Givn 1.1.0;
legacy acceptance is removed and the migration path is a normal visual change.

## Trigger

The developer records or changes the project's user interface declaration in `givn/config.yaml`, or initializes a project.

## Preconditions

- An initialized Givn project exists.

## Main flow

1. The developer declares one or more `User interface` values for the project with the top-level `user-interfaces` policy key in `givn/config.yaml`; a single scalar or a list for a hybrid is accepted.
2. The system validates the declared values and resolves the active gates: `web` and `tui` activate the fail-closed visual contract gates, `cli` keeps the transcript contract, and `none` exempts libraries, APIs, and machine-only tools.
3. When a change starts, the system freezes the declaration in the change's `config-lock.yaml`; the active change resolves its gates from that frozen declaration.
4. The system reports the effective user interfaces and the active obligations through `givn status`, `givn check design`, and the served guidance.

## Extensions

- 1: the declaration is empty, contains an unknown value, repeats a value, uses the bare `interfaces` key, or combines `none` with another value → the system refuses it with a named error, exits non-zero, and leaves `givn/config.yaml` byte-for-byte unchanged; protects the minimal guarantee.
- 1: `givn init` is given an invalid declaration → initialization refuses before writing `givn/config.yaml`; protects the minimal guarantee.
- 3: a change is active and the project declaration is edited → the active change keeps the declaration from its change lock and the edit applies to later changes; protects the success guarantee.
- 4: the project has no `user-interfaces` key → the system reports the legacy path and that the legacy visual path is rejected in Givn 1.1.0 on `givn status`, and every visual gate and check refuses with the named missing declaration; it activates no legacy visual gate and rewrites nothing; protects the minimal guarantee.
- 4: the declaration is `none` → the project stays exempt from visual artifacts and visual gates; protects the success guarantee.
- 4: the declaration is `cli` → the CLI keeps the transcript contract and needs no screen references; protects the success guarantee.

## Rules

- A `User interface` is declared with the top-level `user-interfaces` policy key in `givn/config.yaml`; accepted values are `web`, `tui`, `cli`, and `none`.
- The declaration accepts a single scalar (`user-interfaces: tui`) or a list for a hybrid (`user-interfaces: [cli, web]`); duplicates, an empty list, an empty scalar, an unknown value, and a list that combines `none` with another value are refused by name without rewriting the file.
- The bare `interfaces` key is never the declaration; it is refused by name as a misnamed declaration instead of being ignored or read as absence.
- `web` and `tui` activate the fail-closed visual contract gates; `cli` keeps the transcript contract; `none` exempts non-UI projects.
- The declaration is frozen in the change's `config-lock.yaml` when the change starts; the active change reads its frozen declaration and a mid-change edit applies only to later changes.
- A project without a `user-interfaces` key has no accepted legacy visual path in Givn 1.1.0: `givn status` reports `User interfaces: legacy` and the rejection, while `givn lint`, `givn lint --change`, `givn check design`, `givn check review`, and `givn archive` refuse with a named error that tells the developer to declare `user-interfaces`; historical archived changes stay readable and untouched.
- An undeclared project is migrated through the normal visual migration change prepared by `givn upgrade`; the project declaration is added to the migration change and no legacy contract marker advisory is issued.
- A library may start with `user-interfaces: [none]` and later change the declaration to `web`, `tui`, or `cli`; from that point the first change that declares a visual interface triggers the durable visual structure requirement in `create-change`.
- An unrecognized or empty declaration is refused and never fails open.
- `run.product_type` does not select the visual contract gates.

## Examples

- `duty2cal` declares `user-interfaces: [cli, web]`: the CLI keeps its transcript contract and the web screens carry the visual contract gates.
- `watn` declares `user-interfaces: [tui]`: a changed screen needs a screen description and canonical references per terminal size.
- A library declares `user-interfaces: [none]`: no tokens file, screen description, or visual gate applies; it may later change the declaration to `web`, and its next UI change then establishes the visual structure.
- A developer writes `user-interfaces: [web app]`: the declaration is refused and `givn/config.yaml` stays unchanged.
- A developer writes the bare `interfaces: [web]` key: the declaration is refused by name and `givn/config.yaml` stays unchanged.
- A developer edits `user-interfaces` from `[web]` to `[tui]` after a change started: the active change keeps the `web` gates and the next change uses `tui`.
- A project with no `user-interfaces` key runs `givn lint`: the command exits non-zero, names `user-interfaces`, and states that the legacy visual path is rejected in Givn 1.1.0; the configuration stays byte-for-byte unchanged.
- A project with a prepared visual migration change runs `givn status`: it reports `User interfaces: legacy`, the rejection, and the prepared change id without rewriting anything.

## Minimal guarantee

A refused declaration leaves the previous declaration effective and no configuration file is rewritten.

## Success guarantee

The project declares valid user interfaces, the effective gates follow the declaration, and the active change carries the frozen declaration in its change lock.

## Personas

- developer--primary-user
- givn-maintainer--owner

## Capabilities

- user-interface-declaration

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| user-interface-declaration | declare user interfaces in `givn/config.yaml` and observe the active gate | Consumer declares user interfaces and the visual contract gates become active |

## Includes

- none

## Extends

- none

## Out of scope

- Authoring screen descriptions and tokens: `describe-screens`.
- Migrating a legacy project's declaration and visual artifacts: `migrate-visual-contract`.
- Changing `run.product_type`, the `ise` addon opt-in default, or command settings.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> DECL["Declare user interfaces in givn/config.yaml"]
  DECL --> VALIDATE{"Valid values?"}
  VALIDATE -->|no| REFUSE["Refuse by name; keep previous bytes"]
  VALIDATE -->|yes| STORE["Resolve effective gates"]
  STORE --> LOCK["Freeze declaration in change config lock"]
  STORE --> STATUS["Report effective user interfaces and advisory"]
```
