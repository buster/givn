# Instruction: knowledge

The project's shared knowledge base is a `vaultdb` vault at `knowledge/`. It
is the single source of truth for Kokomo requirements and domain knowledge and
for the Givn cross-tool index records.

## Read first

- `knowledge/CONVENTIONS.md`: record format, IDs, ownership, link direction, relations.
- `knowledge/vaultdb-schema.yaml`: collection schemas.
- `kokomo/INTEGRATION.md`: Kokomo discovery mapping, discovery state, planning fields, and incremental routing.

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
```

There is no `knowledge/usecases/` collection and no `givn knowledge sync`
command. The canonical use-case contract lives in Givn under
`givn/specs/<usecase-id>/usecase.md`. MCP clients may run
`vaultdb-mcp --vault knowledge`. Use the CLI for writes unless the project
explicitly enables the MCP execute tools.

## Ownership and links

- Kokomo owns the requirement and domain collections other than the shared
  vocabulary and persona records: vision, actors, bounded contexts, subdomains,
  aggregates, context relationships, interfaces, processes, commands, policies,
  events, read models, rules, goals, milestones, epics, stories, and acceptance
  criteria. `process-modelling` writes runtime model records and `Aggregate`;
  the other Kokomo skills write their artefacts with the templates under
  `knowledge/.templates/`.
- `terms`, `personas`, `questions`, `decisions`, and `evidence` are shared.
  `Term` and `Persona` are the sole vocabulary and persona source in knowledge
  mode. Kokomo skills and step-1 workshops write them; Givn may create or
  update them only with `status: draft` and `confidence: assumed`. Confirmation
  and promotion stay with the human or Requirements Engineer.
  `Evidence` records capture customer answers, workshops, interviews, documents,
  and observations with `kind`, `reference`, `captured_at`, and `supports` (any
  Kokomo or shared record type). `Decision` records record `resolves`,
  `context`, `rationale`, and `options`; every resolved `Question` is set to
  `status: answered`. `Question.affects` and `Evidence.supports` accept every
  Kokomo and shared record type, including `CM`, `AC`, `CMD`, `POL`, `SD`, `MS`,
  and `AGG`.
- Givn owns the `changes/` and `feedback/` index collections. Givn proposal
  writes `CHG-*` with `change_id` and `implements` only; Givn instructions
  write `Feedback` (`feedback/FB-*.md`, owner `givn`, `targets`, `change`,
  `proposal`) when a change reveals a Kokomo model gap or change proposal
  instead of editing Kokomo records. `Feedback.targets` links only Kokomo and
  shared domain records.
- Links point from Givn-owned records to Kokomo-owned and shared records. A
  Kokomo-owned or shared record never links to a Givn-owned record; cross-tool
  proposals go through `feedback/FB-*.md`.
- Store each relationship once in its canonical direction; read the reverse
  direction with `vaultdb links` or `vaultdb traverse`. The omitted reverse
  fields fail `givn knowledge check`; see `knowledge/CONVENTIONS.md`.
  `Rule.constrains` targets `Command`, `Aggregate`, `Policy`, or `Rule`.
  `Command.process`, `Policy.process`, and `Event.process` target `Process`;
  only `Process` carries `context`, and Process no longer lists commands or
  policies. `Policy.trigger` targets only `Event`, `Policy.result` only
  `Command`, `Process.trigger` only start `Event` records (a command-started
  process leaves `trigger` empty; the command links the process through
  `Command.process`), `Event.data` targets only `Term`, `Event.next` only
  `Event`, `ReadModel.users` only `Actor`, and `Evidence.supports` links the
  records it backs. `Term.see_also` targets only `Term`; mutual references are
  allowed.
  A `ContextInterface` links its `ContextRelationship` through
  `relationship: [[CM-*]]`; `ContextRelationship` carries no `interfaces` list
  and its `pattern` is one of `partnership`, `shared_kernel`,
  `customer_supplier`, `conformist`, `anticorruption_layer`,
  `open_host_service`, `published_language`, or `separate_ways`.
- Field constraints are part of the schema: `Subdomain.kind` is
  `core|supporting|generic`, `BoundedContext.kind` is `internal|external`; an
  internal context requires `subdomain`, an external context must not link one.
  `Goal.metric` is the optional success measure. `Term.states` lists lifecycle
  states and `Term.value_range` describes only a value format or range; the
  check rejects a `value_range` that repeats a state. `Persona` has no
  `represents` field; `Actor.represents` is the only direction. `Goal.vision`,
  `Persona.actors`, and `Actor.tasks` are not fields. There is no separate
  `Definition` record.
- `Process.backbone_order` and `Story.order` are optional YAML integers;
  `Process.backbone_role` is `fluss` or `rand`. A non-integer value fails
  `givn knowledge check` with `field \`<field>\` must be an integer`.
  `Story.depends_on` lists Story wikilinks only and must be acyclic;
  `Decision.affects` lists Kokomo and shared domain records the decision
  changes. `Story.order` is unique within the same milestone.
- Hard gates: `kokomo/state` must not exist because Kokomo discovery state
  lives in `knowledge/`. Every Story referenced by `Change.implements` must be
  `approved`, have at least one approved `AcceptanceCriterion`, and reference
  no `draft` or `deprecated` upstream record (`epic`, `milestone`, `processes`,
  `rules`, `depends_on`, and the acceptance criteria's `verifies` and `uses`,
  including an epic's `context` and a bounded context's `subdomain`). A
  `reviewed` or `approved` record may not reference a `deprecated` record, and
  `Story.depends_on` must not form a cycle.
