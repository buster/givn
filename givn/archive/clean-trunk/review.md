# Review: clean-trunk

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

README-IMPACT: updated - Quick start

## Revision and preflight

- HEAD at review: `317c5974b7656301cee461097d3d0c1cec1e77ac`.
- Change verification receipt (tested head):
  `317c5974b7656301cee461097d3d0c1cec1e77ac`, status passed. The delta
  `non_e2e` level ran 24 scenarios, 24 passed, 0 failed, 0 skipped; the delta
  `e2e` level ran 5 scenarios, 5 passed, 0 failed, 0 skipped.
- Strict mode: `tests/features_runner.rs` and the e2e runner call
  `.fail_on_skipped()`. The undefined-step probe output and exit 101 are
  recorded in `tasks.md` Setup.
- Coverage preflight:
  `GIVN_FEATURES="$PWD/givn/changes/clean-trunk/specs" ./measure-coverage.sh`
  exited 0 and merged with `./merge-coverages.sh` (merged line coverage
  `6564/29975`). Archive measures the full merged candidate again before
  publishing its receipt.
- `givn check tasks --change clean-trunk` exits 0 and writes the 29-scenario
  passed receipt. `givn lint --change clean-trunk` reports four feature files
  clean with one delta shape advisory recorded under Overlap dispositions.

## Findings

None during the initial review. A post-review archive attempt found nine
version-bump fixture expectations and one addon-count expectation:

- The default init summary moved from six to seven default-enabled addons; the
  permanent initialize-project scenario now expects seven, and the archived
  delta records the modified scenario.
- Managed upgrade target expectations moved to 1.2.0 (configuration version)
  while the prepared visual migration change keeps its 1.1.0 cutover identity,
  metadata, id, and action message as designed.
- The bare-project visual-approval fixture now uses a committed Git checkout so
  `givn new` can create the clean-trunk change branch.

These mechanical repairs changed no production behavior beyond the recorded
version bump and are recorded in the candidate repair commit.

## Implementation Evidence Check

**Step definition scan.** 181 step files were scanned under
`tests/steps/**` and `e2e/tests/steps/**`. The new step files
`tests/steps/clean_trunk_new_steps.rs`,
`tests/steps/clean_trunk_archive_steps.rs`, and
`e2e/tests/steps/clean_trunk_new_e2e_steps.rs` contain concrete fixture,
branch-state, stdout, stderr, and receipt assertions; no empty body,
`unimplemented!()`, `todo!()`, or no-op stub remains. No `@wip` tag remains in
the delta specs.

**Commit cross-check.** The checked scenarios name three reachable behavior
batch commits; each contains its implementation or regression tests:

| Batch | Commit | Production and test evidence |
|---|---|---|
| `addon-configuration` | `9eb50d068078f825ff51e2099d87589987525ebe` | `src/config/addons.rs`, `src/config/manifest.rs`, `src/skills/render.rs`, manifest/template assets, fixture opt-out helpers, and init/addon scenarios |
| `clean-trunk-start` | `b652f899f01cc97cf6e3e04b0ded283147476f2d` | `src/clean_trunk.rs`, `src/scm.rs`, `src/git.rs`, `src/fossil.rs`, `src/cli/new.rs`, `tests/steps/clean_trunk_new_steps.rs`, `e2e/tests/steps/clean_trunk_new_e2e_steps.rs` |
| `clean-trunk-archive` | `b1a435addff46dac1e9a2d2dc705ca17125e27bb` | `src/cli/archive.rs`, `tests/steps/clean_trunk_archive_steps.rs`, archive delta scenarios |

The follow-up commit `317c5974` carries fixture opt-outs for existing suites
and the final task state; it is not the evidence commit for the new scenarios.

**Promised architecture.** `CleanTrunkStart` (`clean_trunk::StartGuard`),
`CleanTrunkArchive` (`clean_trunk::ArchiveGuard`), `ScmBranches` (branch
methods on `scm::Backend`), and the existing `AddonRegistry` all exist.
`cli::new` calls only the start guard, `cli::archive` calls only the archive
guard, and no consumer imports an implementation-private helper. The guards
share only private refusal helpers inside `src/clean_trunk.rs`.

**Strict-mode proof.** The probe feature, command, failed step, summary, and
exit status 101 are recorded in `tasks.md` Setup; the probe was removed and the
delta baseline passed.

**E2E integrity.** All `@e2e` tags in the delta are preserved: the new
happy-path outline, the modified addon-list scenario, and the modified
interactive-init scenario. No tag was removed or downgraded.

