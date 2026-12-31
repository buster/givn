# Tasks: integrate-kokomo-discovery-flow

Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

Delta feature files:

- `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/check-knowledge-base.feature` (9 scenarios)
- `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/derive-discovery-flow.feature` (7 scenarios, 1 `@e2e`)

Behavior batches. Non-`@e2e` scenarios first; the single `@e2e` scenario is in
its batch. The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to
`false`; this change records no rebuild decision and no rebuild axes.

Check each scenario box only when its batch commit is recorded on the
scenario's `COMMIT:` line. A checked scenario without a real reachable revision
fails `givn check tasks`.

## Setup (do first)

**Task: re-prove runner strict mode and confirm the existing step bindings.**

**Design constraints**
- Runner `verify.command` is `./run-tests.sh --non-e2e`; `verify.e2e_command`
  is `./run-tests.sh --e2e`; both execute the retained `givn/specs/**` corpus
  and the change's delta features for their test level.
- Strict mode is `.fail_on_skipped()` in `tests/features_runner.rs` and
  `e2e/tests/e2e_runner.rs`; failed, skipped, undefined, or pending scenarios
  exit non-zero.
- All delta phrases already bind in permanent files; no new step-definition
  file and no delta step copy under the change's `specs/` is added:
  `tests/steps/knowledge_vault_steps.rs`, `e2e/tests/steps/knowledge_vault_e2e_steps.rs`,
  shared command/output/directory bindings in `tests/steps/mod.rs`, and project
  fixtures in `tests/steps/default_all_addons_steps.rs`,
  `tests/steps/knowledge_ideation_isolation_steps.rs`, and
  `tests/steps/enable_optional_addons_ise_steps.rs`.
- Re-prove strict mode with a temporary probe outside the repository. The
  non-e2e probe with an undefined step exits 101:
  ```
  GIVN_FEATURES=/tmp/strict-probe/probe.feature GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "probe.feature::Undefined step probe"
  Feature: Strict probe
    Scenario: Undefined step probe
     ✘  Given a phrase no step definition binds
        Step failed:
        Defined: tmp/strict-probe/probe.feature:3:5
        Step doesn't match any function
  [Summary]
  1 feature
  1 scenario (1 failed)
  1 step (1 failed)
  exit=101
  ```
  The `@e2e` probe (an `@e2e` feature with the same undefined step) exits 1
  with the same `Step doesn't match any function` step failure;
  `e2e_runner` accepts no scenario filter and selects every `@e2e` scenario
  under `GIVN_FEATURES`. Both probes are removed after the run; the delta
  baseline returns to exit 0.
- Run commands from design.md:
  `GIVN_FEATURES="$PWD/givn/changes/integrate-kokomo-discovery-flow/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "govern-knowledge-base/check-knowledge-base.feature::A leftover kokomo state directory is rejected"`
  and
  `GIVN_FEATURES="$PWD/givn/changes/integrate-kokomo-discovery-flow/specs" GIVN_BIN="$PWD/target/debug/givn" cargo test --locked --manifest-path e2e/Cargo.toml --test e2e_runner`.

## Batch: knowledge-schema-and-gates

Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

Scenario files: `check-knowledge-base.feature` and `derive-discovery-flow.feature`.

**Design constraints shared by the batch**

- Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_vault`,
  `check_givn_contracts`, `verify_project`, `run_check`). All gates run only
  while `addons.knowledge` is enabled; when disabled no gate runs and no
  finding appears. Checks are read-only and never modify records.
- Embedded schema contract: add optional `Process.backbone_order` (integer),
  `Process.backbone_role` (string enum `fluss`, `rand`), `Story.order`
  (integer), `Story.depends_on` (list), and `Decision.affects` (list) to
  `assets/addons/knowledge/vaultdb-schema.yaml` and byte-identical
  `knowledge/vaultdb-schema.yaml`; `check_embedded_contract` rejects drift.
  `assets/addons/knowledge/templates/DECISION.md` adds `affects: []`.
  Document the fields and gates in `assets/addons/knowledge/CONVENTIONS.md`,
  `knowledge/CONVENTIONS.md`, and `assets/instructions/knowledge.md`.
- Field validation in `src/cli/knowledge.rs`: `check_schema_record` reads
  `field_schema.<field>.type`; when it is `integer` and the frontmatter value
  is not a YAML integer, report `<path>: field \`<field>\` must be an integer`.
  The existing enum check covers `backbone_role`. `RELATION_TARGETS` adds
  `("depends_on", &["Story"])`; `affects` already targets
  `DOMAIN_RECORD_TYPES`. `WIKILINK_LIST_RELATIONS` adds `Story.depends_on`
  and `Decision.affects`; a non-list value or non-wikilink item produces the
  existing typed-list finding (for example `relation field \`depends_on\` for
  \`Story\` contains non-wikilink value \`ST-002\``).
