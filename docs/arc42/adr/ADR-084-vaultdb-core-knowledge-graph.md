---
status: accepted
date: 2027-01-01
decision-makers: buster (project owner)
consulted: none
informed: none
---

# Resolve knowledge coverage selectors through the vaultdb-core link graph

## Context and Problem Statement

`givn coverage --knowledge <ID>` resolves knowledge records under `knowledge/`
to their linked acceptance criteria. The vault is a vaultdb vault, and the
coverage resolver read it with its own markdown walk, YAML frontmatter parse,
and wikilink extraction inside `src/coverage/knowledge.rs`.

Two readings of one vault can diverge. A wikilink form the vault engine
resolves (alias, section anchor, path-qualified target) had to be re-implemented
in Givn, and a vault the engine accepts could resolve differently in coverage
selection (R-187). The vault link graph also carries links that are not
relations: a record body can mention another record, and an unrelated note can
point at a story. A coverage trace must grow only through declared relation
fields.

## Decision Drivers

- One reader of the vault format for coverage selection.
- No link outside the declared relation fields may change a trace.
- The 14 record types and the existing refusals stay stable.
- In-process reading: no daemon, no cache, no subprocess.

## Considered Options

- Keep the mirrored in-process parser in `src/coverage/knowledge.rs`.
- Invoke the `vaultdb` CLI as a subprocess and read its JSON output.
- Link `vaultdb-core` and build the link graph over relation-only record
  projections, verifying every hop against the typed relation fields.

## Decision Outcome

Chosen option: "Link `vaultdb-core` and build the link graph over relation-only
record projections, verifying every hop against the typed relation fields",
because it removes the duplicated vault reader while keeping body prose and
non-relation fields out of the resolution path.

`Cargo.toml` declares `vaultdb-core = "1.6"`, locked to `1.6.1`. The coverage
resolver builds the vault with `Vault::with_root`, loads records with
`load_records_with_content`, projects each record to the wikilinks its
`coverage_trace: true` relation fields carry (`links::extract_links`), builds
the graph with `LinkGraph::build_with_root` over those projections, and answers
each hop from `LinkGraph::incoming_links` bounded by
`LinkGraph::traverse(..., 5, Direction::Incoming)`. A hop counts only when the
source record type and the relation field match the typed edge set the
projection recorded.

The relation metadata is not hardcoded in Givn. `vaultdb-schema.yaml`
annotates every relation field with `targets: [...]` (the record types it may
link, matching `RELATION_TARGETS` in `src/kokomo/check.rs`) and marks the
fields that take part in coverage traversal with `coverage_trace: true`. The
resolver reads `knowledge/vaultdb-schema.yaml` when the project vault carries
one and otherwise the embedded addon schema
(`assets/addons/kokomo/vaultdb-schema.yaml`), mapping each collection's
`fields.type.enum` value to its traced fields.

### Consequences

- Good, because record loading, frontmatter parsing, hidden-directory walking,
  and wikilink target normalization come from the vault engine.
- Good, because relation-only projections keep body wikilinks out of the graph,
  so an unrelated acceptance criterion cannot enter a trace through prose.
- Good, because the refusals, the `Knowledge trace:` text line, and the JSON
  `knowledge` object keep their contract.
- Bad, because the binary gains a dependency tree (`csv`, `fs2`, `pest`,
  `pest_derive`, `regex`, `serde_yaml` 0.9, `tracing`, `url`, `walkdir`) and
  two YAML crates are locked at once.
- Bad, because a `vaultdb-core` update that changes frontmatter parsing or
  link extraction can change resolution; the projection and the typed edge
  check must be re-verified against the delta scenarios.
- Good, because a project can widen or narrow the coverage-trace relations in
  its own `knowledge/vaultdb-schema.yaml` without recompiling.
- Bad, because a project schema that drops the `coverage_trace` marks narrows
  the trace; a stale `knowledge/vaultdb-schema.yaml` must be refreshed through
  the `kokomo` addon.
- Bad, because `Vault::link_graph(GraphScope::All)` reads full record content
  and is unsafe for this purpose, so the graph is built from projected record
  copies instead of directly from the vault.

### Confirmation

The delta scenarios `vaultdb-knowledge-traversal` pin body-link isolation,
aliased and section-anchored relation links, and the multi-hop chain
`Subdomain -> BoundedContext -> Epic -> Story -> AcceptanceCriterion`; the
permanent resolution outline for all 14 record types stays green; the classic
unit tests pin malformed frontmatter, duplicate identifiers, hidden
directories, the projection boundary, the embedded schema's load through
`vaultdb_core::schema::load_schema`, and a project schema that overrides the
coverage-trace fields.

## Pros and Cons of the Options

### Keep the mirrored in-process parser

- Good, because no dependency is added.
- Bad, because the resolver keeps re-implementing vault parsing and can drift
  from the engine (R-187).

### Invoke the `vaultdb` CLI as a subprocess

- Good, because resolution uses the engine's own binary.
- Bad, because `givn coverage` would require an external binary on `PATH`, and
  the vault would be read twice through a process boundary.

### Link `vaultdb-core` over relation-only projections

- Good, because the engine owns record loading and link normalization in
  process.
- Good, because the projection and the typed edge check make the relation-only
  rule explicit and testable.
- Bad, because the dependency tree and a second YAML crate enter the binary.

## More Information

- Proposal: `givn/changes/vaultdb-knowledge-traversal/proposal.md`.
- Design: `givn/changes/vaultdb-knowledge-traversal/design.md`.
- Constraints: chapter 2 TC-62 and TC-63.
- Runtime and concept views: chapter 6.27 and chapter 8.9.
- Risks: chapter 11 R-187 and R-188.

### Amendment (rename-knowledge-addon-to-kokomo)

The addon id is `kokomo`. The `--knowledge <ID>` flag, the `Knowledge trace:`
text line, and the `knowledge` object of the coverage JSON report keep their
names; only the addon gate reads `addons.kokomo` and refuses with
`kokomo addon is disabled: run \`givn addons enable kokomo\` before using
--knowledge selectors`. The embedded schema the resolver falls back to lives at
`assets/addons/kokomo/vaultdb-schema.yaml`, and the relation metadata it is
compared against stays in `src/kokomo/check.rs`.
