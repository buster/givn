# Review: relax-review-context-check

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Revision and preflight

- HEAD at review: `4c4dc648a4ebe00043ddac069ec6a7ff1b7feeba`.
- Receipt (tested head): `c02b3296735e9b7686651125e866cb1d92e43e94`, status
  passed. `non_e2e` 7 total, 7 passed, 0 failed, 0 skipped. Component corpus
  1400 total, 1400 passed, 0 failed, 0 skipped. The delta declares no `@e2e`
  scenario, so the delta `e2e` level is not applicable; the adopted rebuild's
  `@e2e` level ran `./run-tests.sh --e2e` with 125 scenarios and 826 steps
  passed, zero failed, zero skipped.
- Both commits after the tested head are documentation and receipt only
  (`c02b329` task record, `4c4dc64` verification receipt).
- Unit level: `cargo test --locked --lib review_context` 12 passed, 0 failed.
- Strict mode re-proved on this tree: a probe feature with one unbound `Given`
  exits 1 with `Step doesn't match any function`; `tests/features_runner.rs:58`
  calls `.fail_on_skipped()`.
- `givn check tasks --change relax-review-context-check` exits 0;
  `givn lint --change relax-review-context-check` reports one file clean;
  `givn ise check --since 23fe781e` exits 0 with `Specification: match`,
  `Retained files (keep): match`, `End-to-end tests (e2e): match`.

## Findings

### R1: The Step Definitions section broke the promised-file check (resolved)

- Evidence: `givn check review` failed with `Step Definitions: file 'Change'
  does not exist` and six similar errors. `src/integrity_hook.rs:590-635` reads
  every table row under `## Step Definitions` and takes column 2 as a file path.
  The design carried a second table whose column 2 held prose.
- Resolution: the binding table became a bullet list under the same section, so
  one promised-file table remains. `b3b614d`.

### R2: The Capability Routing row named the use case as the capability (resolved)

- Evidence: `givn check review` failed with `delta capability
  'givn-workflow-enforcement' is not declared in the Capability Routing table`.
  `src/spec/routing_table.rs:284` matches the first column against the delta's
  capability tag; the row read `verify-change | EXTEND verify-change`.
- Resolution: the row now reads `givn-workflow-enforcement | EXTEND
  givn-workflow-enforcement`; the rationale keeps the `verify-change` use-case
  name. `b3b614d`.

### R3: The changed design-review guidance had no assertion (resolved)

- Evidence: `git diff 23fe781e~1 23fe781e -- assets/instructions/design-review.md`
  adds the reused-context sentence, the recorded replacement context, and the
  kind-only comparison. The delta scenario asserted only `givn instructions
  review`; no scenario or unit test read `givn instructions design-review`.
- Resolution: added `The design-review instruction carries the one-context
  policy` and four bindings in `tests/steps/workflow_enforcement_steps.rs`. The
  base-revision asset contains none of the three asserted sentences, so the
  scenario fails RED against it and passes now. `b3b614d`; delta 7/7.

### R4: The retained design-review-no-kind refusal had no assertion (resolved)

- Evidence: `src/review_context.rs:99-101` keeps the refusal
  `design-review.md must record 'Review kind: independent' and 'Reviewer
  context:'`. No scenario and no unit test exercised it; the unified block could
  drop it silently.
- Resolution: added `independent_proposal_rejects_a_design_review_without_a_kind`
  to the module's tests. It fails against a block that drops the branch and
  passes now (`db9ebf9`); `cargo test --lib review_context` 12/12. design.md D8
  and the external boundary table record it.

## Implementation Evidence Check

**Step definition scan.** 158 step files scanned (`tests/steps/**`,
`e2e/tests/steps/**`). 0 new empty or no-op step bodies in this change's hunks:
the five added or changed bodies in `tests/steps/workflow_enforcement_steps.rs`
each assert the served text. Seven pre-existing narrative no-ops remain outside
the changed hunks (`preserve_docstrings_on_archive_steps.rs:800,930`,
`run_command_steps.rs:204`, `spec_discovery_deterministic_steps.rs:887`, and
`workflow_enforcement_steps.rs:2933,2956,2959`); their scenarios assert the
outcome in a sibling step. They are unchanged by this change.

**Commit cross-check.** Seven scenarios, two batches. Both revisions carry the
scenario's implementation or step binding; the first revision also carries the
production change.