- State-directory ban: `check_kokomo_state(project_root, report)` runs in
  `run_check` and `verify_project`; if `kokomo/state` exists as a directory or
  file it adds `kokomo/state must not exist; Kokomo discovery state lives in
  knowledge/`. `src/cli/addons.rs` `refresh_kokomo_assets` removes
  `create_dir_all(root.join("state"))` and updates its doc comment. Delete the
  repository's empty `kokomo/state` directory in this batch.
- `Change.implements` gate in `check_givn_contracts`: for every `Change`
  record and every Story ID resolved from `implements`, the Story must exist
  with `status: approved` (otherwise `<change path>: implements story <ST>
  whose status is <status>; implemented stories must be approved`), at least
  one `AcceptanceCriterion` whose `story` links the Story must have
  `status: approved`, and every upstream target (`epic`, `milestone`,
  `processes`, `rules`, `depends_on` on the Story plus `verifies` and `uses`
  of its AcceptanceCriteria) with status `draft` or `deprecated` produces a
  finding naming the implemented Story, the target ID, and the status word.
- Cycle gate in `check_vault`: over all `depends_on` links, report each cycle
  once at the lexicographically smallest Story path as `story dependency
  cycle: ST-A -> ST-B -> ST-A`, naming every participating Story ID and the
  word `cycle`.
- Deprecated targets: every `reviewed` or `approved` record whose frontmatter
  wikilink target resolves to a `deprecated` record reports `<source path>:
  <source ID> (<status>) references deprecated <target ID>`.
- Unique Story order: Stories with an integer `order` sharing the same
  resolved milestone ID and order value report `<source path>: duplicate story
  order <n> in milestone <MS> with <other Story ID>`; Stories without a
  milestone group under the empty key and Stories without an `order` are
  exempt.
- `givn knowledge check` remains read-only; a valid vault exits 0 and stdout
  contains `knowledge base valid`.

- [x] **Scenario: Planning schema fields on Process, Story, and Decision pass validation**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_vault` via `givn knowledge check`).
  - The fixture records use `Process.backbone_order: 1`, `Process.backbone_role: fluss`, `Story.order: 1`, `Story.depends_on: ["[[ST-002]]"]`, and `Decision.affects: ["[[BC-001]]", "[[ST-001]]"]`; the schema accepts all five optional fields without unknown-field findings.
  - `Process.backbone_order` and `Story.order` declare `type: integer`; `Process.backbone_role` is the enum `fluss`, `rand`; `Story.depends_on` targets `Story`; `Decision.affects` targets `DOMAIN_RECORD_TYPES`; embedded and project schema copies stay byte-identical.
  - `assets/addons/knowledge/templates/DECISION.md` adds `affects: []`.
  - `givn knowledge check` exits 0 and stdout contains `knowledge base valid`.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `7c52fba4c93a1de5ab19c93a2b038134bb8a287e` -- Batch: `knowledge-schema-and-gates`

- [x] **Scenario: A leftover kokomo state directory is rejected**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_kokomo_state` from `run_check` and `verify_project`).
  - An existing `kokomo/state` directory or file adds `kokomo/state must not exist; Kokomo discovery state lives in knowledge/`; the fixture creates the directory through the shared `the path "kokomo/state" is a directory` binding; stdout contains `kokomo/state` and the command exits non-zero.
  - `src/cli/addons.rs` `refresh_kokomo_assets` stops creating `kokomo/state`; the repository's empty `kokomo/state` directory is deleted in this batch so the repository vault passes the ban.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `7c52fba4c93a1de5ab19c93a2b038134bb8a287e` -- Batch: `knowledge-schema-and-gates`

