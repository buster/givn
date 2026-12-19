# Review: {{CHANGE_ID}}

Review kind: self-review
Author: <author id>
Reviewer context: <reviewer id>

## Implementation Evidence Check (do this first)

**Step definition scan** — every step definition file checked for empty/no-op
bodies (`{}`, bare `pass`, bare `return`, no assertion reference):

```
<!-- paste grep/scan command and result, e.g.
"0 empty step bodies found across N step definition files"
or list each finding with file:line -->
```

**Commit cross-check** — every checked-off `[x]` task in tasks.md has a
matching commit that touches production source (not just spec/stub files):

| Scenario | Commit hash | Touches production code? |
|---|---|---|
| | | |

**Promised-architecture cross-check** — every component design.md said would
be created actually exists:

| Component (from design.md) | Exists in tree? | Path |
|---|---|---|
| | | |

**Strict-mode proof** — confirmed present and passing in tasks.md setup task:

```
<!-- paste reference to the proof-of-strictness evidence in tasks.md, or
re-run it now and paste the output -->
```

**Downgraded e2e scenario scan** — every `@e2e` scenario's Then steps
checked for a primary assertion on the observable output, return value,
acknowledgement, or visible state of the interface named in design.md, not
repository-only; for a browser-UI capability, the step definitions checked
for actually driving the browser (click/type/navigate), not an HTTP request or
in-page `fetch()`:

| @e2e Scenario | Real-interface assertion present? | Driven via real browser (if UI)? | Downgraded? |
|---|---|---|---|
| | | | |

**E2E test-level check** — two related checks. First, each capability has one
`@e2e` scenario per distinct happy-path action, not one per variant/error case:

| Capability | @e2e scenario count | Distinct actions? | Over-produced? |
|---|---|---|---|
| | | | |

Second, `verify.command` and `verify.e2e_command` read literally from
`givn/commands.yaml`; the `non_e2e` command must exclude `@e2e` and the E2E
command must select only `@e2e`; both receive the same `GIVN_FEATURES` path.
Equal counts or command strings do not invalidate honestly isolated test levels.
Record the evidence from the change verification receipt
(`givn/changes/<change-id>/verification/tasks-verification.json`):

| `verify.command` value | `verify.e2e_command` value | `non_e2e` test-level evidence | `e2e` test-level evidence | Zero failed or skipped? |
|---|---|---|---|---|
| | | | | |

**Duplicate-implementation check** — the exact file(s) `verify.e2e_command`
invokes, and confirmation the tree (including untracked files, via `git
status`) was searched for any other/parallel e2e implementation of the same
capability that might be stronger than the one being reviewed:

| Capability | File(s) verify.e2e_command invokes | Other implementation found? (incl. untracked) | Stronger one used instead? |
|---|---|---|---|
| | | | |

**Local environment check** — the local run command (design.md's Local
Runnability section) starts the full stack, including digital twins,
cleanly:

```
<!-- paste local-run command + confirmation of clean startup -->
```

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | | |
| Capability ownership and typed relationships preserved | | |
| Confirmed Persona-relevant outcomes preserved | | |
| Actors remain distinct from Persona biographies | | |
| Migration ledger and coverage evidence complete, if applicable | | |

Record the Persona review as a real `PERSONAS:` line outside any code fence.
A visual design contract for a rendered interface needs at least one confirmed Persona;
`Interface: none` is exempt from the `PERSONAS:` gate:

```
PERSONAS: <confirmed persona id>
```

A change with visible user or CLI text output names relevant Personas when they
inform the design, without an artificial `PERSONAS:` entry for `Interface: none`.
When no persona is confirmed, record the reason instead:

```
PERSONAS: none — <reason>
```

## Deferred mandatory checks

A mandatory check may be deferred only after an operator question. Record the
pair as real lines outside any code fence; a `DEFERRAL:` without a matching
`OPERATOR-DECISION:` fails the review. Omit both lines when nothing is
deferred.

```
DEFERRAL: <mandatory check>
OPERATOR-DECISION: <the operator's recorded decision>
```

**Design.md conformance check** — implementation's actual commands, file
layout, and framework/driver choices diffed against what design.md
explicitly named. A small technical adjustment (unchanged behavior, external
contracts, and component interfaces) is valid when design.md records it; a
substantive deviation implemented without first updating design.md and
re-running design-review is a finding, not an acceptable shortcut:

| Decision (from design.md) | design.md says | Actually built | Matches? | If not: recorded in design.md? | Substantive: design-review re-run? |
|---|---|---|---|---|---|
| | | | | | |

