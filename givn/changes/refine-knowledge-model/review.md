# Review: refine-knowledge-model

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

README-IMPACT: none

## Revision and preflight

- HEAD at review: `b52bdfa901770dddf69f5a08f71d146bf1c82f2c`.
- Receipt (tested head): `b52bdfa901770dddf69f5a08f71d146bf1c82f2c`, status
  passed, 25 scenarios at zero failed and zero skipped. `non_e2e` ran 24/24 and
  `e2e` ran 1/1.
- Commands: `verify.command` is `./run-tests.sh --non-e2e` and
  `verify.e2e_command` is `./run-tests.sh --e2e` from `givn/commands.yaml`.
- Strict mode: `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs` call
  `.fail_on_skipped()`; the e2e runner exits non-zero when any step is skipped,
  pending, or no scenario runs. The undefined-step probe recorded in `tasks.md`
  Setup exited 101 with `Step doesn't match any function`.
- Preflight checks: `givn knowledge check` reports 31 valid records;
  `givn lint --change refine-knowledge-model` exits 0 (5 files checked, clean);
  the overlap gate reports 403 non-contradiction shape advisories, 6
  contradiction-flagged shape advisories, and no long-scenario findings;
  capability ownership resolves for the four existing capabilities; receipt
  and scenario commit checks pass; `givn check review` passes after this
  review.
- Coverage measurement was run with
  `GIVN_FEATURES=$PWD/givn/changes/refine-knowledge-model/specs ./measure-coverage.sh`
  followed by `./merge-coverages.sh`. The delta-scoped reports show non-e2e
  `8586/31950` lines (26.9%), e2e `3478/31950` lines (10.9%), and merged
  `8586/31950` lines (26.9%); branch coverage is `0/0` (`n/a`) because
  `cargo-llvm-cov --branch` requires nightly and the pinned stable toolchain
  and project baseline report `0/0`. The archive gate re-measures the merged
  candidate and is authoritative. Of the 224 changed production lines with
  coverage data, 212 are covered (94.6%); the remaining 12 are classified
  below.

## Findings

Three findings were fixed before sign-off:

1. **Coverage gap (bucket 2).** The new Policy-derived process path and the
   Question `assumption`/`answer` and ContextInterface `subject` copied-text
   branches (plus the short-text threshold) were not discriminated by the
   delta scenarios. Fixed in `fb23d9cdbd2c2d36798c5a7090725be7ae0256b5` by
   extending `A reviewed story missing a derived process is rejected` with
   `PROC-003` and a Policy-derived process assertion, and
   `A story body copying another record's text is rejected` with Question
   `Q-001`/`Q-002` and ContextInterface `IF-001` fixtures and assertions. All
   24 non-e2e scenarios pass and the previously uncovered lines are covered.
2. **Use-case trigger wording.** `govern-knowledge-base` named the developer
   CLI as mechanism vocabulary. Fixed in
   `bf14cd004b8b34a363192ee6ee3c8b61c2995c7c`; the trigger now states only the
   developer's validation action.
3. **Arc42 module responsibility.** Chapter 05 attributed addon contract asset
   refresh to `cli::knowledge`; the refresh lives in `cli::addons` and is
   invoked by `skills::targets::sync`. Fixed in
   `b52bdfa901770dddf69f5a08f71d146bf1c82f2c`.

No finding remains after these fixes.

## Implementation Evidence Check

**Step definition scan.** 0 empty step bodies found across the 5 changed
step-definition files:
`tests/steps/knowledge_vault_steps.rs`,
`tests/steps/knowledge_ideation_isolation_steps.rs`,
`tests/steps/mod.rs`, `e2e/tests/steps/knowledge_vault_e2e_steps.rs`, and
`e2e/tests/steps/mod.rs`. The shared steps they call
(`tests/steps/mod.rs` and `e2e/tests/steps/mod.rs`) assert command exit
status, stdout, stderr, or written record state. A repository-wide scan found
7 pre-existing no-op Given/Then bindings in unrelated archived capabilities;
none belongs to this change's delta scenarios or was added here.

**Commit cross-check.** All 25 checked scenario tasks carry a `COMMIT:` line
with `Batch:` labels and point to
`24420b2fa5e1ba10cdb12eeea2b731dcc7353c43`. That revision contains the
production implementation (`src/cli/knowledge.rs`, `src/main.rs`,
`src/visual/review.rs`, `src/cli/lint/hygiene.rs`, `src/cli/instructions.rs`),
the step definitions (`tests/steps/knowledge_vault_steps.rs`,
`tests/steps/knowledge_ideation_isolation_steps.rs`,
`e2e/tests/steps/knowledge_vault_e2e_steps.rs`), embedded assets, docs, and
fixtures. The test-only closure `fb23d9cd` extends two existing scenarios'
regression coverage. No scenario is marked `CHARACTERIZATION`.

| Batch | Scenarios | Commit | Evidence |
|---|---|---|---|
| `usecase-index-removal` | Enabling the knowledge addon scaffolds the refined vault without a use-case index; An obsolete usecases collection record is rejected; A change index record rejects a usecases relation list; The removed knowledge sync subcommand is refused | `24420b2f` | `src/cli/knowledge.rs` constants/schema checks, `src/main.rs` subcommand removal, `src/cli/addons.rs` scaffold refresh, `knowledge_vault_steps.rs`, delta features |
| `relation-ownership` | Term and Persona records require the shared owner; Process records reject legacy command and policy lists; Command and Event records reject a direct context link; Policy records reject a mirrored rule list; Feedback targets are limited to domain records; A term cross-reference to a non-term record is rejected | `24420b2f` | ownership/relation checks in `src/cli/knowledge.rs`, embedded schema/conventions/templates, `knowledge_vault_steps.rs`, delta features |
| `story-planning` | A draft story with partial acceptance criteria is not blocked; A reviewed story with an uncovered planned rule is rejected; A reviewed story keeps its backbone process when acceptance criteria use a read model; A reviewed story missing a derived process is rejected | `24420b2f` | planning comparison in `src/cli/knowledge.rs`, `knowledge_vault_steps.rs`, delta features; closure `fb23d9cd` adds the Policy-derived process assertion |
| `story-body-hygiene` | A story body with a wikilink is rejected; A story body copying another record's text is rejected | `24420b2f` | Story body checks in `src/cli/knowledge.rs`, delta features; closure `fb23d9cd` adds Question and ContextInterface copied-text fixtures |
| `acceptance-scope` | A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria; A change-implemented story passes when its acceptance criteria have tagged scenarios; A Gherkin acceptance tag without an acceptance criterion record is rejected | `24420b2f` | `check_givn_contracts` in `src/cli/knowledge.rs`, `knowledge_vault_steps.rs`, delta features |
| `persona-resolution` | A knowledge-mode visual review resolves a shared persona disposition; A knowledge-mode visual review rejects a persona missing from the knowledge vault; A knowledge-mode persona reference resolves a shared persona record; A knowledge-mode persona reference ignores an ideation persona file | `24420b2f` | `src/visual/review.rs`, `src/cli/lint/hygiene.rs`, shared visual-review/health steps, delta features |
| `knowledge-guidance` | Knowledge mode serves and installs only Kokomo discovery guidance | `24420b2f` | `assets/instructions/*`, Kokomo assets, `tests/steps/knowledge_ideation_isolation_steps.rs`, delta feature |
| `knowledge-check-smoke` | A valid knowledge vault reports a clean check (`@e2e`) | `24420b2f` | `e2e/tests/steps/knowledge_vault_e2e_steps.rs`, `e2e/tests/steps/mod.rs`, built-binary CLI invocation |

