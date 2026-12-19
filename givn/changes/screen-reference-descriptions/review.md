# Review: screen-reference-descriptions

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Revision and preflight

- HEAD at review: `a1f3054289360d61d88c526f8819c58111de02e8`.
- Receipt (tested head): `a1f3054289360d61d88c526f8819c58111de02e8`, status
  passed. The delta `non_e2e` result is 2 total, 2 passed, 0 failed, 0 skipped.
  The delta adds no `@e2e` scenario, so the delta `e2e` level is not
  applicable. Full retained run: `./run-tests.sh --non-e2e` 1459 passed, 130
  skipped (the nextest `@e2e` exclusion); `./run-tests.sh --e2e` was run with
  the coverage pass and passed 136 scenarios and 961 steps.
- Strict mode re-proved on this tree: an undefined-step probe exits 101 with
  `Step doesn't match any function`; `tests/features_runner.rs` calls
  `.fail_on_skipped()`. The probe was removed.
- Coverage: `./measure-coverage.sh` plus `./merge-coverages.sh` produced
  `coverage/cobertura-coverage.xml` on this tree: line coverage 86.63%
  (25637/29592), branch coverage n/a (0/0); `src/visual/screens.rs` line
  coverage 94.01% (314/334).
- `givn check tasks --change screen-reference-descriptions` exits 0 and writes
  the 2/2 passed delta receipt; `givn lint` checks the repository screen
  description cleanly and `givn lint --change screen-reference-descriptions`
  reports one file clean.

## Implementation Evidence Check

**Step definition scan.** 178 step files scanned under `tests/steps/**` and
`e2e/tests/steps/**`. 0 new empty or no-op step bodies: the new Given in
`tests/steps/screen_descriptions_steps.rs` writes a fixture, and the changed
support builders emit concrete Markdown reference lines. Existing shared
bindings in `tests/steps/mod.rs` and `tests/steps/user_interface_declaration_steps.rs`
are reused for the guidance scenario.

**Commit cross-check.** Both delta scenarios share one behavior batch commit.
`966a15c9519108d501689b86f67db87e70e291cb` contains `src/visual/screens.rs`,
the regular and e2e support builders, the new Given step, the guidance asset,
durable docs, Givn's own Screen description, and all change artifacts.
`a1f3054289360d61d88c526f8819c58111de02e8` records the task revision.

| Scenario | Commit | Evidence |
|---|---|---|
| A screen reference without a visible description is refused | `966a15c9` | `ScreenReferenceEntry::described`, `references_section_entries`, visible-text parser and finding in `src/visual/screens.rs`; no-description fixture and delta scenario |
| Design guidance requires a short description for each screen reference | `966a15c9` | `assets/instructions/design.md` same-line visible-description rule; delta guidance scenario |

**Promised architecture.** The design declares no Component and no Component
interface under KISS precedence. The promised change exists inside
`src/visual/screens.rs`; it adds no module, dependency, or adapter.

**Strict-mode proof.** Recorded in `tasks.md` Setup and re-run on this tree; the
probe exits 101 with `Step doesn't match any function`.

**E2E integrity.** The delta declares no `@e2e` scenario and removes no
`@e2e` tag. No scenario was downgraded.

**E2E implementation read.** The touched inventory action keeps its permanent
`@e2e` scenario `Consumer validates the screen description and embedded
references` in `givn/specs/describe-screens/screen-descriptions.feature:5`.
It runs `givn lint` through the shared CLI step and asserts exit 0 plus no
visual-contract stderr finding on the real stdout/stderr boundary. No second
implementation exists in the tree.

**Exact e2e files.** `verify.e2e_command` is `./run-tests.sh --e2e`; it builds
the product and runs the standalone `e2e/` package through
`e2e/tests/e2e_runner.rs` with the step modules under `e2e/tests/steps/**`.

**Test levels.** `verify.command` is `./run-tests.sh --non-e2e` with tag filter
`not @e2e and not @givn.removed`; `verify.e2e_command` runs only the standalone
`e2e/` package with the `@e2e` filter. Both receive the same `GIVN_FEATURES`
path. The change receipt records `non_e2e` 2/2 passed and `e2e` not applicable
for the delta; the full retained runs cover the permanent non-e2e corpus and
all 136 e2e scenarios.