- [x] **Scenario: A change implementing a draft story is rejected**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_givn_contracts`).
  - `Change.implements` resolves `[[ST-001]]`; the Story must exist with `status: approved`, otherwise report `<change path>: implements story <ST> whose status is <status>; implemented stories must be approved` naming `ST-001` and `draft`.
  - At least one `AcceptanceCriterion` whose `story` links the Story must be `approved`; the fixture provides the `@AC-001` tagged Gherkin scenario and the existing vault `AC-001` record is `reviewed`, so the draft Story finding is still reported.
  - The command exits non-zero, stdout contains `ST-001` and `draft`, and the check modifies no record.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `7c52fba4c93a1de5ab19c93a2b038134bb8a287e` -- Batch: `knowledge-schema-and-gates`

- [x] **Scenario: A change implementing an approved story with a draft upstream dependency is rejected**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_givn_contracts`).
  - For approved `ST-001` with `depends_on: ["[[ST-002]]"]`, the upstream set includes Story `epic`, `milestone`, `processes`, `rules`, `depends_on` and every AcceptanceCriterion `verifies` and `uses` target; `ST-002` is `draft`, so report the implemented Story ID, target ID `ST-002`, and the status word `draft`.
  - The fixture provides `ST-001` approved, `ST-002` draft, and approved `AC-001` with the `@AC-001` tagged scenario; the command exits non-zero and stdout contains `ST-002` and `draft`.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `7c52fba4c93a1de5ab19c93a2b038134bb8a287e` -- Batch: `knowledge-schema-and-gates`

- [x] **Scenario: A cycle in story dependencies is rejected**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_vault`).
  - `ST-001` depends on `ST-002` and `ST-002` depends on `ST-001`, both reviewed; the dependency graph over all `depends_on` links reports the cycle once at the lexicographically smallest Story path as `story dependency cycle: ST-001 -> ST-002 -> ST-001`, naming every participating Story ID and the word `cycle`.
  - The command exits non-zero and stdout contains `cycle`, `ST-001`, and `ST-002`.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `7c52fba4c93a1de5ab19c93a2b038134bb8a287e` -- Batch: `knowledge-schema-and-gates`

- [x] **Scenario: A reviewed record referencing a deprecated target is rejected**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_vault`).
  - For every `reviewed` or `approved` record, a frontmatter wikilink target resolving to a `deprecated` record reports `<source path>: <source ID> (<status>) references deprecated <target ID>`; the fixture deprecates `EP-001`, which reviewed `ST-001` links through `epic`.
  - The command exits non-zero and stdout contains `ST-001`, `EP-001`, and `deprecated`.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `7c52fba4c93a1de5ab19c93a2b038134bb8a287e` -- Batch: `knowledge-schema-and-gates`

- [x] **Scenario: Duplicate story order within the same milestone is rejected**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_vault`).
  - Stories carrying an integer `order` with the same resolved milestone ID and the same order report `<source path>: duplicate story order <n> in milestone <MS> with <other Story ID>`; `ST-001` and `ST-002` both have `order: 1` in `[[MS-001]]`; Stories without a milestone group under the empty key and Stories without `order` are exempt.
  - The command exits non-zero and stdout contains `order`, `ST-001`, and `ST-002`.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `7c52fba4c93a1de5ab19c93a2b038134bb8a287e` -- Batch: `knowledge-schema-and-gates`

- [x] **Scenario: A non-integer planning order is rejected**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_schema_record`).
  - `check_schema_record` reads `field_schema.<field>.type`; for an `integer` field whose frontmatter value is not a YAML integer, report `<path>: field \`<field>\` must be an integer`; the fixture uses `Story.order: erste`.
  - The command exits non-zero and stdout contains `field \`order\` must be an integer`.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `7c52fba4c93a1de5ab19c93a2b038134bb8a287e` -- Batch: `knowledge-schema-and-gates`

