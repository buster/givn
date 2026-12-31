# Review: integrate-kokomo-discovery-flow

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

README-IMPACT: none

## Revision and preflight

- HEAD at review: `971c027c6e3cd842a96c8995df094c69ac3ddc73`. The remediation
  commits `49a7eec2` (retained-scenario alignment and design corrections) and
  `971c027c` (task record and generated `visual-diff.md`) precede it.
- Receipt (tested head): `971c027c6e3cd842a96c8995df094c69ac3ddc73`, status
  passed, 17 scenarios at zero failed and zero skipped. `non_e2e` ran 16/16 and
  `e2e` ran 1/1.
- Commands: `verify.command` is `./run-tests.sh --non-e2e` and
  `verify.e2e_command` is `./run-tests.sh --e2e` from `givn/commands.yaml`.
- Strict mode: `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs` call
  `.fail_on_skipped()`; both exit non-zero on failed, skipped, pending,
  undefined, or empty runs. Re-proved during review with an undefined-step
  probe outside the repository: the non-e2e runner exited 101 and the `@e2e`
  runner exited 1, both with `Step doesn't match any function`. Recorded in
  `tasks.md` Setup in `49a7eec2`.
- Preflight: `givn knowledge check` reports 32 valid records;
  `givn lint --change integrate-kokomo-discovery-flow` exits 0 (2 files
  checked, clean); the overlap scan reports 1217 subset advisories, 252
  non-contradiction shape advisories, 6 contradiction-flagged shape advisories,
  and no long-scenario findings; capability ownership resolves for
  `check-knowledge-base` and `derive-discovery-flow`; receipt and scenario
  commit checks pass; `givn check review` passes after this review.
- Retained corpus: the full permanent non-e2e corpus (1839 scenarios) passed
  at `971c027c` except the one regression remediated below; the permanent
  `@e2e` corpus passed 141/141.
- Coverage measurement was run with
  `GIVN_FEATURES=$PWD/givn/changes/integrate-kokomo-discovery-flow/specs ./measure-coverage.sh`
  followed by `./merge-coverages.sh`. The delta-scoped reports show non-e2e
  `4725/32701` lines (14.4%), e2e `2837/32701` lines (8.7%), and merged
  `4732/32701` lines (14.5%); branch coverage is `0/0` (`branches-valid: 0`)
  because `cargo-llvm-cov --branch` requires nightly and the pinned stable
  toolchain reports `0/0`. The archive gate re-measures the merged candidate
  (retained permanent corpus plus merged delta) and is authoritative. Of the
  802 changed production lines with coverage data, 595 are covered (74.2%);
  the remaining 207 are classified below.

## Findings

Four findings were fixed before sign-off:

1. **Retained-scenario regression (bucket 2).** Running the retained permanent
   corpus at `971c027c` failed one scenario: `govern-knowledge-base/check-knowledge-base.feature::A change-implemented story passes when its acceptance criteria have tagged scenarios`
   exits 1. The new `Change.implements` gate requires the implemented Story to
   be `approved` with at least one approved `AcceptanceCriterion`, while the
   retained fixture implements the `reviewed` valid-vault `ST-001` with a
   `reviewed` `AC-001`; the change-scoped delta run never exercised that
   retained fixture. Fixed in `49a7eec2` by superseding the retained scenario
   with a `@givn.modified` delta scenario of the same title whose fixture
   approves `ST-001` and `AC-001` while keeping the tagged-scenario coverage
   rule under test. Delta scenarios then pass 16 non-e2e and the merged corpus
   replaces the stale fixture at archive. The design records the supersession
   under hard gate 3 and in the use-case traceability row; `tasks.md` records
   it as batch `retained-scenario-alignment`.
2. **Promised step-definition files (integrity).** `givn check review` failed
   with `[integrity] Step Definitions: file ... does not exist` because two
   `design.md` `## Step Definitions` rows carried several files and prose in
   the file column. Fixed in `49a7eec2`: one file per row and
   `tests/steps/mod.rs` named as a path.
3. **Design run command.** The single-scenario `@e2e` command in `design.md`
   passed `--exact`, which `e2e_runner` rejects (exit 2, `unexpected argument
   '--exact'`); the runner takes no scenario filter. Fixed in `49a7eec2` to the
   scoped `GIVN_FEATURES` invocation.
4. **Strict-mode probe evidence.** `tasks.md` Setup described the probe but
   recorded no output. The probe was re-run during review and its result is
   recorded in `49a7eec2`.

No finding remains after these fixes.

## Implementation Evidence Check

**Step definition scan.** 0 empty step bodies found across the 5 step-definition
files that bind the delta scenarios: `tests/steps/knowledge_vault_steps.rs`,
`tests/steps/knowledge_ideation_isolation_steps.rs`,
`tests/steps/enable_optional_addons_ise_steps.rs`, `tests/steps/mod.rs`, and
`e2e/tests/steps/knowledge_vault_e2e_steps.rs`. Those bodies assert command
exit status, stdout, stderr, or written record and directory state. A
repository-wide scan found 16 pre-existing step bodies that are empty or carry
only a comment, all in unrelated capabilities (`preserve_docstrings_on_archive_steps.rs`,
`run_command_steps.rs`, `run_execution_steps.rs`, `mod.rs` placeholder steps
for `@givn.removed` scenarios, `workflow_enforcement_steps.rs`,
`spec_discovery_deterministic_steps.rs`); none binds a phrase of this delta and
none was added here.

**Commit cross-check.** All 17 checked scenario tasks carry a `COMMIT:` line
with `Batch:` labels pointing to `7c52fba4`, `2565a863`, `5df7d6b8`, and
`49a7eec2`; the fourth batch's record names `e4e8a9a4`. Each revision contains
the batch's production, asset, or delta-specification change. No scenario is
marked `CHARACTERIZATION`.