**Effort shortcuts.** None found. The parser and validation stay in the single
screen-description module; no test level was weakened and no dead code was
left. The parser accepts a description before or after the image on the same
line and refuses only a bare image line.

**Design match.** The implementation matches `design.md`: `ScreenDescription`
stores `ScreenReferenceEntry { target, described }`, validation names the
screen and reference when `described` is false, all regular and e2e fixtures
emit described lines, and guidance and durable docs state the same-line
visible-description rule with the setup-screen example. Givn's own
`docs/design/screens/development-report.md` uses descriptions. No substantive
or structural deviation exists.

**Interaction coverage verification.** The owning use case
(`givn/specs/describe-screens/usecase.md`) declares two interactions. This
change touches one normalized action; the design matrix has one row for it and
no extra rows.

| Inventory entry | Matrix row | `@e2e` scenario | Real interface | Promised driving mechanism | Actual driving mechanism | Match |
|---|---|---|---|---|---|---|
| `describe-screens` / `screen-descriptions`: validate the screen description and embedded references | yes | Consumer validates the screen description and embedded references (`givn/specs/describe-screens/screen-descriptions.feature:5`) | CLI | `e2e/tests/e2e_runner.rs` runs `givn lint` through `GIVN_BIN` | `e2e/tests/steps/mod.rs` executes the parsed command; `then` steps assert exit 0 and no visual-contract finding on real stderr | yes |

The new refusal and guidance scenarios are validation and guidance variants of
the same capability; no new E2E scenario is added.

## Architecture conformance

The change keeps one cohesive responsibility: `src/visual/screens.rs` validates
the durable Screen description. Its parser now derives a description flag per
image line and the existing validation pass emits a finding for an undescribed
canonical reference; no boundary, adapter, dependency direction, or Component
interface changes. Confirmed Personas remain review lenses; no biography enters
Gherkin.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Goal, primary actor, and trigger preserved | `describe-screens` keeps its goal, Developer primary actor, and visual-contract trigger | yes |
| Capabilities and typed relationships preserved | `screen-descriptions` stays the owner; `Includes: none`, `Extends: none` | yes |
| Guarantees and rules preserved or extended as proposed | The delta adds the visible-description rule and refusal; tokens, paths, orphans, and rendering cannot drift | yes |
| Capability placement | The delta stays under `givn/changes/screen-reference-descriptions/specs/describe-screens/` | yes |
| Confirmed Persona-relevant outcomes preserved | See the Persona table | yes |
| Migration ledger | No migration is involved | n/a |

No use-case scope rejection criterion holds: one verb in the goal, named
primary actor, goal-shaped capability, observation stays observation, rules
do not add a success outcome, preconditions are consistent, and no mechanism
word or component-shaped name was introduced.

| Confirmed Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Writes screen descriptions and sees which reference lacks visible description text | Delta refusal and guidance scenarios |
| `external-contributor--open-source-consumer` | Reads the Markdown and can tell which screen state an image shows | Visible-description rule and updated Givn screen description |
| `givn-maintainer--owner` | Maintains parser, guidance, and durable constraint text | D1-D3 and arc42 updates |

No rendered screen exists, so no `PERSONAS:` review entry is added.

## Ise rebuild decision

No rebuild: `givn/ise.yaml` resolves `guidance.default_rebuild: false`, and the
change records no rebuild decision, no rebuild axes, and no clean/check
evidence. `src/visual/screens.rs` is already under `source: src/**`; no path
was added or moved, and no `keep:` or `e2e:` entry was removed or overlapped.

## Visual Review

`design.md` records `Visual change: none` with reason "screen-description
validation, guidance, and documentation only; no rendered screen changes". No
screen, state, or canonical reference changes; the project policy is `optional`
and no visual approval receipt is required. The opposite classification (Web
UI) does not hold: the change adds Markdown validation and guidance, with no
HTML, CSS, or JavaScript and no browser surface.