**Promised architecture.** `design.md` deletes the Component interfaces and
Components section under KISS precedence: the change edits one existing
validation module (`src/cli/knowledge.rs`), two existing persona consumers
(`src/visual/review.rs`, `src/cli/lint/hygiene.rs`), the command surface
(`src/main.rs`), and embedded assets (`assets/`, `kokomo/`). Every named
location exists; no new component boundary was promised or added. Consumers
use the existing module functions and no new implementation import bypasses a
declared boundary.

**Strict-mode proof.** Recorded in `tasks.md` Setup: the undefined-step probe
exited 101 with `Step doesn't match any function`; `tests/features_runner.rs`
and `e2e/tests/e2e_runner.rs` keep `.fail_on_skipped()` and the e2e runner's
nonzero exit on failed, skipped, pending, or empty runs.

**E2E scenario read.** The delta has one `@e2e` scenario, `A valid knowledge
vault reports a clean check`. Its Then steps assert real CLI output:
`the command exits 0` checks the built binary's success status and
`stdout contains "knowledge base valid"` checks stdout. The step definitions
are `e2e/tests/steps/mod.rs` (shared command execution and output assertions)
and `e2e/tests/steps/knowledge_vault_e2e_steps.rs` (valid vault fixture). The
e2e level passed 1 scenario and 4 steps.

**Browser-UI classification.** This is a CLI capability, not a Web UI. The
opposite classification (a rendered page is a Web UI) does not hold: the
scenario invokes the built `givn` binary and reads stdout/exit status; no
HTML, CSS, JS, browser driver, or page rendering is involved.

**Exact e2e files.** `givn/commands.yaml` sets `verify.e2e_command` to
`./run-tests.sh --e2e`. That script builds the product (`target/debug/givn`
unless an instrumented `GIVN_BIN` is supplied), exports `GIVN_BIN`,
`GIVN_READY_FIXTURE`, and `GIVN_FEATURES`, and runs the standalone
`e2e/Cargo.toml` package with `--test e2e_runner`. `e2e/tests/e2e_runner.rs`
selects `@e2e` scenarios, refuses product crates in its lockfile, drives
`GIVN_BIN`, and loads step modules under `e2e/tests/steps/`. A tree search
found no parallel `@e2e` implementation of the knowledge-check capability;
`tests/steps/knowledge_vault_steps.rs` is the component test-level fixture and
is not tagged `@e2e`.

**Canonical E2E policy.** Read `givn instructions specs --change
refine-knowledge-model`. The new `govern-knowledge-base` interaction inventory
has one normalized action, `validate the shared knowledge vault`, with exactly
one matching `@e2e` scenario, `A valid knowledge vault reports a clean check`.
The other 18 `check-knowledge-base` scenarios are regular validation variants
and error cases. The modified scenarios in the four extended capabilities are
regular variants of their existing interaction entries, so they add no
inventory entries or `@e2e` scenarios. There is no over-produced `@e2e`
coverage.

**Two test levels and receipt.** Read
`givn/changes/refine-knowledge-model/verification/tasks-verification.json`:
schema 4, status passed, head `b52bdfa901770dddf69f5a08f71d146bf1c82f2c`.
`./run-tests.sh --non-e2e` selects `not @e2e and not @givn.removed` and
reports `non_e2e` 24/24 passed, 0 failed, 0 skipped;
`./run-tests.sh --e2e` runs the standalone `e2e/` package with the `@e2e`
filter and reports `e2e` 1/1 passed, 0 failed, 0 skipped. Both commands receive
the same `GIVN_FEATURES` path. Review does not re-run the suite.

**Effort shortcuts and removable output.** None. The change deletes the
retired `knowledge/usecases` collection, `UseCase` schema type, `USECASE.md`
template, `givn knowledge sync` subcommand, `run_sync`, `SyncReport`,
`UsecaseIndexFields`, and unused helpers instead of leaving compatibility
stubs. No test level was weakened; the strict probe and both test levels are
intact. The 40 classic unit tests in `src/cli/knowledge.rs` replace three
obsolete tests one-for-one and protect pure validation helpers; no new
redundant scenario-mirroring test was added.

**Design match.** The implementation matches `design.md` Decisions,
Technology Decisions, Step Definitions, Test Strategy, Architecture Impact,
Data Model Changes, Semantic checks, and CLI/scaffold surface. Generated agent
skill copies (`bc7013f6`), `visual-diff.md` (`ddacba9a`), and the verification
receipt are standard generated evidence. The closure commits `fb23d9cd`
(tests), `bf14cd00` (use-case wording), and `b52bdfa9` (arc42 correction) are
not substantive design deviations.

**Interaction coverage verification.**

| Owning use case | Inventory entry | Design matrix row | `@e2e` scenario | Promised driving mechanism | Actual driving mechanism | Match |
|---|---|---|---|---|---|---|
| `govern-knowledge-base` | `check-knowledge-base`: validate the shared knowledge vault | one row, no extras | A valid knowledge vault reports a clean check | `e2e/tests/e2e_runner.rs` spawns the built `givn` binary with `knowledge check` in a knowledge-enabled fixture and reads exit status and stdout | `./run-tests.sh --e2e` builds `GIVN_BIN`; `e2e_runner.rs` selects `@e2e`; `e2e/tests/steps/mod.rs` executes `givn knowledge check`; `knowledge_vault_e2e_steps.rs` enables the addon and writes the valid vault; shared Then steps assert exit 0 and stdout | yes |

The modified capabilities keep their existing inventory rows and `@e2e`
scenarios; their delta scenarios are regular variants: `enable-optional-addons`
under "enable an optional addon" (`Consumer enables the outline addon and it
is listed as enabled`), `instruction-integrity` under its instruction
resolution rows, `visual-review-gate` under "run the review check on a visual
change" (`A declared visual change with complete screen references passes
review`), and `check-specification-health` under "lint the specification
corpus" (`All clean .feature files report a clean summary on stdout`). No
mismatch exists.

## Architecture conformance

`cli::knowledge` owns one cohesive responsibility: validating the shared
vault contract and exposing `knowledge_persona_ids` to persona consumers.
`main.rs` dispatches `givn knowledge check`; `visual::review::persona_finding`
and `cli::lint::hygiene::check_persona_references` resolve persona entries in
knowledge mode through that helper and keep ideation behavior otherwise.
Dependencies point from CLI and gate modules into the knowledge module;
embedded assets flow through `rust-embed`; no new external adapter,
Component interface, or fake boundary is introduced. Confirmed Personas remain
stakeholder review lenses; no biography enters Gherkin or code.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Goal, primary actor, and trigger | `govern-knowledge-base` has one goal, Developer primary actor, Authoring agent as supporting role, and a direct validation trigger with no mechanism wording after `bf14cd00` | yes |
| Capabilities and typed relationships | `check-knowledge-base` is NEW in `govern-knowledge-base`; `enable-optional-addons`, `instruction-integrity`, `visual-review-gate`, and `check-specification-health` remain owned by their existing use cases; Includes/Extends unchanged | yes |
| Guarantees and rules | Minimal guarantee (invalid vault reports findings and exits non-zero without modification), success guarantee (valid vault reports record count), and all nine model rules are stated and implemented | yes |
| Placement and scope rejection criteria | Delta contract under `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/`; no goal conjunction, missing primary actor, placement failure, mutation under observation, missing extension step, inconsistent precondition, mechanism vocabulary, channel-shaped name, oversized leaf, or relationship misuse | yes |
| Persona relevance | New use case records `## Personas: - none`; proposal records no new confirmed Personas; existing confirmed Personas remain review lenses and are reviewed below | yes |
|Migration ledger | No migration or adopted rebuild is involved | n/a |

