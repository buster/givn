# Review: surface-unfinished-transition

Review kind: self-review
Author: opencode
Reviewer context: opencode

## Preflight evidence

- `givn check tasks --change surface-unfinished-transition` passed at `dddec358b8167164982ce0fa550953e4151239c6` with a fresh receipt: `non_e2e` 6/6 passed, `e2e` 2/2 passed, zero failed, zero skipped.
- `./measure-coverage.sh` and `./merge-coverages.sh` exited 0; both source reports and the merged Cobertura output were produced.
- `givn lint --change surface-unfinished-transition`: clean, no overlap or split findings.
- The task list carries the strict-mode proof with the non-zero unbound-step run; every scenario records a batch revision.

## Implementation evidence check

| Check | Result |
|---|---|
| 0. `@e2e` tag integrity | The delta keeps `@givn.added @e2e` on "Instructions surface an unfinished 1.0 transition"; no scenario lost an `@e2e` tag. |
| 1. Empty or trivial step bodies | 0 empty step bodies found across the two changed step files (`tests/steps/run_upgrade_steps.rs`, `e2e/tests/steps/run_upgrade_steps.rs`); every new step asserts on stdout, exit status, or the JSON shape. |
| 2. Scenario commit evidence | `703232e` contains the helper, both report surfaces, the component bindings, the docs updates, the delta feature, and the use case; `ef98d54` contains the E2E bindings, the tag change, and the transcript. Both are behavior revisions, not tag-only or task-only. |
| 3. Declared components | The design declares no new Component interface; the pure helper and the two report call sites exist in `src/config/manifest.rs`, `src/cli/upgrade.rs`, and `src/cli/instructions.rs`. |
| 4. Strict-mode proof | Present in `tasks.md` with the command and the non-zero output (`5 tests run: 0 passed, 5 failed`, `Step doesn't match any function`). |
| 5. `@e2e` Then assertions | The E2E Then steps assert the real `givn instructions` stdout: the advisory line, every `addons.<key>` name, the removal action, and the testrunner reference. |
| 6. Browser driver | Not applicable; the capability is a CLI text interface and 7. confirms the E2E command runs the real binary. |
| 7. E2E implementation location | `verify.e2e_command` is `./run-tests.sh --e2e`, which builds and hands `GIVN_BIN` to the standalone package `e2e/`; the scenario binds in `e2e/tests/steps/run_upgrade_steps.rs`. No second `@e2e` implementation of this action exists. |
| 8. Canonical E2E policy | One normalized action (request project-state instructions) with one `@e2e` outline; the 0 and 2 active-change examples are input variants, not extra actions. |
| 9. Two test levels and receipt | `verify.command` is `./run-tests.sh --non-e2e` (tags `not @e2e and not @givn.removed`); `verify.e2e_command` is `./run-tests.sh --e2e` (tags `@e2e`); both receive the same `GIVN_FEATURES` path. The receipt records both levels with zero failed and zero skipped. |
| 10. Design match | Commands, file layout, and framework match `design.md`. The one small adjustment, reusing the generic `the consumer runs ...` / `the user invokes ...` steps instead of duplicating them, is recorded in `design.md` (commit `1f26c5a`). |
| 11. Interaction coverage | See the table below; the matrix has one row per inventory entry and the E2E bindings use the promised CLI driver. |

### Interaction coverage cross-reference

| Inventory entry | Matrix row | `@e2e` scenario | Driving mechanism in the step file |
|---|---|---|---|
| run a managed upgrade | present | A clean project without migration requirements receives one managed upgrade commit | compiled `givn upgrade` in a temporary project root |
| invoke a retired engine command | present | A consumer invoking a retired engine command is told it does not exist | compiled `givn spec index` refusal |
| invoke the retired history rewrite command | present | A consumer invoking the retired history rewrite command is told it does not exist | compiled `givn rewrite-history` refusal |
| archive a maintenance migration | present | A completed maintenance migration can be archived without a product specification | compiled `givn archive --change <id>` |
| request project-state instructions with an unfinished 1.0 transition | present | Instructions surface an unfinished 1.0 transition | compiled `givn instructions` in a temporary project root |