**E2E implementation read.** `e2e/tests/steps/clean_trunk_new_e2e_steps.rs`
drives the real built CLI through `e2e/tests/e2e_runner.rs` and asserts the
actual branch from `git rev-parse`/`fossil branch current`, the created
directory and proposal file, and real stdout containing the branch. The two
modified addon/init e2e scenarios assert real command output and the written
config. No repository-only Then step substitutes for CLI output.

**Exact e2e files.** `verify.e2e_command` is `./run-tests.sh --e2e`; it builds
the product and runs the standalone `e2e/` package through
`e2e/tests/e2e_runner.rs`, with step modules under `e2e/tests/steps/**`. The
change adds one e2e step module for clean-trunk new-change behavior.

**Test levels.** `verify.command` is `./run-tests.sh --non-e2e` with tag filter
`not @e2e and not @givn.removed`; `verify.e2e_command` runs only the standalone
`e2e/` package with `@e2e`. Both receive the same `GIVN_FEATURES` path
(`givn/changes/clean-trunk/specs` for the change-scoped run). The receipt
records `non_e2e` 24/24 and `e2e` 5/5 passed.

**Effort shortcuts.** No gate or test level was weakened. The addon is
default-on for 1.2.0, disabled behavior is exercised on both backends, and
branch refusal scenarios cover wrong branch, detached HEAD, dirty checkout,
active change, unproven archive, existing branch, no SCM, and archive outside
the change branch.

**Design match.** Implementation follows `design.md`: addon registry and
manifest key `clean-trunk`, version `1.2.0`, SCM branch methods in the existing
`scm::Backend` seam, `clean_trunk::StartGuard`/`ArchiveGuard` before mutation in
`cli::new`/`cli::archive`, `state::list_changes` and
`state::list_unproven_archives` for unarchived detection, and no rebase or merge
automation. Scenario wording changes during implementation stayed inside the
recorded behavior (fixture phrase alignment); no substantive design deviation
exists.

**Interaction coverage verification.** The owning use cases are
`create-change`, `archive-change`, and `initialize-project`. The design matrix
maps every touched inventory entry and adds one inventory entry for starting a
change on the default branch.

| Inventory entry | Matrix row | `@e2e` scenario | Real interface | Promised driving mechanism | Actual driving mechanism | Match |
|---|---|---|---|---|---|---|
| `create-a-change`: start a change on the default branch (clean-trunk enabled; blocked preconditions are variants) | yes | Consumer starts a change on the default branch and Givn creates the change branch | CLI | `e2e/tests/e2e_runner.rs` invokes `givn new branch-demo` on Git `main`/`master` and Fossil `trunk` fixtures | `e2e/tests/steps/clean_trunk_new_e2e_steps.rs` asserts exit status, branch, scaffold files, and stdout from the real binary | yes |
| `enable-optional-addons`: list the registered addons (the default `clean-trunk` line is a variant) | yes | A consumer lists addons and each declared default is reported | CLI | existing e2e addon-list scenario modified to assert `[enabled ]  clean-trunk` | e2e addon-list step invokes `givn init` and `givn addons list` and reads stdout | yes |
| `archive-proof`: archive a completed change (branch precondition and disabled addon are variants) | yes | Consumer archives a completed change and receives a proven archive | CLI | existing e2e archive outline remains the action; branch-gate cases are regular variants | regular archive scenarios assert real CLI stderr and proven receipts on Git and Fossil | yes |
| `initialize-a-project`: select agent targets during interactive init | yes | Consumer selects agent targets during interactive init | CLI | existing real PTY init scenario | modified scenario asserts the fresh default addon set includes `clean-trunk` | yes |

No new archive `@e2e` scenario was added: the archive action and its evidence
are unchanged, and the branch requirement is a precondition variant of that
action.

## Architecture conformance

The change adds cohesive `CleanTrunkStart` and `CleanTrunkArchive` policy
components and extends the existing SCM seam with branch operations. Consumers
use only those interfaces; Git and Fossil remain adapters behind `Backend`, and
the addon registry remains the configuration authority. The guards execute
before any mutation and call no merge or rebase operation. Confirmed Personas
remain review lenses; no biography enters Gherkin.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Goal, primary actor, and trigger preserved | `create-change`, `archive-change`, and `initialize-project` keep their goals, actors, and triggers | yes |
| Capabilities and typed relationships preserved | `create-a-change`, `archive-proof`, `enable-optional-addons`, and `initialize-a-project` remain the owning capabilities; includes and extends are unchanged | yes |
| Guarantees and rules preserved or extended as proposed | New delta rules require the clean default branch, `givn/<slug>`, archive branch equality, disabled no-change behavior, and Git/Fossil branch resolution | yes |
| Capability placement | Delta files remain under their owning use-case directories | yes |
| Confirmed Persona-relevant outcomes preserved | See the Persona table | yes |
| Migration ledger | No migration is involved | n/a |

