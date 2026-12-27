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
  `AC.story`/`AC.verifies`/`AC.uses` (not `STORY.acceptance_criteria` or
  `RULE.verified_by`), `STORY.epic`/`STORY.milestone` (not `EPIC.stories` or
  `MILESTONE.stories`), `AGG.context` and `PROC.context` (not `BC.aggregates` or
  `BC.processes`), `CM.upstream`/`CM.downstream` and `IF.relationship` (not
  `CM.interfaces`, `IF.from`/`IF.to`, or `BC.interfaces`), `BC.subdomain`
  (not `SUBDOMAIN.contexts`), and `EV.process` (not `PROC.events`). The check
  rejects the omitted reverse fields.
- The record body carries human-readable explanation and examples. All
  records except a `Convention` and Givn's `UseCase` and `Change` index
  records require a non-empty body; the index records carry their relations in
  frontmatter and keep their body empty. Do not fill a body with a placeholder
  that only repeats the title or a generic sentence. A `Story` or `Vision`
  body does not repeat frontmatter wikilinks and a `Story` body does not copy
  `Rule` titles or rule text; the `Rule` records own those texts.
- `description` is required in every collection schema and is a real
  one-sentence description. The generic placeholders from the spike generator
  (`Command im Prozessmodell.`, `Fachliches Ereignis aus dem Big Picture.`,
  `Akzeptanzabsicht aus der Feature Story.`, and similar) fail
  `givn knowledge check`.
- `Term.states` lists lifecycle states as a YAML list and `Term.value_range`
  describes a value format or range (for example `1..5` or `nicht leerer
  Text`). Do not repeat state names in `value_range`; `givn knowledge check`
  rejects a `value_range` that repeats a `states` value.
- `Goal.metric` is the optional success measure (measure and target, for
  example `Doppelbuchungsrate < 1 %`); without a metric the goal stays
  `confidence: assumed` and names the open `Question` where one exists.
- `ContextRelationship.pattern` is one of `partnership`, `shared_kernel`,
  `customer_supplier`, `conformist`, `anticorruption_layer`,
  `open_host_service`, `published_language`, or `separate_ways`. Use one
  primary pattern; the direction is in `upstream`/`downstream` and the body
  explains a combined map such as Open Host Service with Published Language.
- `Process.trigger` lists only start `Event` records. A process started by a
  `Command` leaves `trigger` empty and names the command in `commands`.
  `Policy.trigger` lists `Event` records and `Policy.result` lists only
  `Command` records; the resulting `Event` is read from `Command.produces`.
- `Command.context` and `Event.context` carry the same `BoundedContext` as
  their `Process.context`. `givn knowledge check` compares a command in
  `Process.commands` and an event with `Event.process` against that process
  context.
- `BoundedContext` with `kind: internal` requires `subdomain`; a context with
  `kind: external` must not link a `subdomain`. Every `Subdomain` is a separate
  record with `kind: core|supporting|generic`.
- `Story.rules` and `Story.processes` stay on the story as the planning view
  from `feature-map`. Once a story has `AcceptanceCriterion` records,
  `givn knowledge check` compares `Story.rules` with the union of
  `AC.verifies` and `Story.processes` with the processes that contain the
  commands and policies in `AC.uses`.
- An `Epic` title names a user outcome or capability bracket. Do not copy a
  `Process`, `Command`, or `Event` title; `givn knowledge check` reports an
  exact title collision.
- An `Aggregate` record (`knowledge/aggregates/AGG-*.md`) is written in
  `process-modelling` round 5 and carries `context` plus its consistency
  boundary in the body; the governing `Rule` records link it through
  `Rule.constrains`. Do not copy rule prose into the aggregate body.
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
locator and date, and `supports` lists the records the evidence backs (any
Kokomo or shared record type). Keep the short answer or assumption in
`Question.answer`/`Question.assumption` and put the supporting evidence and
its detail in the linked `Evidence` record.

Resolved questions are recorded as `Decision` records
(`knowledge/decisions/DEC-*.md`, owner `shared`) with `resolves`,
`context`, `rationale`, and `options`; every `Question` listed in `resolves`
is set to `status: answered`. Givn records its cross-tool change proposals as
`Feedback` records (`knowledge/feedback/FB-*.md`, owner `givn`) with
`targets`, `change`, and `proposal`; Givn never edits Kokomo-owned records
directly. `Question.affects` and `Evidence.supports` accept every Kokomo and
shared record type, including `CM`, `AC`, `CMD`, `POL`, `SD`, `MS`, and
`AGG`.

## Relations (reference)

```yaml
# Rule
context: "[[BC-001]]"
constrains: ["[[CMD-001]]", "[[AGG-001]]"]

# AcceptanceCriterion
story: "[[ST-001]]"
verifies: ["[[RULE-001]]"]
uses: ["[[CMD-001]]"]

# Story
epic: "[[EP-001]]"
milestone: "[[MS-001]]"
processes: ["[[PROC-001]]"]
rules: ["[[RULE-001]]"]

# Term
states: ["frei", "gebucht", "storniert"]
value_range: "1..5"

# ContextRelationship
upstream: "[[BC-001]]"
downstream: "[[BC-090]]"
pattern: open_host_service

# ContextInterface
relationship: "[[CM-001]]"
kind: async
subject: Zahlungsstatus

# Event
context: "[[BC-001]]"
process: "[[PROC-001]]"
data: ["[[TERM-001]]"]
next: ["[[EV-002]]"]

# Process
context: "[[BC-001]]"
trigger: ["[[EV-014]]"]
commands: ["[[CMD-001]]"]
policies: ["[[POL-001]]"]

# Policy
trigger: ["[[EV-001]]"]
result: ["[[CMD-001]]"]
rules: ["[[RULE-001]]"]

# Aggregate
context: "[[BC-001]]"

# Decision (shared)
resolves: ["[[Q-001]]"]
context: "[[BC-001]]"
rationale: Begründung der Entscheidung.
options: ["Option A", "Option B"]

# Goal
metric: "Doppelbuchungsrate < 1 %"

# Evidence (shared)
kind: customer_answer
reference: Kunde, E-Mail vom 2026-12-23
captured_at: 2026-12-23
supports: ["[[Q-001]]", "[[RULE-001]]"]

# UseCase index (Givn-owned; the contract lives in givn/specs/)
actors: ["[[ACT-001]]"]
capabilities: ["beispiel-capability"]
rules: ["[[RULE-001]]"]
acceptance_criteria: ["[[AC-001]]"]
delivers: ["[[ST-001]]"]

# Change index / Feedback
implements: ["[[ST-001]]"]
usecases: ["[[UC-001]]"]
change_id: beispiel-change
targets: ["[[RULE-001]]"]
change: "[[CHG-001]]"
```

