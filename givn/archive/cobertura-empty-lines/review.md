# Review: cobertura-empty-lines

Review kind: self-review
Author: agent
Reviewer context: agent

README-IMPACT: none

## Implementation evidence check

- **Empty step bodies:** 0 empty step bodies found in
  `tests/steps/scenario_coverage_steps.rs`; the new Given steps write fixture
  templates and call the existing fixture regeneration helper, with no empty
  or bare-return body.
- **@e2e tag integrity:** the delta contains two non-@e2e `@givn.added`
  scenarios; no @e2e tag was removed or downgraded.
- **Scenario commit evidence:** `84788ec09faf571e803a66397890b76ee2453b9b`
  contains the parser defaults, empty-class fixture step, and first delta
  scenario; `c7bc8c3ce4e81fc2ebdd523a67a7ad3476aefca9` contains the validation
  guard, aggregate-only fixture step, positive-counter fixture updates, and
  regression coverage. Both are production/test commits.
- **Promised primitives exist:** serde defaults and `Default` derives are on
  `CoberturaPackage`, `CoberturaClasses`, `CoberturaClass.lines`, and
  `CoberturaLines`; `validate` rejects positive valid lines without per-file
  line data; `ScenarioCoverageState.empty_report_classes` and
  `render_report_xml` include the empty-class fixture path; the aggregate-only
  Given writes the counters-only fixture.
- **Strict-mode proof:** recorded in `tasks.md` with the undefined-step probe
  (`GIVN_FEATURES=/tmp/strict-probe cargo test --locked --test features_runner`)
  exiting 1 with `Step doesn't match any function`.
- **E2E verification:** the delta has no `@e2e` scenario. `verify.e2e_command`
  remains `./run-tests.sh --e2e`, invoking `e2e/tests/e2e_runner.rs` and
  `e2e/tests/steps/scenario_coverage_e2e_steps.rs`; no parallel e2e
  implementation exists. The existing @e2e scenario
  "A developer measures coverage for selected scenarios and sees the touched
  files" is unchanged.
- **Test-level isolation:** `./run-tests.sh --non-e2e` excludes `@e2e` and
  `@givn.removed`; `./run-tests.sh --e2e` selects only `@e2e`; both receive the
  same `GIVN_FEATURES` path. Change receipt
  `verification/tasks-verification.json` records 2 scenarios, 0 failed, 0
  skipped at `a6a2b963`; HEAD is documentation-only after that test.
- **Design conformance:** implementation matches `design.md` file layout,
  commands, and technology choices; no substantive deviation.

### Interaction Coverage

| Inventory entry | @e2e scenario title | Driving mechanism | Match |
|---|---|---|---|
| `measure-scenario-coverage`: measure coverage for selected scenarios (`givn/specs/measure-scenario-coverage/usecase.md` §Interactions) | A developer measures coverage for selected scenarios and sees the touched files | Standalone e2e package drives the built `GIVN_BIN` with scripted coverage fixtures and terminal transcript | yes |

## Ise rebuild decision

The change does not rebuild (`guidance.default_rebuild` is false); `design.md`
records no rebuild axes and no `Rebuild finding`. `source:` already covers
`src/**` and `tests/**`; no source entry changes.

## Architecture conformance

The change modifies the existing `src/cobertura.rs` parser in place. No new
module, external adapter, or Component interface is introduced; KISS precedence
applies. The fixture state extension is local to
`tests/steps/scenario_coverage_steps.rs`.

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| All 12 chapters | `docs/arc42/01..12` | No chapter affected; parser tolerance fix in existing module, no architecture/ADR change | `## Architecture Impact`, `## Data Model Changes`, no ADR candidate | Batch `cobertura-empty-lines` | `src/cobertura.rs` serde defaults; no module/boundary change | yes |

ARC42 CONFORMANCE: CLEAN

- [x] `arc42.md` carries all 12 rows with explicit Yes/No and reason.
- [x] Every Yes chapter was inspected; none were marked Yes.
- [x] Implementation matches every No claim.
- [x] No qualified ADR candidate exists; canonical artifacts are parser tests and
      the capability specification.
- [x] No actionable unresolved MADR downside requires a chapter 11 entry.
- [x] First-change arc42 baseline already exists; no chapter creation needed.

## Ubiquitous language conformance

No new domain term was introduced. Cobertura, coverage report, touched file,
covered lines, and line ranges are existing terms in `docs/glossary.md` and
`docs/internals-glossary.md`. `docs/domain-model.md` has no structural change.

## External contract conformance

The Cobertura XML boundary is covered by the fixture writer in
`tests/steps/scenario_coverage_steps.rs` and parser/validator unit tests in
`src/cobertura.rs`. The fixture emits the standard
`coverage`/`packages`/`package`/`classes`/`class`/`lines`/`line` shape with
`filename`, `number`, and `hits`; malformed, missing, and empty reports remain
rejected by the existing permanent scenarios and classic tests; an
aggregate-only report with positive valid lines and no per-file line data is
rejected by the new delta scenario and validator unit test. Positive-counter
fixtures in `tests/steps/` and `e2e/tests/steps/` now carry a per-file class
and line. No external service or protocol adapter is introduced.

## Coverage

No separate pre-archive coverage receipt exists in the change yet; the archive
measurement is authoritative. Static inspection of the changed production path
shows no dead code and no untested input-validation branch beyond the covered
empty-container parsing:

1. **Dead code (YAGNI/KISS):** none; every added default corresponds to a
   Cobertura container element and every field is read by the existing parser.
2. **Missing test coverage:** none. The delta scenarios cover the observable
   CLI report and aggregate-only refusal;
   `parse_tolerates_empty_line_and_class_containers` covers the empty
   `<lines>`, `<classes>`, and `<packages>` parser paths;
   `validate_rejects_aggregate_only_report_without_file_line_data` covers the
   validator guard; existing malformed/empty/missing scenarios protect refusal
   behavior.
3. **Legitimately hard to test:** none.

The classic unit test is justified because it isolates three container shapes
in one parser call and verifies the exact `file_lines` and `file_line_hits`
maps; the CLI scenario cannot independently isolate all three shapes without
separate projects.

## E2e coverage

The change adds no new interaction and no @e2e scenario. The existing
`measure-scenario-coverage` @e2e scenario remains the single normalized user
action. The opposite browser classification does not hold: the interface is
CLI text output and a Cobertura XML file input, with no rendered page.

## Deferrals

None. The aggregate-only validation hardening is part of this change.

## Use-case and Persona conformance

`givn/specs/measure-scenario-coverage/usecase.md` preserves its goal,
guarantees, rules, typed relationships, and one interaction inventory row. No
confirmed Persona exists and none is invented; the developer actor remains an
interaction role.

## Visual review

Not applicable. `design.md` records `Visual change: none` with a reason; the
change has no rendered interface and no visual evidence is required.

## Sign-off

- [x] Implementation evidence check clean.
- [x] Scenario execution evidence recorded per scope in the change
      verification receipt.
- [x] Every coverage gap classified in one of the three buckets.
- [x] No `@wip` tags remain in the delta spec.
- [x] Delta spec contains no implementation-layer detail.
- [x] Local run command and run declaration pass; no multi-service stack.
- [x] Exact `verify.e2e_command` files identified; no parallel e2e
      implementation.
- [x] Interaction coverage verified.
- [x] Design.md's `## Internal Primitives` accurately lists the parser and
      fixture additions.
- [x] arc42 slug mapping verified; no Yes chapters need opening.
- [x] No finding is excused with a classification outside the three buckets.

REVIEW: PASS