| Confirmed Persona | Relevance | Finding | Persona review |
|---|---|---|---|
| `developer--primary-user` | Runs `givn knowledge check`, enables the knowledge addon, and relies on the canonical use-case contract under `givn/specs/` | No unresolved finding; valid and invalid vault scenarios plus scaffold scenarios exercise the workflow | Satisfied |
| `agent--technical-role` | Follows the served knowledge-mode instructions and Kokomo templates, and resolves shared Term/Persona records | No unresolved finding; `instruction-integrity` delta scenario and embedded asset checks cover the guidance | Satisfied |
| `givn-maintainer--owner` | Maintains the vault schema, conventions, templates, persona gates, and Kokomo skill suite | No unresolved finding; delta scenarios and `givn knowledge check` (31 records) pass | Satisfied |

No rendered screen exists, so no `PERSONAS:` review entry is added.

## Deferred mandatory checks

None. No mandatory check was deferred and no operator decision is required.

## Ise rebuild decision

No rebuild: `givn/ise.yaml` resolves `guidance.default_rebuild: false`, and
the change records no rebuild axes, no fresh-context claim, and no clean/check
evidence. No `source:` boundary, `keep:` entry, or `e2e:` entry changed.

## Visual Review

`design.md` records `Visual change: none` with reason "the change refines
knowledge vault validation, embedded assets, and CLI findings; no rendered
screen changes". The project declares `cli` and `web` with `visual-approval:
optional`; no screen, state, or canonical reference changes, and no visual
approval receipt is required. The opposite classification (Web UI) does not
hold: the change produces CLI findings and embedded guidance, not rendered
pages. The generated `visual-diff.md` is an empty table.

VISUAL-REVIEW: NOT APPLICABLE

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| 01 introduction-and-goals | `docs/arc42/01-introduction-and-goals.md` | No: no new goal, stakeholder, or quality attribute | n/a | n/a | Chapter unchanged; no contradictory fact | yes |
| 02 architecture-constraints TC-60 | `docs/arc42/02-architecture-constraints.md` | Yes: TC-60 added | Decisions, Data Model, Semantic checks | Batch constraints (`relation-ownership`, `story-planning`, `story-body-hygiene`, `acceptance-scope`, `persona-resolution`, `usecase-index-removal`) | `docs/arc42/02-architecture-constraints.md:61` in `210653dd`; enforced by `src/cli/knowledge.rs` in `24420b2f` | yes |
| 03 context-and-scope | `docs/arc42/03-context-and-scope.md` | No: no new external system, bounded context, or context-map entry | n/a | n/a | Chapter unchanged; command surface removal matches `src/main.rs` | yes |
| 04 solution-strategy | `docs/arc42/04-solution-strategy.md` | No: single-binary embedded-asset addon strategy unchanged | n/a | n/a | Chapter unchanged; no structural change | yes |
| 05 building-block-view `cli::knowledge` | `docs/arc42/05-building-block-view.md` | Yes: module row and diagram node added | Overview, Architecture Impact | Batch constraints (all model batches) | `docs/arc42/05-building-block-view.md:18,73` in `210653dd`, corrected in `b52bdfa9`; `src/cli/knowledge.rs` in `24420b2f` | yes |
| 06 runtime-view | `docs/arc42/06-runtime-view.md` | No: validation remains in existing `givn check`/`givn archive` gate flow | n/a | n/a | `src/cli/check.rs:33`, `src/cli/archive.rs:147,429` invoke existing check; no new sequence | yes |
| 07 deployment-view | `docs/arc42/07-deployment-view.md` | No: binary, footprint, distribution, upgrade unchanged | n/a | n/a | Chapter unchanged; no new dependency or artifact | yes |
| 08 crosscutting-concepts §8.32 | `docs/arc42/08-crosscutting-concepts.md` | Yes: §8.32 added | Decisions, Data Model, Semantic checks, Persona resolution | Batch constraints (all model batches) | `docs/arc42/08-crosscutting-concepts.md:806-845` in `210653dd`; `src/cli/knowledge.rs`, `src/visual/review.rs`, `src/cli/lint/hygiene.rs` in `24420b2f`; refresh path `src/skills/targets.rs:460-461` | yes |
| 09 architecture-decisions ADR-083 | `docs/arc42/09-architecture-decisions.md`, `docs/arc42/adr/README.md`, `docs/arc42/adr/ADR-083-knowledge-vault-contract.md` | Yes: ADR-083 recorded in register and index | Decisions, Decisions ledger | Batch constraints (architecture planning) | `210653dd` ADR file, register row, and chapter pointer | yes |
| 10 quality-requirements | `docs/arc42/10-quality-requirements.md` | No: no new quality scenario or goal | n/a | n/a | Chapter unchanged; existing gates are evidence | yes |
| 11 risks-and-technical-debt | `docs/arc42/11-risks-and-technical-debt.md` | No: no unresolved downside after the documented migration plan; tradeoffs in ADR-083 | n/a | n/a | Chapter unchanged; ADR-083 consequences record tradeoffs | yes |
| 12 glossary | `docs/arc42/12-glossary.md` | No: no new shared-vocabulary term; chapter points to `knowledge/terms/TERM-*.md` | n/a | n/a | Chapter unchanged; glossary records remain shared | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every affected chapter was opened and checked for current,
  decision-specific content; no stale contradiction or placeholder remains.
- [x] Every relevant Arc42 fact or decision is represented in `design.md` and
  mapped to the task batches above.
- [x] The completed implementation follows those facts and decisions; evidence
  names files and revisions.
- [x] Architecture changes discovered during review are recorded in the durable
  chapters (`b52bdfa9` corrected chapter 05) and the change assessment.
- [x] arc42 chapter names map to real `docs/arc42/<slug>.md` files; Mermaid is
  the only diagram form and no ASCII-art diagram exists.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

The changed model terms (`AcceptanceCriterion`, `Story`, `Process`, `Command`,
`Policy`, `Event`, `Rule`, `Term`, `Persona`, `Feedback`, `Change`, and
`BoundedContext`) are used with one definition across delta specs, design,
schema, conventions, instructions, and code. The removed mirrored fields
(`Process.commands`, `Process.policies`, `Policy.rules`, `Command.context`,
`Event.context`) and the removed use-case index no longer appear in the
served knowledge contract or the example vault. The demo domain glossary
records `knowledge/terms/TERM-001.md` (Termin) and `TERM-002.md` (Buchung)
are shared and consistent; no competing definition exists.

Structural impact: the shared vault relation structure changed (child-owned
`process`, Process-only `context`, Rule-to-Policy constraint, shared
Term/Persona ownership, slim Change, typed Feedback targets, Term-only
`see_also`, Story body hygiene). The `knowledge/` records and
`knowledge/CONVENTIONS.md` relation reference were migrated in `24420b2f`;
`knowledge/` has no rendered diagram to update. `docs/domain-model.md`
models the Givn workflow rather than vault record types and needs no edit;
no no-op edit was made.

## External contract conformance

No new external service or protocol boundary is introduced. The optional
`vaultdb` CLI invocation keeps its existing contract and failure handling;
the change updates the embedded vault schema and validation only. No issue
found.

## Coverage

The preflight measurement and static inspection found 212 of 224 measured
changed production lines covered (94.6%). Branch instrumentation reports
`0/0` under the pinned stable toolchain (`cargo-llvm-cov --branch` needs
nightly); the project's README baseline reports `n/a`, and this change neither
removed nor altered instrumentation. The archive coverage gate re-measures the
merged candidate and is the authoritative report.

## Coverage gap classification

| Location | Change | Classification | Evidence / action |
|---|---|---|---|
| `src/cli/knowledge.rs` new schema, ownership, relation, planning, body-hygiene, Givn-boundary, and persona helper paths | changed | covered | 24 delta non-e2e scenarios and the `@e2e` valid-vault scenario; closure `fb23d9cd` adds Policy-derived process and Question/ContextInterface copied-text discrimination; 185/189 measured added lines covered |
| `src/cli/knowledge.rs:739` guard skipping an AcceptanceCriterion id absent from `records_by_id` | changed | Legitimately hard to test (bucket 3, defensive invariant) | `acceptance_criteria_by_story` builds ids from `records_by_id` itself, so the missing-entry branch is unreachable for any record set; it protects against a future inconsistent map without adding a user-visible path |
| `src/cli/knowledge.rs:1666` guard skipping a type-matched AcceptanceCriterion without `id` | changed | Legitimately hard to test (bucket 3, defensive guard) | Required-field validation already rejects a record without `id`; the guard exists only to avoid a second empty-id coverage finding on malformed input |
| `src/cli/knowledge.rs:1887` branch edge when a record has no `description` | changed | Legitimately hard to test (bucket 3, defensive branch) | `description` is required in every collection schema and malformed records are rejected before body hygiene; the branch edge is unreachable in a valid vault |
| `src/cli/knowledge.rs:1942` non-Markdown file skip in `knowledge_persona_ids` | changed | Legitimately hard to test (bucket 3, defensive filesystem filter) | Persona records are `PER-*.md`; the filter ignores unrelated files in `knowledge/personas/` and has no user-visible outcome |
| `src/cli/lint/hygiene.rs:139,152,162` non-knowledge persona resolution branches | changed | covered by retained permanent corpus after delta merge (not a gap) | Permanent scenario `A dangling persona reference is reported as an advisory` in `givn/specs/verify-change/check-specification-health.feature` exercises the ideation-mode branch and message; delta scenarios cover the knowledge-mode branch |
| `src/visual/review.rs:472-475,483` non-knowledge persona resolution branch | changed | covered by retained permanent corpus after delta merge (not a gap) | Permanent scenario `An unknown persona disposition is refused` in `givn/specs/verify-change/visual-review-gate.feature` exercises the `givn/personas/` branch and `matches no file` message; delta scenarios cover knowledge mode |
| `src/cli/instructions.rs` changed wording lines | changed | covered | All 4 measured changed lines execute through the instruction scenarios and embedded asset checks |
| `src/main.rs` sync-subcommand removal | changed | covered | Delta scenario `The removed knowledge sync subcommand is refused` exercises the removed command path; no added line remains |
| Branch instrumentation | branch `0/0` | Legitimately hard to test (bucket 3, toolchain constraint) | Pinned stable Rust 1.97.1 rejects `cargo-llvm-cov --branch`; the project baseline reports `n/a` and no instrumentation was removed |
| New behavior validation gaps | schema/planning/body branches | Missing test coverage (bucket 2) | Fixed in `fb23d9cd`; those branches are now covered |

No dead code remains (the use-case index/sync helpers were deleted), no open
coverage gap exists, and no gap is excused outside the three buckets.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "refine-knowledge-model",
  "status": "passed",
  "head": "b52bdfa901770dddf69f5a08f71d146bf1c82f2c",
  "features_path": "givn/changes/refine-knowledge-model/specs",
  "command": "./run-tests.sh --non-e2e",
  "result": {"total": 24, "passed": 24, "failed": 0, "skipped": 0},
  "test_levels": {
    "non_e2e": {"status": "passed", "total": 24, "passed": 24, "failed": 0, "skipped": 0},
    "e2e": {"status": "passed", "total": 1, "passed": 1, "failed": 0, "skipped": 0}
  }
}
```