- [x] **Scenario: A story dependency list must contain wikilinks**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_schema_record`).
  - `Story.depends_on` is in `WIKILINK_LIST_RELATIONS` and `RELATION_TARGETS` (`depends_on` -> `Story`); a non-wikilink item produces the existing typed-list finding `relation field \`depends_on\` for \`Story\` contains non-wikilink value \`ST-002\``; the fixture uses `depends_on: ["ST-002"]`.
  - The command exits non-zero and stdout contains that finding.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `7c52fba4c93a1de5ab19c93a2b038134bb8a287e` -- Batch: `knowledge-schema-and-gates`

- [x] **Scenario: Enabling the knowledge addon does not create a kokomo state directory**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - `src/cli/addons.rs` `refresh_kokomo_assets` removes `create_dir_all(root.join("state"))` and updates its doc comment; no other scaffold path changes.
  - `givn addons enable knowledge` exits 0 and the directory `kokomo/state` does not exist (shared `the directory "<path>" does not exist` binding).
  - Session-only discovery state: no private state file is created; `knowledge/` is the only discovery state store.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/derive-discovery-flow.feature`.
  - [x] COMMIT: `7c52fba4c93a1de5ab19c93a2b038134bb8a287e` -- Batch: `knowledge-schema-and-gates`

## Batch: retained-scenario-alignment

Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

Scenario file: `check-knowledge-base.feature`.

**Design constraints shared by the batch**

- The retained permanent scenario `A change-implemented story passes when its
  acceptance criteria have tagged scenarios` predates the `Change.implements`
  approval gate: its fixture implements a `reviewed` Story with a `reviewed`
  acceptance criterion, so the merged corpus would fail it.
- The delta supersedes it with a `@givn.modified` scenario of the same title
  whose fixture approves `ST-001` and `AC-001` (upstream `EP-001`, `MS-001`,
  `PROC-001`, `RULE-001`, `CMD-001`, `BC-001`, and `SD-001` stay `reviewed`);
  the tagged-scenario coverage rule stays under test and `givn knowledge check`
  exits 0 with stdout `knowledge base valid`.
- Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_givn_contracts`).

- [x] **Scenario: A change-implemented story passes when its acceptance criteria have tagged scenarios**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `KnowledgeVaultCheck` (`cli::knowledge::check_givn_contracts`).
  - `CHG-001.implements` resolves `ST-001`; the overridden `ST-001` is `approved`
    and `AC-001` is `approved` with `story: "[[ST-001]]"`, so the Story maturity,
    approved-acceptance-criterion, and upstream checks all pass.
  - The `@AC-001` tagged Gherkin scenario resolves to the approved `AC-001`
    record, so change-scoped acceptance coverage passes; the command exits 0 and
    stdout contains `knowledge base valid`.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `49a7eec23f69cc8e4b4f4c1d4bc2c17d646c6ec7` -- Batch: `retained-scenario-alignment`