| Scenario | Commit | Evidence |
|---|---|---|
| Independent review accepts a reviewer context matching the author | `97c4377` | `src/review_context.rs` (comparisons deleted), step bindings, delta feature |
| Design review and final review may record different reviewer contexts | `97c4377` | same production change and bindings |
| Recorded self-review accepts a reviewer context that differs from the author | `97c4377` | same production change and bindings |
| A design review recording self-review while the final review records independent is refused | `97c4377` | retained `check_design_review` branch, same bindings |
| A design review recording independent while the final review records self-review is refused | `97c4377` | retained mirrored refusal, same bindings |
| The review instruction carries the one-context policy | `97c4377` | `assets/instructions/review.md`, four instruction bindings |
| The design-review instruction carries the one-context policy | `b3b614d` | `assets/instructions/design-review.md`, `developer reads the design-review instruction` and three Then bindings |

`givn check tasks` reports `scenario commits passed (7 scenario(s))`. The third
retained-rule unit test is a task-level change in `db9ebf9`, not a scenario; the
adopted scenario revision is `97c4377 -- Batch: review-context-relaxation` and
`b3b614d -- Batch: design-review-guidance-coverage`.

**Promised architecture.** The design declares no Component and no Component
interface (KISS precedence: one module, one external dependency, no complex
business rules). The promised module exists: `src/review_context.rs`, 379 lines.
Its two consumers call the module function: `src/integrity_hook.rs:26`
(`run_integrity_hook`) and `src/cli/archive.rs:1115`. No consumer imports an
implementation detail; the module is its own narrow API.

**Strict-mode proof.** Recorded in `tasks.md` Setup and re-run on this tree; the
probe output is the one quoted in `tasks.md` and the command exits 1.

**E2E integrity.** The delta declares no `@e2e` scenario and no tag moved: the
two `@givn.removed` scenarios were never `@e2e` in the permanent corpus. The
touched inventory action keeps its permanent `@e2e` scenario. No scenario
downgraded from `@e2e` exists, so no restoration is required.

**E2E implementation read.** `givn/specs/verify-change/givn-workflow-enforcement.feature:283`
is the one `@e2e` scenario for the touched action. Its Then steps assert stderr
content of a real `givn check review` run and capture the terminal transcript
through `e2e/tests/steps/workflow_enforcement_e2e_steps.rs:26-38`, which writes
the recorded `last_output` of the built binary. No second implementation of the
scenario exists in the tree, and it drives the CLI, not a repository state.

**Exact e2e files.** `verify.e2e_command` is `./run-tests.sh --e2e`. It builds
the product and runs `cargo test --manifest-path e2e/Cargo.toml --test
e2e_runner` from `e2e/`, so the invoked files are `e2e/tests/e2e_runner.rs` and
the step modules under `e2e/tests/steps/**`.

**Test levels.** `verify.command` is `./run-tests.sh --non-e2e`, whose tag
expression is `not @e2e and not @givn.removed`. `verify.e2e_command` runs only
the standalone `e2e/` package, which links no product crate and reaches the
product through `GIVN_BIN`. Both receive the same `GIVN_FEATURES` path
(`FEATURES_ABS`). The receipt records `non_e2e` 7/7 passed and `e2e`
not applicable for the delta; the component corpus records 1400/1400; the
adopted rebuild's `@e2e` run reports 125/125 scenarios and 826/826 steps.

**Effort shortcuts.** None found. No test level was weakened; the removed
comparisons have no replacement rule; the two retained kind refusals keep their
exact text and both directions have a scenario. Gaps found during review were
closed rather than deferred. No code, test, or document can be removed without
losing a requirement: the two removed comparisons are gone, and the four
deleted unit tests named only removed behavior.

**Design match.** The implementation matches `design.md`'s commands, file
layout, and framework choices. Recorded small adjustments: the proposal's
routing row correction, the design's single-table Step Definitions section, the
design-review-instruction scenario, and the third retained-rule unit test. No
substantive or structural deviation remains; arc42 provisions are unchanged by
these adjustments.

**Interaction coverage verification.** The owning use case
(`givn/specs/verify-change/usecase.md`) declares 13 interactions across eight
capabilities. This change touches one normalized action; the design matrix has
one row for it and no extra rows. The other 12 entries' behaviour is unchanged.

