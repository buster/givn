# Review: vaultdb-knowledge-traversal

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

README-IMPACT: none

## Revision and preflight

- HEAD at review: `8ae19c42` (verification receipt commit).
- Receipt (tested head): `3faae3524aebe76e25be3f891382d9193521dc25`, status
  passed. The delta `non_e2e` level ran 4 scenario executions, 4 passed, 0
  failed, 0 skipped; the delta declares no `@e2e` scenario, so that level is
  `not_applicable`. The only commit after the tested head records this receipt
  and changes only `tasks.md`; tested behavior inputs are unchanged.
- Commands: `verify.command` is `./run-tests.sh --non-e2e` and
  `verify.e2e_command` is `./run-tests.sh --e2e` in `givn/commands.yaml`. The
  delta adds no `@e2e` scenario, so `givn check tasks` records the `non_e2e`
  level for the change scope and marks `e2e` `not_applicable`; the permanent
  `@e2e` scenario stays green through `./run-tests.sh --e2e`.
- Strict mode: `tests/features_runner.rs` calls `.fail_on_skipped()` for both
  the nextest and cargo paths; `e2e/tests/e2e_runner.rs` calls
  `.fail_on_skipped()` and exits non-zero when `failed > 0`, `skipped > 0`, or
  no scenario ran. The `unimplemented!("TODO")` probe exits 1 with
  `not implemented: TODO`; the probe transcript is recorded in `tasks.md`
  Strict-mode proof. The probe was removed before the batch.
- Preflight: `givn lint --change vaultdb-knowledge-traversal` exits 0 (1 file
  checked, clean); the net delta is 3 added, 0 modified, 0 removed; the overlap
  scan reports 1 shape match inside the delta and 301 `[SUBST]` subset
  advisories, none contradiction-flagged, and no long-scenario finding;
  capability `measure-scenario-coverage` is already owned by
  `givn/specs/measure-scenario-coverage`; the scenario commit check passed for
  3 scenario entries; `givn check review --change vaultdb-knowledge-traversal`
  exits 0 after this review.
- Coverage measurement ran on two corpora with
  `./measure-coverage.sh` at `GIVN_COVERAGE_LEVELS=non-e2e`: the change delta
  alone, and the delta beside the permanent
  `measure-scenario-coverage.feature`. The archive gate re-measures the merged
  candidate (`GIVN_FEATURES=givn/specs`) and that report is authoritative.

## Findings

No finding remains after this review. Three uncovered guards were classified
under bucket 3 in the coverage gap table with the concrete reason each has no
valid fixture input; no scenario, production behaviour, or receipt was
weakened to reach that classification.

## Implementation Evidence Check

**Step definition scan.** 188 step files scanned under `tests/steps/**` and
`e2e/tests/steps/**`. 0 empty bodies anywhere. The four `fn ...() {}` matches
are pre-existing fixture string literals
(`tests/steps/archive_proof_support.rs:157`,
`tests/steps/ise_worktree_support.rs:409`,
`e2e/tests/steps/archive_proof_support.rs:146`,
`e2e/tests/steps/ise_worktree_support.rs:294`). The change adds no step
definition: the diff of `tests/steps/scenario_coverage_steps.rs` is 78 added
and 1 removed line, all inside the `KNOWLEDGE_FOLLOWUP_FEATURE` constant, the
`KNOWLEDGE_VAULT` fixture table, and one line of `knowledge_coverage_corpus`
that writes the new feature file. No `unimplemented!()` or `todo!()` exists in
the change's files.

**Commit cross-check.** Every checked scenario points at a batch commit that
contains production or test code:

| Batch | Commit | Evidence in the commit |
|---|---|---|
| `vaultdb-graph-traversal` | `3c67cb9a` | 3 scenario definitions: `src/coverage/knowledge.rs` (619 changed lines: vaultdb-core load, relation projection, link graph, typed edge set), `Cargo.toml` (+1), `Cargo.lock` (+507), `assets/addons/knowledge/vaultdb-schema.yaml` (107 changed lines: `targets` and `coverage_trace: true`), `tests/steps/scenario_coverage_steps.rs` (+78), the classic unit tests, and the arc42 chapters plus ADR-084 |