## Batch: discovery-status-and-new-gate

Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/derive-discovery-flow.feature`.

**Design constraints shared by the batch**

- New `src/cli/knowledge_flow.rs` owns the `DiscoveryFlow` Component interface:
  `DiscoveryState::from_vault(project_root: &Path) -> Result<Self>` and
  `run_status(json)`. `src/cli/mod.rs` registers `pub mod knowledge_flow;`.
  The derivation is read-only, deterministic, and never mutates the vault.
- `from_vault` reads every Markdown record under `knowledge/` (hidden
  directories skipped) with the shared frontmatter parser, builds `id`, `type`,
  `status`, and relation maps, and treats a missing `knowledge/` directory as
  the all-pending state with empty lists.
- Steps 3 through 8 in fixed order with skill and required/observed types:
  - 3 `process-modelling`: required `Process`, `Command`, `Event`, `Actor`, `Rule`; observed `Policy`, `ReadModel`, `Aggregate`.
  - 4 `ubiquitous-language`: required `Term`.
  - 5 `context-mapping`: required `BoundedContext`, `Subdomain`; observed `ContextRelationship`, `ContextInterface`.
  - 6 `feature-map`: required `Epic`, `Goal`.
  - 7 `feature-map`: required `Milestone`, `Story`.
  - 8 `feature-story`: required `AcceptanceCriterion`.
  - A step's observed types are its required types plus its listed additional observed types. A step is `in_progress` when any record of its observed types has status `draft` or an open `Feedback` targets a record of an observed type; otherwise `pending` when any required type has no record; otherwise `done` (every observed record is reviewed or approved and every required type exists).
- Next step: skill of the first step in order whose status is not `done`, or
  `None` when all steps are done. Next story: first Story with status
  `reviewed` or `approved` not referenced by any `Change.implements`, sorted by
  `(milestone_id, story.order or i64::MAX, story_id)`. Ready stories: Stories
  with status `approved`, not implemented, with at least one
  `AcceptanceCriterion` whose records are all `approved`, whose `depends_on`
  targets all exist with status `reviewed` or `approved`, and not part of a
  dependency cycle, in the same sort order. Open questions: Question records
  with status `open` or `blocked`, sorted by ID. Open feedback: Feedback
  records with status `open`, sorted by ID. Draft records: every record with
  status `draft` as `(id, type, skill)`, sorted by ID, rendered as
  `ST-001 (Story, draft)`.
- Serialization uses `serde_json` field names `steps`, `next_step`,
  `next_story`, `ready_stories`, `open_questions`, `open_feedback`,
  `draft_records`; each step object carries `number`, `skill`, `status`,
  `draft_records`, `open_feedback`.
- `givn knowledge status [--json]`: `KnowledgeCommands::Status { json }` in
  `src/main.rs` dispatches to `cli::knowledge_flow::run_status(json)`. It loads
  the effective manifest and refuses with stderr `knowledge addon is disabled`
  when `addons.knowledge` is false; no vault is read and no discovery output is
  emitted when disabled. Text output lists each step skill and status
  (`process-modelling`, `ubiquitous-language`, `context-mapping`,
  `feature-map`, `feature-story`), then `next step`, `next story`, `ready
  stories`, `open questions`, and `open feedback` with IDs.
- `givn new` vault gate in `src/cli/new.rs`: after `load_effective()?` and
  before the clean-trunk `StartGuard` and `create_dir_all(&change_dir)`, when
  `manifest.addons.knowledge` is true call
  `crate::cli::knowledge::verify_project(&project_root, None)` with context
  `knowledge check failed`; `verify_project` prints the findings to stdout and
  returns the error, the change directory is never created, and the exit code
  is non-zero.
- Test infrastructure is existing: no new step-definition file and no delta
  step copy; `e2e` uses `GIVN_BIN`, `./run-tests.sh --e2e`, and shared bindings
  in `e2e/tests/steps/mod.rs`; no classic unit test duplicates CLI-observable
  behavior.

- [x] **Scenario: Knowledge status is refused when the knowledge addon is disabled**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `DiscoveryFlow` (`cli::knowledge_flow::run_status`).
  - `run_status` loads the effective manifest first and refuses when `addons.knowledge` is false; the fixture is a Givn project with the knowledge addon disabled and every agent target selected.
  - `givn knowledge status` exits non-zero and stderr contains `knowledge addon is disabled`; no vault file is read and no discovery output is emitted.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/derive-discovery-flow.feature`.
  - [x] COMMIT: `2565a8634290b53d46a93d898c0568765cc9edbd` -- Batch: `discovery-status-and-new-gate`

