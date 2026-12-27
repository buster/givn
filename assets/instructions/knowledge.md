# Instruction: knowledge

The project's shared knowledge base is a `vaultdb` vault at `knowledge/`. It
is the single source of truth for Kokomo requirements and domain knowledge
and for the Givn cross-tool index records.

## Read first

- `knowledge/CONVENTIONS.md` — record format, IDs, ownership, link direction, relations.
- `knowledge/vaultdb-schema.yaml` — collection schemas.
- `kokomo/INTEGRATION.md` — Kokomo discovery mapping and state location.

## Access

Install the external vaultdb CLI first: `cargo install vaultdb --locked`
(v1.6.x). The optional MCP server is `cargo install --path crates/vaultdb-mcp`
from the vaultdb repository. Always pass the vault explicitly; vaultdb
auto-detection expects `.obsidian/` and is not used:

```sh
vaultdb --vault knowledge --recursive query . --where 'type = Rule' --format json
vaultdb --vault knowledge links RULE-001 --folder . --recursive --direction both
vaultdb --vault knowledge traverse BC-001 --folder . --recursive --depth 2
vaultdb --vault knowledge unresolved . --recursive
vaultdb --vault knowledge schema validate rules
givn knowledge check
givn knowledge sync
```

`givn knowledge sync` regenerates the Givn-owned `knowledge/usecases/UC-*.md`
index records from the canonical use-case contracts, the `@AC-*` feature tags,
and `AC.story`. Run it after changing a use-case contract or a feature tag.
MCP clients may run `vaultdb-mcp --vault knowledge`. Use the CLI for writes
unless the project explicitly enables the MCP execute tools.

## Ownership and links

- Kokomo owns the requirement and domain collections: vision, personas,
  actors, terms, bounded contexts, subdomains, aggregates, context
  relationships, interfaces, processes, commands, policies, events, read
  models, rules, goals, milestones, epics, stories, and acceptance criteria.
  `process-modelling` writes runtime model records and `Aggregate`; the other
  Kokomo skills write their artefacts (including `Vision`, `Persona`, and
  `Goal`) with the templates under `knowledge/.templates/`.
- `questions/`, `decisions/`, and `evidence/` are shared. `Evidence` records
  capture customer answers, workshops, interviews, documents, and observations
  with `kind`, `reference`, `captured_at`, and `supports` (any Kokomo or shared
  record type). `Decision` records record `resolves`, `context`, `rationale`,
  and `options`; every resolved `Question` is set to `status: answered`.
  `Question.affects` and `Evidence.supports` accept every Kokomo and shared
  record type, including `CM`, `AC`, `CMD`, `POL`, `SD`, `MS`, and `AGG`.
- Givn owns the `usecases/`, `changes/`, and `feedback/` index collections.
  `givn knowledge sync` writes `UC-*`; Givn proposal writes `CHG-*`; Givn
  instructions write `Feedback` (`feedback/FB-*.md`, owner `givn`, `targets`,
  `change`, `proposal`) when a change reveals a Kokomo model gap or change
  proposal instead of editing Kokomo records.
- Links point from Givn-owned records to Kokomo-owned records. A Kokomo-owned
  record never links to a Givn-owned record; cross-tool proposals go through
  `feedback/FB-*.md`.
- Store each relationship once in its canonical direction; read the reverse
  direction with `vaultdb links` or `vaultdb traverse`. The omitted reverse
  fields fail `givn knowledge check`; see `knowledge/CONVENTIONS.md`.
  `Policy.trigger` targets only `Event`, `Policy.result` only `Command`,
  `Process.trigger` only start `Event` records (a command-started process
  leaves `trigger` empty and names the command in `commands`), `Event.data`
  targets only `Term`, `Event.next` only `Event`, `ReadModel.users` only
  `Actor`, and `Evidence.supports` links the records it backs.
  `Command.context` and `Event.context` match their `Process.context`.
  A `ContextInterface` links its `ContextRelationship` through
  `relationship: [[CM-*]]`; `ContextRelationship` carries no `interfaces`
  list and its `pattern` is one of `partnership`, `shared_kernel`,
  `customer_supplier`, `conformist`, `anticorruption_layer`,
  `open_host_service`, `published_language`, or `separate_ways`.
- Field constraints are part of the schema: `Subdomain.kind` is
  `core|supporting|generic`, `BoundedContext.kind` is `internal|external`; an
  internal context requires `subdomain`, an external context must not link
  one. `Goal.metric` is the optional success measure. `Term.states` lists
  lifecycle states and `Term.value_range` describes only a value format or
  range; the check rejects a `value_range` that repeats a state. `Persona`
  has no `represents` field; `Actor.represents` is the only direction.
  `Goal.vision`, `Persona.actors`, and `Actor.tasks` are not fields. There is
  no separate `Definition` record.
- `Story.rules` and `Story.processes` are the `feature-map` planning view;
  once acceptance criteria exist, the check compares them with `AC.verifies`
  and the processes containing the commands and policies in `AC.uses`. A
  `Story` or `Vision` body does not repeat frontmatter wikilinks and a `Story`
  body does not copy `Rule` titles or rule text. An `Epic` title names an
  outcome bracket and must not copy a `Process`, `Command`, or `Event` title.
  `Aggregate` bodies describe the consistency boundary; governing `Rule`
  records link them through `Rule.constrains`.
