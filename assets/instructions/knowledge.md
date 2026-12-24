# Instruction: knowledge

The project's shared knowledge base is a `vaultdb` vault at `knowledge/`. It
is the single source of truth for Kokomo requirements and domain knowledge
and for the Givn cross-tool interface records.

## Read first

- `knowledge/CONVENTIONS.md` — record format, IDs, ownership, relations.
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

## Ownership

- Kokomo owns the requirement and domain collections: vision, personas,
  actors, terms, definitions, bounded contexts, subdomains, aggregates,
  context relationships, interfaces, processes, commands, policies, events,
  read models, rules, goals, releases, features, stages, and scenarios.
- `questions/` and `decisions/` are shared.
- Givn owns `usecases/`, `changes/`, `realizations/`, and `feedback/`.
- Givn reads Kokomo records and references them by the record filename stem
  (`[[ID-slug]]`, or legacy `[[ID]]` when the file has no slug); it never edits
  them. Givn proposes domain changes through `feedback/FB-*.md`.
- Filenames are `<ID>-<slug>.md` with the immutable ID in frontmatter. A slug
  may change: use `vaultdb rename <old-stem> <new-stem> --folder <collection>
  --recursive` so all wikilinks update; the frontmatter `id` stays unchanged.

## Boundary with Givn

- Use-case contracts live canonically at `knowledge/usecases/UC-*.md`.
- Proposal, design, tasks, review, archive, Arc42 and implementation reference
  remain under `givn/` and `docs/`.
- Executable `.feature` files live under `givn/specs/`. They carry `@SC-*`
  tags; `realizations/REAL-*.md` maps a scenario to the feature file and
  change.
- Kokomo owns the scenario catalogue (`SC-*`), not a second living Gherkin
  copy.

## Check before commit

Run `givn knowledge check`. It validates frontmatter, IDs, links, ownership,
and (when `vaultdb` is installed) the vaultdb schema. `vaultdb schema
validate` can return exit code 0 with violations; do not rely on its exit code
alone.