**Interaction coverage verification** — spec's User Interaction Inventory
cross-referenced against design's Interaction Coverage Matrix, `.feature`
file, and step definitions. Every inventory entry must have a matrix row,
a matching `@e2e` scenario, and step definitions that use the promised
driving mechanism:

| Inventory entry | Matrix row exists? | @e2e scenario exists? (title) | Promised driving mechanism | Actual driving mechanism (from step defs) | Match? |
|---|---|---|---|---|---|
| | | | | | |

## Visual Review

N/A when the change's design declares no visual interface. Otherwise record
the contract, the evidence completeness, the baseline, and the persona lens
findings here.

For a declared `web` or `tui` project, evidence lives under
`evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png` and
the generated `visual-diff.md` lists every new, changed, and removed
reference. Screen references are PNG images only; SVG is refused. For `tui`,
tokens pair `cells` (for example `80x24`) with `pixels` (for example
`800x480`); review validates each PNG against the declared `pixels`, not the
cell count. The visual feature is controlled by `user-interfaces`: `web` and
`tui` enable it, `none` disables it with no screenshots, visual evidence, or
visual gates, and `cli` keeps terminal transcript evidence. With `web` or
`tui`, visual evidence is reviewed by default. The frozen `visual-approval`
policy decides whether the human decision is required: it defaults to
`optional`, so no receipt is required; when `required`, run
`givn visual request --change <id>`, show `visual-diff.md` with its embedded
before and after screenshots, ask the human, and record the answer with
`givn visual approve --change <id>` or `givn visual reject --change <id>`.
The `Visual approval receipt` records the decision, digest, request id,
timestamp, `approval_channel` (`agent-mediated` by default; `tty` only from an
interactive terminal command), and optional note. When the policy is
`optional` or absent, no Visual approval receipt is required. Review records
`VISUAL-REVIEW: PASS` after checking evidence, image headers and dimensions,
the diff report, a confirmed Persona, and the required receipt.

| @e2e Scenario | Screen | Screen capture size | Evidence file | Present and non-empty? |
|---|---|---|---|---|
| | | | | |

| confirmed persona | Goal | Finding | Persona review |
|---|---|---|---|
| | | | |

**Baseline:** every control labeled, no internal identifier visible, a real
page title and heading, no duplicated visible content, a designed error state,
the configured language, reduced-motion honored.

VISUAL-REVIEW: PASS <!-- or VISUAL-REVIEW: UNVERIFIED until a human signs off -->

## Retirements

For every capability retired by this change (a delta tagged
`@givn.retired`), one line naming it and why:

RETIRE: <capability-id> — <reason>

N/A if this change retires nothing.

## Arc42 implementation conformance

**N/A when the arc42 addon is disabled.** When `addons.arc42` is enabled, this
is a mandatory comparison of the durable `docs/arc42/` chapters and the
change-level `arc42.md` assessment against `design.md`, `tasks.md`, and the
completed implementation. This is a fresh implementation review, not a copy
of the design-review table.

First read `arc42.md`'s full 12-row assessment once and confirm every row has
an explicit Yes/No and a reason. Derive the architecture facts from the
completed change; do not re-derive a second 12-row table. Then open only the
chapters marked affected and compare the change-level claims against them.
Record concrete evidence in the table. This block compares Arc42 design tasks and the
completed implementation against available evidence, and records
evidence and material mismatches:

| Arc42 chapter or architectural fact | Durable-doc source | `arc42.md` claim | `design.md` treatment | `tasks.md` treatment | Completed implementation evidence | Match? / finding |
|---|---|---|---|---|---|---|
| | | | | | | |

- [ ] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [ ] Every chapter marked affected was opened once and checked for stale,
      contradictory, or placeholder content.
- [ ] Every Arc42 fact or architecture decision relevant to this change is
      represented in `design.md` and mapped to one or more tasks in `tasks.md`.
- [ ] The completed implementation follows those facts and decisions; evidence
      names the built file, command, test, or observable result.
- [ ] Architecture changes discovered in the completed implementation are
      recorded in the durable Arc42 chapter and the change-level assessment.
- [ ] No mismatch remains. A mismatch was fixed in the affected documentation,
      design, tasks, or implementation and this comparison was repeated; a
      design change also triggered design-review again.

ARC42 CONFORMANCE: CLEAN / FINDINGS

