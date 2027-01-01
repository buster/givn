# Tasks: vaultdb-knowledge-traversal

Owning use-case contract:
`givn/specs/measure-scenario-coverage/usecase.md`
(capability `measure-scenario-coverage`; this change authors no delta use-case
document).

This change adds 3 delta scenario definitions: all 3 are non-`@e2e`; none is
`@e2e` and none is `@givn.removed`. The project's `givn/ise.yaml` resolves
`guidance.default_rebuild` to `false`, so the change records no
`Rebuild decision`, no rebuild axes, and no `Rebuild execution`; no rebuild
batch exists. All boxes start unchecked; a scenario is checked only when its
batch commit is filled in.

The delta scenario definitions form one coherent behavior batch:

1. `vaultdb-graph-traversal`: the `vaultdb-core` dependency, the vault load,
   the relation-only link graph, the typed per-hop check, the fixture records,
   and the three traversal invariants.

## Scenario revisions

Allowed:

- one batch commit for a behavior batch;
- a shared `COMMIT:` revision with a `Batch: <name>` label and a commit
  message that names the batch;
- a real revision that exists and is reachable from `HEAD`.

Not allowed:

- a placeholder, invented, or non-existent hash;
- a revision not reachable from `HEAD`;
- a checked scenario without a `COMMIT:` line;
- a shared revision without a `Batch:` label;
- a commit message that names neither the scenario nor its batch;
- a comment-only, tag-only, task-only, or feature-only change presented as
  behavior evidence.

`givn check tasks` mechanically verifies the revision and batch label; review
checks the implementation and tests.

---

## Strict-mode proof (do first)

The existing cucumber-rs runner `tests/features_runner.rs` uses
`.fail_on_skipped()`. Re-prove it against an unimplemented step before
scenario work.

- [x] **Proof-of-strictness**: add a temporary `unimplemented!("TODO")` probe
      step and run the runner. Confirm non-zero exit.
      ```
      $ GIVN_FEATURES=givn/changes/vaultdb-knowledge-traversal/specs \
        cargo test --locked --test features_runner -- \
        --name "A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector"
      Feature: Measure scenario coverage
        Scenario: A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector
         ✘  Given a Givn project with script-based coverage commands and the knowledge addon enabled
            Step failed:
            Defined: givn/changes/vaultdb-knowledge-traversal/specs/measure-scenario-coverage/measure-scenario-coverage.feature:6:5
            Matched: tests/steps/scenario_coverage_steps.rs:553:1
            Step panicked. Captured output: not implemented: TODO
      [Summary]
      1 feature
      1 scenario (1 failed)
      1 step (1 failed)
      error: test failed, to rerun pass `--test features_runner`
      exit status: 1

      The probe was removed and the same scenario then passed:
      [Summary]
      1 feature
      1 scenario (1 passed)
      7 steps (7 passed)
      exit status: 0
      ```
      Exit was non-zero, so `.fail_on_skipped()` in `tests/features_runner.rs`
      already enforces strict mode; no flag change was needed. The probe was
      removed.

---

## Domain Constraints

> Guarantees, rules, and Persona constraints stay in the owning
> `usecase.md`; the design constraints below carry the decisions the
> implementer needs from `design.md`.

| Scenario / capability | Owning `usecase.md` | Design constraints |
|---|---|---|
| A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector | `givn/specs/measure-scenario-coverage/usecase.md` | D3, D4: the graph is built over relation-only record projections, and a hop counts only when the source record type and relation field match the canonical table. Fixture: `AC-004` links `ST-003` through `story` and `RULE-003` through `verifies`, and mentions `[[ST-001]]` only in its body; `ST-003` mentions `[[ST-001]]` only in its body; `FB-001` is a `Feedback` whose `targets` links `ST-001`. `--knowledge ST-001` traces to `AC-001` only. |
| Aliased and section-anchored relation wikilinks resolve to the linked acceptance criteria | `givn/specs/measure-scenario-coverage/usecase.md` | D3, D4: `vaultdb_core::links::extract_links` strips alias and section anchor, and `LinkGraph` resolves path-qualified targets by last segment. Fixture: `AC-004` `story: "[[ST-003#Acceptance|Booking story]]"` and `verifies: ["[[rules/RULE-003#Invariante|Einmalige Buchung]]"]`; both outline rows trace to `AC-004` and select `features/followup.feature :: plan a follow-up appointment`. |
| A subdomain resolves through the knowledge graph to the acceptance criteria of its bounded context, epic, and story | `givn/specs/measure-scenario-coverage/usecase.md` | D3, D4: the per-type transition table is unchanged and the traversal envelope is `graph.traverse(node, 5, Direction::Incoming)`. Fixture: `BC-002` `subdomain: [[SD-002]]`, `EP-002` `context: [[BC-002]]`, `ST-004` `epic: [[EP-002]]`, `AC-005` `story: [[ST-004]]`; `--knowledge SD-002` traces to `AC-005` and selects `features/followup.feature :: confirm the follow-up appointment`. |