| Batch | Scenarios | Commit | Evidence |
|---|---|---|---|
| `knowledge-schema-and-gates` | Planning schema fields on Process, Story, and Decision pass validation; A leftover kokomo state directory is rejected; A change implementing a draft story is rejected; A change implementing an approved story with a draft upstream dependency is rejected; A cycle in story dependencies is rejected; A reviewed record referencing a deprecated target is rejected; Duplicate story order within the same milestone is rejected; A non-integer planning order is rejected; A story dependency list must contain wikilinks; Enabling the knowledge addon does not create a kokomo state directory | `7c52fba4` | `src/cli/knowledge.rs` planning fields, integer check, state ban, `Change.implements` gate, cycle, deprecated-target and story-order checks; `src/cli/addons.rs` scaffold; embedded schema/conventions/templates and project copies; delta features |
| `retained-scenario-alignment` | A change-implemented story passes when its acceptance criteria have tagged scenarios (`@givn.modified`) | `49a7eec2` | delta `check-knowledge-base.feature` modified scenario with approved `ST-001` and `AC-001`; `design.md` hard-gate note and traceability row; `tasks.md` batch |
| `discovery-status-and-new-gate` | Knowledge status is refused when the knowledge addon is disabled; Creating a change in knowledge mode refuses an invalid knowledge vault; Discovery status reports step progress and next story from the knowledge vault (`@e2e`) | `2565a863` | `src/cli/knowledge_flow.rs` (new), `src/cli/mod.rs`, `src/main.rs` `KnowledgeCommands::Status`, `src/cli/new.rs` vault gate, `src/cli/knowledge.rs` `verify_project`; delta feature |
| `instructions-status-discovery` | Instructions in knowledge mode guide to the earliest incomplete discovery step; Instructions in knowledge mode surface open feedback and draft records for incremental feature requests; Status in knowledge mode reports discovery progress without leaking into ideation mode | `5df7d6b8` | `src/cli/instructions.rs` knowledge branch and JSON `discovery`; `src/cli/status.rs` `Discovery` section and `discovery` object |
| `kokomo-assets-and-docs` | none (asset and documentation batch) | `e4e8a9a4` | `kokomo/skills/**`, `kokomo/*.md`, `assets/instructions/*`, `docs/reference.md`, regenerated `.agents`, `.claude`, `.maki`, `.omp` skill trees |

**Promised architecture.** `design.md` declares two Component interfaces:
`KnowledgeVaultCheck` implemented by `cli::knowledge` (`check_vault`,
`check_givn_contracts`, `verify_project`, `run_check`) and `DiscoveryFlow`
implemented by `cli::knowledge_flow` (`DiscoveryState::from_vault`,
`run_status`). Every named location exists. `src/main.rs` dispatches
`knowledge_flow::run_status`; `src/cli/new.rs` calls
`knowledge::verify_project`; `src/cli/instructions.rs` and `src/cli/status.rs`
consume `DiscoveryState`; `cli::knowledge_flow` imports only record parsing
helpers (`collect_markdown`, `linked_ids`, `parse_frontmatter`,
`single_wikilink_id`, `string_field`) from `cli::knowledge` and never mutates
the vault. No consumer imports an undeclared implementation type.

**Strict-mode proof.** Recorded in `tasks.md` Setup (`49a7eec2`): the non-e2e
undefined-step probe exited 101 and the `@e2e` probe exited 1, both with
`Step doesn't match any function`; `tests/features_runner.rs` and
`e2e/tests/e2e_runner.rs` keep `.fail_on_skipped()` and the nonzero exit on
failed, skipped, pending, or empty runs.

**E2E scenario read.** The delta has one `@e2e` scenario, `Discovery status
reports step progress and next story from the knowledge vault`. Its Then steps
assert real CLI output: `the command exits 0` checks the spawned binary's
success status and `stdout contains "process-modelling"`, `"feature-story"`,
`"ST-001"`, and `"FB-001"` check stdout. `e2e/tests/steps/mod.rs` executes
`GIVN_BIN` through `harness::run_givn`; `e2e/tests/steps/knowledge_vault_e2e_steps.rs`
writes the knowledge-enabled fixture; the e2e level passed 1 scenario and 7
steps.

**Browser-UI classification.** This is a CLI capability, not a Web UI. The
opposite classification (a rendered page is a Web UI) does not hold: the
scenario spawns the built `givn` binary and reads stdout and exit status; no
HTML, CSS, JS, browser driver, or page rendering is involved.

**Exact e2e files.** `givn/commands.yaml` sets `verify.e2e_command` to
`./run-tests.sh --e2e`. That script builds the product (`target/debug/givn`
unless an instrumented `GIVN_BIN` is supplied), exports `GIVN_BIN`,
`GIVN_READY_FIXTURE`, and `GIVN_FEATURES`, and runs the standalone
`e2e/Cargo.toml` package with `--test e2e_runner`. `e2e/tests/e2e_runner.rs`
selects `@e2e` scenarios, refuses product crates in its lockfile, drives
`GIVN_BIN`, and loads the step modules under `e2e/tests/steps/`. A tree search
found no parallel `@e2e` implementation of the discovery-status capability.

**Canonical E2E policy.** Read `givn instructions specs --change
integrate-kokomo-discovery-flow`. The `govern-knowledge-base` interaction
inventory holds two normalized actions, `validate the shared knowledge vault`
and `inspect Kokomo discovery progress from the knowledge vault`; each has
exactly one `@e2e` scenario (`A valid knowledge vault reports a clean check`
and `Discovery status reports step progress and next story from the knowledge
vault`). The 16 other delta scenarios are validation variants and error cases
of the same two actions and add no inventory entry. There is no over-produced
`@e2e` coverage.

**Two test levels and receipt.** Read
`givn/changes/integrate-kokomo-discovery-flow/verification/tasks-verification.json`:
schema 4, status passed, head `971c027c6e3cd842a96c8995df094c69ac3ddc73`.
`./run-tests.sh --non-e2e` selects `not @e2e and not @givn.removed` and
reports `non_e2e` 16/16 passed, 0 failed, 0 skipped; `./run-tests.sh --e2e`
runs the standalone `e2e/` package with the `@e2e` filter and reports `e2e`
1/1 passed, 0 failed, 0 skipped. Both commands receive the same `GIVN_FEATURES`
path. Review does not re-run the suite.