VISUAL-REVIEW: NOT APPLICABLE

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| 02 architecture-constraints: TC-57 requires visible descriptions on reference lines and refuses a bare image line | `docs/arc42/02-architecture-constraints.md:74` | Yes | D1, D2, D3 | Batch constraints | `src/visual/screens.rs`; commit `966a15c9` | yes |
| 06 runtime-view: lint row includes reference descriptions | `docs/arc42/06-runtime-view.md:488` | Yes | D2, D3 | Batch constraints | `src/visual/screens.rs`; commit `966a15c9` | yes |
| 08 crosscutting-concepts: screen description embeds described references and refuses bare image lines | `docs/arc42/08-crosscutting-concepts.md:357-366` | Yes | D1-D3 | Batch constraints | `src/visual/screens.rs`; guidance and docs diff | yes |
| 12 glossary: `Screen description` includes visible descriptions of depicted states | `docs/glossary.md:50` | Yes | D1, D3 | Batch constraints | `docs/glossary.md` diff in `966a15c9` | yes |
| 01, 03, 04, 05, 07, 09, 10, 11 | remaining chapters | No, each with a reason in `arc42.md` | n/a | n/a | No goal, context, strategy, building-block, deployment, ADR, quality, or risk fact changes | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content; no ASCII art or pseudo-diagram appears.
- [x] Every Arc42 fact or decision relevant to this change is represented in `design.md` and mapped to `tasks.md`.
- [x] The completed implementation follows those facts and decisions; the evidence names the built files and revisions.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable chapters and change-level assessment.
- [x] No mismatch remains.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` already holds `Screen`, `Screen description`, `Screen
reference`, `Screen state`, and `References`. The `Screen description`
definition now states that its canonical references carry a short visible
description of each depicted screen state; no new term is invented and the
proposal, design, specs, code, and docs use the same vocabulary.

Structural impact: none. The change extends validation of the existing Screen
description document; it adds no context, aggregate, external system, or
relationship, so `docs/domain-model.md` needs no edit.

## Coverage

The implementation preflight ran `./measure-coverage.sh` and
`./merge-coverages.sh` on this tree (with `NEXTEST_RETRIES=3` configured for
the run). The merged `coverage/cobertura-coverage.xml` reports line coverage
86.63% (25637/29592) and branch coverage n/a (0/0); `src/visual/screens.rs`
reports 94.01% line coverage (314/334). Classification is from that report,
the verification receipt, and static inspection; archive measures again
against the committed candidate.

## Coverage gap classification

| Location | Change | Classification | Evidence |
|---|---|---|---|
| `src/visual/screens.rs` `references_section_entries`, `markdown_image_targets`, `line_has_visible_description` | changed | covered | Delta refusal scenario and all valid fixture scenarios with described references |
| `src/visual/screens.rs` `ScreenDescriptions::validate` reference-description finding | changed | covered | Delta refusal scenario names the canonical path and visible description |
| `src/visual/screens.rs` existing shape, size, orphan, and cross-screen checks | unchanged | covered | Full non-e2e suite 1459 passed and e2e 136 scenarios |
| `assets/instructions/design.md` and durable docs/screen description | changed | not executable | Guidance scenario and arc42 conformance review |
| Shared regular and e2e fixture builders | changed | covered | Delta green and full e2e run |

No dead code remains, no coverage gap is open, and no gap is classified as hard
to test.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "screen-reference-descriptions",
  "status": "passed",
  "head": "a1f3054289360d61d88c526f8819c58111de02e8",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 2, "passed": 2, "failed": 0, "skipped": 0 },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 2, "passed": 2, "failed": 0, "skipped": 0 },
    "e2e": { "status": "not_applicable", "total": 0, "passed": 0, "failed": 0, "skipped": 0 }
  }
}
```

Full retained runs: `./run-tests.sh --non-e2e` = 1459 tests run, 1459 passed,
130 skipped (the nextest `@e2e` exclusion); `./run-tests.sh --e2e` = 136
scenarios and 961 steps passed.

## Overlap dispositions

For every non-contradiction shape-match finding involving this change's delta,
one row. Cross-capability permanent pairs are boundaries with different rules.
No delta-to-delta shape match exists.

