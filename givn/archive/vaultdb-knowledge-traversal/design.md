# Design: vaultdb-knowledge-traversal

## Overview

The change moves the knowledge vault reading of the `--knowledge <ID>` coverage
selector onto the `vaultdb-core` library and pins the traversal invariants that
the hand-rolled parser left implicit.

Three boundaries define the work:

1. **Vault loading (`coverage::knowledge::Vault::read`)**: `Vault::with_root`
   plus `load_records_with_content` replace `collect_markdown` and
   `parse_frontmatter`. Record parsing, hidden-directory skipping, and the
   `parse_errors` diagnostics come from the vault engine.
2. **Relation graph (`coverage::knowledge::Vault`)**: every record is projected
   to the relation fields its vault schema marks `coverage_trace: true`, and the
   `LinkGraph` is built over those projections. Body prose, code blocks, and
   frontmatter fields without the schema mark cannot create an edge.
3. **Typed resolution (`coverage::knowledge::resolve_record`)**: the canonical
   per-type transition table stays unchanged, and every hop is answered by the
   graph's backlink index and verified against the typed edge set (source record
   type plus relation field) before it counts.

The change is behaviour preserving: the 14 record types, the refusals, the
`Knowledge trace:` text line, and the JSON `knowledge` object keep their
current contract. It adds one library dependency and no persisted file.

## Visual Design Contract

- Interface: cli

The change adds no flag, no output field, and no terminal-rendered screen. The
CLI text and JSON output stay byte-identical for the same vault, so a `cli`
contract requires no `Screens:` entries and no `PERSONAS:` review marker.

### Persona disposition

The proposal records no confirmed Personas. The stakeholder lenses below are
review lenses only.

| Persona | Relevance | Evidence |
|---|---|---|
| Developer | Runs `givn coverage --knowledge <ID>` and reads the trace and touched files. | D2, D4; the three delta scenarios. |
| Agent | Relies on the exact refusal diagnostics and on a trace that names only relation-linked acceptance criteria. | D2, D3, D5; body-link isolation scenario and the existing refusal scenarios. |
| Givn maintainer | Maintains `src/coverage/knowledge.rs` and the coverage vault fixture. | D1, D3, D6; unit tests and fixture records. |

## Use-Case Traceability

> Owning use-case ID: measure-scenario-coverage
> Kokomo story and acceptance criterion IDs: none
> Confirmed Persona IDs: none

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| Main flow 1: resolve a knowledge record to its linked acceptance criteria | D2, D3, D4: vault loading through `vaultdb-core`, relation-only link graph, typed per-hop verification | delta scenario `A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector`; existing resolution outline in the permanent corpus |
| Rule: a knowledge record resolves through the canonical relations | D3, D4: the schema-driven coverage-trace relation fields and the unchanged per-type transition table | delta scenarios `Aliased and section-anchored relation wikilinks resolve to the linked acceptance criteria` and `A subdomain resolves through the knowledge graph to the acceptance criteria of its bounded context, epic, and story`; permanent outline rows for all 14 types |
| Rule: every requested record must exist and resolve to at least one acceptance criterion | D2, D5: unchanged index, existence check, and empty-resolution refusal | existing refusal scenarios in the permanent corpus |
| Minimal guarantee: refused runs exit non-zero and touch nothing | D2, D5: malformed frontmatter and duplicate identifiers refuse before selection | classic unit tests `malformed_frontmatter_names_the_record_file` and `rejects_duplicate_record_ids` |
| Success guarantee: trace, selected scenarios, level, touched files | D4: `KnowledgeTrace` and the report contract stay unchanged | existing report scenarios in the permanent corpus |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust | repository toolchain (`rust-toolchain.toml`, edition 2024) | existing |
| `vaultdb-core` | `1.6` in `Cargo.toml`, locked to `1.6.1` in `Cargo.lock` | new dependency; MIT license is allowed by `deny.toml` |
| `vaultdb-core` transitives (`csv`, `fs2`, `pest`, `pest_derive`, `regex`, `serde_yaml` 0.9, `tracing`, `url`, `walkdir`) | locked in `Cargo.lock` | resolved from the local registry cache; the locked build needs no network access |
| `serde_yaml_ng` | locked in `Cargo.lock` | stays the manifest and configuration parser |
| `serde_json` | locked in `Cargo.lock` | existing report serializer |

`vaultdb-core 1.6.1`, its transitives, and its crates.io index entry are
present in the local cargo registry cache, so `cargo check` and
`cargo update -p vaultdb-core` resolve without network access. The crate joins
`serde_yaml_ng` in the dependency tree, so two YAML crates are locked at once;
`deny.toml` sets `multiple-versions = "warn"`, so that duplicate is a warning
and not a build refusal.