**Receipt status:** passed at `b52bdfa9` for 25 scenarios with zero failed or
skipped scenarios across both test levels.

## Overlap dispositions

`givn lint --change refine-knowledge-model --json` reports 409 shape-match
advisories (403 non-contradiction and 6 contradiction-flagged) and 1589
structural subset advisories. Every non-contradiction shape match involving
the delta has one row below; same-capability pairs are variants of the
capability's action and cross-capability pairs are boundaries. Subset
advisories are not shape matches and are not merge candidates. The 6
contradiction-flagged shape findings are recorded separately as boundaries.

| Scenario A | Scenario B | Decision |
|---|---|---|
| A valid knowledge vault reports a clean check | A draft story with partial acceptance criteria is not blocked | variant |
| A valid knowledge vault reports a clean check | A reviewed story keeps its backbone process when acceptance criteria use a read model | variant |
| A valid knowledge vault reports a clean check | A change-implemented story passes when its acceptance criteria have tagged scenarios | variant |
| Term and Persona records require the shared owner | Process records reject legacy command and policy lists | variant |
| Term and Persona records require the shared owner | Command and Event records reject a direct context link | variant |
| Term and Persona records require the shared owner | A reviewed story missing a derived process is rejected | variant |
| Term and Persona records require the shared owner | A story body with a wikilink is rejected | variant |
| Term and Persona records require the shared owner | A Gherkin acceptance tag without an acceptance criterion record is rejected | variant |
| Process records reject legacy command and policy lists | Command and Event records reject a direct context link | variant |
| Process records reject legacy command and policy lists | A reviewed story missing a derived process is rejected | variant |
| Process records reject legacy command and policy lists | A story body with a wikilink is rejected | variant |
| Process records reject legacy command and policy lists | A Gherkin acceptance tag without an acceptance criterion record is rejected | variant |
| Command and Event records reject a direct context link | A reviewed story missing a derived process is rejected | variant |
| Command and Event records reject a direct context link | A story body with a wikilink is rejected | variant |
| Command and Event records reject a direct context link | A Gherkin acceptance tag without an acceptance criterion record is rejected | variant |
| Policy records reject a mirrored rule list | A reviewed story with an uncovered planned rule is rejected | variant |
| Policy records reject a mirrored rule list | An obsolete usecases collection record is rejected | variant |
| Policy records reject a mirrored rule list | A change index record rejects a usecases relation list | variant |
| Policy records reject a mirrored rule list | Feedback targets are limited to domain records | variant |
| Policy records reject a mirrored rule list | A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria | variant |
| Policy records reject a mirrored rule list | A term cross-reference to a non-term record is rejected | variant |
| A draft story with partial acceptance criteria is not blocked | A reviewed story keeps its backbone process when acceptance criteria use a read model | variant |
| A draft story with partial acceptance criteria is not blocked | A change-implemented story passes when its acceptance criteria have tagged scenarios | variant |
| A reviewed story with an uncovered planned rule is rejected | An obsolete usecases collection record is rejected | variant |
| A reviewed story with an uncovered planned rule is rejected | A change index record rejects a usecases relation list | variant |
| A reviewed story with an uncovered planned rule is rejected | Feedback targets are limited to domain records | variant |
| A reviewed story with an uncovered planned rule is rejected | A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria | variant |
| A reviewed story with an uncovered planned rule is rejected | A term cross-reference to a non-term record is rejected | variant |
| A reviewed story keeps its backbone process when acceptance criteria use a read model | A change-implemented story passes when its acceptance criteria have tagged scenarios | variant |
| A reviewed story missing a derived process is rejected | A story body with a wikilink is rejected | variant |
| A reviewed story missing a derived process is rejected | A Gherkin acceptance tag without an acceptance criterion record is rejected | variant |
| A story body with a wikilink is rejected | A Gherkin acceptance tag without an acceptance criterion record is rejected | variant |
| An obsolete usecases collection record is rejected | A change index record rejects a usecases relation list | variant |
| An obsolete usecases collection record is rejected | Feedback targets are limited to domain records | variant |
| An obsolete usecases collection record is rejected | A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria | variant |
| An obsolete usecases collection record is rejected | A term cross-reference to a non-term record is rejected | variant |
| A change index record rejects a usecases relation list | Feedback targets are limited to domain records | variant |
| A change index record rejects a usecases relation list | A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria | variant |
| A change index record rejects a usecases relation list | A term cross-reference to a non-term record is rejected | variant |
| Feedback targets are limited to domain records | A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria | variant |
| Feedback targets are limited to domain records | A term cross-reference to a non-term record is rejected | variant |
| A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria | A term cross-reference to a non-term record is rejected | variant |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Archive accepts a declared visual change with a required approved receipt | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Archive refuses a removed reference that is not a canonical path | The removed knowledge sync subcommand is refused | boundary |
| Archive refuses a removed reference that does not exist | The removed knowledge sync subcommand is refused | boundary |
| Archive accepts a backend-only declared change without promotion | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Archive refuses a promotion whose reference is not embedded | The removed knowledge sync subcommand is refused | boundary |
| Archive refuses a promoted screen reference with missing evidence | The removed knowledge sync subcommand is refused | boundary |
| The outline report is unavailable when the experiment is disabled | The removed knowledge sync subcommand is refused | boundary |
| The default rebuild setting activates enforcement while ise is effective | The removed knowledge sync subcommand is refused | boundary |
| An Ise configuration omitting docs/design is reported while a durable visual contract exists | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| A declared web change is refused while docs/design is not retained in keep | The removed knowledge sync subcommand is refused | boundary |
| A declared web change is accepted while docs/design is retained in keep | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A declared web change is refused while givn/ise.yaml is absent | The removed knowledge sync subcommand is refused | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | The removed knowledge sync subcommand is refused | boundary |
| Id with spaces is rejected | The removed knowledge sync subcommand is refused | boundary |
| Id with non-ASCII letters is rejected | The removed knowledge sync subcommand is refused | boundary |
| Id with a dot is rejected | The removed knowledge sync subcommand is refused | boundary |
| Id ending with a hyphen is rejected | The removed knowledge sync subcommand is refused | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | The removed knowledge sync subcommand is refused | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | The removed knowledge sync subcommand is refused | boundary |
| A declared web change omitting the Visual Design Contract is refused | The removed knowledge sync subcommand is refused | boundary |
| A declared web change declaring Interface none is refused | The removed knowledge sync subcommand is refused | boundary |
| A declared tui change naming a mismatched interface is refused | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A declared visual change without a Screens line is refused | The removed knowledge sync subcommand is refused | boundary |
| A declared web change without an Interface line is refused | The removed knowledge sync subcommand is refused | boundary |
| A declared web change with an unknown Interface value is refused | The removed knowledge sync subcommand is refused | boundary |
| A malformed Screens line is refused | The removed knowledge sync subcommand is refused | boundary |
| A trailing comma in a Screens line is accepted | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A backend-only declared change records Visual change none with a reason | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Visual change none without a reason is refused | The removed knowledge sync subcommand is refused | boundary |
| A fresh declared web change establishes the visual contract structure | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| An ISE rebuild never records Visual change none | The removed knowledge sync subcommand is refused | boundary |
| A declared project refuses a legacy Visual Design Contract field | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Change-scoped lint refuses a legacy field in a declared project | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A declared project refuses the legacy Interface terminal form | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| An undeclared project is refused by the design check | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Project lint refuses an undeclared project even when a change carries a frozen declaration | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Consumer records a visual reference step and validates its canonical path | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A visual reference step with a malformed path is refused | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Two scenarios recording the same canonical path are refused | The removed knowledge sync subcommand is refused | boundary |
| A visual reference step outside an @e2e scenario is refused | The removed knowledge sync subcommand is refused | boundary |
| An affected screen state without a visual reference step is refused | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| An affected screen without a screen description is refused | The removed knowledge sync subcommand is refused | boundary |
| Visual change none requires a visual reference step in the durable structure | The removed knowledge sync subcommand is refused | boundary |
| A visual reference step naming a screen state absent from the design is refused | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A fresh declared UI change without a visual reference step is refused | The removed knowledge sync subcommand is refused | boundary |
| A TUI visual reference step names the canonical PNG path | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A TUI visual reference step naming an SVG path is refused | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Consumer declares user interfaces and the visual contract gates become active | The removed knowledge sync subcommand is refused | boundary |
| A single interface value is accepted and reported | A valid knowledge vault reports a clean check | boundary |
| A single interface value is accepted and reported | A draft story with partial acceptance criteria is not blocked | boundary |
| A single interface value is accepted and reported | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| A single interface value is accepted and reported | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A hybrid interface list activates both contracts | The removed knowledge sync subcommand is refused | boundary |
| A mid-change declaration edit does not change the frozen change declaration | A valid knowledge vault reports a clean check | boundary |
| A mid-change declaration edit does not change the frozen change declaration | A draft story with partial acceptance criteria is not blocked | boundary |
| A mid-change declaration edit does not change the frozen change declaration | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| A mid-change declaration edit does not change the frozen change declaration | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A declaration edit applies to the next change | A valid knowledge vault reports a clean check | boundary |
| A declaration edit applies to the next change | A draft story with partial acceptance criteria is not blocked | boundary |
| A declaration edit applies to the next change | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| A declaration edit applies to the next change | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| The none declaration keeps the project exempt | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| The cli declaration keeps the transcript contract | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A cli declaration passes check design with a cli contract | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A cli declaration without a visual contract passes review | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A cli change recording Visual change none passes review | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A cli change with an invalid contract is refused | The removed knowledge sync subcommand is refused | boundary |
| A cli change without its transcript is refused | The removed knowledge sync subcommand is refused | boundary |
| A cli change still requires the visual verdict | The removed knowledge sync subcommand is refused | boundary |
| A cli change requires a confirmed Persona | The removed knowledge sync subcommand is refused | boundary |
| A hybrid cli change uses the transcript contract | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A screen description missing a required section is refused | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A screen description with no embedded reference is refused | The removed knowledge sync subcommand is refused | boundary |
| A dead link in a screen description is refused | The removed knowledge sync subcommand is refused | boundary |
| An unembedded canonical reference file is refused as an orphan | The removed knowledge sync subcommand is refused | boundary |
| A screen reference with a malformed file name is refused | The removed knowledge sync subcommand is refused | boundary |
| A screen description may not embed another screen's reference | The removed knowledge sync subcommand is refused | boundary |
| A declared web or tui project requires at least one screen description | The removed knowledge sync subcommand is refused | boundary |
| A screen reference using an undeclared screen capture size is refused | The removed knowledge sync subcommand is refused | boundary |
| A screen description with an unterminated reference link is refused | The removed knowledge sync subcommand is refused | boundary |
| An extra file under docs/design is refused | The removed knowledge sync subcommand is refused | boundary |
| A screen reference using the SVG extension is refused | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A screen reference without a visible description is refused | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A declared web or tui project requires a token file | The removed knowledge sync subcommand is refused | boundary |
| A declared web or tui project requires a design system document | The removed knowledge sync subcommand is refused | boundary |
| A web token set must declare the default browser viewports | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A tui token set must declare the default terminal sizes | The removed knowledge sync subcommand is refused | boundary |
| A structural subset is reported as an overlap | A valid knowledge vault reports a clean check | boundary |
| A structural subset is reported as an overlap | A draft story with partial acceptance criteria is not blocked | boundary |
| A structural subset is reported as an overlap | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| A structural subset is reported as an overlap | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A malformed permanent feature reports its path and fails the audit | The removed knowledge sync subcommand is refused | boundary |
| A missing permanent specifications directory is an empty corpus | A valid knowledge vault reports a clean check | boundary |
| A missing permanent specifications directory is an empty corpus | A draft story with partial acceptance criteria is not blocked | boundary |
| A missing permanent specifications directory is an empty corpus | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| A missing permanent specifications directory is an empty corpus | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Archived scenarios are excluded from the audit | A valid knowledge vault reports a clean check | boundary |
| Archived scenarios are excluded from the audit | A draft story with partial acceptance criteria is not blocked | boundary |
| Archived scenarios are excluded from the audit | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Archived scenarios are excluded from the audit | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Lexical search reports an empty result for unknown terms | A valid knowledge vault reports a clean check | boundary |
| Lexical search reports an empty result for unknown terms | A draft story with partial acceptance criteria is not blocked | boundary |
| Lexical search reports an empty result for unknown terms | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Lexical search reports an empty result for unknown terms | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| The transition is idempotent after the removal is committed | A valid knowledge vault reports a clean check | boundary |
| The transition is idempotent after the removal is committed | A draft story with partial acceptance criteria is not blocked | boundary |
| The transition is idempotent after the removal is committed | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| The transition is idempotent after the removal is committed | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| The dedicated check names a tracked rule and exits non-zero | Policy records reject a mirrored rule list | boundary |
| The dedicated check names a tracked rule and exits non-zero | A reviewed story with an uncovered planned rule is rejected | boundary |
| The dedicated check names a tracked rule and exits non-zero | An obsolete usecases collection record is rejected | boundary |
| The dedicated check names a tracked rule and exits non-zero | A change index record rejects a usecases relation list | boundary |
| The dedicated check names a tracked rule and exits non-zero | Feedback targets are limited to domain records | boundary |
| The dedicated check names a tracked rule and exits non-zero | A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria | boundary |
| The dedicated check names a tracked rule and exits non-zero | A term cross-reference to a non-term record is rejected | boundary |
| The dedicated check passes on a clean project | A valid knowledge vault reports a clean check | boundary |
| The dedicated check passes on a clean project | A draft story with partial acceptance criteria is not blocked | boundary |
| The dedicated check passes on a clean project | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| The dedicated check passes on a clean project | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| The check names rules that survive in reachable history | Policy records reject a mirrored rule list | boundary |
| The check names rules that survive in reachable history | A reviewed story with an uncovered planned rule is rejected | boundary |
| The check names rules that survive in reachable history | An obsolete usecases collection record is rejected | boundary |
| The check names rules that survive in reachable history | A change index record rejects a usecases relation list | boundary |
| The check names rules that survive in reachable history | Feedback targets are limited to domain records | boundary |
| The check names rules that survive in reachable history | A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria | boundary |
| The check names rules that survive in reachable history | A term cross-reference to a non-term record is rejected | boundary |
| A proposal matching an existing capability surface recommends EXTEND | A valid knowledge vault reports a clean check | boundary |
| A proposal matching an existing capability surface recommends EXTEND | A draft story with partial acceptance criteria is not blocked | boundary |
| A proposal matching an existing capability surface recommends EXTEND | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| A proposal matching an existing capability surface recommends EXTEND | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Routing requires exactly one input | The removed knowledge sync subcommand is refused | boundary |
| A proposal with no matching surface reports no signal | A valid knowledge vault reports a clean check | boundary |
| A proposal with no matching surface reports no signal | A draft story with partial acceptance criteria is not blocked | boundary |
| A proposal with no matching surface reports no signal | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| A proposal with no matching surface reports no signal | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| givn addons disable when already disabled is idempotent | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| givn addons enable errors when givn/ is not initialised | The removed knowledge sync subcommand is refused | boundary |
| givn addons disable errors when givn/ is not initialised | The removed knowledge sync subcommand is refused | boundary |
| A default init reports the compact addon summary | A valid knowledge vault reports a clean check | boundary |
| A default init reports the compact addon summary | A draft story with partial acceptance criteria is not blocked | boundary |
| A default init reports the compact addon summary | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| A default init reports the compact addon summary | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A non-default addon selection keeps the per-addon report | A valid knowledge vault reports a clean check | boundary |
| A non-default addon selection keeps the per-addon report | A draft story with partial acceptance criteria is not blocked | boundary |
| A non-default addon selection keeps the per-addon report | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| A non-default addon selection keeps the per-addon report | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Initialization names the next step for the selected agent | A valid knowledge vault reports a clean check | boundary |
| Initialization names the next step for the selected agent | A draft story with partial acceptance criteria is not blocked | boundary |
| Initialization names the next step for the selected agent | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Initialization names the next step for the selected agent | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Initialization for multiple targets names the general next step | A valid knowledge vault reports a clean check | boundary |
| Initialization for multiple targets names the general next step | A draft story with partial acceptance criteria is not blocked | boundary |
| Initialization for multiple targets names the general next step | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Initialization for multiple targets names the general next step | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Detail mode — unknown change errors | The removed knowledge sync subcommand is refused | boundary |
| Uninitialized project errors | The removed knowledge sync subcommand is refused | boundary |
| Status reports the effective visual approval policy | A valid knowledge vault reports a clean check | boundary |
| Status reports the effective visual approval policy | A draft story with partial acceptance criteria is not blocked | boundary |
| Status reports the effective visual approval policy | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Status reports the effective visual approval policy | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Status reports optional approval when the configuration file is absent | A valid knowledge vault reports a clean check | boundary |
| Status reports optional approval when the configuration file is absent | A draft story with partial acceptance criteria is not blocked | boundary |
| Status reports optional approval when the configuration file is absent | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Status reports optional approval when the configuration file is absent | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Status reports the frozen visual approval policy for an active change | A valid knowledge vault reports a clean check | boundary |
| Status reports the frozen visual approval policy for an active change | A draft story with partial acceptance criteria is not blocked | boundary |
| Status reports the frozen visual approval policy for an active change | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Status reports the frozen visual approval policy for an active change | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Status reports the effective visual approval policy in the active change list | A valid knowledge vault reports a clean check | boundary |
| Status reports the effective visual approval policy in the active change list | A draft story with partial acceptance criteria is not blocked | boundary |
| Status reports the effective visual approval policy in the active change list | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Status reports the effective visual approval policy in the active change list | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Status reports the effective visual approval policy for a single active change | A valid knowledge vault reports a clean check | boundary |
| Status reports the effective visual approval policy for a single active change | A draft story with partial acceptance criteria is not blocked | boundary |
| Status reports the effective visual approval policy for a single active change | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Status reports the effective visual approval policy for a single active change | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Status reports the effective visual approval policy for an archived change | A valid knowledge vault reports a clean check | boundary |
| Status reports the effective visual approval policy for an archived change | A draft story with partial acceptance criteria is not blocked | boundary |
| Status reports the effective visual approval policy for an archived change | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Status reports the effective visual approval policy for an archived change | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Path traversal id is rejected by status | The removed knowledge sync subcommand is refused | boundary |
| Path traversal id is rejected by archive | The removed knowledge sync subcommand is refused | boundary |
| Path traversal id is rejected by check | The removed knowledge sync subcommand is refused | boundary |
| Path traversal id is rejected by lint | The removed knowledge sync subcommand is refused | boundary |
| Path traversal id is rejected by instructions | The removed knowledge sync subcommand is refused | boundary |
| The check passes on a complete README | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Missing impact decision refuses the review | The removed knowledge sync subcommand is refused | boundary |
| Updated impact decision passes the review | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A disabled addon needs no impact decision | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A recorded impact decision passes the review | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| The command help omits Ise while the project disables the addon | The removed knowledge sync subcommand is refused | boundary |
| The Ise command remains available while the project enables the addon | A valid knowledge vault reports a clean check | boundary |
| The Ise command remains available while the project enables the addon | A draft story with partial acceptance criteria is not blocked | boundary |
| The Ise command remains available while the project enables the addon | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| The Ise command remains available while the project enables the addon | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A retained screen description changed during the rebuild is reported | The removed knowledge sync subcommand is refused | boundary |
| A retained canonical screen reference missing during the rebuild is reported | The removed knowledge sync subcommand is refused | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | The removed knowledge sync subcommand is refused | boundary |
| An extra fresh rebuild reference with no canonical target is refused | The removed knowledge sync subcommand is refused | boundary |
| A fresh rebuild reference with invalid dimensions is refused | The removed knowledge sync subcommand is refused | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | The removed knowledge sync subcommand is refused | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A rebuild with no fresh evidence is refused | The removed knowledge sync subcommand is refused | boundary |
| A rebuild with an empty fresh evidence file is refused | The removed knowledge sync subcommand is refused | boundary |
| A rebuild with invalid image evidence is refused | The removed knowledge sync subcommand is refused | boundary |
| A rebuild with a malformed extra evidence file is refused | The removed knowledge sync subcommand is refused | boundary |
| An extra rebuild reference step with no canonical target is refused | The removed knowledge sync subcommand is refused | boundary |
| An unrecognized Rebuild finding outcome is refused | The removed knowledge sync subcommand is refused | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | The removed knowledge sync subcommand is refused | boundary |
| An approved adopted rebuild passes review when approval is required | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A TUI rebuild accepts fresh evidence at the declared pixel size | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A TUI rebuild refuses fresh evidence at the cell grid pixel count | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| The upgrade reports rules that survive in reachable history | A valid knowledge vault reports a clean check | boundary |
| The upgrade reports rules that survive in reachable history | A draft story with partial acceptance criteria is not blocked | boundary |
| The upgrade reports rules that survive in reachable history | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| The upgrade reports rules that survive in reachable history | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| The upgrade command remains available for an older configuration | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A change seed proposed by an archived change is reported as stale | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| An advisory seed finding is counted in the summary and still exits 0 | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| The change scope reports a dangling persona reference | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | A valid knowledge vault reports a clean check | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | A draft story with partial acceptance criteria is not blocked | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Integrity hook passes when tasks.md commit hashes are present | A valid knowledge vault reports a clean check | boundary |
| Integrity hook passes when tasks.md commit hashes are present | A draft story with partial acceptance criteria is not blocked | boundary |
| Integrity hook passes when tasks.md commit hashes are present | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Integrity hook passes when tasks.md commit hashes are present | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Integrity hook fails on placeholder commit hash | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Integrity hook fails on missing step-definition file | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Integrity hook fails on empty step-definition file | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Integrity hook fails on Step Definitions section that is not a table | The removed knowledge sync subcommand is refused | boundary |
| Integrity hook passes when arc42 is disabled | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Integrity hook fails on unedited arc42 chapter | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Integrity hook passes on edited arc42 chapter | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | A valid knowledge vault reports a clean check | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | A draft story with partial acceptance criteria is not blocked | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Review refuses a change whose delta fails the lint gate | The removed knowledge sync subcommand is refused | boundary |
| Archive refuses a change without a signed design-review | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | The removed knowledge sync subcommand is refused | boundary |
| Check tasks blocked when delta spec has @wip | The removed knowledge sync subcommand is refused | boundary |
| An opaque revision identifier passes the integrity check | A valid knowledge vault reports a clean check | boundary |
| An opaque revision identifier passes the integrity check | A draft story with partial acceptance criteria is not blocked | boundary |
| An opaque revision identifier passes the integrity check | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| An opaque revision identifier passes the integrity check | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| Review accepts a current verification receipt | A valid knowledge vault reports a clean check | boundary |
| Review accepts a current verification receipt | A draft story with partial acceptance criteria is not blocked | boundary |
| Review accepts a current verification receipt | A reviewed story keeps its backbone process when acceptance criteria use a read model | boundary |
| Review accepts a current verification receipt | A change-implemented story passes when its acceptance criteria have tagged scenarios | boundary |
| A recorded self-review is accepted | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| An independent review by a different context is accepted | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A self-review cannot satisfy a recorded independent request | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Review rejects add-on configuration drift | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Check design refuses an enforced change without a rebuild decision | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Check design refuses a rebuild without a rebuild execution value | The removed knowledge sync subcommand is refused | boundary |
| Check design refuses a skip with an empty reason | The removed knowledge sync subcommand is refused | boundary |
| Check design refuses a skip when the replaceable source is empty | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses targeted evidence without a matching command | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses a session record from another change | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses a subagent record from another change | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses a name-only session record | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses check evidence with different declared targets | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses a rebuild without clean evidence | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses a rebuild without check evidence | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses a skip without the reviewed confirmation | The removed knowledge sync subcommand is refused | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | The removed knowledge sync subcommand is refused | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Check design refuses a repeated decision line | The removed knowledge sync subcommand is refused | boundary |
| Check design refuses a target outside the project | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Check review refuses a change without the enforced decision | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses a skip confirmed only in review | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses a skip confirmed only in design-review | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses a mismatched skip reason | The removed knowledge sync subcommand is refused | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Check review refuses a dry-run clean | The removed knowledge sync subcommand is refused | boundary |
| Check review accepts a whole-system clean for a component rebuild | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Check review refuses a check before the clean | The removed knowledge sync subcommand is refused | boundary |
| Check design refuses a rebuild without targets | The removed knowledge sync subcommand is refused | boundary |
| Check design refuses repeated target and execution lines | The removed knowledge sync subcommand is refused | boundary |
| Check review accepts a truncated command label with structured evidence | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Check review refuses a clean with no removed files | The removed knowledge sync subcommand is refused | boundary |
| Check design refuses repeated skip reason lines | The removed knowledge sync subcommand is refused | boundary |
| Check review refuses a failed check command | The removed knowledge sync subcommand is refused | boundary |
| Independent review accepts a reviewer context matching the author | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Design review and final review may record different reviewer contexts | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A design review recording self-review while the final review records independent is refused | The removed knowledge sync subcommand is refused | boundary |
| A design review recording independent while the final review records self-review is refused | The removed knowledge sync subcommand is refused | boundary |
| A self-review proposal refuses an independent final review | The removed knowledge sync subcommand is refused | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | The removed knowledge sync subcommand is refused | boundary |
| A spaced and mixed-case self-review spelling is accepted | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| Review passes when a shape match exists only between permanent scenarios | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A modified delta matching its merge target in the same capability is allowed | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A removed delta referencing its target by title is allowed | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A scenario whose assertion sequence is a subset of another produces a subset warning | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| A scenario with more than 14 steps produces a long-scenario warning | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| The default scope excludes the archive tree | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Consecutive And and But steps normalise to the same shape as plain Then steps | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| Quoted strings are masked in the shape comparison | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| Scenario outlines sharing a template produce a shape-match warning | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| Docstrings are ignored in the shape comparison | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| givn check with known artifact proceeds to run hooks | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A mid-change edit cannot disable a required approval policy | The removed knowledge sync subcommand is refused | boundary |
| A mid-change edit cannot enable a required policy for an existing change | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| The approval policy is core configuration and works without the ISE addon | The removed knowledge sync subcommand is refused | boundary |
| The visual approval policy is refused in givn/ise.yaml | The removed knowledge sync subcommand is refused | boundary |
| A backend-only declared change cannot request visual approval | The removed knowledge sync subcommand is refused | boundary |
| A legacy project cannot request visual approval | The removed knowledge sync subcommand is refused | boundary |
| A declared non-visual project cannot request visual approval | The removed knowledge sync subcommand is refused | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Non-approved inputs do not invalidate the approval receipt | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A legacy project cannot record a visual approval decision | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A removed reference listed in the change must be a canonical existing reference | The removed knowledge sync subcommand is refused | boundary |
| An unlisted removed canonical reference is refused as an orphan | The removed knowledge sync subcommand is refused | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | The removed knowledge sync subcommand is refused | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | The removed knowledge sync subcommand is refused | boundary |
| A declared visual change with complete screen references passes review | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A declared visual change with missing screen reference evidence is refused | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| An empty screen reference evidence file is refused | The removed knowledge sync subcommand is refused | boundary |
| Screen reference evidence with an invalid image header is refused | The removed knowledge sync subcommand is refused | boundary |
| Screen reference evidence with mismatched dimensions is refused | The removed knowledge sync subcommand is refused | boundary |
| A declared project change still requires the visual verdict | The removed knowledge sync subcommand is refused | boundary |
| An unverified visual verdict cannot pass a declared visual change | The removed knowledge sync subcommand is refused | boundary |
| A declared visual change requires a confirmed Persona | The removed knowledge sync subcommand is refused | boundary |
| A backend-only declared change passes review without visual evidence | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A declared visual change omitting the Visual Design Contract fails review | The removed knowledge sync subcommand is refused | boundary |
| A declared visual change without a design document fails review | The removed knowledge sync subcommand is refused | boundary |
| A review carrying both visual verdicts is refused | The removed knowledge sync subcommand is refused | boundary |
| An unknown persona disposition is refused | The removed knowledge sync subcommand is refused | boundary |
| A web reference using the SVG extension is refused | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A removed reference that is still embedded is refused | The removed knowledge sync subcommand is refused | boundary |
| A screen reference image with invalid PNG content is refused | The removed knowledge sync subcommand is refused | boundary |
| A declared visual change without an Interface line fails review | The removed knowledge sync subcommand is refused | boundary |
| A duplicate reference step is refused at review | The removed knowledge sync subcommand is refused | boundary |
| A required approval policy refuses review with only an agent PASS | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A declared visual change with an approved receipt passes review when required | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A rejected approval receipt refuses review | The removed knowledge sync subcommand is refused | boundary |
| A stale approval receipt refuses review after a visual contract Markdown file changes | The removed knowledge sync subcommand is refused | boundary |
| An approval receipt with an unsupported digest version is refused | The removed knowledge sync subcommand is refused | boundary |
| A malformed approval receipt refuses review | The removed knowledge sync subcommand is refused | boundary |
| An approval receipt with an unsupported or mismatched field is refused | The removed knowledge sync subcommand is refused | boundary |
| An unreadable approval receipt refuses review | The removed knowledge sync subcommand is refused | boundary |
| A project without the visual approval policy key requires no approval receipt | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| An explicit optional approval policy requires no approval receipt | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A backend-only declared change requires no approval receipt under a required policy | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A declared none project passes review under a required approval policy | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| A declared cli change passes review under a required approval policy | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| An undeclared project is refused by the review gate | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A legacy project is refused by review under a required approval policy | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A terminal screen reference PNG must match the terminal size | A knowledge-mode visual review rejects a persona missing from the knowledge vault | boundary |
| A terminal screenshot with the declared pixel size passes review | A knowledge-mode visual review resolves a shared persona disposition | boundary |

