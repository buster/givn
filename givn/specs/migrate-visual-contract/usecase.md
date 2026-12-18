<!-- givn:base-sha256:9fc57331d9f0d414a84cc84dada0d34350581aefbcc651ed9c183bbed08617a4 -->
# Use case: migrate-visual-contract

## Level

!

## Actors

- Developer

## Goal

Migrate an existing project to declared user interfaces and the durable visual contract through a normal visual change.

## Trigger

The developer starts or completes the visual migration change prepared for a project below Givn 1.1.0, or starts a migration change for a project that lacks a user interface declaration.

## Preconditions

- An initialized Givn project exists.
- For a project below Givn 1.1.0, the upgrade prepared the visual migration change unless an existing migration change or a release migration already owns the upgrade.
- For a `web` or `tui` migration, the project has existing screens and `@e2e` scenarios or a harness that can render the declared screen states.
- The project's visual harness can run through the declared `@e2e` command.

## Main flow

1. The developer opens the prepared visual migration change or starts a migration change; the change declares the project's `user-interfaces` in `givn/config.yaml`, and the change freezes the declaration in its `config-lock.yaml`.
2. The developer adds `docs/design/tokens.json`, `docs/design/design-system.md`, and the screen descriptions under `docs/design/screens/`; the system validates the durable visual contract set.
3. The developer adds `record visual reference` steps to the project's existing `@e2e` scenarios for every affected screen state and screen capture size; the project harness writes the change evidence under `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png`.
4. The migration change completes the normal design, review, approval, and archive flow; archive promotes the approved evidence to the canonical screen references under `docs/design/screens/<screen>/`.
5. The project leaves the legacy visual path; later changes use the declared interfaces and the durable visual contract.

## Extensions

- 1: the migration change declares an invalid or empty user interface or mixes `none` with another value → the system refuses the declaration with a named error and leaves `givn/config.yaml` unchanged; protects the minimal guarantee.
- 1: the project still has no `user-interfaces` declaration while its prepared migration change is unfinished or abandoned → every visual gate and check refuses the legacy path instead of accepting it; protects the success guarantee.
- 2: the migration change supplies tokens, a screen description, or references that fail the durable contract validation → the system refuses with the named invalid artifact; protects the minimal guarantee.
- 3: an `@e2e` scenario or affected screen state has no `record visual reference` step → the normal visual gate refuses the migration change; protects the success guarantee.
- 3: the project contains old legacy screenshots under `evidence/visual/<scenario-slug>/` → they are historical only; the system never imports them as canonical references; protects the minimal guarantee.
- 3: a migration change declares screen references without visual reference steps or fresh evidence → the normal review gate refuses it; protects the success guarantee.
- 4: the migration change is abandoned before archive → the project stays undeclared and the legacy visual path stays refused; existing legacy files remain untouched; protects the minimal guarantee.
- 4: the project declares `none` → the migration needs no screen references and the project stays exempt from visual artifacts and gates; protects the success guarantee.
- 4: the project declares `cli` → the migration needs no screen references and the plain CLI keeps the transcript contract; protects the success guarantee.

## Rules

- A visual migration change is a normal visual change; it declares its `user-interfaces`, carries the normal Visual Design Contract, traces, and review, and leaves the project only through the normal archive gates.
- The migration change adds `docs/design/tokens.json`, `docs/design/design-system.md`, and screen descriptions, adds `record visual reference` steps to existing `@e2e` scenarios, and generates change evidence under `evidence/visual/screens/`; canonical references are promoted only by normal archive promotion.
- There is no `Baseline references:` grammar, no migration-only evidence acceptance, and no import command; older legacy screenshots are historical only and are never auto-imported.
- The migration change does not invent project design content; an upgrade-prepared scaffold contains no token, screen description, canonical reference, or project specification change until the project fills it.
- The legacy visual path is rejected in Givn 1.1.0; an unfinished, abandoned, or absent migration does not restore legacy acceptance, and historical archived changes remain readable and untouched.
- A `none` migration declares `none` and needs no screen references; a `cli` migration declares `cli` and keeps the transcript contract.
- One project leaves the legacy path through one normal visual migration change; prepared migration changes are preserved, not overwritten, on repeated upgrades.

## Examples

- A legacy browser project receives a prepared `migrate-visual-contract-1-1-0` change; the developer declares `user-interfaces: [web]`, adds tokens, a design system and screen descriptions, adds reference steps to the existing browser scenarios, runs the harness, and archives; the canonical references are promoted.
- A legacy library project completes its migration with `user-interfaces: [none]` and no `docs/design/` artifacts.
- A legacy CLI project completes its migration with `user-interfaces: [cli]` and keeps its scenario transcripts.
- A project keeps old screenshots under `evidence/visual/<scenario-slug>/`; the migration does not copy them into `docs/design/screens/`, and a migration without reference steps or fresh evidence is refused by review.
- A developer abandons a prepared migration change; legacy screenshots stay on disk, `givn lint` still refuses the missing declaration, and no canonical reference appears under `docs/design/screens/`.

## Minimal guarantee

An aborted, invalid, or unfinished migration leaves existing project files and historical legacy evidence untouched, creates no canonical screen reference, and keeps the legacy visual path refused rather than accepted.

## Success guarantee

The project declares its user interfaces, the durable visual contract is validated and archived through the normal visual change flow, approved evidence is promoted to canonical screen references, and later changes use the declared interfaces and durable visual contract.

## Personas

- developer--primary-user
- givn-maintainer--owner

## Capabilities

- visual-contract-migration

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| visual-contract-migration | complete a prepared visual migration change | Consumer completes a prepared visual migration change and canonical references are promoted |

## Includes

- none

## Extends

- none

## Out of scope

- Preparing the migration change during upgrade: `upgrade-a-project`.
- Authoring tokens and screen descriptions: `describe-screens`.
- Promoting canonical references: `archive-change`.
- Importing legacy screenshots or accepting migration-only evidence.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> OPEN["Open prepared visual migration change"]
  OPEN --> DECL["Declare user-interfaces"]
  DECL --> ART["Add tokens, design-system, screen descriptions"]
  ART --> STEP["Add record visual reference steps to existing @e2e scenarios"]
  STEP --> EVID["Project harness writes evidence/visual/screens"]
  EVID --> NORMAL["Normal design, review, approval, archive"]
  NORMAL -->|archived| LIVE["Canonical references promoted; durable contract active"]
  NORMAL -->|abandoned| REFUSED["Legacy path stays refused; history untouched"]
```