- `Story.rules` and `Story.processes` are the `feature-map` planning view. For
  a `reviewed` or `approved` Story, the check compares `Story.rules` with the
  union of `AC.verifies` and requires the processes derived from `CMD-*` and
  `POL-*` records in `AC.uses` to be included in `Story.processes`; draft
  stories and ReadModel/ContextInterface-only stories are not blocked. A
  `Story` body carries only story-owned content (goal and value, UX notes, out
  of scope and assumptions, definition of done): it contains no wikilinks and
  copies no text from other records. A `Vision` body does not repeat frontmatter
  wikilinks. An `Epic` title names an outcome bracket and must not copy a
  `Process`, `Command`, or `Event` title. `Aggregate` bodies describe the
  consistency boundary; governing `Rule` records link them through
  `Rule.constrains`.
- `Change` index records keep their body empty and carry `change_id` and
  `implements` only; relations live in frontmatter. Stable IDs are referenced
  as wikilinks. Records never store file paths into `givn/` (`path`,
  `feature_file`, and similar fields fail `givn knowledge check`); Givn
  derives locations from IDs and `change_id`.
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
  The contract references Kokomo and shared records by stable IDs only; there
  is no generated knowledge use-case index.
- `knowledge/changes/CHG-*.md` is a Givn-owned index record with `implements`
  and the required stable `change_id`. It has no `milestone` field: milestones
  are derived through `implements -> Story.milestone`. It stores no path.
  `change_id` is a unique kebab-case identifier; the check does not require a
  directory under `givn/changes/` or `givn/archive/`, so deleting archived
  changes leaves the vault valid. `givn archive` never scans the archive
  directory.
- The roadmap is `Milestone` (`knowledge/milestones/MS-*.md`), `Epic`
  (`knowledge/epics/EP-*.md`), and `Story` (`knowledge/stories/ST-*.md`); a
  Story links `epic` and `milestone`, and "Release" names a shipped product
  version only. `AcceptanceCriterion` records (`knowledge/acceptance-criteria/AC-*.md`)
  remain separate; Gherkin stays in Givn's `.feature` files.
- When two active changes define the same use-case contract, the check reports
  the conflicting contract paths instead of selecting one.
- Executable `.feature` files live under `givn/specs/`. They carry only
  `@AC-*` tags linking them to the Kokomo AcceptanceCriterion catalogue
  (`knowledge/acceptance-criteria/AC-*.md`); relation tags (`@RULE-*`,
  `@CMD-*`, `@POL-*`, `@RM-*`, `@IF-*`) are rejected. `AC.verifies` and
  `AC.uses` are the sole source of the acceptance criterion's rule and model
  relations; several Gherkin scenarios may carry the same `@AC-*` tag and
  titles are not matched. Every `@AC-*` tag in the Givn corpus must resolve to
  an AcceptanceCriterion record. An AcceptanceCriterion record whose story is
  referenced by a Change record's `implements` needs at least one tagged
  Gherkin scenario; criteria outside change scope need no tag. There is no
  `Realization` record and no second living Gherkin copy in Kokomo.
- In knowledge mode, review and lint persona gates resolve
  `knowledge/personas/PER-*.md` record IDs; `givn/personas/` is not used as a
  second persona store.
- Proposal, design, tasks, review, archive, Arc42 and implementation reference
  remain under `givn/` and `docs/`.

## Check before commit

Run `givn knowledge check`. It validates frontmatter against the embedded
schema (required and allowed fields, enums), collection folders (including
`acceptance-criteria/`, `epics/`, `stories/`, and `milestones/`; no
`definitions/` and no `usecases/`), relation targets, canonical relation
direction, ownership direction, required confidence and description, placeholder
descriptions, required bodies, empty `Change` index bodies, forbidden path and
reverse fields, typed relation lists, Subdomain/context rules, Term
state/value-range conflicts, `Decision.resolves` question status,
planning field integer/enum/list validation, `kokomo/state` absence, Story
maturity, upstream, cycle, and per-milestone order gates on
`Change.implements`, deprecated-target references, Story/AC planning
consistency for reviewed/approved stories, Story body
hygiene, Epic title collisions, arc42 bounded-context references when chapter
03 has a Bounded contexts section and both addons are enabled, link resolution,
embedded schema, convention, and template drift, Kokomo-suite and configured
agent-target skill-copy drift, use-case contract consistency with Givn
contracts and `@AC-*` feature tags (including active change deltas and
conflicts between multiple active changes), validation of the `## Interactions`
capability inventory and E2E scenario titles against the feature files,
change-scoped AcceptanceCriterion `@AC-*` tag coverage, stable unique
`change_id` values, and (when `vaultdb` is installed) the vaultdb schema and
unresolved links. `givn skills sync` refreshes `knowledge/vaultdb-schema.yaml`,
`knowledge/CONVENTIONS.md`, `knowledge/.templates/` (creating a missing
directory), `kokomo/`, and the configured agent-target copies. `givn check
<artifact>` (for artifact checks other than `rules`) and `givn archive` run the
same check while the `knowledge` addon is enabled; `givn archive` checks a
fresh change's active delta before mutation and checks the merged permanent
corpus after the merge without scanning `givn/archive/`. `vaultdb schema
validate` can return exit code 0 with violations; do not rely on its exit code
alone.
