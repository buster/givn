# Review: status-visual-approval

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Revision and preflight

- HEAD at review: `4e6494b5a55ecf39aececd00f99316482baf063f`.
- Receipt (tested head): `bbc08e393543323567ff9910de94f65762ac5ce0`, status
  passed. The delta `non_e2e` result is 13 total, 13 passed, 0 failed, 0
  skipped. The delta adds no `@e2e` scenario, so the delta `e2e` level is not
  applicable. Full-suite runs on the implemented tree: `./run-tests.sh
  --non-e2e` 1453 passed (130 `@e2e` tests excluded by the nextest tag filter);
  `./run-tests.sh --e2e` 136 scenarios and 961 steps passed, zero failed or
  skipped. Commits after the tested head are documentation and design-table
  fixes only; the tested behavior inputs are unchanged.
- Strict mode re-proved on this tree: an undefined-step probe exits 101 with
  `Step doesn't match any function`; `tests/features_runner.rs` calls
  `.fail_on_skipped()`. The probe was removed and the delta baseline re-ran at
  exit 0.
- Coverage: `./measure-coverage.sh` plus `./merge-coverages.sh` produced
  `coverage/cobertura-coverage.xml` on this tree: line coverage 86.66%
  (25601/29543), branch coverage n/a (0/0); `src/cli/status.rs` line coverage
  97.02% (293/302).
- `givn check tasks --change status-visual-approval` exits 0 and writes the
  13/13 passed delta receipt; `givn lint --change status-visual-approval`
  reports one file clean.

## Findings

### R1: Step Definitions table file column failed the promised-file check (resolved)

- Evidence: `givn check review --change status-visual-approval` failed with
  `integrity check failed: promised files` because the Step Definitions table's
  second column held prose listing several files instead of one path.
- Resolution: `design.md` now names `tests/steps/mod.rs` in the single file
  column and lists the other reused binding files in the paragraph below the
  table; commit `4e6494b5`. The behavior and tested inputs do not change.

## Implementation Evidence Check

**Step definition scan.** 178 step files scanned under `tests/steps/**` and
`e2e/tests/steps/**`. 0 new empty or no-op step bodies: this change adds no
step definition file or binding. The delta reuses `the user runs`, exit and
stdout assertions, `a givn project declaring`, `the project sets
visual-approval`, `the user starts a change`, `the user changes the visual
approval policy`, and `a change ... has a proven archive` from
`tests/steps/mod.rs`, `tests/steps/run_command_steps.rs`,
`tests/steps/user_interface_declaration_steps.rs`, and
`tests/steps/visual_approval_steps.rs`.

**Commit cross-check.** Six delta scenarios share one behavior batch commit.
`27c152c0337c6294f67bc7f05e5609b954145f59` contains the production change in
`src/cli/status.rs`, the delta feature and use-case delta, design,
design-review, proposal, arc42 assessment, tasks, and the documentation rows.
The archived scenario's JSON example row was added in
`bbc08e393543323567ff9910de94f65762ac5ce0` before review; the batch commit
still carries the production change and the scenario's original regression
body.

| Scenario | Commit | Evidence |
|---|---|---|
| Status reports the effective visual approval policy | `27c152c0` | `src/cli/status.rs` project policy load, shared text reporter, JSON fields; feature outline |
| Status reports optional approval when the configuration file is absent | `27c152c0` | `VisualApprovalPolicy::load` default path and status no-change text; feature scenario |
| Status reports the frozen visual approval policy for an active change | `27c152c0` | `VisualApprovalPolicy::effective_for_change` lock precedence, detail text and JSON; feature outline |
| Status reports the effective visual approval policy in the active change list | `27c152c0` | project policy load and list text/JSON payloads; feature outline |
| Status reports the effective visual approval policy for a single active change | `27c152c0` | project policy load and single-active auto-detail text/JSON payloads; feature outline |
| Status reports the effective visual approval policy for an archived change | `27c152c0`, `bbc08e39` | archived lock lookup and text line; JSON field assertion added in `bbc08e39` |

**Promised architecture.** The design declares no Component and no Component
interface under KISS precedence: one status adapter file, one external
dependency (project files), and no complex business rules. The promised change
exists in `src/cli/status.rs`; it imports the existing
`VisualApprovalPolicy` reader and adds no module or dependency.

**Strict-mode proof.** Recorded in `tasks.md` Setup and re-run on this tree; the
probe output is quoted there.