| Scenario A | Scenario B | Decision |
|---|---|---|
| The proposal guidance requires a release note | Design guidance requires a short description for each screen reference | boundary |
| A declared tui change naming a mismatched interface is refused | A screen reference without a visible description is refused | boundary |
| A declared project refuses a legacy Visual Design Contract field | A screen reference without a visible description is refused | boundary |
| Change-scoped lint refuses a legacy field in a declared project | A screen reference without a visible description is refused | boundary |
| A declared project refuses the legacy Interface terminal form | A screen reference without a visible description is refused | boundary |
| An undeclared project is refused by the design check | A screen reference without a visible description is refused | boundary |
| Project lint refuses an undeclared project even when a change carries a frozen declaration | A screen reference without a visible description is refused | boundary |
| A visual reference step with a malformed path is refused | A screen reference without a visible description is refused | boundary |
| An affected screen state without a visual reference step is refused | A screen reference without a visible description is refused | boundary |
| A visual reference step naming a screen state absent from the design is refused | A screen reference without a visible description is refused | boundary |
| A TUI visual reference step naming an SVG path is refused | A screen reference without a visible description is refused | boundary |
| Status json reports declared interfaces with multiple active changes | Design guidance requires a short description for each screen reference | boundary |
| A screen description missing a required section is refused | A screen reference without a visible description is refused | boundary |
| A screen reference using the SVG extension is refused | A screen reference without a visible description is refused | boundary |
| A web token set must declare the default browser viewports | A screen reference without a visible description is refused | boundary |
| A goal-aligned capability ranks above a lexically similar candidate | Design guidance requires a short description for each screen reference | boundary |
| A TUI rebuild refuses fresh evidence at the cell grid pixel count | A screen reference without a visible description is refused | boundary |
| Integrity hook fails on placeholder commit hash | A screen reference without a visible description is refused | boundary |
| Integrity hook fails on missing step-definition file | A screen reference without a visible description is refused | boundary |
| Integrity hook fails on empty step-definition file | A screen reference without a visible description is refused | boundary |
| Integrity hook fails on unedited arc42 chapter | A screen reference without a visible description is refused | boundary |
| Archive refuses a change without a signed design-review | A screen reference without a visible description is refused | boundary |
| A self-review cannot satisfy a recorded independent request | A screen reference without a visible description is refused | boundary |
| Review rejects add-on configuration drift | A screen reference without a visible description is refused | boundary |
| Check design refuses an enforced change without a rebuild decision | A screen reference without a visible description is refused | boundary |
| Check design refuses a target outside the project | A screen reference without a visible description is refused | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | A screen reference without a visible description is refused | boundary |
| A legacy project cannot record a visual approval decision | A screen reference without a visible description is refused | boundary |
| A declared visual change with missing screen reference evidence is refused | A screen reference without a visible description is refused | boundary |
| A web reference using the SVG extension is refused | A screen reference without a visible description is refused | boundary |
| A required approval policy refuses review with only an agent PASS | A screen reference without a visible description is refused | boundary |
| An undeclared project is refused by the review gate | A screen reference without a visible description is refused | boundary |
| A legacy project is refused by review under a required approval policy | A screen reference without a visible description is refused | boundary |
| A terminal screen reference PNG must match the terminal size | A screen reference without a visible description is refused | boundary |

## Split-or-keep

No delta scenario exceeds the 14-step threshold; the longest has six steps. No
split-or-keep row applies.

## README impact decision

README-IMPACT: none

README describes the declared user-interface workflow but does not state the
Screen-description reference format or validation rule; the detailed contract
is documented in `docs/reference.md`, the served design instruction, and
`docs/design/screens/development-report.md`. No README section needs an edit.

## Sign-off

- [x] Implementation evidence check clean: 0 new empty step bodies, both scenario revisions carry the production change and regression coverage, no Component interface was promised, and the strict-mode proof is recorded.
- [x] Scenario execution evidence is recorded per scope in the change verification receipt and the full retained runs; review did not re-run the suite for sign-off.
- [x] Every coverage gap is classified under the three buckets; no gap remains open.
- [x] No `@wip` tags remain in the delta spec and no implementation detail appears in the spec.
- [x] Canonical E2E policy read; the touched normalized action keeps exactly one `@e2e` scenario and variants stay regular.
- [x] Every `@e2e` scenario has a real-interface assertion; the CLI driver is unchanged; no browser or HTTP substitute applies.
- [x] The exact files `verify.e2e_command` invokes were read and the tree was searched for a second `@e2e` implementation.
- [x] Design match: commands, file layout, and framework match `design.md`; no small adjustments beyond the reviewed plan.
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