| Inventory entry | Matrix row | `@e2e` scenario | Real interface | Promised driving mechanism | Actual driving mechanism | Match |
|---|---|---|---|---|---|---|
| `givn-workflow-enforcement`: run the review check on a change with use-case schema errors | yes | Consumer runs review and receives every use-case schema problem in one pass (`givn/specs/verify-change/givn-workflow-enforcement.feature:283`) | CLI | `givn check review --change <id>` through the built binary | `givn check review --change <id>` spawns the binary; Then steps assert stderr and the captured transcript | yes |

The delta's regular scenarios are input variants of the same completed-review
action (recorded kinds and recorded context values), so the canonical E2E
policy keeps one `@e2e` scenario per action and no new `@e2e` scenario. The
two instruction scenarios read served guidance; that is a regular text
assertion on the CLI, not a second normalized review action.

## Architecture conformance

The change keeps one cohesive responsibility: `review_context` validates the
completed-review record. The module interface is one function, `check(&Path)`,
used by the integrity hook and by archive; both are composition roots, and no
component boundary, adapter, or dependency direction changes. No consumer reads
the module's private types. The design declares no Component interface, which
KISS precedence permits for one module with one external dependency. Confirmed
Personas remain review lenses; no biography appears as a Gherkin actor.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Goal, primary actor, and trigger preserved | `verify-change` keeps one goal, the Developer as primary actor, and the change review as trigger | yes |
| Capabilities and typed relationships preserved | `givn-workflow-enforcement` keeps its owner and interactions; `Includes: fragment: support`, `Extends: none` | yes |
| Guarantees and rules preserved or relaxed as proposed | The success guarantee "actionable failures, not refusals of valid work" is strengthened for the three accepted cases; extension 5 still blocks a missing required verdict | yes |
| Capability placement | The delta stays under `givn/changes/relax-review-context-check/specs/verify-change/` | yes |
| Confirmed Persona-relevant outcomes preserved | See the table below | yes |
| Migration ledger | No migration is involved | n/a |

No use-case scope rejection criterion holds: one verb in the goal, a named
primary actor, goal-shaped capabilities, observation stays observation, all
extensions reference their step, preconditions are consistent, and no
mechanism word or component-shaped name was introduced.

| Confirmed Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | No longer receives a false refusal when the recorded reviewer context matches the author or differs between the two records | Three acceptance scenarios and the changed check |
| `agent--technical-role` | Records the review context and follows the served guidance that allows a replacement context | Decides D3 and D5; both instruction scenarios |
| `givn-maintainer--owner` | Keeps the gate, its constraints, and its chapter consistent | TC-44 and §8.26b |

`Interface: none` exempts the change from the `PERSONAS:` gate; no artificial
entry is recorded. No Persona is invented or promoted.

## Ise rebuild decision

```text
Rebuild scope: component
Rebuild access: working-tree
Rebuild outcome: adopt
```

Rebuild execution: same context

Reason: the harness running this change exposes no subagent launcher and no
separate session, so the rebuild ran in the implementing context with the
Specification paths, test commands, and `givn instructions ise`, as `design.md`
D2 records. The execution value matches `design.md`.

`givn ise clean src/review_context.rs tests/steps/workflow_enforcement_steps.rs`
removed both declared targets at base revision `23fe781e`; the change-scoped
event log holds the clean, and `givn ise check --since 23fe781e` exits 0 with
`Specification: match`, `Retained files (keep): match`, and `End-to-end tests
(e2e): match`. The current outside-scope report lists eight paths, all inside
`givn/changes/relax-review-context-check/` (design, proposal, delta feature,
tasks, the rebuild instance token, and three verification files). None is a
source file, and none is a Specification gap.

This is a working-tree adopt. Green verification proves the tested behaviour,
not that the Specification alone was sufficient.

**Rebuild finding: irrelevant deviation.** One outcome, recorded before any
fix. `src/review_context.rs` was rebuilt from the Specification. The second
target, `tests/steps/workflow_enforcement_steps.rs`, was restored from the
base revision and edited for the declared bindings; the implementer could not
regenerate its 3,606-line fixture surface for the whole verify-change corpus.
The deviation is provenance, not an artifact defect: `givn ise check` reports
`Specification: match`, every delta phrase is bound, and both levels are green.
No Specification, implementation, or E2E test artifact is wrong, so the
deviation is irrelevant to the delivered behaviour. The design's own limitation
statement stands: this review makes no clean-room claim.

## Visual Review

The design declares `Interface: none`; `givn check review` applies no visual
verdict requirement. The opposite classification (a rendered page is a Web UI)
does not hold: no HTML, CSS, or JavaScript is produced or rendered. The served
guidance is plain prose served by `givn instructions review` and `givn
instructions design-review`; it has no viewports, states, screenshots, or
baseline. The change adds no rendered screen and the refusal text is unchanged.