**E2E integrity.** The delta declares no `@e2e` scenario and removes no
`@e2e` tag. No scenario was downgraded.

**E2E implementation read.** The touched inventory action keeps its permanent
`@e2e` scenario `Detail mode — active change with all required done (text)` in
`givn/specs/inspect-change-state/report-change-status.feature:95`. Its Then
steps assert real CLI stdout through `e2e/tests/steps/run_command_steps.rs:42`
after the shared `the user runs` step in `e2e/tests/steps/mod.rs:393` executes
the built binary. No second implementation exists in the tree.

**Exact e2e files.** `verify.e2e_command` is `./run-tests.sh --e2e`; it builds
the product and runs the standalone `e2e/` package through
`e2e/tests/e2e_runner.rs` with the step modules under `e2e/tests/steps/**`.

**Test levels.** `verify.command` is `./run-tests.sh --non-e2e` with tag filter
`not @e2e and not @givn.removed`; `verify.e2e_command` runs only the standalone
`e2e/` package with the `@e2e` filter. Both receive the same
`GIVN_FEATURES` path. The change receipt records `non_e2e` 13/13 passed and
`e2e` not applicable for the delta; the full runs above cover the retained
non-e2e corpus and all 136 permanent e2e scenarios.

**Effort shortcuts.** None found. The change adds no test level weakening, no
speculative abstraction, and no dead code. The shared reporter removes repeated
per-branch printing; the policy reader and lock lookup are reused unchanged.

**Design match.** The implementation matches `design.md`: `src/cli/status.rs`
resolves the policy through `VisualApprovalPolicy::load` for project-wide views
and `effective_for_change` for named active and archived changes, prints the
line through the shared reporter, and adds `visual_approval` to every JSON
payload. Small documentation adjustment recorded before review: `README.md`
Configuration and `design.md` D5 now name the status report. The design-table
fix `4e6494b5` corrects the Step Definitions file column found by this review's
promised-file check. No substantive or structural deviation exists.

**Interaction coverage verification.** The owning use case
(`givn/specs/inspect-change-state/usecase.md`) declares four interactions. This
change touches one normalized action; the design matrix has one row for it and
no extra rows.

| Inventory entry | Matrix row | `@e2e` scenario | Real interface | Promised driving mechanism | Actual driving mechanism | Match |
|---|---|---|---|---|---|---|
| `inspect-change-state` / `report-change-status`: inspect detailed change state (text/JSON and receipt freshness are variants) | yes | Detail mode — active change with all required done (text) (`givn/specs/inspect-change-state/report-change-status.feature:95`) | CLI | `e2e/tests/e2e_runner.rs` runs `givn status --change done` through `GIVN_BIN` | `e2e/tests/steps/mod.rs:393` executes the parsed command against the fixture; `e2e/tests/steps/run_command_steps.rs:42` asserts required artifacts complete on real stdout | yes |

The delta's regular scenarios are output variants of the same status action
(policy value, text/JSON, project/change view), so the canonical E2E policy
keeps one `@e2e` scenario per action and adds no new E2E scenario.

## Architecture conformance

The change keeps one cohesive responsibility: `src/cli/status.rs` reports
filesystem-derived change state. Its existing branches call the existing
`VisualApprovalPolicy` reader and format one additional text line and JSON
field; no boundary, adapter, dependency direction, or Component interface
changes. Confirmed Personas remain review lenses; no biography enters Gherkin.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Goal, primary actor, and trigger preserved | `inspect-change-state` keeps its goal, Developer primary actor, and status request trigger | yes |
| Capabilities and typed relationships preserved | `report-change-status` stays the owner; `Includes: fragment: support`, `Extends: none` | yes |
| Guarantees and rules preserved or extended as proposed | The use-case delta adds the effective policy report rule and example; observation, no-mutation, and no-verification guarantees remain | yes |
| Capability placement | The delta stays under `givn/changes/status-visual-approval/specs/inspect-change-state/` | yes |
| Confirmed Persona-relevant outcomes preserved | See the Persona table | yes |
| Migration ledger | No migration is involved | n/a |

No use-case scope rejection criterion holds: one verb in the goal, named
primary actor, goal-shaped capability, observation stays observation, rules do
not add a success outcome, preconditions are consistent, and no mechanism word
or component-shaped name was introduced.