**Result:** CLEAN / FINDINGS (if findings, list remediation taken — reopened
tasks, re-run RED/GREEN/REFACTOR/COMMIT, real-interface obstacle fixed per
design.md, or design.md corrected + design-review re-run — before
continuing this review).

---

## Coverage

Coverage is measured once by the archive against the committed candidate and
recorded in the verification receipt. Review does not run an instrumented
pass; classify gaps from the most recent measured evidence plus static
inspection, and say explicitly when no measured evidence exists yet.

**Coverage result:** <!-- paste line/branch percentages from the merged report recorded in givn/archive/<id>/verification.json and README, or state explicitly that no receipt exists yet. -->

```
<!-- paste the coverage summary from the archive receipt or the last
     published merged report. The archive receipt is the durable measured
     result; review classification uses it rather than re-running the suite. -->
```

## Coverage gap classification

Every uncovered region must be classified as exactly one of:
1. **Dead code** (YAGNI/KISS) → delete it.
2. **Missing test coverage** → fix step definitions, or add a scenario and run RED/GREEN/REFACTOR.
3. **Legitimately hard to test** — rare; requires concrete technical justification.

These three buckets are exhaustive — **no fourth bucket**. Do not excuse a
gap with invented language such as "acceptable for this iteration scope,"
"sufficient for current scope," or "future scope" — a missing or downgraded
`@e2e` scenario is always bucket 2 (missing test coverage).

Coverage is **complete** when every gap is classified and resolved.
There is no minimum percentage; a high number is a side effect, not the target.

| Location | Lines | Classification | Action taken |
|---|---|---|---|
| | | | |

---

## Scenario execution evidence

Review does not re-run the suite. Record the change verification receipt for
this change:

```
<!-- paste the per-test-level status and counts from
     givn/changes/<change-id>/verification/tasks-verification.json, or state
     "missing receipt". Never paste a fresh manual full-suite run here:
     `givn check tasks` is the change-scoped execution authority. -->
```

**Receipt status:** passed / not applicable / missing

## Overlap dispositions

For every shape-match finding involving this change's delta, one row.
Decision must be one of: `duplicate`, `variant`, `boundary`.

| Scenario A | Scenario B | Decision |
|---|---|---|
| | | |

## Split-or-keep

For every scenario longer than the lint threshold, one row: `split` or `keep`.

| Scenario | Decision |
|---|---|
| | |

## Sign-off

- [ ] Implementation evidence check: CLEAN (0 empty step bodies, all commits verified,
      all promised components exist, no downgraded e2e scenarios, no e2e
      scenario driven via HTTP/fetch() in place of real browser interaction,
      no over-produced e2e coverage).
- [ ] Scenario execution evidence recorded per scope in the change
      verification receipt (review does not run the suite).
- [ ] Every coverage gap is classified and resolved (or justified) from the
      most recent measured evidence plus static inspection.
- [ ] No `@wip` tags remain in the delta spec.
- [ ] The delta spec contains no implementation-layer detail.
- [ ] Local run command starts the full stack, including digital twins,
      cleanly.
- [ ] The exact file(s) `verify.e2e_command` invokes were identified, and
      the tree (including untracked files) was searched for a parallel e2e
      implementation before accepting a weaker one.
- [ ] The `non_e2e` command excludes `@e2e` and the `e2e` command selects only
      `@e2e`; both receive the same `GIVN_FEATURES` path. Equal counts or
      command strings are acceptable with that honest isolation, and both
      executions report zero failures and skips.
- [ ] Implementation (commands, file layout, framework/driver) matches
      design.md as reviewed; a small technical adjustment is recorded in
      design.md, and a substantive deviation went through a design.md update
      + design-review re-run, not a silent shortcut.
- [ ] Interaction coverage verified: every spec inventory entry maps to a
      design matrix row, an existing `@e2e` scenario, and step definitions
      using the promised driving mechanism — no mismatches.
- [ ] Design.md's `## Internal Primitives` section accurately lists every
      internal data structure and abstraction this change introduces; no
      production-code struct/fn/enum that the step definitions rely on is
      omitted (or the section states "none" if the change has no new
      primitives).
- [ ] arc42 slug-mapping verified: every arc42 chapter slug in arc42.md
      was mapped to a real `docs/arc42/<slug>.md` file.
- [ ] No finding anywhere in this report is excused with a classification
      outside the three buckets (no "acceptable for now," "future scope,"
      "sufficient for current scope," or similar invented exception).

**REVIEW: PASS** <!-- change to FAIL if any sign-off item is unchecked -->
