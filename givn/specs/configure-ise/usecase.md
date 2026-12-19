<!-- givn:base-sha256:433eeb88a26b0063e5648678a77c8c3b9cd83b418bb01ece3624d600ff49da95 -->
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

1. The developer maps each retained Specification path to a `keep:` entry, names the End-to-end package under `e2e:`, and lists the replaceable `source:` roots in `givn/ise.yaml`; the system reads the Ise configuration and the project working tree.
2. The developer saves the changed Ise configuration; the system validates it against the strict schema before any reader acts on it and refuses an unknown key, a repeated key, an omitted key, an absent list of replaceable `source:` entries, and an entry outside the project.
3. The system exposes the resolved `keep:`, `e2e:`, and `source:` entries to the flows that read them: the project-health findings in `verify-change`, the boundary check and archive guard, and the working-tree rebuild.

## Extensions

- 2: an unknown key → the refusal names it and nothing is read; protects the minimal guarantee.
- 2: a key is named twice → the refusal names the key and nothing is read; protects the minimal guarantee.
- 2: `keep`, `e2e`, or `source` is omitted → the refusal names the missing key and nothing is read; protects the minimal guarantee.
- 2: a `keep:`, `e2e:`, or `source:` entry falls outside the project → the refusal names the entry and nothing is read; protects the minimal guarantee.
- 2: the Ise configuration cannot be read → the refusal names the file and the read error, exits 1, and nothing is read; protects the minimal guarantee.
- 2: the Ise configuration cannot be parsed → the refusal names the file and the loader's reason, exits 1, and nothing is read; protects the minimal guarantee.
- 1: `ise` is not effective → the Ise configuration is never read, and a file left in the tree is preserved; protects the success guarantee.

## Rules

- The Ise configuration is `givn/ise.yaml`, holding exactly three keys: `keep:`, `e2e:`, and `source:`.
- `keep:` holds the retained Specification entries: behaviour specifications, vocabulary and structural model, templates and static rebuild inputs, contracts and build manifests, and technical limits.
- `e2e:` names the End-to-end (E2E) package that holds the test runner and every `@e2e` step definition; its matched paths are compared separately from the rest of the Specification.
- Exactly one `source:` list of replaceable roots; every declared entry is bounded to the project.
- `givn/ise.yaml` is an implicit retained entry and is never removed by `givn ise clean`; at least one `keep:` or `e2e:` entry must be declared before a clean.
- The schema is strict: an unknown key, a repeated key, an omitted key, an absent `source:` list, or an entry outside the project is refused, named, and never read. The Ise configuration is project-owned text: a refusal never rewrites the file and never exposes a partial entry set.
- An empty list matches nothing and produces no finding; a declared non-empty entry that matches nothing does.
- No `components:` key and no per-component file list: the rebuilt Component's paths are a command input for `rebuild-in-working-tree`, not a permanent project configuration.
- A declared entry missing from the tree and a `.feature` file outside every `keep:` entry are advisory findings reported by `verify-change`; neither refuses the Ise configuration. The duplicate-entry finding is retired: one path may appear once, and only `keep:`, `e2e:`, and `source:` exist.
- The `e2e:` entries stay disjoint from `source:`. An `e2e` path that overlaps a `source:` path in either direction is a `verify-change` finding and a `givn ise clean` refusal, not a schema refusal.
- `guidance.default_rebuild: true` activates the new rebuild-decision enforcement only while the project has `ise` enabled and the change lock does not record `ise:false`. This is an additional opt-in for the new function; the existing lock, old instructions, old gates, and ISE CLI keep their current behavior. With the project off or the lock false the new code does not read or validate `givn/ise.yaml`, even when a valid or invalid file is left behind. With the guards passed, a missing or invalid file cannot establish opt-in; `givn check design` keeps its current result, `implement` stays unknown, no new history step appears, and the existing `check tasks`/`check review`/`ise` configuration errors are unchanged. `false` or an absent key also leaves the enforcement inactive. The setting is not a schema change and never rewrites the file.
- The Ise-configuration reader parses text and does not own file access. `givn lint` reads the project working tree's Ise configuration and refuses a present but unreadable file by name with exit 1. `givn ise clean` reads the working-tree Ise configuration and refuses a missing or malformed file before deleting anything. `givn ise check --since <revision>` reads the Ise configuration recorded at that revision and refuses a revision that does not record it or bytes that are not a valid Ise configuration, naming the path and the revision. Every surface parses the bytes with the same strict loader and never rewrites the file.
- One Ise configuration feeds every reader: no second entry list or component list exists elsewhere.
- A written Ise configuration is project-owned: setup and upgrade scaffold it only when absent and never rewrite its content.