### Contradiction-flagged shape advisories

| Scenario A | Scenario B | Decision |
|---|---|---|
| A CLI product forwards the product's exit code | A knowledge-mode visual review resolves a shared persona disposition | boundary |
| Check refuses an unknown revision | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| A PENDING step is reported on stderr and exits 2 | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| A removed scenario does not suppress an unrelated later @wip scenario | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| Change-scoped lint reports a delta capability with no projected owner | A knowledge-mode persona reference ignores an ideation persona file | boundary |
| A delta of another active change duplicating a permanent spec title is a hard error | A knowledge-mode persona reference ignores an ideation persona file | boundary |

## Split-or-keep

No delta scenario exceeds the long-scenario threshold; the lint report has no
`long_scenario` findings, so no split-or-keep decision applies.

## Removed and added scenario pairs

Net delta: 24 added, 1 modified, 0 removed. There are no removed-and-added
pairs to classify.

## Advisory outline evidence

`givn outline report` analyzed the Python and Rust sources under `src/` (126
files, 474 units, 36 advisory hints). It covers the changed production Rust
units `src/cli/knowledge.rs`, `src/cli/instructions.rs`, `src/main.rs`,
`src/visual/review.rs`, and `src/cli/lint/hygiene.rs`. It omits embedded
assets under `assets/` and `kokomo/`, the `e2e/` acceptance package, tests,
shell scripts, and documentation; those were assessed directly from source.