VISUAL-REVIEW: NOT APPLICABLE

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| 02 architecture-constraints: TC-44 states the mandatory record, the kind-only comparison, and no inference | `docs/arc42/02-architecture-constraints.md:56` | Yes | D3, D4, D7 | Batch constraints (base revision) | `src/review_context.rs:48-118`; base commit `23fe781e` | yes |
| 08 crosscutting 8.26b: independent row requires the kind and a recorded context with no value comparison; prose names the replacement context and the kind-only comparison | `docs/arc42/08-crosscutting-concepts.md:519-532` | Yes | D5, D7 | Batch constraints (base revision) | Same module; both instruction assets | yes |
| 04 solution strategy: no technical strategy change | `docs/arc42/04-solution-strategy.md` | No | Overview | n/a | One module drops four comparisons; no new pattern | yes |
| 05 building-block view: no building block added or removed | `docs/arc42/05-building-block-view.md` | No | Architecture Impact | n/a | No new module or Component interface | yes |
| 06 runtime view: the gate order is unchanged | `docs/arc42/06-runtime-view.md` | No | D4 | n/a | `check` keeps its order; no new call edge | yes |
| 01, 03, 07, 09, 10, 11, 12 | the seven remaining chapters | No, each with a reason | n/a | n/a | no goal, context, deployment, ADR, quality, risk, or glossary fact changes | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content.
- [x] Every Arc42 fact or decision relevant to this change is represented in `design.md` and mapped to one or more tasks in `tasks.md`.
- [x] The completed implementation follows those facts and decisions; the evidence names the built file and the revision.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable chapters and the change-level assessment.
- [x] No mismatch remains; the review's routing, section-format, scenario, and unit-test corrections do not change an Arc42 fact.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` holds `Review`, `Design review`, and `Overlap
classification`. `Review kind`, `Author`, and `Reviewer context` are the record
labels defined by §8.26b and reused by the served instructions, the module, and
the delta scenarios; this change introduces no term and adds no new label. The
proposal, design, specs, and code use `review context`, `review kind`, and
`completed-review check` consistently, and no two unqualified definitions exist.

Structural impact: none. The change alters a validation rule inside
`verify-change`; it adds no context, aggregate, external system, or
relationship, so `docs/domain-model.md` needs no edit and receives none.

## Coverage

No coverage report is current for this change: `coverage/*.xml` predates the
batches, and the archive measures again against the committed candidate. The
classification below is from the verification receipt and static inspection;
the archive receipt carries the measured result. The declared runner executes
the feature corpus; unit-level evidence is `cargo test --lib`.

## Coverage gap classification

| Location | Change | Classification | Evidence |
|---|---|---|---|
| `src/review_context.rs` `check`: legacy bypass, proposal-versus-review kind rule | changed | covered | Delta refusal scenarios plus `legacy_record_without_kinds_is_ignored` and `independent_proposal_rejects_a_review_without_a_kind` |
| `src/review_context.rs` `check_design_review`: other-kind refusal and mirrored refusal | changed | covered | Two refusal scenarios; unit test `inconsistent_design_kind_is_refused` |
| `src/review_context.rs` `check_design_review`: design review naming no kind under an independent proposal | retained | covered after remediation | `independent_proposal_rejects_a_design_review_without_a_kind` (`db9ebf9`) |
| `src/review_context.rs` `required` missing-field refusals | changed | covered | `named_kind_requires_author_and_reviewer_context`, `design_review_with_a_kind_requires_a_reviewer_context` |
| `src/review_context.rs` `parse`, `marker_value`, `ReviewKind::parse` | unchanged | covered | `fenced_examples_are_ignored`, `invalid_kind_is_named`, `matching_context_values_are_accepted`, `differing_context_values_are_accepted` |
| Four recorded-context comparisons | deleted | dead code removed | No behavior, call, or test refers to them; the acceptance scenarios would fail if one returned |
| `assets/instructions/review.md` paragraph | changed | covered | `The review instruction carries the one-context policy` |
| `assets/instructions/design-review.md` paragraph | changed | covered after remediation | `The design-review instruction carries the one-context policy` (`b3b614d`) |
| Permanent feature adaptation of the three superseded scenarios | changed | covered | Component corpus 1400/1400, legacy names green |
| `docs/arc42/02`, `docs/arc42/08` | changed | not executable | Reviewed by the arc42 conformance table above |

No dead code remains, no coverage gap is open, and no gap is classified as hard
to test. The four deleted unit tests named only removed behavior, so they are
not redundant duplicates but obsolete tests.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "relax-review-context-check",
  "status": "passed",
  "head": "c02b3296735e9b7686651125e866cb1d92e43e94",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 7, "passed": 7, "failed": 0, "skipped": 0 },
  "component": {
    "features_path": "givn/specs",
    "result": { "total": 1400, "passed": 1400, "failed": 0, "skipped": 0 }
  },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 7, "passed": 7, "failed": 0, "skipped": 0 },
    "e2e": { "status": "not_applicable", "total": 0, "passed": 0, "failed": 0, "skipped": 0 }
  }
}
```

The adopted rebuild's `@e2e` level ran separately: 125 scenarios and 826 steps
passed, zero failed, zero skipped (`tasks.md` Closeout). The run's evidence
capture rewrites the archived `development-timeline` screenshots; those files
were reverted and are not part of this change.

## Overlap dispositions

| Scenario A | Scenario B | Decision |
|---|---|---|
| Independent review accepts a reviewer context matching the author | An independent review whose reviewer is the author is refused | duplicate |
| Design review and final review may record different reviewer contexts | Design review and final review share one independent context | duplicate |
| Independent review accepts a reviewer context matching the author | Design review and final review may record different reviewer contexts | variant |
| Independent review accepts a reviewer context matching the author | Recorded self-review accepts a reviewer context that differs from the author | variant |
| Design review and final review may record different reviewer contexts | Recorded self-review accepts a reviewer context that differs from the author | variant |
| A design review recording self-review while the final review records independent is refused | A design review recording independent while the final review records self-review is refused | variant |
| An independent review whose reviewer is the author is refused | Design review and final review may record different reviewer contexts | variant |
| An independent review whose reviewer is the author is refused | Recorded self-review accepts a reviewer context that differs from the author | variant |
| Design review and final review share one independent context | Independent review accepts a reviewer context matching the author | variant |
| Design review and final review share one independent context | Recorded self-review accepts a reviewer context that differs from the author | variant |

The two `duplicate` rows are the pre-merge pairs the closeout task names: each
temporary permanent title carries the acceptance body of its delta counterpart
until archive removes it. The acceptance rows in the delta are variants: same
action, different recorded kinds and reviewer-context values. The two refusal
rows are variants: mirrored branches with different starting kinds, both
retained. The remaining `[SHAPE]` and `[SUBST]` advisories pair the delta with
unrelated permanent scenarios that share a generic assertion sequence; no
Given path, fact, or observable result coincides.

## Split-or-keep

No delta scenario exceeds the 14-step threshold; the longest has eight steps and
the added design-review scenario has five. No split-or-keep row applies.

## README impact decision

README-IMPACT: none

The README documents the workflow phases and the existence of `givn check
review`, and names no review-kind or reviewer-context rule, no command, no flag,
and no configuration key that this change alters. The changed surface is served
instruction prose and the acceptance of two previously refused records.

## Sign-off

- [x] Implementation evidence check clean: 0 new empty step bodies, all seven scenario revisions carry their binding or production change, no Component interface was promised, and the strict-mode proof is recorded.
- [x] Scenario execution evidence recorded per scope in the change verification receipt; review did not run the suite for sign-off.
- [x] Every coverage gap is classified under the three buckets; the two open gaps found were closed in `b3b614d` and `db9ebf9`.
- [x] No `@wip` tags remain in the delta spec and no implementation detail appears in the spec.
- [x] Canonical E2E policy read; the touched normalized action keeps exactly one `@e2e` scenario; variants stay regular.
- [x] Every `@e2e` scenario has a real-interface assertion; the CLI driver is unchanged; no browser or HTTP substitute applies.
- [x] The exact files `verify.e2e_command` invokes were read and the tree was searched for a second `@e2e` implementation.
- [x] Design match: commands, file layout, and framework match `design.md`; the recorded adjustments are small technical ones.
- [x] Interaction coverage maps the touched inventory entry to a matrix row, the existing `@e2e` scenario, and step definitions using the promised CLI mechanism.
- [x] The local run command starts the full stack cleanly; this CLI uses no service, database, or digital twin.
- [x] No finding is excused outside the three coverage buckets.

REVIEW: PASS