- While `ise` is effective and the project has a durable visual contract under `docs/design/`, `keep:` covers the durable visual files; `givn lint` reports an uncovered durable file as an advisory and `givn check design` refuses a declared `web` or `tui` change whose durable files are not retained.
- The scaffold seeds `docs/design/**` when the directory holds a file, and `givn ise check --since` guards retained screen descriptions and canonical references like every other `keep:` entry.
## Examples

- A Givn self-rebuild Ise configuration reads `keep: ["givn/specs/**", "docs/reference.md", "Cargo.toml", "rust-toolchain.toml"]`, `e2e: ["e2e"]`, and `source: ["src/**", "tests/**"]`; the Ise configuration is accepted, and a later Component rebuild naming `src/cli/archive.rs` accepts that path because it falls inside `src/**`.
- The developer writes a fourth key named `acceptance`; the refusal names `acceptance`, and the Ise configuration keeps its three keys.
- The developer writes `e2e` twice; the refusal names `e2e` and the file is never read as an entry set.
- The developer writes `source: ["../gh-notify/crates/**"]`; the refusal names `../gh-notify/crates/**` because the entry leaves the project.
- The developer moves `docs/reference.md` from `keep:` to another path; the next read retains the new path, and `docs/reference.md` is now outside the Ise configuration.
- The developer declares a `keep:` entry for `docs/performance.md` while that file does not exist; the Ise configuration is accepted, and `givn lint` reports an advisory finding naming `docs/performance.md` and still exits 0.
- A project edits its `keep:` entries and later crosses a release gap; `givn upgrade` leaves the Ise configuration byte-identical.

## Minimal guarantee

A refused Ise configuration leaves the previous file byte-for-byte unchanged
and exposes no partial entry set.

## Success guarantee

The Ise configuration names exactly the three keys, every entry bounded to the
project, and the resolved `keep:`, `e2e:`, and `source:` entries are available
to the flows that read them.

## Personas

- developer--primary-user
- agent--technical-role
- givn-maintainer--owner

## Capabilities

- ise-config

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| ise-config | declare `keep:`, `e2e:`, and the replaceable `source:` entries (an unknown key, a repeated key, an omitted key, an absent source list, and an entry outside the project are refusal variants) | The declared entries are read by the project-health pass |

## Includes

- none

## Extends

- none

## Out of scope

Boundary: how the project declares its Specification and replaceable Source
code through the Ise configuration. Everything below stays outside this case.

- Authoring the durable contracts the `keep:` entries retain: the change's
  authoring flow.
- Removing the replaceable source: `rebuild-in-working-tree`.
- Reporting Ise-configuration findings: `verify-change`.
- Scaffolding the Ise configuration file: `initialize-project` and
  `upgrade-a-project`.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> EDIT["Edit keep, e2e, and source entries"]
  EDIT --> VALIDATE["Validate the strict schema before any reader acts"]
  VALIDATE -->|refused| REFUSE["Name the condition; read nothing"]
  VALIDATE -->|accepted| READERS["keep, e2e, and source entries available to the findings and the worktree rebuild"]
```
