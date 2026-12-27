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
```

MCP clients may run `vaultdb-mcp --vault knowledge`. Use the CLI for writes
unless the project explicitly enables the MCP execute tools.

## Ownership and links

- Kokomo owns the requirement and domain collections: vision, personas,
  actors, terms, definitions, bounded contexts, subdomains, aggregates,
  context relationships, interfaces, processes, commands, policies, events,
  read models, rules, goals, releases, features, stages, and scenarios.
- `questions/`, `decisions/`, and `evidence/` are shared (`Evidence` records
  capture customer answers, workshops, interviews, documents, and observations
  with `kind`, `reference`, `captured_at`, and `supports`).
- Givn owns the `usecases/`, `changes/`, and `feedback/` index collections.
- Links point from Givn-owned records to Kokomo-owned records. A Kokomo-owned
  record never links to a Givn-owned record; cross-tool proposals go through
  `feedback/FB-*.md`.
- Store each relationship once in its canonical direction; read the reverse
  direction with `vaultdb links` or `vaultdb traverse`. The omitted reverse
  fields fail `givn knowledge check`; see `knowledge/CONVENTIONS.md`. Event
  `next`/`data` and Policy `trigger`/`result` are typed wikilinks, not free text;
  Evidence `supports` links the records it backs.
- Stable IDs are referenced as wikilinks. Records never store file paths into
  `givn/` (`path`, `feature_file`, and similar fields fail `givn knowledge
  check`); Givn derives locations from IDs and `change_id`.
- Filenames are `<ID>-<slug>.md` with the immutable ID in frontmatter. A slug
  may change: use `vaultdb rename <old-stem> <new-stem> --folder <collection>
  --recursive` so all wikilinks update; the frontmatter `id` stays unchanged.

## Boundary with Givn

- The canonical use-case contract is the Givn document at
  `givn/specs/<usecase-id>/usecase.md`, together with the change delta under
  `givn/changes/<id>/specs/<usecase-id>/usecase.md`. Its `## Interactions`
  inventory is authoritative for capabilities and E2E scenarios.
- `knowledge/usecases/UC-*.md` is a Givn-owned index record with frontmatter
  relations only (`actors`, `capabilities`, `rules`, `scenarios`, `delivers`).
  It contains no prose copy and no file paths; Givn creates or validates it
  against the contract and feature tags.
- `knowledge/changes/CHG-*.md` is a Givn-owned index record with relations
  (`implements`, `usecases`) and the stable `change_id`. It stores no path.
  `change_id` is a unique kebab-case identifier; the check does not require a
  directory under `givn/changes/` or `givn/archive/`, so deleting archived
  changes leaves the vault valid. `givn archive` never scans the archive
  directory.
- A Stage record (`knowledge/stages/F-*.md`) carries the self-contained feature
  story body. Its `## Szenarien` acceptance intentions and `## Abdeckung`
  table must match the Scenario records; `givn knowledge check` validates
  both.
- When two active changes define the same use-case contract, the check reports
  the conflicting contract paths instead of selecting one.
- Executable `.feature` files live under `givn/specs/`. They carry `@SC-*`
  tags linking them to the Kokomo scenario catalogue; there is no
  `Realization` record and no path field. Kokomo owns the scenario catalogue
  (`SC-*`), not a second living Gherkin copy.
- Proposal, design, tasks, review, archive, Arc42 and implementation reference
  remain under `givn/` and `docs/`.

## Check before commit

Run `givn knowledge check`. It validates frontmatter against the embedded
schema (required and allowed fields, enums), collection folders, relation
targets, canonical relation direction, ownership direction, required
confidence and description, placeholder descriptions, required bodies,
forbidden path and reverse fields, typed Policy/Event/Evidence relation lists,
arc42 bounded-context references when chapter 03 has a Bounded contexts section and both addons are enabled, link resolution, embedded schema,
convention, and template drift, Kokomo-suite and configured agent-target
skill-copy drift, UseCase and Change index consistency with Givn contracts
and feature tags (including active change deltas and conflicts between
multiple active changes), Stage acceptance intentions and coverage tables,
stable unique `change_id` values, and (when `vaultdb` is installed) the
vaultdb schema and unresolved links. `givn skills sync` refreshes
`knowledge/vaultdb-schema.yaml`, `knowledge/CONVENTIONS.md`,
`knowledge/.templates/` (creating a missing directory), `kokomo/`, and the
configured agent-target copies. `givn check <artifact>` (for artifact checks
other than `rules`) and `givn archive` run the same check while the `knowledge`
addon is enabled; `givn archive` checks a fresh
change's active delta before mutation and checks the merged permanent corpus
after the merge without scanning `givn/archive/`. `vaultdb schema validate`
can return exit code 0 with violations; do not rely on its exit code alone.