Reconstructed changed units: `cli::knowledge` validates the shared vault
(records and Givn contracts through schema, ownership, relation, planning,
body-hygiene, and boundary checks) and exposes `knowledge_persona_ids` for
persona consumers; `cli::lint::hygiene::check_persona_references` gathers
active-change and ideation use-case documents and resolves `## Personas`
entries against knowledge personas in knowledge mode; `visual::review::
persona_finding` validates the review `PERSONAS:` disposition against the
same knowledge persona ids; `main.rs` dispatches `givn knowledge check` to
`cli::knowledge::run_check`; `cli::instructions` serves the updated
knowledge-mode guidance text. Their names and call order state the domain
operations in the project's vocabulary. Responsibilities are cohesive,
interfaces are narrow, dependencies point from CLI/gates into the knowledge
module, and no substantive readability finding remains.

## README impact decision

README-IMPACT: none

The README does not state the removed `givn knowledge sync` command or the
removed `knowledge/usecases/` index; `docs/reference.md` was updated for the
CLI and schema change. No README section carries a falsified command,
configuration, or workflow fact.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 empty step bodies in changed
      files, all scenario commits verified, promised locations exist, no
      downgraded e2e scenario, no over-produced e2e coverage).
- [x] Scenario execution evidence recorded per scope in the change
      verification receipt (review does not re-run the suite).