All 3 checked `COMMIT:` entries name the batch (`Batch: vaultdb-graph-traversal`
in the commit body), are reachable from HEAD, and the batch label appears in
the commit message. The unit-test task shares the same revision and names the
same batch.

**Promised architecture.** `ScenarioCoverage` in `src/coverage/mod.rs` is the
one Component interface, implemented by `src/coverage/` (`selection`,
`measure`, `report`, `corpus`, plus the internal helper
`src/coverage/knowledge.rs`). `src/cli/coverage.rs:9` imports only
`crate::coverage::{CoverageSelector, ScenarioCoverage}`.
`src/coverage/selection.rs:11` imports `crate::coverage::knowledge::{KnowledgeTrace,
resolve as resolve_knowledge}` and `src/coverage/report.rs:6` imports
`crate::coverage::knowledge::KnowledgeTrace` inside the component; nothing
outside `src/coverage/` names the resolver. `vaultdb_core` is imported only by
`src/coverage/knowledge.rs:16-17`, so the library boundary from ADR-084 holds.

**Strict-mode proof.** Recorded in `tasks.md` Strict-mode proof: the probe step
fails with `not implemented: TODO` and exit 1; the probe was removed and the
scenario then passed with 7 steps green at exit 0.

**E2E integrity.** The delta keeps no `@e2e` scenario and no `@e2e` tag was
added to or removed from any scenario; no `@wip` remains. The 3 delta scenario
definitions are regular variations of the existing capability action, so the
normalized inventory still holds one entry.

**Exact e2e files.** `verify.e2e_command` is `./run-tests.sh --e2e`; it runs
the standalone `e2e/` package through `e2e/tests/e2e_runner.rs` with the step
modules under `e2e/tests/steps/**` selected by `@e2e and not @givn.removed`, and
spawns the built binary through `GIVN_BIN` (`e2e/tests/steps/mod.rs`). A tree
search for a second `@e2e` implementation of `givn coverage` found only
`e2e/tests/steps/scenario_coverage_e2e_steps.rs` (unchanged by this change)
plus the regular step module `tests/steps/scenario_coverage_steps.rs`; no
stronger parallel implementation exists elsewhere in the tree. The `@e2e`
scenario `A developer measures coverage for selected scenarios and sees the
touched files` (`e2e/tests/steps/scenario_coverage_e2e_steps.rs:105`) asserts
real CLI stdout through the shared `stdout contains "..."` step; no assertion
rests on repository or database state alone.

**Test levels.** `verify.command` runs `./run-tests.sh --non-e2e`, whose regular
tag filter is `not @e2e and not @givn.removed`; `verify.e2e_command` runs
`./run-tests.sh --e2e`, which selects `@e2e` and excludes `@givn.removed`. Both
receive the same `GIVN_FEATURES` path. The receipt records `non_e2e` 4/4 passed
with zero failed and zero skipped; the delta declares no `@e2e` scenario, so
that level is `not_applicable` for the change scope.

**Effort shortcuts.** None. No test level, gate, receipt, or instrumentation
was weakened. The hand-rolled markdown walk, frontmatter parser, and wikilink
extractor were deleted rather than kept beside the library, and the fixture
vault records that pin the three invariants are permanent content of
`tests/steps/scenario_coverage_steps.rs` with no delta copy to merge.

**Design match.** The implementation matches `design.md` D1-D6 and the
affected-modules table: `Cargo.toml`, `Cargo.lock`,
`assets/addons/knowledge/vaultdb-schema.yaml`, `src/coverage/knowledge.rs`,
`tests/steps/scenario_coverage_steps.rs`, and the documentation set. The
relation table moved into `vaultdb-schema.yaml` as design D3 records. No
substantive deviation exists.

**Interaction coverage verification.** The owning use case
(`givn/specs/measure-scenario-coverage/usecase.md:86-90`) declares one
`## Interactions` entry. The design's Interaction Coverage Matrix has one row
for that entry and no extras.

