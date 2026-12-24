---
id: CONVENTIONS
type: Convention
title: Knowledge Base Conventions
description: Shared record format, IDs, ownership, and vaultdb commands for the Kokomo/Givn knowledge base.
owner: shared
status: approved
confidence: confirmed
---

# Knowledge Base Conventions

`knowledge/` is the single shared knowledge store for Kokomo and Givn. It is
a vaultdb vault. The collection folders are defined in
`vaultdb-schema.yaml`; each record is `<ID>-<slug>.md` (legacy `<ID>.md` is accepted).

## Record format

Every record starts with YAML frontmatter and carries at least:

```yaml
id: RULE-001
type: Rule
title: Kurzer fachlicher Titel
owner: kokomo
status: draft
confidence: assumed
```

- `owner` is `kokomo`, `givn`, or `shared`.
- `status` follows the collection enum (`Question` and `Feedback` have their
  own lifecycle values; see `vaultdb-schema.yaml`).
- `sources` lists the records or inputs a claim came from, as `[[ID]]` links.
- Typed relationships are frontmatter fields whose values are `[[ID]]`
  wikilinks. The field name is the relation name; the target record supplies
  the target type. Lists are YAML lists of quoted wikilinks.
- The record body carries human-readable explanation and examples. Do not
  restate the same relation as a second authoritative list in prose.
- IDs are globally unique and never reused. The immutable ID lives in the
  frontmatter `id`; the filename is `<ID>-<slug>.md` with a lowercase
  kebab-case slug. A legacy `<ID>.md` filename is accepted.
- The slug is a human-readable suffix and may change. Rename through
  `vaultdb rename <old-stem> <new-stem> --folder <collection> --recursive`
  (or later project tooling) so every `[[...]]` wikilink is updated; the
  frontmatter `id` never changes.
- vaultdb resolves wikilinks by the filename stem, so links use
  `[[ID-slug]]` (or legacy `[[ID]]` when the file has no slug), not the bare
  immutable ID when the file carries a slug.
- Kokomo writes requirement/domain records. Givn writes UseCase, Change,
  Realization, and Feedback records. Neither tool mutates the other's records;
  cross-tool changes go through `Feedback`.

## Relations (reference)

```yaml
# Rule
context: "[[BC-001]]"
constrains: ["[[CMD-001]]", "[[AGG-001]]"]
verified_by: ["[[SC-001.1-01]]"]

# Scenario
stage: "[[F-001.1]]"
verifies: ["[[RULE-001]]"]
uses: ["[[CMD-001]]"]
realized_by: ["[[REAL-001]]"]

# UseCase
actors: ["[[ACT-001]]"]
rules: ["[[RULE-001]]"]
scenarios: ["[[SC-001.1-01]]"]

# Change / Realization / Feedback
implements: ["[[F-001.1]]"]
usecases: ["[[UC-001]]"]
targets: ["[[RULE-001]]"]
change: "[[CHG-001]]"
```

## Ownership matrix

| Collection | Owner | Writer |
|---|---|---|
| `personas`, `actors`, `terms`, `definitions`, `subdomains`, `bounded-contexts`, `aggregates`, `context-relationships`, `interfaces`, `processes`, `commands`, `policies`, `events`, `read-models`, `rules`, `goals`, `releases`, `features`, `stages`, `scenarios` | kokomo | Kokomo skills |
| `questions`, `decisions` | shared | both |
| `usecases`, `changes`, `realizations`, `feedback` | givn | Givn from proposal onward |

## Commands

Always pass the vault explicitly. The vault auto-detection expects `.obsidian/`
and is not used.

```sh
# Read across all collections
vaultdb --vault knowledge --recursive query . --where 'type = Rule' --format json

# Graph
vaultdb --vault knowledge links RULE-001 --folder . --recursive --direction both
vaultdb --vault knowledge traverse BC-001 --folder . --recursive --depth 2

# Check
vaultdb --vault knowledge unresolved . --recursive
vaultdb --vault knowledge schema validate rules
```

## Scenario and Gherkin boundary

Kokomo owns `scenarios/SC-*.md` as the scenario catalogue. Givn owns the
executable `.feature` files under `givn/specs/` and links them through
`realizations/REAL-*.md`. Kokomo must not maintain a second living Gherkin
copy in the integrated mode.

## Migration and demo records

The records in this vault are spike fixtures for a small Terminbuchung domain.
They demonstrate the format and query surface; they are not production data.
Existing Kokomo tables and Givn documents are migrated into records in a
later step.