- `UseCase` and `Change` index records keep their body empty; relations live in
  frontmatter. Stable IDs are referenced as wikilinks. Records never store
  file paths into `givn/` (`path`, `feature_file`, and similar fields fail
  `givn knowledge check`); Givn derives locations from IDs and `change_id`.
- Filenames are `<ID>-<slug>.md` with the immutable ID in frontmatter. A slug
  may change: use `vaultdb rename <old-stem> <new-stem> --folder <collection>
  --recursive` so all wikilinks update; the frontmatter `id` stays unchanged.

## Boundary with Givn

- The canonical use-case contract is the Givn document at
  `givn/specs/<usecase-id>/usecase.md`, together with the change delta under
  `givn/changes/<id>/specs/<usecase-id>/usecase.md`. Its `## Interactions`
  inventory is authoritative for capabilities and E2E scenarios; the
  `## Capabilities` list must agree with it, and every declared E2E scenario
  title is compared with the `@e2e` scenarios of the capability feature file.
- `knowledge/usecases/UC-*.md` is a Givn-owned index record with frontmatter
  relations only (`actors`, `capabilities`, `rules`, `acceptance_criteria`,
  `delivers`) and an empty body. `givn knowledge sync` regenerates the
  relations from the contract, the `@AC-*` feature tags, and `AC.story`; the
  check compares all five relation sets and rejects path fields and non-Givn
  edges to Givn records.
- `knowledge/changes/CHG-*.md` is a Givn-owned index record with relations
  (`implements`, `usecases`) and the required stable `change_id`. It has no
  `milestone` field: milestones are derived through `implements ->
  Story.milestone`. It stores no path. `change_id` is a unique kebab-case
  identifier; the check does not require a directory under `givn/changes/` or
  `givn/archive/`, so deleting archived changes leaves the vault valid.
  `givn archive` never scans the archive directory.
- The roadmap is `Milestone` (`knowledge/milestones/MS-*.md`), `Epic`
  (`knowledge/epics/EP-*.md`), and `Story` (`knowledge/stories/ST-*.md`); a
  Story links `epic` and `milestone`, and "Release" names a shipped product
  version only. A Story body duplicates no acceptance intentions and no
  coverage table; it links its `AcceptanceCriterion` records, and executable
  Gherkin remains in Givn.
- When two active changes define the same use-case contract, the check reports
  the conflicting contract paths instead of selecting one.
- Executable `.feature` files live under `givn/specs/`. They carry only
  `@AC-*` tags linking them to the Kokomo AcceptanceCriterion catalogue
  (`knowledge/acceptance-criteria/AC-*.md`); relation tags (`@RULE-*`,
  `@CMD-*`, `@POL-*`, `@RM-*`, `@IF-*`) are rejected. `AC.verifies` and
  `AC.uses` are the sole source of the acceptance criterion's rule and model
  relations; several Gherkin scenarios may carry the same `@AC-*` tag and
  titles are not matched. When the corpus contains at least one `@AC-*` tag,
  every AcceptanceCriterion needs at least one tagged Gherkin scenario. There
  is no `Realization` record and no second living Gherkin copy in Kokomo.
- Proposal, design, tasks, review, archive, Arc42 and implementation reference
  remain under `givn/` and `docs/`.

## Check before commit

Run `givn knowledge check`. It validates frontmatter against the embedded
schema (required and allowed fields, enums), collection folders (including
`acceptance-criteria/`, `epics/`, `stories/`, and `milestones/`; no
`definitions/`), relation targets, canonical relation direction, ownership
direction, required confidence and description, placeholder descriptions,
required bodies, empty `UseCase`/`Change` index bodies, forbidden path and
reverse fields, typed relation lists, process/context consistency,
Subdomain/context rules, Term state/value-range conflicts, `Decision.resolves`
question status, Story/AC planning consistency, Story/Vision body hygiene,
Epic title collisions, arc42 bounded-context references when chapter 03 has a
Bounded contexts section and both addons are enabled, link resolution,
embedded schema, convention, and template drift, Kokomo-suite and configured
agent-target skill-copy drift, UseCase and Change index consistency with Givn
contracts and `@AC-*` feature tags (including active change deltas and
conflicts between multiple active changes), validation of the `## Interactions`
capability inventory and E2E scenario titles against the feature
files, AcceptanceCriterion `@AC-*` tag coverage, stable unique `change_id`
values, and (when `vaultdb` is installed) the vaultdb schema and unresolved
links. `givn knowledge sync` regenerates the `knowledge/usecases/UC-*.md`
index records from the use-case contracts, the `@AC-*` tags, and `AC.story`.
`givn skills sync` refreshes `knowledge/vaultdb-schema.yaml`,
`knowledge/CONVENTIONS.md`, `knowledge/.templates/` (creating a missing
directory), `kokomo/`, and the configured agent-target copies. `givn check
<artifact>` (for artifact checks other than `rules`) and `givn archive` run the
same check while the `knowledge` addon is enabled; `givn archive` checks a
fresh change's active delta before mutation and checks the merged permanent
corpus after the merge without scanning `givn/archive/`. `vaultdb schema
validate` can return exit code 0 with violations; do not rely on its exit code
alone.