**Effort shortcuts and removable output.** None. The change deletes
`create_dir_all(root.join("state"))` and the `kokomo/state` directory instead
of leaving a compatibility path; the `givn new` gate is a real pre-mutation
check; both test levels and the strict probes are intact. The 18 new classic
unit tests (`src/cli/knowledge_flow.rs` 9, `src/cli/instructions.rs` 6,
`src/cli/status.rs` 3) protect derivation and rendering branches the delta's
CLI fixtures do not reach; no unit test duplicates a delta scenario assertion.

**Design match.** The implementation matches `design.md` Decisions, Technology
Decisions, Step Definitions, Test Strategy, Architecture Impact, Data Model
Changes, hard gates, discovery state model, and CLI/scaffold surface, with the
three recorded adjustments from Finding 2, Finding 3, and the retained-scenario
supersession. Generated agent skill copies, `visual-diff.md`, and the
verification receipt are standard generated evidence.

**Interaction coverage verification.**

| Owning use case | Inventory entry | Design matrix row | `@e2e` scenario | Promised driving mechanism | Actual driving mechanism | Match |
|---|---|---|---|---|---|---|
| `govern-knowledge-base` | `check-knowledge-base`: validate the shared knowledge vault | one row, no extras | A valid knowledge vault reports a clean check | `e2e/tests/e2e_runner.rs` spawns the built `givn` binary with `givn knowledge check` and reads exit status and stdout | `./run-tests.sh --e2e` exports `GIVN_BIN`; `e2e_runner.rs` selects `@e2e`; `e2e/tests/steps/mod.rs` executes the binary; `knowledge_vault_e2e_steps.rs` writes the valid vault | yes |
| `govern-knowledge-base` | `derive-discovery-flow`: inspect Kokomo discovery progress from the knowledge vault | one row, no extras | Discovery status reports step progress and next story from the knowledge vault | `e2e/tests/e2e_runner.rs` spawns the built `givn` binary with `givn knowledge status` and reads exit status and stdout | same runner and shared command steps; the scenario asserts exit 0 and four stdout substrings | yes |

The remaining `check-knowledge-base` and `derive-discovery-flow` delta
scenarios are variants of these two actions. No mismatch exists.

## Architecture conformance

`cli::knowledge` owns vault validation (schema, ownership, relations, planning
fields, hard gates) and exposes `verify_project` to `givn new`;
`cli::knowledge_flow` owns the read-only discovery derivation and the
`givn knowledge status` adapter. Dependencies point from CLI surfaces into
these two modules; `main.rs` is the composition root; embedded assets flow
through `rust-embed`; no new external adapter, service, or fake boundary is
introduced. Confirmed Personas remain stakeholder review lenses; no biography
enters Gherkin or code.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Goal, primary actor, and trigger | `govern-knowledge-base` has one goal, Developer primary actor, Authoring agent as supporting role, and a direct validation trigger with no mechanism wording | yes |
| Capabilities and typed relationships | `check-knowledge-base` stays owned by `govern-knowledge-base`; `derive-discovery-flow` is added to the same use case; Includes/Extends unchanged | yes |
| Guarantees and rules | Minimal guarantee (invalid vault reports findings and exits non-zero without modification) and success guarantee (valid vault reports record count) still hold; the new planning fields and four hard gates are stated in the design and implemented | yes |
| Placement and scope rejection criteria | Delta contract under `givn/changes/integrate-kokomo-discovery-flow/specs/govern-knowledge-base/`; no goal conjunction, missing primary actor, placement failure, mutation under observation, missing extension step, inconsistent precondition, mechanism vocabulary, channel-shaped name, oversized leaf, or relationship misuse | yes |
| Persona relevance | Use case records `## Personas: - none`; the proposal records no new confirmed Personas; existing confirmed Personas remain review lenses and are reviewed below | yes |
| Migration ledger | No migration or adopted rebuild is involved | n/a |

| Confirmed Persona | Relevance | Finding | Persona review |
|---|---|---|---|
| `developer--primary-user` | Runs `givn knowledge check`, `givn knowledge status`, `givn instructions`, `givn status`, and `givn new` in knowledge mode | No unresolved finding; delta scenarios exercise the refusal, output, and gate paths | Satisfied |
| `agent--technical-role` | Follows the knowledge-mode instruction routing and the rewritten Kokomo skills; resumes discovery from draft records and open Feedback | No unresolved finding; delta instructions scenarios and the rewritten `kokomo/` assets cover the guidance | Satisfied |
| `givn-maintainer--owner` | Maintains the vault contract, planning fields, gates, and Kokomo suite alignment | No unresolved finding; delta check scenarios and `givn knowledge check` (32 records) pass | Satisfied |

No rendered screen exists, so no `PERSONAS:` review entry is added.

## Deferred mandatory checks

None. No mandatory check was deferred and no operator decision is required.

## Ise rebuild decision

No rebuild: `givn/ise.yaml` resolves `guidance.default_rebuild: false`, and
the change records no rebuild axes, no fresh-context claim, and no clean/check
evidence. `src/**` and `tests/**` stay the declared replaceable roots; the new
module lives under an existing root and no `e2e:` entry changed.

## Visual Review

`design.md` records `Visual change: none` with the reason that the change adds
CLI text and JSON output and edits embedded knowledge assets and Kokomo skill
files; no rendered screen, token, design system, or component changes. The
project declares `cli` and `web` with `visual-approval: optional`; no screen,
state, or canonical reference changes, and no visual approval receipt is
required. The opposite classification (Web UI) does not hold: the change
produces CLI output and embedded guidance, not rendered pages. The generated
`visual-diff.md` is an empty table.