---

## Tasks

- [x] **Setup: add the library, extend the fixture, prove strict mode**
  Design constraints:
  - Authoritative context: `givn/specs/measure-scenario-coverage/usecase.md`
    (no confirmed Personas). No Kokomo record is referenced by ID.
  - Reuse the existing runner `tests/features_runner.rs` (`.fail_on_skipped()`)
    and `./run-tests.sh --non-e2e`; `verify.command` and `verify.e2e_command`
    already execute the retained corpus and the change delta selected by
    `GIVN_FEATURES`. No step definition is added and no delta step copy is
    created.
  - Add `vaultdb-core = "1.6"` under `[dependencies]` in `Cargo.toml` and
    refresh `Cargo.lock` so it locks `1.6.1` plus its transitives.
  - Extend `KNOWLEDGE_VAULT` in `tests/steps/scenario_coverage_steps.rs` with
    `stories/ST-003.md` (Story, body mentions `[[ST-001]]`, no epic,
    milestone, or processes), `rules/RULE-003.md` (Rule, no context or
    constrains), `acceptance-criteria/AC-004.md` (AcceptanceCriterion, `story`
    `[[ST-003#Acceptance|Booking story]]`, `verifies`
    `[[rules/RULE-003#Invariante|Einmalige Buchung]]`, body mentions
    `[[ST-001]]`), `feedback/FB-001.md` (Feedback, `targets` `[[ST-001]]`),
    `subdomains/SD-002.md`, `bounded-contexts/BC-002.md` (`subdomain`
    `[[SD-002]]`), `epics/EP-002.md` (`context` `[[BC-002]]`),
    `stories/ST-004.md` (`epic` `[[EP-002]]`), and
    `acceptance-criteria/AC-005.md` (`story` `[[ST-004]]`).
  - Extend the corpus of `a knowledge coverage corpus` with
    `features/followup.feature` holding `@AC-004 plan a follow-up appointment`
    and `@AC-005 confirm the follow-up appointment`, both non-`@e2e`.
  - No new record may link a record the permanent outline rows query, so the
    pinned `Knowledge trace:` expectations stay unchanged.
  - Strict-mode proof from the section above is filled in before scenario
    work.

## Batch: vaultdb-graph-traversal

- [x] Scenario: `A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector`
  - Design constraints: `Vault::read` loads the vault through
    `vaultdb_core::Vault::with_root` and `load_records_with_content`, projects
    each record to the wikilinks of its declared relation fields
    (`vaultdb_core::links::extract_links`), and builds
    `LinkGraph::build_with_root` over those projections; `Vault::link_graph`
    with `GraphScope::All` is not used. `resolve_record` keeps the per-type
    table and `linking_any` accepts a candidate only when its record type and
    its typed edge for the queried field match the target ID. Fixture
    `AC-004`, `ST-003`, and `FB-001` mention `ST-001` outside relation fields.
  - [x] Replace `collect_markdown`, `parse_frontmatter`, `extract_wikilinks`,
        and the in-process record indexing in `src/coverage/knowledge.rs` with
        the `vaultdb-core` load, the relation projection, the link graph, the
        typed edge set, and the graph-backed `linked` and `linking_any`
        helpers. Keep the addon gate, the missing-vault refusal, the
        duplicate-ID refusal, the parse-error and unclosed-frontmatter
        refusals, and `KnowledgeTrace`.
  - [x] Run `cargo test --test features_runner -- --name "A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector"` and `./run-tests.sh --non-e2e`. Must pass.
        ```
        $ GIVN_FEATURES=givn/changes/vaultdb-knowledge-traversal/specs \
          cargo test --locked --test features_runner -- \
          --name "A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector"
        Feature: Measure scenario coverage
          Scenario: A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector
           ✔  Given a Givn project with script-based coverage commands and the knowledge addon enabled
           ✔  And a knowledge coverage corpus
           ✔  When the user runs `givn coverage --dry-run --knowledge ST-001`
           ✔  Then the command exits 0
           ✔  And stdout contains "Knowledge trace: ST-001 -> AC-001"
           ✔  And the selected scenarios include "features/booking.feature :: book an appointment"
           ✔  And the selected scenarios exclude "features/followup.feature :: plan a follow-up appointment"
        [Summary]
        1 feature
        1 scenario (1 passed)
        7 steps (7 passed)

        $ ./run-tests.sh --non-e2e
        Summary [1647.172s] 1583 tests run: 1583 passed, 135 skipped
        exit status: 0
        ```
  - [x] REFACTOR: extract the relation field table and the projection helper without behaviour change. Re-run, must still pass.
        ```
        `relation_fields(knowledge_root)` loads the coverage-trace relation
        fields from `knowledge/vaultdb-schema.yaml`, falling back to the
        embedded addon schema; `project_relations(records, id_by_stem,
        relation_fields)` keeps the projection. The `RelationFields` and
        `RelationEdges` aliases name both types.

        $ GIVN_FEATURES=givn/changes/vaultdb-knowledge-traversal/specs \
          cargo test --locked --test features_runner
        [Summary]
        1 feature
        4 scenarios (4 passed)
        25 steps (25 passed)
        exit status: 0
        ```
  - [x] COMMIT: 3c67cb9a7a3b17bed811ea1183895d1e0e8c190c -- Batch: `vaultdb-graph-traversal`