## Decisions

The proposal records no open questions (`D<n>`). Every implementation decision
is recorded here. The change does not rebuild: `guidance.default_rebuild` is
false and no `Ise rebuild decision`, rebuild axis, or `Rebuild execution` is
recorded. `Cargo.toml` and `Cargo.lock` are inside the existing `keep:` entries,
and the source edits stay under the existing `source:` (`src/**`, `tests/**`)
entries; `givn/ise.yaml` is unchanged.

The code review of the first implementation chose Option 1: the relation
metadata lives in `vaultdb-schema.yaml` instead of a hardcoded field table in
`src/coverage/knowledge.rs`. D3 records the schema-driven form; the per-type
transition table, the refusals, and the outputs are unchanged.

- **Decides D1:** `Cargo.toml` adds `vaultdb-core = "1.6"` to
  `[dependencies]`; `Cargo.lock` gains `vaultdb-core 1.6.1` and its
  transitives. The crate is the library engine of the vault format the
  knowledge addon already owns; its public surface used here is
  `Vault::with_root`, `Vault::load_records_with_content`, `LoadResult`,
  `Record`, `Value`, `LinkGraph::build_with_root`, `LinkGraph::incoming_links`,
  `LinkGraph::traverse`, `Direction`, and `links::extract_links`. Realized in
  `Cargo.toml` and `Cargo.lock`.
- **Decides D2:** `coverage::knowledge` loads the vault through
  `Vault::with_root(knowledge_root)` and
  `load_records_with_content(&knowledge_root, true, false)`. The missing-vault
  refusal (`knowledge vault not found: expected a knowledge/ directory at
  <path>`) still runs before the load. A non-empty `parse_errors` entry refuses
  with `parse frontmatter in <file>: <message>`, and a `.md` file that opens a
  `---` block which the engine loads as a field-less record (`NoFrontmatter`,
  unclosed block) refuses with `parse frontmatter in <file>: frontmatter block
  is not closed`. Files without any frontmatter (`knowledge/CONVENTIONS.md`)
  stay ignored, hidden directories stay skipped by the engine walker, and a
  duplicate frontmatter `id` keeps the refusal naming both paths. Realized in
  `src/coverage/knowledge.rs`; replaces `collect_markdown` and
  `parse_frontmatter`.
- **Decides D3:** every record is projected to its coverage-trace relation
  fields before the graph is built. For each record, the resolver extracts
  wikilinks with `vaultdb_core::links::extract_links` from the record's
  relation field values only (a scalar `Value::String` or a sequence of
  `Value::String`), resolves each target to a record ID through the
  filename-stem index (last path segment, then `id_by_stem`, then the raw stem),
  and stores two things: a typed edge set keyed by
  `(source record ID, relation field)` and a relation-only copy of the record
  whose `raw_content` is the extracted targets as `[[target]]` lines.
  `LinkGraph::build_with_root(&projected, Some(&vault.root))` builds the graph
  over those copies. The engine's `Vault::link_graph(GraphScope::All)` is
  deliberately not used: it reads full record content, so a body wikilink would
  create an edge.

  Which fields take part is relation metadata in `vaultdb-schema.yaml`, not a
  table in code. Every relation field carries `targets: [...]` (the record
  types it may link, matching `RELATION_TARGETS` in `src/cli/knowledge.rs`) and
  the fields that participate in coverage graph traversal carry
  `coverage_trace: true`. `relation_fields(knowledge_root)` reads
  `<project_root>/knowledge/vaultdb-schema.yaml` when the project vault carries
  one and otherwise the embedded addon schema
  (`assets/addons/knowledge/vaultdb-schema.yaml`, `include_str!`), derives each
  collection's record type from its single `fields.type.enum` value, and
  collects that collection's `coverage_trace: true` fields. A traced field
  without `targets`, or a collection with traced fields and no single `type`
  enum value, refuses naming the schema file. Any other field, and any record
  type the schema does not mark, contributes no edge. The embedded schema marks
  exactly:

  | Record type | Coverage-trace relation fields |
  |---|---|
  | `AcceptanceCriterion` | `story`, `verifies`, `uses` |
  | `Story` | `epic`, `milestone`, `processes` |
  | `Epic` | `context` |
  | `Milestone` | none |
  | `Rule` | `context`, `constrains` |
  | `Command` | `process` |
  | `Policy` | `process` |
  | `ReadModel` | `source_events` |
  | `ContextInterface` | `relationship` |
  | `Aggregate` | `context` |
  | `Process` | `context` |
  | `BoundedContext` | `subdomain` |
  | `Subdomain` | none |
  | `Change` | `implements` |
  | `Event` | `process` |
  | `ContextRelationship` | `upstream`, `downstream` |
  | other types (`Term`, `Feedback`, `Decision`, ...) | none |

  Realized in `src/coverage/knowledge.rs`; replaces `extract_wikilinks` and
  `linked_ids`.