VISUAL-REVIEW: NOT APPLICABLE

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| 01 introduction-and-goals | `docs/arc42/01-introduction-and-goals.md` | No: no new top-level goal, stakeholder, or quality goal | n/a | n/a | Chapter unchanged; no contradictory fact | yes |
| 02 architecture-constraints TC-61 | `docs/arc42/02-architecture-constraints.md` | Yes: TC-61 added | Decisions D1-D3, Data Model, hard gates | Batch constraints (`knowledge-schema-and-gates`, `discovery-status-and-new-gate`) | `docs/arc42/02-architecture-constraints.md:62` in `d5283299`; enforced by `src/cli/knowledge.rs` and `src/cli/knowledge_flow.rs` in `7c52fba4` and `2565a863` | yes |
| 03 context-and-scope | `docs/arc42/03-context-and-scope.md` | Yes: CLI row, scope list, and the `Bounded contexts` section | Decisions, CLI and scaffold surface | Batch constraints | `docs/arc42/03-context-and-scope.md` in `d5283299`; `givn knowledge check` validates the chapter's bounded-context references and passes on 32 records | yes |
| 04 solution-strategy | `docs/arc42/04-solution-strategy.md` | No: single-binary embedded-asset strategy unchanged | n/a | n/a | Chapter unchanged; no new crate or service | yes |
| 05 building-block-view `cli::knowledge_flow` | `docs/arc42/05-building-block-view.md` | Yes: module row and diagram node added; `cli::knowledge` and `cli::new` rows updated | Overview, Architecture Impact | Batch constraints (`knowledge-schema-and-gates`, `discovery-status-and-new-gate`) | `docs/arc42/05-building-block-view.md:19,50-51,76-77` in `d5283299`; `src/cli/knowledge_flow.rs` (new) in `2565a863`; `src/cli/new.rs` gate in `2565a863` | yes |
| 06 runtime-view §6.26 | `docs/arc42/06-runtime-view.md` | Yes: section 6.26 plus 6.2, 6.3, 6.5 notes | Decisions, CLI and scaffold surface | Batch constraints (`discovery-status-and-new-gate`, `instructions-status-discovery`) | `docs/arc42/06-runtime-view.md:67-72,113-119,180-185,646-672` in `d5283299`; `src/cli/new.rs`, `src/cli/instructions.rs`, `src/cli/status.rs` in `2565a863` and `5df7d6b8` | yes |
| 07 deployment-view | `docs/arc42/07-deployment-view.md` | No: binary, footprint, distribution, upgrade unchanged | n/a | n/a | Chapter unchanged; no new dependency or artifact | yes |
| 08 crosscutting-concepts §8.32 | `docs/arc42/08-crosscutting-concepts.md` | Yes: planning fields, hard gates, discovery derivation added | Data Model, hard gates, discovery state model | Batch constraints (all batches) | `docs/arc42/08-crosscutting-concepts.md:841-869` in `d5283299`; `src/cli/knowledge.rs`, `src/cli/knowledge_flow.rs`, `src/cli/instructions.rs`, `src/cli/status.rs` | yes |
| 09 architecture-decisions ADR-083 amendment | `docs/arc42/09-architecture-decisions.md`, `docs/arc42/adr/README.md`, `docs/arc42/adr/ADR-083-knowledge-vault-contract.md` | Yes: `AMEND_ADR` amendment registered | Decisions ledger, Decisions | Batch constraints (`kokomo-assets-and-docs` docs work) | `docs/arc42/09-architecture-decisions.md:26`, `docs/arc42/adr/ADR-083-knowledge-vault-contract.md:80-112`, `docs/arc42/adr/README.md` in `d5283299` | yes |
| 10 quality-requirements | `docs/arc42/10-quality-requirements.md` | No: no new quality goal or scenario | n/a | n/a | Chapter unchanged; existing gates are the evidence | yes |
| 11 risks-and-technical-debt | `docs/arc42/11-risks-and-technical-debt.md` | No: no unresolved downside; tradeoffs recorded with ADR-083 | n/a | n/a | Chapter unchanged; ADR-083 consequences record the tradeoffs | yes |
| 12 glossary | `docs/arc42/12-glossary.md` | No: no new shared-vocabulary term; chapter points to `knowledge/terms/TERM-*.md` | n/a | n/a | Chapter unchanged; planning field names are vault schema fields in the conventions | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every affected chapter was opened and checked for current,
  decision-specific content; no stale contradiction or placeholder remains.
- [x] Every relevant Arc42 fact or decision is represented in `design.md` and
  mapped to the task batches above.
- [x] The completed implementation follows those facts and decisions; evidence
  names files and revisions.
- [x] Architecture changes discovered during review are recorded in the durable
  chapters and the change assessment (`design.md` hard-gate note and
  traceability row in `49a7eec2`).
- [x] arc42 chapter names map to real `docs/arc42/<slug>.md` files; Mermaid is
  the only diagram form and no ASCII-art diagram exists.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

The changed vocabulary (`Process`, `Story`, `Decision`, `AcceptanceCriterion`,
`Change`, `Feedback`, `BoundedContext`, `Subdomain`, `Term`, `Persona`) keeps
one definition across delta specs, design, embedded schema, conventions, and
code. The new technical field names (`backbone_order`, `backbone_role`,
`order`, `depends_on`, `affects`) and the discovery-state vocabulary
(`process-modelling`, `ubiquitous-language`, `context-mapping`, `feature-map`,
`feature-story`) are vault schema and CLI terms documented once in
`assets/addons/knowledge/CONVENTIONS.md` and `assets/instructions/knowledge.md`;
no competing definition exists in the vault `knowledge/terms/TERM-*.md`
records, which describe the demo domain (`Termin`, `Buchung`) and stay
consistent.

Structural impact: the vault contract changed (five optional planning fields
and the `depends_on` Story relation); the embedded schema, conventions,
`DECISION.md` template, and the project copies `knowledge/vaultdb-schema.yaml`,
`knowledge/CONVENTIONS.md`, and `knowledge/.templates/DECISION.md` were updated
together and are byte-identical to their embedded sources. `docs/arc42/03-context-and-scope.md`
gained the rendered `Bounded contexts` table and Mermaid map that matches the
`knowledge/bounded-contexts/BC-001.md` and `BC-090` records and the context
relationship; `givn knowledge check` validates that view. No other rendered
structural view exists.