| Confirmed Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Reads `givn status` to confirm the effective policy before changing configuration or running visual approval | Delta scenarios for project, frozen change, list, single-active, and archived views |

No rendered screen exists, so no `PERSONAS:` review entry is added.

## Ise rebuild decision

No rebuild: `givn/ise.yaml` resolves `guidance.default_rebuild: false`, and the
change records no rebuild decision, no rebuild axes, and no clean/check
evidence. `src/cli/status.rs` is already under `source: src/**`; no path was
added or moved, and no `keep:` or `e2e:` entry was removed or overlapped.

## Visual Review

`design.md` records `Visual change: none` with reason "the change adds one
status text line and one JSON field; no rendered screen changes". No screen,
state, or canonical reference changes; the project policy is `optional` and no
visual approval receipt is required. The opposite classification (Web UI) does
not hold: the output is plain terminal text and JSON, with no HTML, CSS, or
JavaScript and no browser surface.

VISUAL-REVIEW: NOT APPLICABLE

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| 06 runtime-view §6.5: status reports effective user interfaces and visual approval, with frozen policy for a named change and project default | `docs/arc42/06-runtime-view.md:127-136` | Yes | D1, D2, D5 | Batch constraints | `src/cli/status.rs:31-142,194-211,357-405`; commits `27c152c0`, `2fae7d98` | yes |
| `givn status` documentation row names effective policy and frozen named change | `docs/reference.md:21` | Yes via notes | D5 | Batch constraints | `docs/reference.md` diff in `27c152c0` | yes |
| README Configuration names the status report | `README.md:107` | Yes in design D5 | D5 | Batch constraints | README diff in `2fae7d98` | yes |
| Config template comment names the status report | `assets/config.yaml.tmpl:53-62` | Yes via notes | D5 | Batch constraints | asset diff in `27c152c0` | yes |
| 01, 02, 03, 04, 05, 07, 08, 09, 10, 11, 12 | remaining chapters | No, each with a reason in `arc42.md` | n/a | n/a | No goal, constraint, context, strategy, building-block, deployment, ADR, quality, risk, or glossary fact changes | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content; no ASCII art or pseudo-diagram appears.
- [x] Every Arc42 fact or decision relevant to this change is represented in `design.md` and mapped to `tasks.md`.
- [x] The completed implementation follows those facts and decisions; the evidence names the built files and revisions.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable chapter and change-level assessment.
- [x] No mismatch remains; the documentation adjustment does not change an Arc42 fact.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` already holds `Visual approval policy`, `Config lock`, and
`User interface`. The design and scenarios introduce no new term and reuse
those terms consistently; `visual_approval` is the JSON field name for the
existing policy, and `VisualApprovalPolicy` is the existing code symbol. No
two unqualified definitions exist.

Structural impact: none. The change extends the status projection only; it
adds no context, aggregate, external system, or relationship, so
`docs/domain-model.md` needs no edit and receives none.

## Coverage

The implementation preflight ran `./measure-coverage.sh` and
`./merge-coverages.sh` on this tree (with `NEXTEST_RETRIES=3` after two
unrelated timing flakes in the coverage run: the `ready_fixture` binary race
and a Maki reporter timing race; the retried run passed the full non-e2e and
e2e levels). The merged `coverage/cobertura-coverage.xml` reports line coverage
86.66% (25601/29543) and branch coverage n/a (0/0); `src/cli/status.rs` reports
97.02% line coverage (293/302). Classification is from that report, the
verification receipt, and static inspection; archive measures again against
the committed candidate.

## Coverage gap classification

| Location | Change | Classification | Evidence |
|---|---|---|---|
| `src/cli/status.rs` project policy load and no-change/list/single-active text and JSON | changed | covered | Project text/JSON outline, missing-config scenario, active-list outline, single-active outline |
| `src/cli/status.rs` named active change lock lookup and detail text/JSON | changed | covered | Frozen-policy outline after a mid-change project edit |
| `src/cli/status.rs` archived change lock lookup and archived text/JSON | changed | covered | Archived-change outline with text and JSON rows |
| `src/cli/status.rs` shared `report_effective_policies` and legacy stderr path | changed | covered | All delta scenarios plus permanent legacy status scenarios |
| `src/cli/status.rs` `print_json` field insertion | changed | covered | Frozen active change JSON and permanent detail JSON scenarios |
| `src/cli/status.rs` unchanged SCM, stage, artifact, verification, and archive branches | unchanged | covered | Full non-e2e suite 1453 passed |
| `docs/reference.md`, `README.md`, `assets/config.yaml.tmpl`, `docs/arc42/06-runtime-view.md` | changed | not executable | Reviewed by the arc42 conformance table and documentation diff |

No dead code remains, no coverage gap is open, and no gap is classified as hard
to test.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "status-visual-approval",
  "status": "passed",
  "head": "bbc08e393543323567ff9910de94f65762ac5ce0",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 13, "passed": 13, "failed": 0, "skipped": 0 },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 13, "passed": 13, "failed": 0, "skipped": 0 },
    "e2e": { "status": "not_applicable", "total": 0, "passed": 0, "failed": 0, "skipped": 0 }
  }
}
```