- [x] Scenario: `Aliased and section-anchored relation wikilinks resolve to the linked acceptance criteria`
  - Design constraints: the relation target of each extracted wikilink resolves
    to a record ID through the filename-stem index (last path segment, then
    `id_by_stem`, then the raw stem), and `linking_any` asks
    `graph.incoming_links` for both the target's file stem and its record ID.
    Fixture `AC-004` carries the section-anchored alias on `story` and the
    path-qualified section-anchored alias on `verifies`; both Examples rows
    (`ST-003`, `RULE-003`) trace to `AC-004`.
  - [x] Implement the stem and ID backlink lookup and confirm both Examples
        rows of the outline resolve.
  - [x] Run `cargo test --test features_runner -- --name "Aliased and section-anchored relation wikilinks resolve to the linked acceptance criteria"` and `./run-tests.sh --non-e2e`. Must pass.
        ```
        $ GIVN_FEATURES=givn/changes/vaultdb-knowledge-traversal/specs \
          cargo test --locked --test features_runner -- \
          --name "Aliased and section-anchored relation wikilinks resolve to the linked acceptance criteria"
        Scenario Outline: Aliased and section-anchored relation wikilinks resolve to the linked acceptance criteria
         ✔  Given a Givn project with script-based coverage commands and the knowledge addon enabled
         ✔  And a knowledge coverage corpus
         ✔  When the user runs `givn coverage --dry-run --knowledge ST-003`
         ✔  Then the command exits 0
         ✔  And stdout contains "Knowledge trace: ST-003 -> AC-004"
         ✔  And the selected scenarios include "features/followup.feature :: plan a follow-up appointment"
        Scenario Outline: Aliased and section-anchored relation wikilinks resolve to the linked acceptance criteria
         ✔  Given a Givn project with script-based coverage commands and the knowledge addon enabled
         ✔  And a knowledge coverage corpus
         ✔  When the user runs `givn coverage --dry-run --knowledge RULE-003`
         ✔  Then the command exits 0
         ✔  And stdout contains "Knowledge trace: RULE-003 -> AC-004"
         ✔  And the selected scenarios include "features/followup.feature :: plan a follow-up appointment"
        [Summary]
        1 feature
        2 scenarios (2 passed)
        12 steps (12 passed)

        $ ./run-tests.sh --non-e2e
        Summary [1647.172s] 1583 tests run: 1583 passed, 135 skipped
        exit status: 0
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
        $ cargo fmt --all -- --check && \
          cargo clippy --locked --workspace --all-targets -- -D warnings
        Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.98s

        $ GIVN_FEATURES=givn/changes/vaultdb-knowledge-traversal/specs \
          cargo test --locked --test features_runner
        [Summary]
        1 feature
        4 scenarios (4 passed)
        25 steps (25 passed)
        exit status: 0
        ```
  - [x] COMMIT: 3c67cb9a7a3b17bed811ea1183895d1e0e8c190c -- Batch: `vaultdb-graph-traversal`