- **Decides D4:** resolution keeps the current per-type transition table and
  answers every hop through the graph. `linked(record, field)` reads the typed
  edge set of that record and field. `linking_any(types, field, targets)` asks
  `graph.incoming_links` for the file stem and for the record ID of each target
  (so `[[stories/ST-001-booking]]` and `[[ST-001]]` both resolve), and accepts a
  candidate only when its record type is one of `types` and its typed edge for
  `field` contains the target ID. `graph.traverse(&node, 5, Direction::Incoming)`
  bounds the walk to the longest canonical chain (Subdomain, BoundedContext,
  Aggregate or Epic or Process or Event or ContextRelationship, Rule or Story or
  Command or Policy or ReadModel or ContextInterface, AcceptanceCriterion); a
  candidate whose node is outside that envelope is skipped. For a `Change`, the
  envelope is computed from each story its `implements` links, because that
  first hop follows the record's own outgoing edge. Realized in
  `src/coverage/knowledge.rs`.
- **Decides D5:** the refusals, the first-request record order, the sorted
  unique acceptance criteria, and the report contract stay unchanged;
  `KnowledgeTrace` keeps its shape. The classic unit tests stay
  (`deduplicates_repeatedly_requested_records`,
  `resolves_path_qualified_and_aliased_wikilinks_by_stem`,
  `malformed_frontmatter_names_the_record_file`,
  `rejects_duplicate_record_ids`,
  `ignores_hidden_directories_and_files_without_frontmatter`) and one unit
  test is added for a record whose body links a story while its relation field
  is empty. Realized in `src/coverage/knowledge.rs`.
- **Decides D6:** no new step definition is written. The existing phrases in
  `tests/steps/scenario_coverage_steps.rs` are reused, and the fixture written
  by `a knowledge coverage corpus` gains the graph records and the
  `features/followup.feature` corpus entries the delta scenarios read. Realized
  in `tests/steps/scenario_coverage_steps.rs`.

## Step Definitions

| Capability | Step definition file |
|---|---|
| measure-scenario-coverage | `tests/steps/scenario_coverage_steps.rs` |

Test runner command (from `verify.command` in `givn/commands.yaml`): `./run-tests.sh --non-e2e`.
The runner is the existing cucumber-rs binary `tests/features_runner.rs` with
`.fail_on_skipped()`, executing `givn/specs/**` and the change's `specs/**`
selected by `GIVN_FEATURES`.

Single-scenario run command (exact invocation for ONE named scenario):

```
cargo test --test features_runner -- --name "<title>"
```

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `KnowledgeTrace` | `struct` (`Serialize`) | Requested record IDs in first-request order plus sorted unique resolved `AC-*` IDs; unchanged |
| `Vault` | `struct` | Loaded records by ID, `id_by_stem`, `stem_by_id`, the relation `LinkGraph`, and the typed edge set |
| `Vault::read` | `fn` | `Vault::with_root`, `load_records_with_content`, parse-error and unclosed-frontmatter refusals, duplicate-ID refusal, relation projection, `LinkGraph::build_with_root` |
| `relation_fields` | `fn` | Loads the coverage-trace relation fields per record type from `knowledge/vaultdb-schema.yaml`, falling back to the embedded addon schema |
| `RelationFields` | `type` | Record type -> coverage-trace relation fields |
| `RelationEdges` | `type` | `(source record ID, relation field)` -> linked record IDs |
| `Vault::linked` | `fn` | Typed edges of one record and field |
| `Vault::linking_any` | `fn` | Graph backlinks filtered by source type, relation field, and traversal envelope |
| `resolve_record` | `fn` | Unchanged canonical per-type transition table |
| `resolve` | `fn` | Addon gate, vault read, existence check, relation resolution, empty-resolution refusal |

## Classic Unit Tests