Full retained runs: `./run-tests.sh --non-e2e` = 1453 tests run, 1453 passed,
130 skipped (the nextest `@e2e` exclusion); `./run-tests.sh --e2e` = 65
features, 136 scenarios passed, 961 steps passed.

## Overlap dispositions

For every non-contradiction shape-match finding involving this change's delta,
one row. Delta-to-delta pairs are variants of the same status reporting action;
cross-capability permanent pairs are boundaries with different rules. The 588
`[SUBST]` advisories are structural subset notices, not shape matches, so no
overlap disposition row applies.

| Scenario A | Scenario B | Decision |
|---|---|---|
| Status reports the effective visual approval policy | Status reports optional approval when the configuration file is absent | variant |
| Status reports the effective visual approval policy | Status reports the frozen visual approval policy for an active change | variant |
| Status reports the effective visual approval policy | Status reports the effective visual approval policy in the active change list | variant |
| Status reports the effective visual approval policy | Status reports the effective visual approval policy for a single active change | variant |
| Status reports the effective visual approval policy | Status reports the effective visual approval policy for an archived change | variant |
| Status reports optional approval when the configuration file is absent | Status reports the frozen visual approval policy for an active change | variant |
| Status reports optional approval when the configuration file is absent | Status reports the effective visual approval policy in the active change list | variant |
| Status reports optional approval when the configuration file is absent | Status reports the effective visual approval policy for a single active change | variant |
| Status reports optional approval when the configuration file is absent | Status reports the effective visual approval policy for an archived change | variant |
| Status reports the frozen visual approval policy for an active change | Status reports the effective visual approval policy in the active change list | variant |
| Status reports the frozen visual approval policy for an active change | Status reports the effective visual approval policy for a single active change | variant |
| Status reports the frozen visual approval policy for an active change | Status reports the effective visual approval policy for an archived change | variant |
| Status reports the effective visual approval policy in the active change list | Status reports the effective visual approval policy for a single active change | variant |
| Status reports the effective visual approval policy in the active change list | Status reports the effective visual approval policy for an archived change | variant |
| Status reports the effective visual approval policy for a single active change | Status reports the effective visual approval policy for an archived change | variant |
| A single interface value is accepted and reported | Status reports the effective visual approval policy | boundary |
| A single interface value is accepted and reported | Status reports optional approval when the configuration file is absent | boundary |
| A single interface value is accepted and reported | Status reports the frozen visual approval policy for an active change | boundary |
| A single interface value is accepted and reported | Status reports the effective visual approval policy in the active change list | boundary |
| A single interface value is accepted and reported | Status reports the effective visual approval policy for a single active change | boundary |
| A single interface value is accepted and reported | Status reports the effective visual approval policy for an archived change | boundary |
| A mid-change declaration edit does not change the frozen change declaration | Status reports the effective visual approval policy | boundary |
| A mid-change declaration edit does not change the frozen change declaration | Status reports optional approval when the configuration file is absent | boundary |
| A mid-change declaration edit does not change the frozen change declaration | Status reports the frozen visual approval policy for an active change | boundary |
| A mid-change declaration edit does not change the frozen change declaration | Status reports the effective visual approval policy in the active change list | boundary |
| A mid-change declaration edit does not change the frozen change declaration | Status reports the effective visual approval policy for a single active change | boundary |
| A mid-change declaration edit does not change the frozen change declaration | Status reports the effective visual approval policy for an archived change | boundary |
| A declaration edit applies to the next change | Status reports the effective visual approval policy | boundary |
| A declaration edit applies to the next change | Status reports optional approval when the configuration file is absent | boundary |
| A declaration edit applies to the next change | Status reports the frozen visual approval policy for an active change | boundary |
| A declaration edit applies to the next change | Status reports the effective visual approval policy in the active change list | boundary |
| A declaration edit applies to the next change | Status reports the effective visual approval policy for a single active change | boundary |
| A declaration edit applies to the next change | Status reports the effective visual approval policy for an archived change | boundary |
| A structural subset is reported as an overlap | Status reports the effective visual approval policy | boundary |
| A structural subset is reported as an overlap | Status reports optional approval when the configuration file is absent | boundary |
| A structural subset is reported as an overlap | Status reports the frozen visual approval policy for an active change | boundary |
| A structural subset is reported as an overlap | Status reports the effective visual approval policy in the active change list | boundary |
| A structural subset is reported as an overlap | Status reports the effective visual approval policy for a single active change | boundary |
| A structural subset is reported as an overlap | Status reports the effective visual approval policy for an archived change | boundary |
| A missing permanent specifications directory is an empty corpus | Status reports the effective visual approval policy | boundary |
| A missing permanent specifications directory is an empty corpus | Status reports optional approval when the configuration file is absent | boundary |
| A missing permanent specifications directory is an empty corpus | Status reports the frozen visual approval policy for an active change | boundary |
| A missing permanent specifications directory is an empty corpus | Status reports the effective visual approval policy in the active change list | boundary |
| A missing permanent specifications directory is an empty corpus | Status reports the effective visual approval policy for a single active change | boundary |
| A missing permanent specifications directory is an empty corpus | Status reports the effective visual approval policy for an archived change | boundary |
| Archived scenarios are excluded from the audit | Status reports the effective visual approval policy | boundary |
| Archived scenarios are excluded from the audit | Status reports optional approval when the configuration file is absent | boundary |
| Archived scenarios are excluded from the audit | Status reports the frozen visual approval policy for an active change | boundary |
| Archived scenarios are excluded from the audit | Status reports the effective visual approval policy in the active change list | boundary |
| Archived scenarios are excluded from the audit | Status reports the effective visual approval policy for a single active change | boundary |
| Archived scenarios are excluded from the audit | Status reports the effective visual approval policy for an archived change | boundary |
| Lexical search reports an empty result for unknown terms | Status reports the effective visual approval policy | boundary |
| Lexical search reports an empty result for unknown terms | Status reports optional approval when the configuration file is absent | boundary |
| Lexical search reports an empty result for unknown terms | Status reports the frozen visual approval policy for an active change | boundary |
| Lexical search reports an empty result for unknown terms | Status reports the effective visual approval policy in the active change list | boundary |
| Lexical search reports an empty result for unknown terms | Status reports the effective visual approval policy for a single active change | boundary |
| Lexical search reports an empty result for unknown terms | Status reports the effective visual approval policy for an archived change | boundary |
| The transition is idempotent after the removal is committed | Status reports the effective visual approval policy | boundary |
| The transition is idempotent after the removal is committed | Status reports optional approval when the configuration file is absent | boundary |
| The transition is idempotent after the removal is committed | Status reports the frozen visual approval policy for an active change | boundary |
| The transition is idempotent after the removal is committed | Status reports the effective visual approval policy in the active change list | boundary |
| The transition is idempotent after the removal is committed | Status reports the effective visual approval policy for a single active change | boundary |
| The transition is idempotent after the removal is committed | Status reports the effective visual approval policy for an archived change | boundary |
| The dedicated check passes on a clean project | Status reports the effective visual approval policy | boundary |
| The dedicated check passes on a clean project | Status reports optional approval when the configuration file is absent | boundary |
| The dedicated check passes on a clean project | Status reports the frozen visual approval policy for an active change | boundary |
| The dedicated check passes on a clean project | Status reports the effective visual approval policy in the active change list | boundary |
| The dedicated check passes on a clean project | Status reports the effective visual approval policy for a single active change | boundary |
| The dedicated check passes on a clean project | Status reports the effective visual approval policy for an archived change | boundary |
| A proposal matching an existing capability surface recommends EXTEND | Status reports the effective visual approval policy | boundary |
| A proposal matching an existing capability surface recommends EXTEND | Status reports optional approval when the configuration file is absent | boundary |
| A proposal matching an existing capability surface recommends EXTEND | Status reports the frozen visual approval policy for an active change | boundary |
| A proposal matching an existing capability surface recommends EXTEND | Status reports the effective visual approval policy in the active change list | boundary |
| A proposal matching an existing capability surface recommends EXTEND | Status reports the effective visual approval policy for a single active change | boundary |
| A proposal matching an existing capability surface recommends EXTEND | Status reports the effective visual approval policy for an archived change | boundary |
| A proposal with no matching surface reports no signal | Status reports the effective visual approval policy | boundary |
| A proposal with no matching surface reports no signal | Status reports optional approval when the configuration file is absent | boundary |
| A proposal with no matching surface reports no signal | Status reports the frozen visual approval policy for an active change | boundary |
| A proposal with no matching surface reports no signal | Status reports the effective visual approval policy in the active change list | boundary |
| A proposal with no matching surface reports no signal | Status reports the effective visual approval policy for a single active change | boundary |
| A proposal with no matching surface reports no signal | Status reports the effective visual approval policy for an archived change | boundary |
| A default init reports the compact addon summary | Status reports the effective visual approval policy | boundary |
| A default init reports the compact addon summary | Status reports optional approval when the configuration file is absent | boundary |
| A default init reports the compact addon summary | Status reports the frozen visual approval policy for an active change | boundary |
| A default init reports the compact addon summary | Status reports the effective visual approval policy in the active change list | boundary |
| A default init reports the compact addon summary | Status reports the effective visual approval policy for a single active change | boundary |
| A default init reports the compact addon summary | Status reports the effective visual approval policy for an archived change | boundary |
| A non-default addon selection keeps the per-addon report | Status reports the effective visual approval policy | boundary |
| A non-default addon selection keeps the per-addon report | Status reports optional approval when the configuration file is absent | boundary |
| A non-default addon selection keeps the per-addon report | Status reports the frozen visual approval policy for an active change | boundary |
| A non-default addon selection keeps the per-addon report | Status reports the effective visual approval policy in the active change list | boundary |
| A non-default addon selection keeps the per-addon report | Status reports the effective visual approval policy for a single active change | boundary |
| A non-default addon selection keeps the per-addon report | Status reports the effective visual approval policy for an archived change | boundary |
| Initialization names the next step for the selected agent | Status reports the effective visual approval policy | boundary |
| Initialization names the next step for the selected agent | Status reports optional approval when the configuration file is absent | boundary |
| Initialization names the next step for the selected agent | Status reports the frozen visual approval policy for an active change | boundary |
| Initialization names the next step for the selected agent | Status reports the effective visual approval policy in the active change list | boundary |
| Initialization names the next step for the selected agent | Status reports the effective visual approval policy for a single active change | boundary |
| Initialization names the next step for the selected agent | Status reports the effective visual approval policy for an archived change | boundary |
| Initialization for multiple targets names the general next step | Status reports the effective visual approval policy | boundary |
| Initialization for multiple targets names the general next step | Status reports optional approval when the configuration file is absent | boundary |
| Initialization for multiple targets names the general next step | Status reports the frozen visual approval policy for an active change | boundary |
| Initialization for multiple targets names the general next step | Status reports the effective visual approval policy in the active change list | boundary |
| Initialization for multiple targets names the general next step | Status reports the effective visual approval policy for a single active change | boundary |
| Initialization for multiple targets names the general next step | Status reports the effective visual approval policy for an archived change | boundary |
| The Ise command remains available while the project enables the addon | Status reports the effective visual approval policy | boundary |
| The Ise command remains available while the project enables the addon | Status reports optional approval when the configuration file is absent | boundary |
| The Ise command remains available while the project enables the addon | Status reports the frozen visual approval policy for an active change | boundary |
| The Ise command remains available while the project enables the addon | Status reports the effective visual approval policy in the active change list | boundary |
| The Ise command remains available while the project enables the addon | Status reports the effective visual approval policy for a single active change | boundary |
| The Ise command remains available while the project enables the addon | Status reports the effective visual approval policy for an archived change | boundary |
| The upgrade reports rules that survive in reachable history | Status reports the effective visual approval policy | boundary |
| The upgrade reports rules that survive in reachable history | Status reports optional approval when the configuration file is absent | boundary |
| The upgrade reports rules that survive in reachable history | Status reports the frozen visual approval policy for an active change | boundary |
| The upgrade reports rules that survive in reachable history | Status reports the effective visual approval policy in the active change list | boundary |
| The upgrade reports rules that survive in reachable history | Status reports the effective visual approval policy for a single active change | boundary |
| The upgrade reports rules that survive in reachable history | Status reports the effective visual approval policy for an archived change | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | Status reports the effective visual approval policy | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | Status reports optional approval when the configuration file is absent | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | Status reports the frozen visual approval policy for an active change | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | Status reports the effective visual approval policy in the active change list | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | Status reports the effective visual approval policy for a single active change | boundary |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | Status reports the effective visual approval policy for an archived change | boundary |
| Integrity hook passes when tasks.md commit hashes are present | Status reports the effective visual approval policy | boundary |
| Integrity hook passes when tasks.md commit hashes are present | Status reports optional approval when the configuration file is absent | boundary |
| Integrity hook passes when tasks.md commit hashes are present | Status reports the frozen visual approval policy for an active change | boundary |
| Integrity hook passes when tasks.md commit hashes are present | Status reports the effective visual approval policy in the active change list | boundary |
| Integrity hook passes when tasks.md commit hashes are present | Status reports the effective visual approval policy for a single active change | boundary |
| Integrity hook passes when tasks.md commit hashes are present | Status reports the effective visual approval policy for an archived change | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | Status reports the effective visual approval policy | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | Status reports optional approval when the configuration file is absent | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | Status reports the frozen visual approval policy for an active change | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | Status reports the effective visual approval policy in the active change list | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | Status reports the effective visual approval policy for a single active change | boundary |
| Integrity hook skips arc42 check when slug cannot be resolved | Status reports the effective visual approval policy for an archived change | boundary |
| An opaque revision identifier passes the integrity check | Status reports the effective visual approval policy | boundary |
| An opaque revision identifier passes the integrity check | Status reports optional approval when the configuration file is absent | boundary |
| An opaque revision identifier passes the integrity check | Status reports the frozen visual approval policy for an active change | boundary |
| An opaque revision identifier passes the integrity check | Status reports the effective visual approval policy in the active change list | boundary |
| An opaque revision identifier passes the integrity check | Status reports the effective visual approval policy for a single active change | boundary |
| An opaque revision identifier passes the integrity check | Status reports the effective visual approval policy for an archived change | boundary |
| Review accepts a current verification receipt | Status reports the effective visual approval policy | boundary |
| Review accepts a current verification receipt | Status reports optional approval when the configuration file is absent | boundary |
| Review accepts a current verification receipt | Status reports the frozen visual approval policy for an active change | boundary |
| Review accepts a current verification receipt | Status reports the effective visual approval policy in the active change list | boundary |
| Review accepts a current verification receipt | Status reports the effective visual approval policy for a single active change | boundary |
| Review accepts a current verification receipt | Status reports the effective visual approval policy for an archived change | boundary |

