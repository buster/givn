# Use case: upgrade-a-project

## Level

!

## Actors

- Project maintainer
- Supporting: Authoring agent

## Goal

Cross a supported release gap with reviewable managed revisions, preserving
user-owned content and accurately reporting recovery from a committed
checkpoint.

## Trigger

The maintainer upgrades Givn.

## Preconditions

- The project configuration and repository state are available.
- Git or Fossil is selected, with a clean-state witness and a committed
  version-control checkpoint.

## Main flow

1. The maintainer requests `givn upgrade`; the system resolves the project's
   configured user interfaces and addons.
2. The system applies the managed revision to the project's owned and
   managed files.
3. When the project has no declared user interfaces, the system reports the
   legacy path as an advisory; it keeps the legacy evidence layout and gate
   behavior.
4. When the project declares `web` or `tui`, the system refreshes the
   guidance and checks for the visual contract artifacts without rewriting
   project-authored screen descriptions or references.
5. The upgrade records the managed revision and preserves user-owned
   content and the committed checkpoint.

## Extensions

- 1: the project is a legacy project without declared user interfaces → the
  upgrade reports an advisory and does not force the migration
  `(open: Q11)`; protects the success guarantee.
- 3: the project's existing `givn/ise.yaml` lacks `docs/design/**` while a
  durable visual contract exists → the upgrade reports the missing retained
  entry and does not rewrite the project-edited file; protects the minimal
  guarantee.
- 4: a project-authored token file, screen description, or canonical
  reference differs from the scaffold → it stays byte-for-byte; protects the
  minimal guarantee.
- 4: the project's visual contract structure is missing on an already
  declared `web`/`tui` project → the upgrade reports the missing artifact and
  does not invent tokens or screen descriptions; protects the minimal
  guarantee.

## Rules

- Upgrade never activates strict visual gates silently; a project without
  declared user interfaces stays on the legacy path with an advisory.
- Upgrade never forces migration to the durable visual contract; migration is
  the separate `migrate-visual-contract` change `(open: Q11)`.
- Upgrade never rewrites project-owned visual contract files; scaffolding
  happens only when absent, following the existing managed-file policy.
- For a declared `web` or `tui` user interface, upgrade guidance names the
  visual contract requirements without inventing content.
- The existing upgrade guarantees, managed allowlist, and recovery behavior
  remain unchanged.

## Examples

- `duty2cal`, `watn`, and `flugplaner` run `givn upgrade`: none of them has a
  visual contract declaration yet, so all stay on the legacy path with an
  advisory and keep their current evidence layout until they run a migration
  change.
- A newly declared web project with `docs/design/tokens.json` runs upgrade;
  its edited tokens and screen descriptions stay byte-identical.
- A legacy project with `ise: true` but no `docs/design/**` in `keep:` gets
  an advisory about the missing retained visual contract; its `ise.yaml`
  stays untouched.

## Minimal guarantee

An upgrade leaves every user-owned visual contract file and project-edited
Ise configuration byte-for-byte unchanged and activates no unapproved strict
gate.

## Success guarantee

The upgrade crosses the release gap with a reviewable managed revision,
preserves user-owned visual content, and reports the project's legacy or
declared visual path truthfully.

## Personas

- developer--primary-user
- givn-maintainer--owner

## Capabilities

- `apply-a-managed-upgrade` — modified

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| apply-a-managed-upgrade | upgrade a legacy project | Consumer sees the advisory and keeps the legacy visual path |
| apply-a-managed-upgrade | upgrade a declared web project | Consumer keeps project-authored visual files byte-identical |
| apply-a-managed-upgrade | upgrade with a missing retained visual contract entry | Consumer sees the advisory and the Ise configuration stays untouched |

## Includes

- none

## Extends

- none

## Out of scope

- The migration change itself: `migrate-visual-contract`.
- Declaring user interfaces: `declare-user-interfaces`.
- Writing or validating screen descriptions: `describe-screens`.

## Diagram

```mermaid
flowchart TB
  DEV([Project maintainer]) --> UPGRADE["givn upgrade"]
  UPGRADE --> DECL{"Declared user interfaces?"}
  DECL -->|no| LEGACY["Report legacy advisory; no forced migration"]
  DECL -->|yes| KEEP["Refresh managed files; keep project visual files byte-identical"]
  LEGACY --> DONE["Upgrade revision recorded"]
  KEEP --> DONE
```