## External contract conformance

No new external service or protocol boundary is introduced. The optional
`vaultdb` CLI invocation keeps its existing contract and is not required by the
fixtures; discovery derivation reads local Markdown records and the
state-directory check inspects the local project filesystem. No issue found.

## Coverage

The delta-scoped measurement at the reviewed delta reports `non_e2e`
`4725/32701` lines (14.4%), `e2e` `2837/32701` lines (8.7%), and merged
`4732/32701` lines (14.5%), with `branches-valid: 0` under the pinned stable
toolchain. It measures only the change delta, so lines reachable solely through
the retained permanent corpus (`givn status --json`, `givn instructions` JSON
output, knowledge-mode instruction scenarios) are not counted here. Of the 802
changed production lines carrying coverage data, 595 are covered (74.2%). The
archive coverage gate re-measures the merged candidate and is the authoritative
report.

## Coverage gap classification

| Location | Change | Classification | Evidence / action |
|---|---|---|---|
| `src/cli/knowledge.rs` planning-field, state-ban, `Change.implements`, cycle, deprecated-target, and story-order checks | changed | covered | 14 delta `check-knowledge-base` scenarios plus the retained check scenarios; 227 of 243 measured changed lines covered |
| `src/cli/knowledge.rs:940,943,955,1798,1803,1818,1824,1863-1864,1867,1872,2046,2064,2074,2088` | changed | Legitimately hard to test (bucket 3, defensive guards) | Each is a `continue`/`return` for a record without frontmatter, status, or `id`, a link target missing from `records_by_id`, a non-`ST-` link, a duplicate cycle key, or an empty cycle; the malformed inputs are already rejected by the required-field checks and unknown-target findings, so the branch has no user-visible outcome |
| `src/cli/knowledge_flow.rs` derivation branches (52-485) | changed | Legitimately hard to test (bucket 3) | The uncovered lines are the `DiscoveryState::from_vault` branch matrix (ready-story approval and dependency checks, cycle membership, milestone/order sorting, open/blocked question filtering, all-pending state, JSON rendering). Each branch is one vault-state combination; the 9 classic unit tests in the module assert them directly (including the cycle and ready-story cases), and the delta's `@e2e` scenario covers the CLI derivation path |
| `src/cli/instructions.rs` discovery guidance branches and generic JSON (773-1374) | changed | Legitimately hard to test (bucket 3) + retained permanent corpus | The uncovered lines are the next-story, ready-stories, and idle `givn-start` guidance branches and the `discovery` JSON field; the 6 classic unit tests in the module assert them, and the retained `givn instructions` machine-readable scenarios cover the JSON path in the merged candidate |
| `src/cli/status.rs` JSON views and discovery section (72-510) | changed | Legitimately hard to test (bucket 3) + retained permanent corpus | The uncovered lines are the `discovery` JSON composition and the per-view `Discovery` section; the 3 classic unit tests assert `with_discovery` and the section text, and the retained `givn status --json` / `givn status --change <id> --json` scenarios cover the JSON paths in the merged candidate |
| `src/cli/new.rs:30` | changed | Legitimately hard to test (bucket 3, structural line) | Closing brace of the knowledge gate block; the delta scenario `Creating a change in knowledge mode refuses an invalid knowledge vault` covers the gate's error path |
| Branch instrumentation | branch `0/0` | Legitimately hard to test (bucket 3, toolchain constraint) | Pinned stable Rust 1.97.1 rejects `cargo-llvm-cov --branch`; the report records `branches-valid: 0` and the project baseline reports `n/a`; no instrumentation was removed |
| New unit-test-only branches | derivation and rendering | covered by classic unit tests, not a gap | 18 new classic unit tests protect branches the delta's CLI fixtures do not reach; no unit test duplicates a scenario assertion |

