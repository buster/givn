# Use case: configure-ise

## Level

!

## Actors

- Developer
- Supporting: Authoring agent (reads the Ise configuration before authoring a change)

## Goal

Declare the boundary between the Specification and the Source code in the Ise
configuration.

## Trigger

The developer changes a `keep:` or `e2e:` entry, a replaceable `source:` root,
or a durable contract moves to another path.

## Preconditions

- The project is initialized.
- `ise` is effective.
- The Ise configuration is present from project setup or upgrade.
- The project is the developer's to configure.

## Main flow

1. The developer maps each retained Specification path to a `keep:` entry,
   names the End-to-end package under `e2e:`, and lists the replaceable
   `source:` roots in `givn/ise.yaml`; for a project with a durable visual
   contract the `keep:` entries include `docs/design/**`.
2. The developer saves the changed Ise configuration; the system validates it
   against the strict schema before any reader acts on it.
3. The system exposes the resolved `keep:`, `e2e:`, and `source:` entries to
   the flows that read them, including the visual contract and rebuild checks.

## Extensions

- 1: the project has a durable visual contract under `docs/design/` and
  `keep:` omits `docs/design/**` while `ise` is effective → the system reports
  the missing retained visual contract or refuses as the schema requires;
  protects the success guarantee.
- 2: an unknown key, repeated key, omitted key, missing `source:` list, or
  entry outside the project → the refusal names the condition and nothing is
  read; protects the minimal guarantee.
- 2: the Ise configuration cannot be read or parsed → the refusal names the
  file and reason and exits 1; protects the minimal guarantee.
- 1: `ise` is not effective → the Ise configuration is never read, and a file
  left in the tree is preserved; protects the success guarantee.

## Rules

- The Ise configuration is `givn/ise.yaml`, holding exactly three keys:
  `keep:`, `e2e:`, and `source:`.
- While `ise` is effective and the project has a durable visual contract,
  `docs/design/**` is part of the retained Specification (`keep:`), so a
  clean-room rebuild may read tokens, screen descriptions, and canonical
  references and `givn ise check` guards them.
- `keep:` holds the retained Specification entries: behaviour specifications,
  vocabulary and structural model, templates and static rebuild inputs,
  contracts and build manifests, technical limits, and the durable visual
  contract when present.
- The scaffold seeds `docs/design/**`; an existing project upgrade adds it
  when `ise` becomes effective and never rewrites a project-edited file.
- The strict schema refusals and advisory findings of the existing contract
  stay unchanged.
- The Ise configuration is project-owned text; no refusal rewrites it.

## Examples

- A project with `docs/design/tokens.json` and `docs/design/screens/reader.md`
  lists `docs/design/**` in `keep:`; `givn ise check` reports no Specification
  drift when the rebuild leaves those files untouched.
- A project edits `docs/design/screens/reader.md` after `givn ise clean`;
  `givn ise check --since <base>` names the changed retained path.
- A project with no durable visual contract leaves `docs/design/**` absent
  or empty; no missing-path refusal occurs.
- A project writes a fourth key in `givn/ise.yaml`; the refusal names it and
  reads nothing.

## Minimal guarantee

A refused Ise configuration leaves the previous file byte-for-byte unchanged
and exposes no partial entry set.

## Success guarantee

The Ise configuration names exactly the three keys, the durable visual
contract is retained under `keep:` when it exists, and the resolved entries are
available to the flows that read them.

## Personas

- developer--primary-user
- agent--technical-role
- givn-maintainer--owner

## Capabilities

- `ise-config` — modified

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| ise-config | declare `keep:` with `docs/design/**` | Consumer retains the visual contract in the Specification |
| ise-config | omit `docs/design/**` while a visual contract exists | Consumer receives a refusal or finding naming the retained visual contract |
| ise-config | change a retained visual file after clean | Consumer receives a Specification drift finding naming the path |

## Includes

- none

## Extends

- none

## Out of scope

- Building the durable visual contract: `describe-screens`.
- Running a rebuild and verifying its visuals: `rebuild-in-working-tree`.
- The upgrade's scaffolding policy: `upgrade-a-project`.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> EDIT["Edit keep, e2e, source"]
  EDIT --> HAS{"Durable visual contract?"}
  HAS -->|yes| KEEP["Require docs/design/** in keep when ise effective"]
  HAS -->|no| VALIDATE["Validate strict schema"]
  KEEP --> VALIDATE
  VALIDATE -->|refused| REFUSE["Name the condition; read nothing"]
  VALIDATE -->|accepted| READERS["Entries available to findings and rebuild"]
```