| Production path | Why Cucumber cannot reasonably reach it | Test |
|---|---|---|
| Unclosed frontmatter refuses naming the record file | The delta scenarios read valid vaults; vault corruption is a read error path outside the specified behaviours | `malformed_frontmatter_names_the_record_file` in `src/coverage/knowledge.rs` |
| Duplicate record identifiers refuse naming both files | The fixture vault holds unique identifiers | `rejects_duplicate_record_ids` in `src/coverage/knowledge.rs` |
| Hidden directories and files without frontmatter are ignored | The delta fixture writes no hidden vault directories | `ignores_hidden_directories_and_files_without_frontmatter` in `src/coverage/knowledge.rs` |
| Path-qualified and aliased wikilinks resolve by filename stem | The delta fixture pins the section-anchored and path-qualified pair on three records; the unit test pins the stem index on its own minimal vault | `resolves_path_qualified_and_aliased_wikilinks_by_stem` in `src/coverage/knowledge.rs` |
| A body wikilink in a record with an empty relation field creates no edge | The delta scenario reads a full vault fixture; the unit test isolates the projection boundary on one record | `body_wikilinks_create_no_relation_edges` in `src/coverage/knowledge.rs` |
| The embedded schema parses through `vaultdb_core::schema::load_schema` and declares the coverage-trace table | The delta scenarios read a vault fixture without a schema file, so they exercise the fallback but not the engine's schema loader | `embedded_schema_declares_the_coverage_trace_relation_fields` in `src/coverage/knowledge.rs` |
| A project schema overrides the embedded coverage-trace fields without recompiling | The delta fixture carries no `knowledge/vaultdb-schema.yaml`; an override has to write its own vault | `project_schema_overrides_the_embedded_coverage_trace_fields` in `src/coverage/knowledge.rs` |
| A `coverage_trace` field without `targets` refuses naming the schema file | No scenario writes a broken schema | `schema_marks_without_targets_refuse_naming_the_schema` in `src/coverage/knowledge.rs` |

## Strict Mode (mandatory)

- Mechanism: cucumber-rs `.fail_on_skipped()` on the `tests/features_runner.rs`
  builder, plus the shared step module in `tests/steps/mod.rs`. Undefined,
  ambiguous, or pending steps fail the runner.
- Not-implemented stub for new step bodies: `unimplemented!("TODO")`. This
  change adds no step body, so no stub is expected.
- Proof-of-strictness is re-run in the setup task before scenario work.

## External contracts and test doubles (mandatory)

| External boundary | Contract source | Operations and fields | Domain mapping | Test-double enforcement |
|---|---|---|---|---|
| Knowledge vault (`knowledge/**/*.md`) | `vaultdb-core 1.6.1` (locked in `Cargo.lock`), `assets/addons/knowledge/vaultdb-schema.yaml`, and `knowledge/CONVENTIONS.md` | `Vault::with_root` and `load_records_with_content` return `Record { path, fields, raw_content }` plus `parse_errors`; `fields` carries `id`, `type`, and the fields of D3; `links::extract_links` yields wikilink targets with alias, section anchor, and folder prefix stripped by the graph | Relation fields map records to records; the schema's `coverage_trace: true` marks select the projected fields and `targets` names the record types they may link; the canonical per-type table maps a requested record to `AcceptanceCriterion` IDs; unknown ID and empty resolution refuse | The temporary vault fixture gains `ST-003`, `RULE-003`, `AC-004`, `FB-001`, `SD-002`, `BC-002`, `EP-002`, `ST-004`, and `AC-005`; delta scenarios pin body-link isolation, aliased and section-anchored links, and the multi-hop chain; unit tests pin malformed frontmatter, duplicate IDs, the projection boundary, and the schema-driven relation metadata |

Boundary cases: wrong identity (unknown `ST-999`, existing refusal), malformed
shape (unclosed or invalid frontmatter refuses naming the file), empty relation
(`TERM-001`, existing refusal), body-only link (AC-004 body mentions `ST-001`),
section-anchored and aliased link (AC-004 `story` and `verifies`), multi-hop
chain (`SD-002` to `AC-005`), and disabled addon (existing refusal). Timeout,
partial response, and replay do not apply because the boundary is a local
read-only filesystem read through a linked library.

## Local Runnability & Digital Twins (mandatory)

- **Local run command**: `./run-tests.sh --non-e2e` runs the component suite
  (`tests/features_runner.rs`) over the permanent corpus and the change delta;
  `./run-tests.sh --e2e` runs the existing standalone `@e2e` package.
- **Isolated network**: not applicable. The library reads local files and the
  tests invoke the compiled `givn` binary in a `TempDir` project.
- **Digital twin per external dependency**: none. The vault is a temporary
  directory fixture written by the existing Given step; `vaultdb-core` is a
  linked library over that same directory.
