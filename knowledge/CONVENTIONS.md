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

- `owner` is `kokomo`, `givn`, or `shared`. `Term` and `Persona` are `shared`
  records; requirement and domain records other than them are `kokomo`; the
  `Change` and `Feedback` index records are `givn`.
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
  not mirrored in a second frontmatter field. Canonical directions:
  - `RULE.context` and `RULE.constrains` (not `BC.rules`, `CMD.rules`,
    `AGG.rules`, or `POL.rules`); `RULE.constrains` targets `Command`,
    `Aggregate`, `Policy`, or `Rule`.
  - `AC.story`, `AC.verifies`, and `AC.uses` (not `STORY.acceptance_criteria`
    or `RULE.verified_by`).
  - `STORY.epic` and `STORY.milestone` (not `EPIC.stories` or
    `MILESTONE.stories`). `STORY.depends_on` targets only `Story` and records
    ordering; it does not duplicate `epic` or `milestone`.
  - `DECISION.affects` targets Kokomo and shared domain records and lists the
    records a decision changes.
  - `AGG.context`, `PROC.context`, `CMD.process`, `POL.process`, and
    `EV.process` (not `BC.aggregates`, `BC.processes`, `PROC.commands`,
    `PROC.policies`, `PROC.events`, `CMD.context`, or `EV.context`). Only
    `Process` carries the BoundedContext `context` link.
  - `CM.upstream`/`CM.downstream` and `IF.relationship` (not `CM.interfaces`,
    `IF.from`/`IF.to`, or `BC.interfaces`).
  - `BC.subdomain` (not `SUBDOMAIN.contexts`).
  - `TERM.see_also` targets only `Term`; mutual `see_also` entries are allowed.
  The check rejects the omitted reverse fields.
- The record body carries human-readable explanation and examples. All
  records except a `Convention` and Givn's `Change` index record require a
  non-empty body; the `Change` index record keeps its body empty. Do not fill
  a body with a placeholder that only repeats the title or a generic sentence.
  A `Story` body carries only story-owned content (goal and value, UX notes,
  out of scope and assumptions, definition of done): it contains no wikilinks
  and no copied text from other records. A `Vision` body does not repeat
  frontmatter wikilinks. The `Rule` records own rule texts.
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
  `Command` leaves `trigger` empty and names the starting command through the
  command's `process` link. `Policy.trigger` lists `Event` records and
  `Policy.result` lists only `Command` records; the resulting `Event` is read
  from `Command.produces`.
- `BoundedContext` with `kind: internal` requires `subdomain`; a context with
  `kind: external` must not link a `subdomain`. Every `Subdomain` is a separate
  record with `kind: core|supporting|generic`.
- `Story.rules` and `Story.processes` stay on the story as the planning view
  from `feature-map`. Once the Story is `reviewed` or `approved`,
  `givn knowledge check` compares `Story.rules` with the union of
  `AC.verifies` and requires the processes derived from `CMD-*` and `POL-*`
  records in `AC.uses` to be included in `Story.processes`. Draft stories and
  ReadModel- or ContextInterface-only stories are not blocked.
- `Process.backbone_order` (integer) and `Process.backbone_role`
  (`fluss` or `rand`) record the Feature Map backbone order and type.
  `Story.order` (integer) is unique within its milestone and
  `Story.depends_on` lists Story wikilinks without cycles. `Decision.affects`
  lists the domain records the decision changes.
- Hard gates in `givn knowledge check`: `kokomo/state` must not exist because
  Kokomo discovery state lives in `knowledge/`; every Story referenced by
  `Change.implements` must be `approved` with at least one approved
  `AcceptanceCriterion` and only non-`draft`, non-`deprecated` upstream
  records; a `reviewed` or `approved` record may not reference a `deprecated`
  record; `Story.depends_on` must be acyclic; and `Story.order` is unique per
  milestone.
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

Kokomo writes requirement and domain records, except that `Term` and `Persona`
are shared records: Kokomo skills and step-1 workshops write them, and Givn may
create or update them only with `status: draft` and `confidence: assumed`.
Confirmation and promotion stay with the human or Requirements Engineer.
Givn writes the `Change` index and `Feedback` records. Neither tool mutates the
other's records; cross-tool change proposals go through `Feedback`.

Links point from Givn-owned records to Kokomo-owned and shared records. A
Kokomo-owned or shared record never links to a Givn-owned record; `givn
knowledge check` rejects such an edge. Shared `Question`, `Decision`, `Evidence`,
`Term`, and `Persona` records may link only to Kokomo and shared records.
Stable IDs are referenced as wikilinks; file paths are not links.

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
`targets`, `change`, and `proposal`; `targets` links only Kokomo and shared
domain records, never Givn-owned records. Givn never edits Kokomo-owned
records directly. `Question.affects` and `Evidence.supports` accept every
Kokomo and shared record type, including `CM`, `AC`, `CMD`, `POL`, `SD`, `MS`,
and `AGG`.

## Relations (reference)