## Ownership matrix

| Collection | Owner | Writer |
|---|---|---|
| `vision`, `personas`, `actors`, `terms`, `subdomains`, `bounded-contexts`, `aggregates`, `context-relationships`, `interfaces`, `processes`, `commands`, `policies`, `events`, `read-models`, `rules`, `goals`, `milestones`, `epics`, `stories`, `acceptance-criteria` | kokomo | Kokomo skills (`process-modelling` writes runtime model plus `Aggregate`; `ubiquitous-language` writes `Term`; `context-mapping` writes `Subdomain`, `ContextRelationship`, `ContextInterface`; `feature-map` writes `Goal`, `Milestone`, `Epic`, `Story`; `feature-story` writes `AcceptanceCriterion`; step-1 workshop records `Vision`, `Persona`, `Actor`, `Goal` get their templates in `knowledge/.templates/`) |
| `questions`, `decisions`, `evidence` | shared | Kokomo skills write open `Question`, `Evidence`, and `Decision` records during discovery and workshops; Givn may write change questions; a `Decision.resolves` requires the linked `Question` to be `status: answered` |
| `usecases`, `changes`, `feedback` | givn | `givn knowledge sync` writes `UseCase` indexes; Givn proposal writes `Change` indexes; Givn instructions write `Feedback` for cross-tool proposals |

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

# Check and sync
givn knowledge check
givn knowledge sync
vaultdb --vault knowledge unresolved . --recursive
vaultdb --vault knowledge schema validate rules
```

## Use-case, story, and acceptance-criterion boundary

The canonical use-case contract is the Givn document at
`givn/specs/<usecase-id>/usecase.md`, together with the change delta under
`givn/changes/<id>/specs/<usecase-id>/usecase.md`. Its `## Interactions`
inventory is the authority for capabilities and E2E scenarios; the
`## Capabilities` list must agree with the capabilities named in the table.
`givn knowledge check` validates the table and compares each declared E2E
scenario title with the `@e2e` scenarios of the capability feature file.

`knowledge/usecases/UC-*.md` is the Givn-owned index record for that contract.
It carries only frontmatter relations (`actors`, `capabilities`, `rules`,
`acceptance_criteria`, `delivers`) and no prose copy or file paths; the body
stays empty. `givn knowledge sync` regenerates the relations deterministically
from the contract (`actors`, `rules`, `capabilities` from `## Interactions`),
the `@AC-*` tags in the contract's feature files (`acceptance_criteria`), and
`AC.story` (`delivers`). `givn knowledge check` compares all five relation
sets with those derived values and rejects path fields and non-Givn edges to
Givn records.

Kokomo owns the acceptance-criterion catalogue
(`knowledge/acceptance-criteria/AC-*.md`) with flat `AC-*` IDs and relations
(`story`, `verifies`, `uses`). A Story record (`knowledge/stories/ST-*.md`)
carries the self-contained story in its body: goal and value, bounded context
and language, domain-model excerpt, acceptance criteria links, interfaces, UX
notes, out of scope and assumptions, and definition of done. The body does not
repeat frontmatter wikilinks and does not copy `Rule` titles or rule text.
Gherkin stays in Givn's `.feature` files. The AcceptanceCriterion record body
is a concise human-readable sentence (not a step transcript) for the
catalogue; the `.feature` file is the authoritative executable specification.
One AcceptanceCriterion maps 1:n to Gherkin scenarios: several Gherkin scenarios
may carry the same `@AC-*` tag. Gherkin scenarios carry only `@AC-*` tags;
relation tags (`@RULE-*`, `@CMD-*`, `@POL-*`, `@RM-*`, `@IF-*`) are rejected
by `givn knowledge check`. When the Givn spec corpus contains at least one
`@AC-*` tag, every AcceptanceCriterion needs at least one Gherkin scenario
tagged with its `@AC-*` ID. `AC.verifies` and `AC.uses` are the sole source of
the acceptance criterion's rule and model relations; titles are not compared.
Gherkin scenarios without an `@AC-*` tag remain allowed. Givn owns the
executable `.feature` files under `givn/specs/` and tags each scenario with
its `@AC-*` ID. There is no `Realization` record and no second living Gherkin
copy in Kokomo. Traceability from an acceptance criterion to its executable
file comes from the `@AC-*` tags in Givn specs; traceability from an
acceptance criterion to changes and use cases comes from the `UC` and `CHG`
index records. `Change` index records carry `change_id` (required in the
schema) and keep their body empty; file locations are derived by Givn, never
stored in the vault. A `Change` has no `milestone` field: its milestones are
read through `implements -> Story.milestone`.

When two active changes define the same use-case contract, the check reports
the conflict. `givn archive` never scans `givn/archive/`; a `change_id` stays
valid when the archive is deleted.