- [x] **Scenario: Creating a change in knowledge mode refuses an invalid knowledge vault**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `KnowledgeVaultCheck` (`cli::knowledge::verify_project`) called from `src/cli/new.rs` when `manifest.addons.knowledge` is true.
  - The call runs after `load_effective()?` and before the clean-trunk `StartGuard` and `create_dir_all(&change_dir)` with context `knowledge check failed`; findings go to stdout (the fixture's invalid `TERM-003` has `owner: kokomo` on a shared `Term`) and the error goes to stderr.
  - `givn new discovery-change` exits non-zero, stdout contains `TERM-003`, stderr contains `knowledge check failed`, and the directory `givn/changes/discovery-change` does not exist.
  - When `addons.knowledge` is disabled no vault gate runs.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/derive-discovery-flow.feature`.
  - [x] COMMIT: `2565a8634290b53d46a93d898c0568765cc9edbd` -- Batch: `discovery-status-and-new-gate`

- [x] **@e2e Scenario: Discovery status reports step progress and next story from the knowledge vault**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `DiscoveryFlow` (`DiscoveryState::from_vault`, `run_status`) exposed through `KnowledgeCommands::Status { json }` in `src/main.rs`; `givn knowledge status` loads the effective manifest and prints the derived steps 3 through 8.
  - The valid vault fixture derives `ST-001` as next story (reviewed, `CHG-001.implements` is empty), `FB-001` as open feedback, and the fixed step skills; `givn knowledge status` exits 0 and stdout contains `process-modelling`, `feature-story`, `ST-001`, and `FB-001`.
  - Text output lists the step skills and statuses, then `next step`, `next story`, `ready stories`, `open questions`, and `open feedback` with IDs; `--json` prints the serialized `DiscoveryState`.
  - E2E runner `./run-tests.sh --e2e`; step definitions live in `e2e/tests/steps/knowledge_vault_e2e_steps.rs` and shared bindings in `e2e/tests/steps/mod.rs`; the scenario spawns the built `GIVN_BIN` binary and asserts its real stdout and exit status, never an internal stub or repository-only state.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/derive-discovery-flow.feature`.
  - [x] COMMIT: `2565a8634290b53d46a93d898c0568765cc9edbd` -- Batch: `discovery-status-and-new-gate`

## Batch: instructions-status-discovery

Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/derive-discovery-flow.feature`.

**Design constraints shared by the batch**

- Both surfaces consume the same `DiscoveryFlow` result
  (`DiscoveryState::from_vault` / `run_status`); no skill-side script
  duplicates the derivation. Output is read-only and deterministic; a missing
  `knowledge/` directory yields the all-pending state; instructions never fail
  in knowledge mode.
- `src/cli/instructions.rs`: in `run_generic`, the 0-active-change branch when
  `manifest.addons.knowledge` is true renders the discovery state instead of
  the ideation wording: the step checklist, the earliest incomplete skill and
  its draft record IDs, all draft record IDs with `(Type, draft)`, and all open
  feedback IDs. When `next_step` is `None` it points to `givn-start` for new
  feature requests or technical changes. The JSON response adds a `discovery`
  object in knowledge mode; the active-change report keeps its current shape.
- `src/cli/status.rs`: when the effective manifest has `addons.knowledge` true,
  every non-archived text view prints the compact block:
  ```text
  Discovery:
    next step: ubiquitous-language
    next story: ST-001
    open feedback: FB-001
  ```
  JSON views add a top-level `discovery` object (the serialized state) only in
  knowledge mode. When the addon is disabled, neither the `Discovery` text nor
  the `discovery` JSON is emitted and no vault file is read.

- [x] **Scenario: Instructions in knowledge mode guide to the earliest incomplete discovery step**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `DiscoveryFlow` (`DiscoveryState::from_vault` rendered by `cli::instructions::run_generic` when `manifest.addons.knowledge` is true and no change is active).
  - The fixture overrides `TERM-002` to `draft`; step 4 `ubiquitous-language` is `in_progress` because the draft `Term` is in its observed types, so it is the earliest incomplete step and the output names that skill, `TERM-002`, and the draft record IDs.
  - `givn instructions` exits 0 and stdout contains `ubiquitous-language` and `TERM-002`; the step checklist also covers steps 3 through 8 and the JSON response adds `discovery` in knowledge mode.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/derive-discovery-flow.feature`.
  - [x] COMMIT: `5df7d6b85bfd781407375c772f0269a464822ff2` -- Batch: `instructions-status-discovery`

- [x] **Scenario: Instructions in knowledge mode surface open feedback and draft records for incremental feature requests**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `DiscoveryFlow` (`DiscoveryState::from_vault` rendered by `cli::instructions::run_generic` in the knowledge-mode no-active-change branch).
  - The fixture overrides `ST-001` to `draft`; the valid vault also provides open `FB-001` targeting `ST-001`; output lists all draft record IDs as `(Type, draft)` (for example `ST-001 (Story, draft)`) and all open feedback IDs, pointing to `givn-start` when `next_step` is `None`.
  - `givn instructions` exits 0 and stdout contains `FB-001`, `ST-001`, and `draft`; open feedback and draft records drive the incremental feature-request path.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/derive-discovery-flow.feature`.
  - [x] COMMIT: `5df7d6b85bfd781407375c772f0269a464822ff2` -- Batch: `instructions-status-discovery`

- [x] **Scenario: Status in knowledge mode reports discovery progress without leaking into ideation mode**

  Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

  **Design constraints**
  - Component interface: `DiscoveryFlow` consumed by `src/cli/status.rs`.
  - With `addons.knowledge` enabled, every non-archived text view prints the compact `Discovery:` block with next step, next story `ST-001`, and open feedback `FB-001`; `givn status` exits 0 and stdout contains `Discovery` and `ST-001`.
  - After `givn addons disable knowledge`, `givn status` exits 0 and stdout contains neither `Discovery` nor `ST-001`; JSON views add the top-level `discovery` object only in knowledge mode and no vault file is read when the addon is disabled.

  Scenario file: `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/derive-discovery-flow.feature`.
  - [x] COMMIT: `5df7d6b85bfd781407375c772f0269a464822ff2` -- Batch: `instructions-status-discovery`

## Batch: kokomo-assets-and-docs

Owning use case: `givn/specs/govern-knowledge-base/usecase.md`.

**Task: rewrite Kokomo skills, instructions, and documents for vault-backed discovery state and sync generated skills.**

**Design constraints**
- Kokomo skill trees `kokomo/skills/process-modelling/**`,
  `kokomo/skills/ubiquitous-language/**`, `kokomo/skills/context-mapping/**`,
  `kokomo/skills/feature-map/**`, and `kokomo/skills/feature-story/**` remove
  every `kokomo/state/` reference and resume from `givn knowledge status` plus
  draft records and open `Feedback` records in `knowledge/`.
  `process-modelling` and `context-mapping` gain an incremental mode that
  updates only affected records from the existing model and open `FB-*`
  records instead of restarting the full dialogue; all five skills read open
  `Feedback` targeting their record types and, after RE approval, apply the
  record change and set the Feedback to `resolved` with `resolution` (or
  `rejected` with `resolution`). The `feature-map` and `feature-story`
  templates document `Process.backbone_order`, `Process.backbone_role`,
  `Story.order`, `Story.depends_on`, and `Decision.affects`.
- `assets/instructions/start.md` knowledge-mode section names
  `givn knowledge status`, draft records, open `Feedback`, and incremental
  feature requests.
- `kokomo/INTEGRATION.md`, `kokomo/README.md`, `kokomo/CLAUDE.md`,
  `kokomo/docs/spec-workflow-overview.md`, and
  `kokomo/project-template/CLAUDE.md` replace the state-file description with
  session-only working state and `givn knowledge status`, and document the
  planning fields and Feedback handling.
- `docs/reference.md` adds `givn knowledge status [--json]`, updates the
  knowledge check and knowledge addon rows, and removes the `kokomo/` state
  note.
- Regenerate `.agents/skills/**`, `.claude/skills/**`, `.maki/skills/**`, and
  `.omp/skills/**` with `givn skills sync`; run `givn instructions`; delete the
  repository's empty `kokomo/state` directory; `givn knowledge check` passes on
  the repository vault; hermetic isolation verification confirms no
  `kokomo/state` reference remains under `kokomo/` or `assets/` and disabled
  addon status/instructions emit no discovery content.

COMMIT: `e4e8a9a4b07bdf18852835a714e2176b2d5ac7bf` -- Batch: `kokomo-assets-and-docs`