No dead code remains (no compatibility stub was added; the `kokomo/state`
directory creation was deleted), no open coverage gap exists, and no gap is
excused outside the three buckets.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "integrate-kokomo-discovery-flow",
  "status": "passed",
  "head": "971c027c6e3cd842a96c8995df094c69ac3ddc73",
  "features_path": "givn/changes/integrate-kokomo-discovery-flow/specs",
  "command": "./run-tests.sh --non-e2e",
  "result": {"total": 16, "passed": 16, "failed": 0, "skipped": 0},
  "test_levels": {
    "non_e2e": {"status": "passed", "total": 16, "passed": 16, "failed": 0, "skipped": 0},
    "e2e": {"status": "passed", "total": 1, "passed": 1, "failed": 0, "skipped": 0}
  }
}
```

**Receipt status:** passed at `971c027c` for 17 scenarios with zero failed or
skipped scenarios across both test levels.

## Overlap dispositions

`givn lint --change integrate-kokomo-discovery-flow --json` reports 1217
subset advisories, 252 non-contradiction shape-match advisories, and 6
contradiction-flagged shape-match advisories involving the delta, and no
long-scenario findings. Every non-contradiction shape match involving the
delta has one row below. Same-capability pairs are variants of the capability's
validation action; cross-capability pairs are boundaries. Subset advisories are
not shape matches and are not merge candidates. The 6 contradiction-flagged
shape findings are recorded separately as boundaries.

| Scenario A | Scenario B | Decision |
|---|---|---|
| A change-implemented story passes when its acceptance criteria have tagged scenarios | Planning schema fields on Process, Story, and Decision pass validation | variant |
| A leftover kokomo state directory is rejected | A non-integer planning order is rejected | variant |
| A leftover kokomo state directory is rejected | A story dependency list must contain wikilinks | variant |
| A change implementing a draft story is rejected | A change implementing an approved story with a draft upstream dependency is rejected | variant |
| A cycle in story dependencies is rejected | A reviewed record referencing a deprecated target is rejected | variant |
| A cycle in story dependencies is rejected | Duplicate story order within the same milestone is rejected | variant |
| A reviewed record referencing a deprecated target is rejected | Duplicate story order within the same milestone is rejected | variant |
| A non-integer planning order is rejected | A story dependency list must contain wikilinks | variant |
| Archive refuses a removed reference that is not a canonical path | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Archive refuses a removed reference that does not exist | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Archive refuses a promotion whose reference is not embedded | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Archive refuses a promoted screen reference with missing evidence | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared none project archives without visual promotion | Enabling the knowledge addon does not create a kokomo state directory | boundary |
| The outline report is unavailable when the experiment is disabled | Knowledge status is refused when the knowledge addon is disabled | boundary |
| The default rebuild setting activates enforcement while ise is effective | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared web change is refused while docs/design is not retained in keep | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared web change is refused while givn/ise.yaml is absent | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | Knowledge status is refused when the knowledge addon is disabled | boundary |
| The proposal guidance requires a release note | Instructions in knowledge mode guide to the earliest incomplete discovery step | boundary |
| Id with spaces is rejected | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Id with non-ASCII letters is rejected | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Id with a dot is rejected | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Id ending with a hyphen is rejected | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared web change omitting the Visual Design Contract is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared web change declaring Interface none is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared visual change without a Screens line is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared web change without an Interface line is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared web change with an unknown Interface value is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A malformed Screens line is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Visual change none without a reason is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An ISE rebuild never records Visual change none | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Two scenarios recording the same canonical path are refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A visual reference step outside an @e2e scenario is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An affected screen without a screen description is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Visual change none requires a visual reference step in the durable structure | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A fresh declared UI change without a visual reference step is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Consumer declares user interfaces and the visual contract gates become active | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A single interface value is accepted and reported | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A single interface value is accepted and reported | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| A hybrid interface list activates both contracts | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A mid-change declaration edit does not change the frozen change declaration | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A mid-change declaration edit does not change the frozen change declaration | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| A declaration edit applies to the next change | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A declaration edit applies to the next change | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| A cli change with an invalid contract is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A cli change without its transcript is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A cli change still requires the visual verdict | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A cli change requires a confirmed Persona | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Status json reports declared interfaces with multiple active changes | Instructions in knowledge mode guide to the earliest incomplete discovery step | boundary |
| A screen description with no embedded reference is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A dead link in a screen description is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An unembedded canonical reference file is refused as an orphan | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A screen reference with a malformed file name is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A screen description may not embed another screen's reference | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared web or tui project requires at least one screen description | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A screen reference using an undeclared screen capture size is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A screen description with an unterminated reference link is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An extra file under docs/design is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Design guidance requires a short description for each screen reference | Instructions in knowledge mode guide to the earliest incomplete discovery step | boundary |
| A declared web or tui project requires a token file | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared web or tui project requires a design system document | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A tui token set must declare the default terminal sizes | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A structural subset is reported as an overlap | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A structural subset is reported as an overlap | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| A malformed permanent feature reports its path and fails the audit | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A missing permanent specifications directory is an empty corpus | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A missing permanent specifications directory is an empty corpus | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Archived scenarios are excluded from the audit | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Archived scenarios are excluded from the audit | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Lexical search reports an empty result for unknown terms | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Lexical search reports an empty result for unknown terms | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| The transition is idempotent after the removal is committed | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| The transition is idempotent after the removal is committed | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| The dedicated check names a tracked rule and exits non-zero | A leftover kokomo state directory is rejected | boundary |
| The dedicated check names a tracked rule and exits non-zero | A non-integer planning order is rejected | boundary |
| The dedicated check names a tracked rule and exits non-zero | A story dependency list must contain wikilinks | boundary |
| The dedicated check passes on a clean project | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| The dedicated check passes on a clean project | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| The check names rules that survive in reachable history | A leftover kokomo state directory is rejected | boundary |
| The check names rules that survive in reachable history | A non-integer planning order is rejected | boundary |
| The check names rules that survive in reachable history | A story dependency list must contain wikilinks | boundary |
| A proposal matching an existing capability surface recommends EXTEND | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A proposal matching an existing capability surface recommends EXTEND | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Routing requires exactly one input | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A goal-aligned capability ranks above a lexically similar candidate | Instructions in knowledge mode guide to the earliest incomplete discovery step | boundary |
| A proposal with no matching surface reports no signal | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A proposal with no matching surface reports no signal | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| A valid knowledge vault reports a clean check | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A valid knowledge vault reports a clean check | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Term and Persona records require the shared owner | A change implementing a draft story is rejected | boundary |
| Term and Persona records require the shared owner | A change implementing an approved story with a draft upstream dependency is rejected | boundary |
| Process records reject legacy command and policy lists | A change implementing a draft story is rejected | boundary |
| Process records reject legacy command and policy lists | A change implementing an approved story with a draft upstream dependency is rejected | boundary |
| Command and Event records reject a direct context link | A change implementing a draft story is rejected | boundary |
| Command and Event records reject a direct context link | A change implementing an approved story with a draft upstream dependency is rejected | boundary |
| Policy records reject a mirrored rule list | A leftover kokomo state directory is rejected | boundary |
| Policy records reject a mirrored rule list | A non-integer planning order is rejected | boundary |
| Policy records reject a mirrored rule list | A story dependency list must contain wikilinks | boundary |
| A draft story with partial acceptance criteria is not blocked | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A draft story with partial acceptance criteria is not blocked | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| A reviewed story with an uncovered planned rule is rejected | A leftover kokomo state directory is rejected | boundary |
| A reviewed story with an uncovered planned rule is rejected | A non-integer planning order is rejected | boundary |
| A reviewed story with an uncovered planned rule is rejected | A story dependency list must contain wikilinks | boundary |
| A reviewed story keeps its backbone process when acceptance criteria use a read model | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A reviewed story keeps its backbone process when acceptance criteria use a read model | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| A reviewed story missing a derived process is rejected | A change implementing a draft story is rejected | boundary |
| A reviewed story missing a derived process is rejected | A change implementing an approved story with a draft upstream dependency is rejected | boundary |
| A story body with a wikilink is rejected | A change implementing a draft story is rejected | boundary |
| A story body with a wikilink is rejected | A change implementing an approved story with a draft upstream dependency is rejected | boundary |
| An obsolete usecases collection record is rejected | A leftover kokomo state directory is rejected | boundary |
| An obsolete usecases collection record is rejected | A non-integer planning order is rejected | boundary |
| An obsolete usecases collection record is rejected | A story dependency list must contain wikilinks | boundary |
| A change index record rejects a usecases relation list | A leftover kokomo state directory is rejected | boundary |
| A change index record rejects a usecases relation list | A non-integer planning order is rejected | boundary |
| A change index record rejects a usecases relation list | A story dependency list must contain wikilinks | boundary |
| Feedback targets are limited to domain records | A leftover kokomo state directory is rejected | boundary |
| Feedback targets are limited to domain records | A non-integer planning order is rejected | boundary |
| Feedback targets are limited to domain records | A story dependency list must contain wikilinks | boundary |
| A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria | A leftover kokomo state directory is rejected | boundary |
| A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria | A non-integer planning order is rejected | boundary |
| A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria | A story dependency list must contain wikilinks | boundary |
| A change-implemented story passes when its acceptance criteria have tagged scenarios | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| A Gherkin acceptance tag without an acceptance criterion record is rejected | A change implementing a draft story is rejected | boundary |
| A Gherkin acceptance tag without an acceptance criterion record is rejected | A change implementing an approved story with a draft upstream dependency is rejected | boundary |
| A term cross-reference to a non-term record is rejected | A leftover kokomo state directory is rejected | boundary |
| A term cross-reference to a non-term record is rejected | A non-integer planning order is rejected | boundary |
| A term cross-reference to a non-term record is rejected | A story dependency list must contain wikilinks | boundary |
| The removed knowledge sync subcommand is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| givn addons enable errors when givn/ is not initialised | Knowledge status is refused when the knowledge addon is disabled | boundary |
| givn addons disable errors when givn/ is not initialised | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A default init reports the compact addon summary | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A default init reports the compact addon summary | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| A non-default addon selection keeps the per-addon report | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A non-default addon selection keeps the per-addon report | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Initialization names the next step for the selected agent | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Initialization names the next step for the selected agent | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Initialization for multiple targets names the general next step | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Initialization for multiple targets names the general next step | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Detail mode — unknown change errors | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Uninitialized project errors | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Status reports the effective visual approval policy | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Status reports the effective visual approval policy | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Status reports optional approval when the configuration file is absent | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Status reports optional approval when the configuration file is absent | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Status reports the frozen visual approval policy for an active change | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Status reports the frozen visual approval policy for an active change | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Status reports the effective visual approval policy in the active change list | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Status reports the effective visual approval policy in the active change list | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Status reports the effective visual approval policy for a single active change | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Status reports the effective visual approval policy for a single active change | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Status reports the effective visual approval policy for an archived change | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Status reports the effective visual approval policy for an archived change | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Path traversal id is rejected by status | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Path traversal id is rejected by archive | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Path traversal id is rejected by check | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Path traversal id is rejected by lint | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Path traversal id is rejected by instructions | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Missing impact decision refuses the review | Knowledge status is refused when the knowledge addon is disabled | boundary |
| The command help omits Ise while the project disables the addon | Knowledge status is refused when the knowledge addon is disabled | boundary |
| The Ise command remains available while the project enables the addon | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| The Ise command remains available while the project enables the addon | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| A retained screen description changed during the rebuild is reported | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A retained canonical screen reference missing during the rebuild is reported | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An extra fresh rebuild reference with no canonical target is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A fresh rebuild reference with invalid dimensions is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A rebuild with no fresh evidence is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A rebuild with an empty fresh evidence file is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A rebuild with invalid image evidence is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A rebuild with a malformed extra evidence file is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An extra rebuild reference step with no canonical target is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An unrecognized Rebuild finding outcome is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | Knowledge status is refused when the knowledge addon is disabled | boundary |
| The upgrade reports rules that survive in reachable history | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| The upgrade reports rules that survive in reachable history | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Integrity hook passes when tasks.md commit hashes are present | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Integrity hook passes when tasks.md commit hashes are present | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Integrity hook fails on Step Definitions section that is not a table | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Review refuses a change whose delta fails the lint gate | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check tasks blocked when delta spec has @wip | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An opaque revision identifier passes the integrity check | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| An opaque revision identifier passes the integrity check | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Review accepts a current verification receipt | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Review accepts a current verification receipt | Planning schema fields on Process, Story, and Decision pass validation | boundary |
| Check design refuses a rebuild without a rebuild execution value | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check design refuses a skip with an empty reason | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check design refuses a skip when the replaceable source is empty | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses targeted evidence without a matching command | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a session record from another change | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a subagent record from another change | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a name-only session record | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses check evidence with different declared targets | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a rebuild without clean evidence | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a rebuild without check evidence | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a skip without the reviewed confirmation | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check design refuses a repeated decision line | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a change without the enforced decision | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a skip confirmed only in review | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a skip confirmed only in design-review | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a mismatched skip reason | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a dry-run clean | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a check before the clean | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check design refuses a rebuild without targets | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check design refuses repeated target and execution lines | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a clean with no removed files | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check design refuses repeated skip reason lines | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Check review refuses a failed check command | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A design review recording self-review while the final review records independent is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A design review recording independent while the final review records self-review is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A self-review proposal refuses an independent final review | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | Knowledge status is refused when the knowledge addon is disabled | boundary |
| The net-delta receipt counts added, modified, and removed scenarios | Discovery status reports step progress and next story from the knowledge vault | boundary |
| A mid-change edit cannot disable a required approval policy | Knowledge status is refused when the knowledge addon is disabled | boundary |
| The approval policy is core configuration and works without the ISE addon | Knowledge status is refused when the knowledge addon is disabled | boundary |
| The visual approval policy is refused in givn/ise.yaml | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A backend-only declared change cannot request visual approval | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A legacy project cannot request visual approval | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared non-visual project cannot request visual approval | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A removed reference listed in the change must be a canonical existing reference | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An unlisted removed canonical reference is refused as an orphan | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An empty screen reference evidence file is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Screen reference evidence with an invalid image header is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| Screen reference evidence with mismatched dimensions is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared project change still requires the visual verdict | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An unverified visual verdict cannot pass a declared visual change | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared visual change requires a confirmed Persona | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared visual change omitting the Visual Design Contract fails review | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared visual change without a design document fails review | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A review carrying both visual verdicts is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An unknown persona disposition is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A removed reference that is still embedded is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A screen reference image with invalid PNG content is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A declared visual change without an Interface line fails review | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A duplicate reference step is refused at review | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A rejected approval receipt refuses review | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A stale approval receipt refuses review after a visual contract Markdown file changes | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An approval receipt with an unsupported digest version is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| A malformed approval receipt refuses review | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An approval receipt with an unsupported or mismatched field is refused | Knowledge status is refused when the knowledge addon is disabled | boundary |
| An unreadable approval receipt refuses review | Knowledge status is refused when the knowledge addon is disabled | boundary |

### Contradiction-flagged shape advisories

| Scenario A | Scenario B | Decision |
|---|---|---|
| Outside-scope changes do not hide Specification drift | Instructions in knowledge mode surface open feedback and draft records for incremental feature requests | boundary |
| Check reports a changed Specification file | Discovery status reports step progress and next story from the knowledge vault | boundary |
| Check reports a Specification file deleted from the working tree | Instructions in knowledge mode surface open feedback and draft records for incremental feature requests | boundary |
| Check reports a newly added Specification file | Discovery status reports step progress and next story from the knowledge vault | boundary |
| Check reports a changed End-to-end test | Discovery status reports step progress and next story from the knowledge vault | boundary |
| Check treats the project root as the whole End-to-end test set | Instructions in knowledge mode guide to the earliest incomplete discovery step | boundary |

## Split-or-keep

No delta scenario exceeds the long-scenario threshold; the lint report has no
`long_scenario` findings, so no split-or-keep decision applies.

## Removed and added scenario pairs

Net delta: 16 added, 1 modified, 0 removed. There are no removed-and-added
pairs to classify. The modified scenario
(`A change-implemented story passes when its acceptance criteria have tagged
scenarios`) supersedes the retained permanent scenario of the same title in
`givn/specs/govern-knowledge-base/check-knowledge-base.feature` and replaces
its stale `reviewed` Story and acceptance-criterion fixture with approved ones.

## Advisory outline evidence

`givn outline report` analyzed python+rust: 127 files, 481 units, 37 advisory
hints. It covers the changed production Rust units `src/cli/knowledge.rs`,
`src/cli/knowledge_flow.rs`, `src/cli/instructions.rs`, `src/cli/status.rs`,
`src/cli/new.rs`, `src/cli/mod.rs`, `src/cli/addons.rs`, and `src/main.rs`. It
omits embedded assets under `assets/` and `kokomo/`, the `e2e/` acceptance
package, tests, shell scripts, and documentation; those were assessed directly
from source.

Reconstructed changed units: `cli::knowledge` validates the shared vault and
exposes the planning-field, state-ban, `Change.implements`, cycle,
deprecated-target, and story-order gates; `cli::knowledge_flow` derives the
discovery state from the vault and renders `givn knowledge status`;
`cli::instructions` renders the knowledge-mode discovery guidance and the JSON
`discovery` field; `cli::status` prints the compact `Discovery` section and the
`discovery` JSON object; `cli::new::run` refuses an invalid vault before the
change directory exists; `cli::addons::refresh_kokomo_assets` no longer creates
`kokomo/state/`. Their type and method names state the domain operations in the
project's vocabulary. Responsibilities are cohesive, interfaces are narrow, and
no substantive readability finding remains.

## README impact decision

README-IMPACT: none

The README carries only the pointer row `Shared Kokomo knowledge base` and
states no `givn knowledge status` command, planning field, or `kokomo/state`
fact; `docs/reference.md` was updated for the new subcommand, the knowledge
check gates, and the knowledge addon row. No README section carries a
falsified command, configuration, or workflow fact.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 empty step bodies in the bound
      step-definition files, all scenario commits verified, promised Component
      interfaces exist, consumers use only the declared interfaces, strict-mode
      proof present).
- [x] Scenario execution evidence recorded per scope in the change
      verification receipt (review does not re-run the suite).
- [x] Every coverage gap is classified under the three buckets; no dead code,
      no open missing-test gap, defensive and toolchain gaps justified from the
      measured report and static inspection.
- [x] Runner capabilities proven by the retained runners and scenarios:
      Scenario Outlines with Examples, Background, data tables, shared step
      bindings across capabilities, and strict undefined/ambiguous/pending
      failure; no `@wip` remains in the delta.
- [x] Delta specs contain no implementation-layer detail; the modified scenario
      supersedes the retained one.
- [x] Canonical E2E policy read; two normalized interactions map to two `@e2e`
      scenarios with real CLI-output assertions; variants stay regular.
- [x] Exact e2e files identified (`e2e/tests/e2e_runner.rs`,
      `e2e/tests/steps/**`, `e2e/tests/harness/mod.rs`) and the tree searched
      for a parallel `@e2e` implementation.
- [x] Implementation (commands, file layout, framework/driver) matches
      `design.md`; the recorded adjustments are in `design.md` (`49a7eec2`).
- [x] Interaction coverage maps every inventory entry to a design matrix row,
      an existing `@e2e` scenario, and the promised driving mechanism.
- [x] External adapters and test doubles: no new external boundary; no issue
      found.
- [x] Local run command (`cargo run -- instructions`) starts the full stack (a
      local CLI with no server, database, network, or digital twin) and the run
      declaration passes.
- [x] No finding is excused with a classification outside the three buckets.

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

REVIEW: PASS