## Architecture conformance

The change adds one pure configuration-reading helper and two report call sites. Responsibilities stay cohesive, dependencies point from the CLI reports into the configuration module, and no consumer imports another component's implementation. There are no external adapters. No dead code was found: the helper is used by both surfaces and covered by three unit tests.

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| Configured built-in-core keys are reported at upgrade time and in the no-change instructions report; detection never uses the version marker | `docs/arc42/08-crosscutting-concepts.md` §8.10 | Chapter 8 Yes; the section gains the report, the advisory, and the marker rule | "Report contract" and D2/D3 | Scenario batch `transition-reporting`; scenario `An upgrade without built-in-core keys adds no transition report` | `src/cli/upgrade.rs`, `src/cli/instructions.rs`, `src/config/manifest.rs`; delta scenarios | Yes |
| No other chapter gains an architecture fact | `arc42.md` rows 1-7, 9-12 | No, with reasons | No new boundary, flow, deployment, or term | No matching tasks | No changed chapter files beyond 8 | Yes |

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`built-in-core key`, `runner contract`, and `manual 1.0 transition` are descriptive CLI wording, not domain terms; `docs/glossary.md` stays unchanged and its existing `Managed upgrade` vocabulary is used consistently. `docs/domain-model.md` needs no edit because the change alters no bounded context, aggregate, external system, or relationship; the design recorded the no-op assessment and review confirms it.

## Coverage classification

| Bucket | Result |
|---|---|
| Dead code | None. The helper serves both call sites and has unit coverage. |
| Missing test coverage | None found. The upgrade report, absence, marker-only, repeated-upgrade, silent-instructions, JSON-shape, and E2E advisory behaviors each have a delta scenario; the helper has present/absent/malformed unit tests. |
| Legitimately hard to test | None. The limitation that an arbitrary runner script cannot be inspected is documented behavior, not an untested code path. |

Branch instrumentation was not removed; the coverage run used the project's existing scripts.

## E2E coverage

The capability is a CLI text interface. The opposite classification fails: nothing renders HTML, CSS, or JavaScript. The single inventory action runs the compiled binary in a temporary project root and asserts its stdout, with one transcript committed at `givn/changes/surface-unfinished-transition/evidence/visual/instructions-surface-an-unfinished-1-0-transition/transcript.txt`. No HTTP or in-process substitute is used.

## Use-case and Persona conformance

The implementation preserves `upgrade-a-project`'s goal, rules, capability ownership, and interaction inventory; the use-case rules now state the report and the marker rule. The scope rejection criteria do not apply: the goal and guarantee remain single outcomes, the primary actor and trigger are unchanged, extensions keep their step references, and the capability stays goal-shaped (`apply-a-managed-upgrade`).

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Runs both commands and reads the report and advisory. | Transcript and CLI scenarios assert the exact text. |
| `givn-maintainer--owner` | Owns the manual-transition contract. | D1 records warn-and-continue; the runner line points at the canonical testrunner instruction. |

PERSONAS: developer--primary-user

## Visual review

Interface: terminal. The committed transcript records the real `givn instructions` run with exit code 0, the advisory naming all three built-in-core keys and the removal action, and the testrunner reference. The text is readable, names no internal identifier in user-facing prose, and duplicates no content. The review saw the single declared evidence kind; no UI states apply to a text report.

VISUAL-REVIEW: PASS

## Deterministic gate classifications

`givn lint --change surface-unfinished-transition` reports no shape-match, subset, or long-scenario findings, so there are no overlap dispositions and no split-or-keep decisions to record.

## README impact decision

README-IMPACT: none

The README does not describe the output of `givn upgrade` or `givn instructions`; the command contract is updated in `docs/reference.md` and `docs/migrations/README.md`, which are the durable home for these reports. No README section was misdescribed by this change.

## Findings

None. The implementation matches the reviewed design; the only adjustment (shared invocation steps) was recorded in `design.md` before this review.

REVIEW: PASS