- [x] Every coverage gap is classified under the three buckets; dead code
      deleted, missing tests added, defensive/toolchain gaps justified from
      the measured report and static inspection.
- [x] Runner capabilities proven by the retained runners and scenarios:
      Scenario Outlines with Examples, Background, data tables, shared step
      bindings across capabilities, and strict undefined/ambiguous/pending
      failure; no `@wip` remains in the delta.
- [x] Delta specs contain no implementation-layer detail.
- [x] Canonical E2E policy read; one normalized interaction has one `@e2e`
      scenario with a real CLI-output assertion; variants stay regular.
- [x] Exact e2e files identified (`e2e/tests/e2e_runner.rs`,
      `e2e/tests/steps/**`) and the tree searched for a parallel `@e2e`
      implementation.
- [x] Implementation (commands, file layout, framework/driver) matches
      `design.md`; small adjustments and closure commits are recorded above.
- [x] Interaction coverage maps every new inventory entry to a design matrix
      row, an existing `@e2e` scenario, and the promised driving mechanism.
- [x] External adapters and test doubles: no new external boundary; no issue
      found.
- [x] Local run command (`cargo run -- instructions`) starts the full stack
      (a local CLI with no server, database, network, or digital twin) and the
      run declaration passes.
- [x] No finding is excused with a classification outside the three buckets.

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

REVIEW: PASS