## Split-or-keep

No delta scenario exceeds the 14-step threshold; the longest has seven steps.
No split-or-keep row applies.

## README impact decision

README-IMPACT: updated - Configuration

`README.md` Configuration now states that `givn status` reports the effective
project `visual-approval` policy or the frozen policy for a named change. The
change is consumer-observed CLI output, so the Configuration section was
edited rather than claiming no public-face impact.

## Sign-off

- [x] Implementation evidence check clean: 0 new empty step bodies, all scenario revisions carry the production change and regression coverage, no Component interface was promised, and the strict-mode proof is recorded.
- [x] Scenario execution evidence is recorded per scope in the change verification receipt and the full retained runs; review did not re-run the suite for sign-off.
- [x] Every coverage gap is classified under the three buckets; no gap remains open.
- [x] No `@wip` tags remain in the delta spec and no implementation detail appears in the spec.
- [x] Canonical E2E policy read; the touched normalized action keeps exactly one `@e2e` scenario and variants stay regular.
- [x] Every `@e2e` scenario has a real-interface assertion; the CLI driver is unchanged; no browser or HTTP substitute applies.
- [x] The exact files `verify.e2e_command` invokes were read and the tree was searched for a second `@e2e` implementation.
- [x] Design match: commands, file layout, and framework match `design.md`; the recorded documentation adjustment is small and leaves observable behavior unchanged.
- [x] Interaction coverage maps the touched inventory entry to a matrix row, the existing `@e2e` scenario, and step definitions using the promised CLI mechanism.
- [x] The local run command starts the full stack cleanly; this CLI uses no service, database, or digital twin.
- [x] No finding is excused outside the three coverage buckets.

## Review context

```text
Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator
```

REVIEW: PASS