| Confirmed Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Runs `givn new`/`givn archive`, switches branches, and follows refusal guidance | Delta create and archive scenarios |
| `agent--technical-role` | Reads refusal guidance, works on `givn/<slug>`, archives, and fast-forwards | Delta refusal guidance and disabled-addon scenarios |
| `givn-maintainer--owner` | Relies on default-enabled addon posture, configuration toggle, and 1.2.0 version | Delta init/list/disable scenarios and version metadata |

No rendered screen exists, so no `PERSONAS:` review entry is required for this
`Visual change: none` change.

## Ise rebuild decision

No rebuild: `givn/ise.yaml` resolves `guidance.default_rebuild: false`, and the
change records no rebuild decision, no rebuild axes, and no clean/check
evidence. `src/clean_trunk.rs` and `tests/steps/clean_trunk_*.rs` fall under
the existing `source: src/**` and `source: tests/**` entries; no `keep:` or
`e2e:` entry was removed or overlapped.

## Visual Review

`design.md` records `Visual change: none` with reason "the change alters CLI
errors and branch behavior only; no rendered screen changes". No Screen,
Screen state, or canonical reference changes; the project policy is `optional`
and no Visual approval receipt is required. The opposite classification (Web
UI) does not hold: the output is terminal text and SCM branch state, with no
browser surface.