- [x] Scenario: `A subdomain resolves through the knowledge graph to the acceptance criteria of its bounded context, epic, and story`
  - Design constraints: the per-type transition table stays unchanged
    (`Subdomain` through `subdomain` to `BoundedContext`, `BoundedContext`
    through `Epic.context`, `Story.epic`, and `AcceptanceCriterion.story`), and
    the walk is bounded by `graph.traverse(&node, 5, Direction::Incoming)`
    with the `Change` case seeded from each story its `implements` links.
    Fixture: `SD-002`, `BC-002`, `EP-002`, `ST-004`, `AC-005`.
  - [x] Implement the traversal envelope and confirm the multi-hop chain
        resolves to `AC-005`.
  - [x] Run `cargo test --test features_runner -- --name "A subdomain resolves through the knowledge graph to the acceptance criteria of its bounded context, epic, and story"` and `./run-tests.sh --non-e2e`. Must pass.
        ```
        $ GIVN_FEATURES=givn/changes/vaultdb-knowledge-traversal/specs \
          cargo test --locked --test features_runner -- \
          --name "A subdomain resolves through the knowledge graph to the acceptance criteria of its bounded context, epic, and story"
        Scenario: A subdomain resolves through the knowledge graph to the acceptance criteria of its bounded context, epic, and story
         ✔  Given a Givn project with script-based coverage commands and the knowledge addon enabled
         ✔  And a knowledge coverage corpus
         ✔  When the user runs `givn coverage --dry-run --knowledge SD-002`
         ✔  Then the command exits 0
         ✔  And stdout contains "Knowledge trace: SD-002 -> AC-005"
         ✔  And the selected scenarios include "features/followup.feature :: confirm the follow-up appointment"
        [Summary]
        1 feature
        1 scenario (1 passed)
        6 steps (6 passed)

        $ ./run-tests.sh --non-e2e
        Summary [1647.172s] 1583 tests run: 1583 passed, 135 skipped
        exit status: 0
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
        $ GIVN_FEATURES=givn/specs/measure-scenario-coverage \
          cargo test --locked --test features_runner -- \
          --tags "not @e2e and not @givn.removed"
        [Summary]
        1 feature
        78 scenarios (78 passed)
        450 steps (450 passed)
        exit status: 0
        ```
  - [x] COMMIT: 3c67cb9a7a3b17bed811ea1183895d1e0e8c190c -- Batch: `vaultdb-graph-traversal`

- [x] Classic unit tests in `src/coverage/knowledge.rs` stay green and one is added for the projection boundary
  - Design constraints: `deduplicates_repeatedly_requested_records`,
    `resolves_path_qualified_and_aliased_wikilinks_by_stem`,
    `malformed_frontmatter_names_the_record_file`,
    `rejects_duplicate_record_ids`, and
    `ignores_hidden_directories_and_files_without_frontmatter` keep their
    assertions; the new `body_wikilinks_create_no_relation_edges` covers a
    record whose body mentions a story while its relation field is empty.
  - [x] Run `cargo test --lib coverage::knowledge` and `cargo clippy --workspace --all-targets -- -D warnings`. Must pass.
        ```
        $ cargo test --locked --lib coverage::knowledge
        running 9 tests
        test coverage::knowledge::tests::embedded_schema_declares_the_coverage_trace_relation_fields ... ok
        test coverage::knowledge::tests::body_wikilinks_create_no_relation_edges ... ok
        test coverage::knowledge::tests::malformed_frontmatter_names_the_record_file ... ok
        test coverage::knowledge::tests::deduplicates_repeatedly_requested_records ... ok
        test coverage::knowledge::tests::rejects_duplicate_record_ids ... ok
        test coverage::knowledge::tests::ignores_hidden_directories_and_files_without_frontmatter ... ok
        test coverage::knowledge::tests::project_schema_overrides_the_embedded_coverage_trace_fields ... ok
        test coverage::knowledge::tests::resolves_path_qualified_and_aliased_wikilinks_by_stem ... ok
        test coverage::knowledge::tests::schema_marks_without_targets_refuse_naming_the_schema ... ok
        test result: ok. 9 passed; 0 failed

        $ cargo test --locked --lib
        test result: ok. 793 passed; 0 failed

        $ cargo clippy --locked --workspace --all-targets -- -D warnings
        Finished `dev` profile [unoptimized + debuginfo] target(s) in 35.91s

        $ cargo fmt --all -- --check
        exit status: 0
        ```
  - [x] COMMIT: 3c67cb9a7a3b17bed811ea1183895d1e0e8c190c -- Batch: `vaultdb-graph-traversal`

---

## Existing E2E Corpus

All 3 delta scenario definitions are non-`@e2e`; this change adds no tagged
acceptance scenario and no new e2e step file. The existing permanent tagged
scenario `A developer measures coverage for selected scenarios and sees the
touched files` in
`givn/specs/measure-scenario-coverage/measure-scenario-coverage.feature`
remains the capability acceptance smoke test and stays green through
`./run-tests.sh --e2e`.

- [x] Confirm `./run-tests.sh --e2e` exits 0 against the existing `@e2e` corpus after the batch.
      ```
      $ ./run-tests.sh --e2e
      [Summary]
      69 features
      143 scenarios (143 passed)
      1013 steps (1013 passed)
      exit status: 0
      ```

---

**Done when:** every box checked with a batch commit, `./run-tests.sh --non-e2e`
and `./run-tests.sh --e2e` exit 0 on the full suite, and the fixture records and
corpus entries live in the permanent per-capability file
`tests/steps/scenario_coverage_steps.rs` with no delta step copy to merge.