| Inventory entry | Matrix row | `@e2e` scenario | Real interface | Promised driving mechanism | Actual driving mechanism | Match |
|---|---|---|---|---|---|---|
| `measure-scenario-coverage` / measure coverage for selected scenarios | yes | A developer measures coverage for selected scenarios and sees the touched files | CLI | compiled `givn` binary invoked in a temporary project by `e2e/tests/steps/scenario_coverage_e2e_steps.rs` | `e2e/tests/steps/mod.rs` spawns `GIVN_BIN`; `stdout contains "..."` asserts the real stdout; the transcript is captured | yes |

The 3 delta scenario definitions are relation-isolation, wikilink-form, and
multi-hop variants of that one normalized action, so the canonical E2E policy
keeps one `@e2e` scenario and adds none.

## Architecture conformance

The change keeps cohesive responsibilities: `ScenarioCoverage` orchestrates
selection, corpus materialization, measurement, and reporting;
`coverage::knowledge` is an internal helper that gates on the addon, loads the
vault through `vaultdb-core`, projects every record to its coverage-trace
relation fields, and resolves records through the canonical relation table; the
CLI adapter holds only argument validation and output selection. Dependency
direction runs `main -> cli::coverage -> coverage -> {knowledge -> vaultdb_core,
gherkin::parse, subprocess, cobertura}` with no back edge, and the module never
shells out to `vaultdb` or re-enters `cli::knowledge`. The knowledge vault is
read through the linked library, not a subprocess. Confirmed Personas remain
review lenses; no biography enters Gherkin.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Goal, primary actor, and trigger preserved | `measure-scenario-coverage` keeps its goal, the Developer actor, and the trigger naming the knowledge record selector | yes |
| Capabilities and typed relationships preserved | `measure-scenario-coverage` is the owner; `Includes: none`, `Extends: none` | yes |
| Guarantees and rules preserved or extended as proposed | The rule "A knowledge record resolves to acceptance criteria through the canonical knowledge relations" now resolves through declared relation fields only; the existence and non-empty resolution requirement and every refusal stay unchanged | yes |
| Capability placement | The delta extends the existing `givn/specs/measure-scenario-coverage/` capability; no new use case or fragment | yes |
| Confirmed Persona-relevant outcomes preserved | None confirmed (`usecase.md` records no Persona contract); see the Persona table | yes |
| Migration ledger | No migration is involved | n/a |

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` (confirmed project Persona) | Runs `givn coverage --knowledge <ID>` and reads the trace and the touched files | `givn/personas/developer--primary-user.md`; see Visual Review |
| Agent, Givn maintainer (review lenses, not confirmed Personas) | Relies on exact refusal diagnostics and a trace that names only relation-linked acceptance criteria; maintains the resolver and the fixture vault | Resolution outline, the three delta scenarios, the classic unit tests |

No rendered screen exists. The `PERSONAS:` marker below names the confirmed
project Persona the `cli` transcript contract resolves against.

## Ise rebuild decision

No rebuild: `givn/ise.yaml` resolves `guidance.default_rebuild: false`, and the
change records no `Ise rebuild decision`, no rebuild axes, and no
`Rebuild execution`. Every new source edit lives under the existing `source:`
entries (`src/**`, `tests/**`); `Cargo.toml`, `Cargo.lock`, and the schema live
under existing `keep:` entries along with the `docs/arc42/**` chapters; no
`keep:` or `e2e:` entry was added, removed, or overlapped.

## Visual Review

`design.md` declares `Interface: cli` in its Visual Design Contract. The
project declares `user-interfaces: [cli, web]`, so the declared visual gate
runs the CLI transcript contract: `givn check review` requires the visual
verdict and the persona disposition, and requires a transcript under
`evidence/visual/<scenario-slug>/transcript.txt` for every `@e2e` scenario in
the delta. The delta declares no `@e2e` scenario, so no transcript is required
and none is missing; the existing permanent transcript for
`A developer measures coverage for selected scenarios and sees the touched files`
stays the capability's captured terminal read
(`givn/archive/scenario-coverage/evidence/visual/a-developer-measures-coverage-for-selected-scenarios-and-sees-the-touched-files/transcript.txt`). The change adds no flag, no
output field, and no screen; `givn/changes/vaultdb-knowledge-traversal/visual-diff.md`
records an empty diff table. The opposite classification (Web UI) does not
hold: the change replaces the internal vault read behind an unchanged selector
with no browser surface, no rendered page, and no screen description change.

Persona disposition: `addons.knowledge` is `false` in `givn/config.yaml`, so
the gate resolves the `PERSONAS:` value against `givn/personas/`, which holds
four confirmed persona records. This CLI capability declares no persona-specific
interface contract, so `developer--primary-user` (the human who runs
`givn coverage`) is the record the gate resolves and the CLI transcript is
judged against: the run prints the `Knowledge trace:` line, then the selected
scenarios with their level, then the touched files with covered/valid counts,
which is the use case's Success guarantee. Outcome: satisfied.

VISUAL-REVIEW: PASS
PERSONAS: developer--primary-user

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| 01 introduction-and-goals: Scenario coverage row names the relation-field resolution | `docs/arc42/01-introduction-and-goals.md` | Yes | D2-D4 | `vaultdb-graph-traversal` | `3c67cb9a` docs diff, `src/coverage/knowledge.rs` | yes |
| 02 architecture-constraints: TC-62 relation-only rule and TC-63 library boundary | `docs/arc42/02-architecture-constraints.md` | Yes | D1-D3 | batch constraints | `src/coverage/knowledge.rs`, `Cargo.toml` | yes |
| 03 context-and-scope: scenario coverage scope bullet names the vault link graph | `docs/arc42/03-context-and-scope.md` | Yes | D3 | batch constraints | `3c67cb9a` docs diff | yes |
| 04 solution-strategy: coverage paragraph names the vaultdb-core link graph over relation-only projections | `docs/arc42/04-solution-strategy.md` | Yes | D2, D3 | `vaultdb-graph-traversal` | `src/coverage/knowledge.rs` | yes |
| 05 building-block-view: `cli::coverage`, `coverage` row and the new `vaultdb-core` dependency row | `docs/arc42/05-building-block-view.md` | Yes | D1, D2 | batch constraints | module file and the §5.5 dependency table match | yes |
| 06 runtime-view §6.27: knowledge resolution row and the flowchart node | `docs/arc42/06-runtime-view.md` | Yes | D2-D4 | batch constraints | `src/coverage/knowledge.rs` | yes |
| 08 crosscutting-concepts §8.9: knowledge selector, gate, relation graph, typed hop check | `docs/arc42/08-crosscutting-concepts.md` | Yes | D3, D4 | batch constraints | `src/coverage/knowledge.rs` | yes |
| 09 architecture-decisions: ADR-084 in the register | `docs/arc42/adr/README.md`, `docs/arc42/adr/ADR-084-vaultdb-core-knowledge-graph.md` | Yes | D1 | batch constraints | ADR-084 exists and is accepted | yes |
| 10 quality-requirements: QC-24 | `docs/arc42/10-quality-requirements.md` | Yes | D3, D4 | batch constraints | the three delta scenarios | yes |
| 11 risks-and-technical-debt: the narrowed R-187 (two YAML parsers) and the new R-188 (full-content link extraction) | `docs/arc42/11-risks-and-technical-debt.md` | Yes | D1, D3 | batch constraints | `src/coverage/knowledge.rs` module doc, `project_relations`, `linking_any` | yes |
| 07, 12 | remaining chapters | No, each with a reason in `arc42.md` | n/a | n/a | No persisted file, configuration key, or deployment artifact; no new user-facing vocabulary appears, so the glossary stays unchanged | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content; no ASCII art or pseudo-diagram appears.
- [x] Every Arc42 fact or decision relevant to this change is represented in `design.md` and mapped to `tasks.md`.
- [x] The completed implementation follows those facts and decisions; the evidence names the built files and revisions.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable chapter and change-level assessment.
- [x] No mismatch remains.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/internals-glossary.md:117` already holds `Knowledge selector`, and
`docs/glossary.md` holds `Scenario coverage`; both stay unchanged because the
change adds no user-facing vocabulary. Code uses the same nouns:
`KnowledgeTrace`, `resolve`, `CoverageSelector.knowledge`,
`ScenarioSelection.knowledge`, the `records` / `acceptance_criteria` JSON
fields, and now `RelationFields`, `RelationEdges`, `relation_fields`,
`project_relations`, `linking_any`, and `incoming_envelope`. The delta
scenarios say "relation fields" and "acceptance criteria"; no competing
definition exists. `vaultdb-core` is named by its locked crate in design and
chapters, which the glossary does not own.

Structural impact: none. The change adds invariants to an existing capability
contract under `givn/specs/measure-scenario-coverage/`; no bounded context,
aggregate, external system, or relationship changes, so no rendered diagram or
boundaries/relationships table needs maintenance.

## External contract conformance

One external boundary is declared: the knowledge vault (`knowledge/**/*.md`),
read through `vaultdb-core 1.6.1` (locked in `Cargo.lock`) and contracted by
`assets/addons/knowledge/vaultdb-schema.yaml`. `src/coverage/knowledge.rs` uses
`Vault::with_root`, `load_records_with_content`, `links::extract_links`, and
`LinkGraph::{build_with_root, incoming_links, traverse}` only, reads the record
fields the schema names (`id`, `type`, and the relation fields marked
`coverage_trace: true`), and derives the record type from each collection's
single `fields.type.enum` value.

The fixture is a real vault, not a permissive double:
`tests/steps/scenario_coverage_steps.rs` writes 30 markdown records into a
temporary project and the compiled binary parses them through the same code
path as a repository vault. The delta fixtures carry all 14 record types plus
the helper `EV-001` and `CM-001` records, the body-only mention of `ST-001` in
`AC-004`, `ST-003`, and `FB-001`, the aliased and section-anchored links on
`AC-004`, and the `SD-002` -> `BC-002` -> `EP-002` -> `ST-004` -> `AC-005`
chain. Boundary cases: wrong identity (unknown `ST-999`, existing refusal),
malformed shape (unclosed frontmatter refuses naming the file), empty relation
(`TERM-001`, existing refusal), body-only link, section-anchored and aliased
link, multi-hop chain, and a disabled addon (existing refusal). Timeout,
partial response, and replay do not apply because the boundary is a local
read-only filesystem read through a linked library.

No issue found.

## Coverage

Measured with `./measure-coverage.sh` at `GIVN_COVERAGE_LEVELS=non-e2e`.

- Change delta alone (`GIVN_FEATURES=$PWD/givn/changes/vaultdb-knowledge-traversal/specs`):
  3 tests run, 3 passed; of the changed executable lines
  `src/coverage/knowledge.rs` covers 177 of 199 (88.9%).
- Delta beside the permanent `measure-scenario-coverage.feature`
  (`GIVN_FEATURES` holding both `.feature` files): 43 tests run, 43 passed, 1
  skipped by the tag filter; 179 of 199 changed executable lines (89.9%).

`src/coverage/knowledge.rs` is the only changed file under `src/`; the other
changed paths are `Cargo.toml`, `Cargo.lock`, `assets/**`,
`tests/steps/scenario_coverage_steps.rs`, and documentation (not executable).
Branch instrumentation reports `0/0` because the pinned stable toolchain
rejects `cargo-llvm-cov --branch`; no instrumentation was removed. The archive
gate re-measures the merged candidate and is authoritative.

## Coverage gap classification

| Location | Change | Classification | Evidence |
|---|---|---|---|
| `src/coverage/knowledge.rs` (179 lines) | changed | covered | The vault load, the relation projection, the link graph, the typed edge check, the per-type transition table, and `resolve` are driven through the compiled binary by the delta and permanent scenarios |
| `src/coverage/knowledge.rs:91,92,93` | changed | covered by classic unit test, not a gap | The project `knowledge/vaultdb-schema.yaml` override branch is reached by `project_schema_overrides_the_embedded_coverage_trace_fields`; the scenario fixture carries no schema file, so the scenarios exercise the embedded fallback |
| `src/coverage/knowledge.rs:110` | changed | covered by classic unit test, not a gap | The `coverage_trace` without `targets` refusal is reached by `schema_marks_without_targets_refuse_naming_the_schema`; no scenario writes a broken schema |
| `src/coverage/knowledge.rs:180,182,405-413` | changed | covered by classic unit test, not a gap | The unclosed-frontmatter refusal and the `unclosed_frontmatter` helper are reached by `malformed_frontmatter_names_the_record_file`; the fixture vault holds only closed frontmatter blocks |
| `src/coverage/knowledge.rs:192` | changed | covered by classic unit test, not a gap | The duplicate-ID refusal naming both paths is reached by `rejects_duplicate_record_ids`; the fixture vault holds unique IDs |
| `src/coverage/knowledge.rs:126,129` | changed | Legitimately hard to test (bucket 3, defensive guard) | Refuses a schema collection that marks a `coverage_trace` field but declares no single `fields.type.enum` value; the vault schema contract declares exactly one record type per collection and `assets/addons/knowledge/vaultdb-schema.yaml` satisfies it, so no valid fixture reaches the arm |
| `src/coverage/knowledge.rs:168,170` | changed | Legitimately hard to test (bucket 3, defensive guard) | Refuses a record whose frontmatter the engine reports in `parse_errors`; the vault contract writes parseable YAML and the only malformed-frontmatter behavior a fixture can express without breaking the contract is the unclosed block, which the row above already pins |
| `src/coverage/knowledge.rs:278` | changed | Legitimately hard to test (bucket 3, no observable effect) | The traversal-envelope continuation in `linking_any`; `incoming_envelope` traverses from the same node set `incoming_links` is queried from and `LinkGraph::traverse` includes every depth-1 neighbour of its start, so every candidate the loop accepts is already inside the envelope and the branch has no user-visible outcome |
| Classic unit tests in `src/coverage/knowledge.rs` | changed | covered by classic unit tests, not a gap | Nine tests: five retained resolver tests, one new projection test (`body_wikilinks_create_no_relation_edges`), and three schema tests; they are not reached by the `--test features_runner` measurement, which builds the library without `cfg(test)` |
| `tests/steps/scenario_coverage_steps.rs` | changed | not executable | The diff adds fixture constants and one corpus file write |
| `Cargo.toml`, `Cargo.lock`, `assets/**`, `docs/**` | changed | not executable | Reviewed by the arc42 conformance table and the documentation diff |
| Branch instrumentation | branch `0/0` | Legitimately hard to test (bucket 3, toolchain constraint) | Pinned stable Rust rejects `cargo-llvm-cov --branch`; the report records `branches-valid: 0` and no instrumentation was removed |

No dead code remains, no open coverage gap is unclassified, and no gap is
excused outside the three buckets.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "vaultdb-knowledge-traversal",
  "status": "passed",
  "head": "3faae3524aebe76e25be3f891382d9193521dc25",
  "features_path": "givn/changes/vaultdb-knowledge-traversal/specs",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 4, "passed": 4, "failed": 0, "skipped": 0 },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 4, "passed": 4, "failed": 0, "skipped": 0 },
    "e2e": { "status": "not_applicable", "total": 0, "passed": 0, "failed": 0, "skipped": 0 }
  }
}
```

**Receipt status:** passed at `3faae352` for 4 scenario executions with zero
failed or skipped scenarios; the `e2e` level is `not_applicable` because the
delta adds no `@e2e` scenario, and the permanent `@e2e` corpus runs under
`./run-tests.sh --e2e`. The commit after the tested head records this receipt
and changes only `tasks.md`.

## Overlap dispositions

| Scenario A | Scenario B | Disposition | Reason |
|---|---|---|---|
| A subdomain resolves through the knowledge graph to the acceptance criteria of its bounded context, epic, and story | Aliased and section-anchored relation wikilinks resolve to the linked acceptance criteria | variant | Three separate invariants of the same selector: the first walks a five-hop chain, the second resolves aliased and section-anchored link forms, and the outline's two Examples rows differ in the relation field they read (`story` on `AC-004`, `verifies` from `RULE-003`); they share only the three-assertion outline shape |

No contradiction-flagged shape match involves the delta. The remaining lint
notices are `[SUBST]` subset advisories, not shape matches.

## Split-or-keep

No delta scenario exceeds the long-scenario threshold; the lint report has no
long-scenario finding, so no split-or-keep decision applies.

## Removed and added scenario pairs

Net delta: 3 added, 0 modified, 0 removed. There are no removed-and-added pairs
to classify.

## Advisory outline evidence

`givn outline report` analyzed python+rust: 135 files, 510 units, 37 hints. It
covers the changed production unit `src/coverage/knowledge.rs`, where the
module and its seven types (`Vault`, `KnowledgeTrace`, `RelationEdges`,
`RelationFields`, `SchemaDocument`, `CollectionDocument`, `FieldDocument`) are
all `WITHIN-LIMITS`. It omits tests, embedded assets, and documentation; those
were assessed directly from source.

Reconstructed changed units: `relation_fields` reads the coverage-trace
relation fields from the project schema or the embedded addon schema;
`Vault::read` loads the vault through `vaultdb-core`, refuses parse errors,
unclosed frontmatter, and duplicate identifiers, projects each record to its
relation targets, and builds the link graph over the projections;
`Vault::linking_any` answers a hop from the graph backlinks and accepts a
candidate only on record type, typed edge, and envelope; `project_relations`,
`relation_targets`, and `resolve_target` keep the projection and the stem
index. Responsibilities are cohesive, interfaces are narrow, and the type and
method names state the domain operations; no readability finding remains.

## README impact decision

README-IMPACT: none

`README.md` names no knowledge-resolution detail; its coverage badge and
summary blocks are owned by the archive gate. The capability row that names
the shared Kokomo knowledge base and its vaultdb vault stays accurate. The
change adds no flag, no output field, and no top-level command.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 empty step bodies across 188
      step files, the scenario commit verified, the promised Component
      interface exists and its consumer imports only that interface,
      strict-mode proof present).
- [x] Scenario execution evidence recorded per scope in the change
      verification receipt; review does not re-run the suite.
- [x] Every coverage gap is classified under the three buckets, dead code was
      not introduced, and the remaining guards carry concrete technical
      justification.
- [x] Runner capabilities proven: Scenario Outline with Examples, shared step
      bindings across capabilities, and strict undefined/pending failure; no
      `@wip` remains in the delta.
- [x] Delta specs contain no implementation detail; every scenario asserts an
      observable CLI result.
- [x] Canonical E2E policy read; the one normalized interaction keeps its one
      `@e2e` scenario with a real CLI-stdout assertion; variants stay regular.
- [x] Exact e2e files identified (`e2e/tests/e2e_runner.rs`,
      `e2e/tests/steps/**`) and the tree searched for a parallel `@e2e`
      implementation.
- [x] Implementation (commands, file layout, framework/driver) matches
      `design.md` D1-D6.
- [x] External adapters and test doubles match the documented contracts; the
      vault fixture is real markdown read by the real engine, not a permissive
      double.
- [x] Interaction coverage maps every inventory entry to a design matrix row,
      an existing `@e2e` scenario, and the promised driving mechanism.
- [x] Local run command (`cargo run -- coverage --dry-run --knowledge ST-001`)
      starts the full stack (a local CLI with no server, database, or digital
      twin) and the run declaration passes: the repository carries no
      knowledge vault and the knowledge addon is disabled, so the selector
      refuses before any vault read with `knowledge addon is disabled`, which
      is the documented refusal; the resolution path itself is asserted by the
      delta scenarios.
- [x] No finding is excused with a classification outside the three buckets.

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

REVIEW: PASS