- **Anticipated interface obstacles**: the fixture records must not link any
  record the permanent outline rows query, otherwise a pinned trace grows. The
  new records link only each other, `ST-003` and `AC-004` are linked by the new
  records, and the only mentions of `ST-001` are the body prose in `AC-004`,
  `ST-003`, and `FB-001`.

## E2E Smoke Test Infrastructure

- **Interface type**: CLI. Tests invoke the compiled `givn` binary, assert exit
  status and stdout, and read touched files from the report.
- **E2E runner command**: `./run-tests.sh --e2e` (`verify.e2e_command`), which
  runs the standalone `e2e` package with its `@e2e` tag filter against
  `GIVN_FEATURES`.
- **E2E step definition location**: `e2e/tests/steps/scenario_coverage_e2e_steps.rs`
  (existing, unchanged).
- **Local test infrastructure**: the compiled `givn` binary reached through
  `GIVN_BIN` in a temporary project; no server, port, database, or browser
  driver.
- **E2E framework choice and justification**: cucumber-rs in the standalone
  `e2e` package already owns the black-box CLI acceptance package.
- **E2E strict-mode proof**: the existing `e2e_runner.rs` uses
  `.fail_on_skipped()` and is proved by the existing setup; it stays unchanged.
- **Interaction Coverage Matrix**:

  | Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
  |---|---|---|---|
  | measure-scenario-coverage / measure coverage for selected scenarios | `A developer measures coverage for selected scenarios and sees the touched files` | CLI | compiled `givn` binary invoked in a temporary project by `e2e/tests/steps/scenario_coverage_e2e_steps.rs` |

  This change adds no `@e2e` scenario; the permanent `@e2e` scenario above
  stays the capability smoke test and stays green. Primary assertions are on
  the real interface's stdout and exit status.

## Architecture Impact

Affected files:

- `Cargo.toml`: add `vaultdb-core = "1.6"` under `[dependencies]`.
- `Cargo.lock`: lock `vaultdb-core 1.6.1` and its transitives.
- `src/coverage/knowledge.rs`: replace `collect_markdown`, `parse_frontmatter`,
  `extract_wikilinks`, and the in-process frontmatter indexing with the
  `vaultdb-core` load, the relation projection, the link graph, and the typed
  edge set; keep the resolution table, the refusals, and `KnowledgeTrace`.
- `tests/steps/scenario_coverage_steps.rs`: extend the `KNOWLEDGE_VAULT`
  fixture and the corpus of `a knowledge coverage corpus` with the new records
  and `features/followup.feature`.
- `docs/arc42/02`, `05`, `06`, `08`, `10`, `11`, the chapter 9 register, and
  `docs/arc42/adr/ADR-084-vaultdb-core-knowledge-graph.md`: record the library
  dependency, the relation-only graph boundary, and the retired duplication.

```mermaid
flowchart LR
    CLI["cli::coverage"] --> SC["ScenarioCoverage"]
    SC --> SEL["selection::select"]
    SEL --> K["coverage::knowledge::resolve"]
    K --> V["Vault::read"]
    V --> VC["vaultdb_core::Vault"]
    VC --> FS["knowledge/**/*.md"]
    V --> LG["LinkGraph over relation projections"]
    V --> TE["typed edge set"]
    K --> RES["resolve_record: canonical table"]
    RES --> LG
    RES --> TE
```

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `ScenarioCoverage` | measure-scenario-coverage | `cli::coverage` | `coverage` (`src/coverage/`, internal helper `src/coverage/knowledge.rs`) | selection or knowledge resolution acquires a consumer beyond `cli::coverage` |

`coverage::knowledge` stays an internal helper with no Component interface.
`vaultdb-core` is a library used inside that helper; it exposes no surface of
its own to the CLI adapter.

## Data Model Changes

- `vaultdb_core::Record` (path, frontmatter field map, raw content) replaces the
  module-local `KnowledgeRecord`.
- The resolver keeps two indexes plus two derived structures: `id_by_stem` and
  `stem_by_id` for identifier and filename-stem lookup, a typed edge set keyed
  by `(source record ID, relation field)`, and the `LinkGraph` over the
  relation-only record projections.
- `vaultdb-schema.yaml` carries the relation metadata: `targets: [...]` on
  every relation field and `coverage_trace: true` on the fields the coverage
  graph traverses. The schema file is already a project artifact
  (`knowledge/vaultdb-schema.yaml`); the annotations add keys `vaultdb-core`'s
  `FieldSchema` ignores, so `vaultdb schema validate` and
  `vaultdb_core::schema::load_schema` still accept the file.
- `KnowledgeTrace`, `CoverageSelector`, `ScenarioSelection`, the text output,
  and the JSON output keep their current fields.

## Open Technical Questions

None.