VISUAL-REVIEW: NOT APPLICABLE

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| TC-52 clean-trunk branch boundary and disabled rule | `docs/arc42/02-architecture-constraints.md` | Yes | D1-D6 | Batch constraints | `src/clean_trunk.rs`, `src/cli/new.rs`, `src/cli/archive.rs`, commit `b652f899`/`b1a435ad` | yes |
| Project configuration and SCM branch interfaces | `docs/arc42/03-context-and-scope.md` | Yes | D1, D6 | Batch constraints | `src/config/manifest.rs`, `src/scm.rs`, `src/git.rs`, `src/fossil.rs` | yes |
| Clean-trunk strategic choice and ADR-082 | `docs/arc42/04-solution-strategy.md`, `docs/arc42/adr/ADR-082-clean-trunk-branch-boundary.md` | Yes | D1-D6 | Batch constraints | ADR-082, `docs/arc42/adr/README.md`, commit `9eb50d06` | yes |
| `clean_trunk` module and SCM branch operations | `docs/arc42/05-building-block-view.md` | Yes | D1-D5 | Batch constraints | `src/clean_trunk.rs`, `src/scm.rs`, `src/git.rs`, `src/fossil.rs` | yes |
| Start and archive guard runtime flows | `docs/arc42/06-runtime-view.md` §6.2, §6.7, §6.16 | Yes | D2-D5 | Batch constraints | `src/cli/new.rs`, `src/cli/archive.rs`, delta scenarios | yes |
| 1.2.0 configuration footprint | `docs/arc42/07-deployment-view.md` | Yes | D6 | Batch constraints | `Cargo.toml`, `src/config/addons.rs`, `assets/default-manifest.yaml` | yes |
| Addon row, lock record, and SCM branch seam | `docs/arc42/08-crosscutting-concepts.md` §8.11, §8.18 | Yes | D1, D6 | Batch constraints | `src/config/addons.rs`, `src/config/lock.rs`, `src/scm.rs` | yes |
| ADR-082 in active register and R-184 risk | `docs/arc42/adr/README.md`, `docs/arc42/11-risks-and-technical-debt.md` | Yes | D1-D6 | Batch constraints | ADR file, register row, risk row, commit `9eb50d06` | yes |
| QC-20 branch-boundary quality scenario | `docs/arc42/10-quality-requirements.md` | Yes | D2-D6 | Batch constraints | Delta create/archive/addon scenarios | yes |
| Glossary and internals glossary terms | `docs/glossary.md`, `docs/internals-glossary.md` | Yes | D1-D6 | Batch constraints | Glossary diff in `9eb50d06`; consistent term use in code/specs | yes |
| 01 introduction-and-goals (No in `arc42.md`) | `docs/arc42/01-introduction-and-goals.md` | No with reason | n/a | n/a | No goal or capability change beyond the recorded addon behavior | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content; no ASCII art or pseudo-diagram appears.
- [x] Every Arc42 fact or decision relevant to this change is represented in `design.md` and mapped to `tasks.md`.
- [x] The completed implementation follows those facts and decisions; the evidence names the built files and revisions.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable chapter and change-level assessment.
- [x] No mismatch remains; the documentation adjustment does not change an Arc42 fact.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` defines **Default branch**, **Change branch**, **Clean-trunk
addon**, and **Unarchived change**; `docs/internals-glossary.md` defines the
technical `clean-trunk` addon term. Code symbols (`clean_trunk`, `StartGuard`,
`ArchiveGuard`, `current_branch`, `default_branch`, `branch_exists`,
`create_branch`), specs, design, and docs use the same branch and addon
vocabulary. No competing term is introduced.

Structural impact: the structural overview diagram is unchanged, and the
`Change`/`Project configuration` responsibilities and Change-to-SCM relationship
in `docs/domain-model.md` now name the branch boundary and clean-trunk addon.
No no-op edit was made; the rendered relationships remain traceable.

## Coverage

The implementation preflight ran the change-scoped receipt (`non_e2e` 24/24
and `e2e` 5/5 passed at `317c5974`) and the project coverage command over the
change scope (`./measure-coverage.sh` and `./merge-coverages.sh`, exit 0,
merged line coverage `6564/29975`). Archive measures the merged candidate
before publishing the authoritative receipt. Classification below is from the
receipt, the measured report, and static inspection.

## Coverage gap classification

| Location | Change | Classification | Evidence |
|---|---|---|---|
| `src/clean_trunk.rs` start refusals and branch creation | changed | covered | Delta new-change scenarios for wrong branch, detached HEAD, dirty checkout, active change, pending archive, existing branch, no SCM, disabled addon, and happy path |
| `src/clean_trunk.rs` archive branch guard | changed | covered | Delta archive scenarios for default branch, detached HEAD, other branch, change branch, and disabled addon on Git and Fossil |
| `src/scm.rs`, `src/git.rs`, `src/fossil.rs` branch operations | changed | covered | Git `main`/`master`, Fossil `trunk`, detached HEAD, other-work, existing branch, and disabled-addon scenarios |
| `src/cli/new.rs`, `src/cli/archive.rs` guard calls | changed | covered | Happy-path creation/archive and refusal scenarios; disabled scenarios prove no branch call |
| `src/config/addons.rs`, `src/config/manifest.rs`, `src/skills/render.rs`, manifest/template assets | changed | covered | Init, `--no-addons`, addons-list, partial-block, disable, and config-lock tests |
| Existing unrelated fixture suites | changed | covered | Follow-up fixture opt-out commit `317c5974`; targeted permanent archive, workflow, and prose checks passed |
| `docs/`, README, and arc42 chapters | changed | not executable | Reviewed by the arc42 conformance table and documentation diffs |

No dead code remains, no coverage gap is open, and no gap is classified as hard
to test.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "clean-trunk",
  "status": "passed",
  "head": "317c5974b7656301cee461097d3d0c1cec1e77ac",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 24, "passed": 24, "failed": 0, "skipped": 0 },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 24, "passed": 24, "failed": 0, "skipped": 0 },
    "e2e": { "status": "passed", "total": 5, "passed": 5, "failed": 0, "skipped": 0 }
  }
}
```

## Overlap dispositions

| Scenario A | Scenario B | Decision |
|---|---|---|
| Archive with clean-trunk accepts the change branch | Disabled clean-trunk leaves archive behavior unchanged | variant |

The remaining lint notices are `[SUBST]` structural subset advisories, not
shape matches, so no overlap disposition applies. No delta scenario exceeds the
14-step threshold, so no split-or-keep row applies.

## Scenario commit evidence

All 21 checked scenario tasks record their batch revision and label:
`addon-configuration` (`9eb50d06`), `clean-trunk-start` (`b652f899`), and
`clean-trunk-archive` (`b1a435ad`). Each commit contains production code or
regression tests for its scenarios; the fixture follow-up commit
`317c5974` and the arc42/documentation commit are not claimed as scenario
evidence. The strict-mode proof and all checkboxes are recorded in `tasks.md`.

REVIEW: PASS
