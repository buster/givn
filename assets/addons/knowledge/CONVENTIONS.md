---
id: CONVENTIONS
type: Convention
title: Knowledge Base Conventions
description: Shared record format, IDs, ownership, link direction, and vaultdb commands for the Kokomo/Givn knowledge base.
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
- `confidence` is required. Use `confirmed` only when the Requirements Engineer
  or customer explicitly confirmed the claim; use `assumed` for derived or
  unconfirmed content. An assumed claim names the responsible `Question` where
  one exists.
- Typed relationships are frontmatter fields whose values are `[[ID]]`
  wikilinks. The field name is the relation name; the target record supplies
  the target type. Lists are YAML lists of quoted wikilinks.
- Each relationship is stored once, on the record that owns the fact. The
  reverse direction is read through `vaultdb links` and `vaultdb traverse`,
  not mirrored in a second frontmatter field. Canonical directions: `RULE.context`
  and `RULE.constrains` (not `BC.rules`, `CMD.rules`, or `AGG.rules`),
  `SC.stage`/`SC.verifies`/`SC.uses` (not `STAGE.scenarios` or
  `RULE.verified_by`), `STAGE.feature`/`STAGE.release` (not `FEATURE.stages` or
  `RELEASE.stages`), `AGG.context` and `PROC.context` (not `BC.aggregates` or
  `BC.processes`), `IF.from`/`IF.to` (not `BC.interfaces`), `BC.subdomain`
  (not `SUBDOMAIN.contexts`), and `EV.process` (not `PROC.events`). The check
  rejects the omitted reverse fields.
- The record body carries human-readable explanation and examples. All
  records except a `Convention` and Givn's `UseCase` and `Change` index
  records require a non-empty body; the index records carry their relations in
  frontmatter. Do not fill a body with a placeholder that only repeats the
  title or a generic sentence.
- `description` is required and is a real one-sentence description. The generic placeholders
  from the spike generator (`Command im Prozessmodell.`, `Fachliches Ereignis
  aus dem Big Picture.`, `Akzeptanzabsicht aus der Feature Story.`, and
  similar) fail `givn knowledge check`.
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
- Records never store file paths into `givn/` (`path`, `feature_file`, and
  similar fields are rejected). Givn locations move during archive; stable
  IDs and the Givn change ID are the only cross-references. Use `change_id`
  for the stable Givn change identifier and let Givn derive file locations.

## Ownership and link direction

Kokomo writes requirement and domain records. Givn writes the `UseCase`
index, `Change` index, and `Feedback` records. Neither tool mutates the
other's records; cross-tool change proposals go through `Feedback`.

Links point from Givn-owned records to Kokomo-owned records. A Kokomo-owned
record never links to a Givn-owned record; `givn knowledge check` rejects
such an edge. Shared `Question`, `Decision`, and `Evidence` records may link
to Kokomo and shared records. Stable IDs are referenced as wikilinks; file
paths are not links.

Customer answers, workshop notes, interviews, documents, and observations are
`Evidence` records (`knowledge/evidence/EVID-*.md`, owner `shared`). `kind`
names the evidence type, `reference` and `captured_at` record the source
locator and date, and `supports` lists the records the evidence backs. Keep
the short answer or assumption in `Question.answer`/`Question.assumption` and
put the supporting evidence and its detail in the linked `Evidence` record.

## Relations (reference)

```yaml
# Rule
context: "[[BC-001]]"
constrains: ["[[CMD-001]]", "[[AGG-001]]"]

# Scenario
stage: "[[F-001.1]]"
verifies: ["[[RULE-001]]"]
uses: ["[[CMD-001]]"]

# Event
context: "[[BC-001]]"
process: "[[PROC-001]]"
data: ["[[TERM-001]]", "[[DEF-001]]"]
next: ["[[EV-002]]"]

# Policy
trigger: ["[[EV-001]]"]
result: ["[[CMD-001]]", "[[EV-002]]"]
rules: ["[[RULE-001]]"]

# Evidence (shared)
kind: customer_answer
reference: Kunde, E-Mail vom 2026-12-23
captured_at: 2026-12-23
supports: ["[[Q-001]]", "[[RULE-001]]"]

# UseCase index (Givn-owned; the contract lives in givn/specs/)
actors: ["[[ACT-001]]"]
capabilities: ["beispiel-capability"]
rules: ["[[RULE-001]]"]
scenarios: ["[[SC-001.1-01]]"]
delivers: ["[[F-001.1]]"]

# Change index / Feedback
implements: ["[[F-001.1]]"]
usecases: ["[[UC-001]]"]
change_id: beispiel-change
targets: ["[[RULE-001]]"]
change: "[[CHG-001]]"
```

## Ownership matrix

| Collection | Owner | Writer |
|---|---|---|
| `vision`, `personas`, `actors`, `terms`, `definitions`, `subdomains`, `bounded-contexts`, `aggregates`, `context-relationships`, `interfaces`, `processes`, `commands`, `policies`, `events`, `read-models`, `rules`, `goals`, `releases`, `features`, `stages`, `scenarios` | kokomo | Kokomo skills |
| `questions`, `decisions`, `evidence` | shared | both |
| `usecases`, `changes`, `feedback` | givn | Givn from proposal onward |

`eventstorming/` stores the Event Storming input SVG and generated YAML; it is
an input folder, not a record collection. Event records carry the derived
`next` sequence and `data` links from that input as typed relations.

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
givn knowledge check
vaultdb --vault knowledge unresolved . --recursive
vaultdb --vault knowledge schema validate rules
```

## Use-case, scenario, and Gherkin boundary

The canonical use-case contract is the Givn document at
`givn/specs/<usecase-id>/usecase.md`, together with the change delta under
`givn/changes/<id>/specs/<usecase-id>/usecase.md`. Its `## Interactions`
inventory is the authority for capabilities and E2E scenarios.

`knowledge/usecases/UC-*.md` is the Givn-owned index record for that contract.
It carries only frontmatter relations (`actors`, `capabilities`, `rules`,
`scenarios`, `delivers`) and no prose copy or file paths. Givn creates or
validates it from the contract and feature tags; `givn knowledge check`
compares actors, capabilities, rules, and scenarios with the canonical
contract and the `@SC-*` feature tags, and rejects path fields and non-Givn
edges to Givn records.

Kokomo owns the scenario catalogue (`knowledge/scenarios/SC-*.md`) with
stable `SC-*` IDs, acceptance intent, and relations. A Stage record
(`knowledge/stages/F-*.md`) carries the self-contained feature story in its
body: goal and value, bounded context and language, domain-model excerpt,
scenarios, interfaces, UX notes, out of scope and assumptions, definition of
done, and coverage. Gherkin stays in Givn's `.feature` files. The Scenario record body is a concise
human-readable acceptance-intention sentence (not a step transcript) for the
catalogue; the `.feature`
file and its tags are the authoritative executable specification. `givn
knowledge check` validates scenario titles, relations, and tags against the
Gherkin corpus. Givn owns the executable
`.feature` files under `givn/specs/` and tags each scenario with its `@SC-*`
ID. There is no `Realization` record and no second living Gherkin copy in
Kokomo. Traceability from a scenario to its executable file comes from the
`@SC-*` tags in Givn specs; traceability from a scenario to changes and use
cases comes from the `UC` and `CHG` index records. Givn changes record their
stable `change_id`; file locations are derived by Givn, never stored in the
vault.

The check validates each Stage body's acceptance intention and coverage table
against the Scenario records. When two active changes define the same use-case
contract, the check reports the conflict. `givn archive` never scans
`givn/archive/`; a `change_id` stays valid when the archive is deleted.