```yaml
# Rule
context: "[[BC-001]]"
constrains: ["[[CMD-001]]", "[[AGG-001]]", "[[POL-001]]"]

# AcceptanceCriterion
story: "[[ST-001]]"
verifies: ["[[RULE-001]]"]
uses: ["[[CMD-001]]"]

# Story
epic: "[[EP-001]]"
milestone: "[[MS-001]]"
processes: ["[[PROC-001]]"]
rules: ["[[RULE-001]]"]
order: 1
depends_on: ["[[ST-002]]"]

# Term
states: ["frei", "gebucht", "storniert"]
value_range: "1..5"
see_also: ["[[TERM-002]]"]

# ContextRelationship
upstream: "[[BC-001]]"
downstream: "[[BC-090]]"
pattern: open_host_service

# ContextInterface
relationship: "[[CM-001]]"
kind: async
subject: Zahlungsstatus

# Event
process: "[[PROC-001]]"
data: ["[[TERM-001]]"]
next: ["[[EV-002]]"]

# Process
context: "[[BC-001]]"
trigger: ["[[EV-014]]"]
backbone_order: 1
backbone_role: fluss

# Command
actor: "[[ACT-001]]"
process: "[[PROC-001]]"
produces: ["[[EV-001]]"]

# Policy
process: "[[PROC-001]]"
trigger: ["[[EV-001]]"]
result: ["[[CMD-001]]"]

# Aggregate
context: "[[BC-001]]"

# Decision (shared)
resolves: ["[[Q-001]]"]
context: "[[BC-001]]"
rationale: Begründung der Entscheidung.
options: ["Option A", "Option B"]
affects: ["[[BC-001]]", "[[ST-001]]"]

# Goal
metric: "Doppelbuchungsrate < 1 %"

# Evidence (shared)
kind: customer_answer
reference: Kunde, E-Mail vom 2026-12-23
captured_at: 2026-12-23
supports: ["[[Q-001]]", "[[RULE-001]]"]

# Change index / Feedback
implements: ["[[ST-001]]"]
change_id: beispiel-change
targets: ["[[RULE-001]]"]
change: "[[CHG-001]]"
```

## Ownership matrix

| Collection | Owner | Writer |
|---|---|---|
| `vision`, `actors`, `subdomains`, `bounded-contexts`, `aggregates`, `context-relationships`, `interfaces`, `processes`, `commands`, `policies`, `events`, `read-models`, `rules`, `goals`, `milestones`, `epics`, `stories`, `acceptance-criteria` | kokomo | Kokomo skills (`process-modelling` writes runtime model plus `Aggregate`; `context-mapping` writes `Subdomain`, `ContextRelationship`, `ContextInterface`; `feature-map` writes `Goal`, `Milestone`, `Epic`, `Story`; `feature-story` writes `AcceptanceCriterion`; step-1 workshops record `Vision`, `Actor`, `Goal` with the templates in `knowledge/.templates/`) |
| `terms`, `personas`, `questions`, `decisions`, `evidence` | shared | Kokomo skills and workshops write vocabulary, personas, open questions, decisions, and evidence; Givn may write `Term` and `Persona` only with `status: draft` and `confidence: assumed`, and may write change questions; a `Decision.resolves` requires the linked `Question` to be `status: answered` |
| `changes`, `feedback` | givn | Givn proposal writes `Change`; Givn instructions write `Feedback` for cross-tool proposals |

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

## Use-case, story, and acceptance-criterion boundary

The canonical use-case contract is the Givn document at
`givn/specs/<usecase-id>/usecase.md`, together with the change delta under
`givn/changes/<id>/specs/<usecase-id>/usecase.md`. Its `## Interactions`
inventory is the authority for capabilities and E2E scenarios; the
`## Capabilities` list must agree with the capabilities named in the table.
`givn knowledge check` validates the table and compares each declared E2E
scenario title with the `@e2e` scenarios of the capability feature file.

There is no `knowledge/usecases/` collection and no `givn knowledge sync`
command. Use-case contracts stay under `givn/specs/` and reference Kokomo and
shared records by stable IDs only; Kokomo and shared records never point to
Givn records.

Kokomo owns the acceptance-criterion catalogue
(`knowledge/acceptance-criteria/AC-*.md`) with flat `AC-*` IDs and relations
(`story`, `verifies`, `uses`). A Story record (`knowledge/stories/ST-*.md`)
carries only story-owned content in its body: goal and value, UX notes, out of
scope and assumptions, and definition of done. The body contains no wikilinks
and copies no text from other records. `AcceptanceCriterion` records remain
separate; Gherkin stays in Givn's `.feature` files. The AcceptanceCriterion
record body is a concise human-readable sentence (not a step transcript) for
the catalogue; the `.feature` file is the authoritative executable
specification. One AcceptanceCriterion maps 1:n to Gherkin scenarios: several
Gherkin scenarios may carry the same `@AC-*` tag. Gherkin scenarios carry only
`@AC-*` tags; relation tags (`@RULE-*`, `@CMD-*`, `@POL-*`, `@RM-*`, `@IF-*`)
are rejected by `givn knowledge check`. Every `@AC-*` tag in the Givn spec
corpus must resolve to an AcceptanceCriterion record. When a Story is
referenced by a `Change` record's `implements`, its AcceptanceCriterion records
need at least one tagged Gherkin scenario; criteria outside change scope need
no tag. `AC.verifies` and `AC.uses` are the sole source of the acceptance
criterion's rule and model relations; titles are not compared. Gherkin
scenarios without an `@AC-*` tag remain allowed. There is no `Realization`
record and no second living Gherkin copy in Kokomo.

`Change` index records (`knowledge/changes/CHG-*.md`, owner `givn`) carry the
required stable `change_id` and `implements` (Story links) only; their body
stays empty. A `Change` has no `milestone` field: its milestones are read
through `implements -> Story.milestone`. File locations are derived by Givn,
never stored in the vault. When two active changes define the same use-case
contract, the check reports the conflict. `givn archive` never scans
`givn/archive/`; a `change_id` stays valid when the archive is deleted.
