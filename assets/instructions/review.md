# Instruction: review

Completeness-based coverage review. Every uncovered region is deliberately
classified and resolved; there is no percentage threshold.

## Preconditions

- **Tasks must be done.** Warn and confirm when `givn status --change <id>`
  shows unchecked tasks.
- **Never change production code to force a pass.** A failing test is a finding
  to classify or remediate, not an edit made to turn the suite green.

## Review context (mandatory)

Default: review in the current context and record `Review kind: self-review`.
A self-review is not an independent review; do not label it independent.

For a major change, or on user request, review in exactly one fresh context:
one review subagent, one separate reviewer session, or one human reviewer.
One context covers both the design-review and final-review obligations when it
can be reused. The reviewer must not be the author, must not receive the
author's conversation history, and must review only. Do not start planning,
design, design updates, coverage, implementation, or additional review
subagents. When the first context cannot be resumed, use a replacement fresh
context for the remaining obligation and record the replacement context in
`review.md` and `design-review.md`.

A change is major when the change records any of: a public contract, CLI or API
change; persistent data, schema, or migration; security, privacy, or
authorization; concurrency or distributed behavior; an architecture boundary or
external adapter; an irreversible or destructive operation; multiple
capabilities or high blast radius; or an explicit user request for independent
review. If classification is ambiguous, ask one question; do not infer "major"
silently.

The proposal records the requested kind. Design review and review record
`Review kind`, `Author`, and `Reviewer context`; the record is mandatory
whenever a kind is recorded. The gate compares the recorded review kinds, not
the recorded context values. A gate requiring independence
accepts only `Review kind: independent`; gate inference never turns a
self-review into an independent claim. If independence is required but no fresh
context is available, ask the user; do not silently fall back to self-review.

{{#if addons.outline}}
The outline report is advisory evidence for the one recorded review context.
A self-review uses the self context; an independent review uses the one
independent reviewer. Never create a second outline review context, require an
outline verdict, or treat the outline as a gate.
{{/if}}

The review writes only `review.md`; it does not edit production code, tests,
specs, design, tasks, ADRs, glossary, coverage, or README.

## Preflight and closure

The implementing agent runs these mechanical checks and fixes every failure
before the review starts:

- full `verify.command` with a fresh `GIVN_RESULT_FILE` when the delta has
  regular scenarios: `total > 0`, zero failed, zero skipped;
{{#if addons.ise}}
- for an adopted rebuild, the executed count also equals the declared component
  units;
{{/if}}
- full `verify.e2e_command` with a fresh `GIVN_RESULT_FILE` when the delta has
  `@e2e` scenarios and the command is configured: the declared `@e2e` units,
  zero failed, zero skipped;
- the project coverage command with branch instrumentation when
  `addons.coverage` is enabled;
- `givn check review --change <id>`, dead code and dead Component interface
  members, receipt freshness, canonical proposal and use-case format, and
  README badges or other generated evidence.

Never start the review on a tree that fails a mechanical check. The review
finds semantic problems, not deterministic work the implementer can verify.

A declared test level with no executed result is a critical finding, not a
follow-up or an acceptable known limit. This covers the `@e2e` test level when
its scenarios exist.
{{#if addons.ise}}
For an adopted rebuild, it also covers the retained component corpus when a
rebuilt source root owns its step definitions or fakes.
{{/if}}
`REVIEW: PASS` is invalid while such a level is missing.

After review, fix and verify every finding. One targeted closure checks the
recorded findings and material regressions introduced by their fixes; it is not another open-ended audit and does not require a redundant full-suite run.
Critical defects remain repairable blockers. Minor naming, style polish, and
unrelated findings go to the existing backlog or a separate follow-up batch. A
new non-critical finding goes to the next change.
{{#if addons.ise}}
A new critical finding invalidates the rebuild result rather than extending the
loop.
{{/if}}

## Implementation evidence check (mandatory, before any other artifact)

Every task can be checked and the runner green while steps are empty/no-op
stubs. Run these checks before trusting any other artifact:

0. **Verify `@e2e` tag integrity.** Grep every delta `.feature` file in
   `givn/changes/<change-id>/specs/`. A scenario changed from including `@e2e`
   to excluding it is an implementation-evidence finding: coverage was planned
   and removed to bypass the `e2e` test level. Restore the tag and configure
   `verify.e2e_command`. `givn check review` and `givn lint` also detect tag
   removal through the tasks.md cross-reference.
1. Grep every step definition file for empty or trivial bodies: `{}`,
   `() {}`, whitespace-only, bare `pass`/`return`, or no reference to an
   assertion library, mock, HTTP client, or domain object. Any match is a
   fabricated step.
2. Cross-check every checked scenario's `COMMIT:` revision. It must contain the
   scenario's implementation or regression test; a comment-only, whitespace-only,
   tag-only, task-only, feature-only, or transcript-only change is not evidence.
   A shared revision is allowed when the `COMMIT:` line names `Batch: <name>`.
   A normal change must not use `CHARACTERIZATION` to avoid tests; that marker
   is reserved for reverse-engineering. For high-risk rules (identity, omitted
   alternative, boundary, lifetime limit, precedence), the reviewer may ask for
   a discrimination proof: mutate the production behavior and confirm the test
   fails. A prior run's violation is not a compliance argument.

   | Evidence | Verdict |
   |---|---|
   | commit contains only `# Scenario: ...` in production | not evidence |
   | commit removes only `@wip` | not evidence |
   | two scenarios, same hash, `Batch: issuance` | valid |
   | shared hash without `Batch:` | ignored |
   | normal change marked CHARACTERIZATION | ignored |

3. Cross-check every component `design.md` promised exists. Missing means
   incomplete implementation, not a "hard to test" gap. Every declared
   Component interface must be the only surface its consumers use; an import of
   the implementation is a finding. Apply
   `givn instructions architecture-principles` when the design declares
   Component interfaces. The composition root and the implementation's own
   tests are the exceptions.
4. Confirm the runner's strict-mode proof is present with output in
   `tasks.md`. Missing means every PASS in this change is unverified.
5. **Read every `@e2e` scenario's Then steps.** Assertions only against a
   repository or database, with no page content, HTTP response, redirect, or
   CLI output, are a downgraded e2e scenario. Record each occurrence.
6. **For a browser-UI capability, read every `@e2e` step definition.** A step
   that sends HTTP directly, or calls `fetch()`/`XMLHttpRequest` from page JS,
   instead of driving the browser through a real driver is downgraded even when
   its Then assertion checks page content.
7. **Identify the exact file(s) `verify.e2e_command` invokes.** Read the command
   from `givn/commands.yaml`, not its name. Search the tree, including untracked
   files, for another `@e2e` implementation of the same capability. A stronger
   real-interface implementation elsewhere must be credited; reviewing the
   weaker one is a finding.
8. **Check the `e2e` test level using the canonical specs instruction.**
   Inventory entries must be normalized distinct user actions, each with one
   E2E scenario. Variants, error cases, and output-affecting flags are regular
   scenarios. Excess E2E scenarios are a finding.
9. **Confirm the two test levels and receipt reading.** `verify.command` runs
   the `non_e2e` test level and excludes `@e2e`; `verify.e2e_command` runs only
   `@e2e`; both receive the same `GIVN_FEATURES` path. Equal counts or identical
   commands do not by themselves invalidate honest isolation. Read
   `givn/changes/<change-id>/verification/tasks-verification.json` for
   per-test-level evidence; zero failed or skipped remains required. Do not
   re-run the suite in review.
10. **Effort shortcuts and removable output.** Check for effort shortcuts: a
    weaker fix chosen because the right one costs more work, or a test level
    weakened to avoid the work. Check for code, tests, and documentation that
    can be removed without losing a needed requirement.
11. **Diff the implementation against `design.md`'s commands, file layout, and
    framework choices.** A small technical adjustment that leaves observable
    behavior, external contracts, and Component interfaces unchanged is valid
    when `design.md` records it. A substantive or structural deviation that
    `design.md` never recorded is a finding: conform the implementation, or
    update `design.md`, re-run design-review, and reassess affected arc42
    chapters before sign-off.
12. **Interaction coverage verification.** Read the owning
    `givn/specs/<usecase-id>/usecase.md` `## Interactions` inventory (never a
    `.feature` comment). Confirm the design's Interaction Coverage Matrix has
    one row per entry and no extras; confirm each row has an `@e2e` scenario
    with a clearly matching title; grep the e2e step file(s) for the promised
    driving mechanism (browser driver and action, or the declared HTTP client).
    Record the cross-reference as a table in the implementation evidence check
    section of `review.md`.
13. Any finding from 0-12 is unfinished work, not a coverage gap. Reopen the
    batch: implement the missing behavior and tests, then refactor by driving
    the real interface per design.md's "Anticipated interface obstacles" fix,
    not by asserting on the repository. Do not write `REVIEW: PASS` while any
    finding remains.

Record the result even when clean: "0 empty step bodies found across N files."

**Before accepting PASS, re-check a sample:** grep two or three step files (or
all when fewer than five) for empty bodies; confirm two or three checked tasks
have revisions touching production code via `git show --stat <hash>`; read every
`@e2e` step definition and confirm a real-interface assertion; confirm one
`@e2e` scenario per normalized action; name the exact file(s)
`verify.e2e_command` invokes and search for a parallel implementation; read both
commands and confirm the tag isolation and shared `GIVN_FEATURES` path;
spot-check one design decision; scan for invented exception language
("acceptable for now," "future scope," "sufficient for current scope," or
similar). Any contradiction rejects PASS and re-runs the review with the
discrepancy named.

{{#if addons.ise}}
## Ise rebuild decision and Rebuild finding

Read the design ledger and proposal before classifying any difference.

- **One `Ise rebuild decision` for a rebuilding change.** Record exactly one
  decision with all three axes: `Rebuild scope`, `Rebuild access`, and
  `Rebuild outcome`. A change that does not rebuild records none.
- **A fresh-context claim needs a start task.** A `Rebuild execution` claim of
  `fresh context` without a fresh-context start task is a finding.
- **A working-tree adopt states its limitation.** With
  `Rebuild access: working-tree` and `Rebuild outcome: adopt`, green
  verification proves tested behaviour, not that the Specification alone was
  sufficient; a review that claims otherwise is a finding.
- **Both test levels are executed for an adopted rebuild.** Review the
  component and End-to-end results. Accepting a frozen-only run, or recording
  the component corpus as a known limit, is a finding.
- **One `Rebuild finding` outcome before any fix.** Record exactly one `Rebuild finding` outcome before any fix: `spec gap`, `implementation bug`, `e2e test bug`, or `irrelevant deviation`.
  More than one outcome, or one recorded after a fix, is a finding. Name the
  wrong artifact, not who found it.
- **Only `spec gap` is a gap in the Specification.** An `e2e test bug` is a gap
  in the E2E test, an `implementation bug` is a gap in the build, and an
  `irrelevant deviation` is no gap.
- **An `e2e test bug` stops the rebuild.** Correct the E2E test and restart
  from the corrected suite. The `e2e` package is part of the Specification, so
  the corrected test is a Specification correction, not an exception to the
  freeze.
- **Outside-scope changes come from the check.** Read the `Changed outside scope` line and its paths from `givn ise check --since <base-revision>`. Keep
  or E2E drift blocks; outside-scope paths are advisory. A file the rebuild
  read but the Specification did not declare is a candidate for a `spec gap`.
  This is one review question, never a gate; the optional manual clean-room
  audit stays outside Givn's commands and writes no record.

{{/if}}
{{#if addons.arc42}}
## Architecture conformance from the first implementation

Review substantive boundaries from the first implementation, not filenames or a
later polish pass:

- cohesive responsibilities and narrow Component interfaces;
- external adapters separate from the domain, with a separate composition root;
- explicit dependency direction, with consumers using the declared boundary and
  confirmed actual imports and calls rather than inferring boundaries from filenames;
- a narrow module API may satisfy a Component interface unless isolation or substitution needs an explicit interface;
- confirmed Personas remain stakeholder review lenses, without invented
  identities or an internal-change exemption.

Run this after the implementation evidence check and before coverage
classification.

## Arc42 implementation conformance

This mandatory check catches stale or missing durable architecture
documentation and architecture facts the change ignores or contradicts.

1. Read `docs/arc42/` and the change-level `arc42.md`. Every one of its 12 rows
   must carry an explicit Yes/No and a reason; a missing row or unreasoned "No"
   is a finding.
2. Derive the architecture facts from the completed implementation,
   `design.md`, and `tasks.md`. `arc42.md` supplies the single assessment; this
   review checks it. Compare Arc42 design tasks and the completed implementation against available evidence, not an unwritten review verdict or a future archive receipt.
3. Open every chapter marked affected once and confirm current,
   decision-specific content rather than a placeholder or stale contradiction.
   Chapters marked "No" need no inspection.
4. Cross-reference each fact or decision against `design.md`, its specific
   task(s), and implementation evidence. Record the full comparison:

   | Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
   |---|---|---|---|---|---|---|
   | | | | | | | |

5. Treat every omission, contradiction, stale chapter, or missing task mapping
   as a finding and record and resolve every material conformance mismatch. Fix
   the chapter, `arc42.md`, `design.md`, `tasks.md`, or implementation, then
   repeat. A substantive design change requires design-review again; a small
   technical adjustment is recorded in `design.md` and checked here.
6. Record `ARC42 CONFORMANCE: CLEAN` only when every row matches and all six
   template sign-off checks are checked. Do not write `REVIEW: PASS` with an
   unresolved finding here.

{{else}}
The architecture conformance check is `N/A when the arc42 addon is disabled`;
continue with the coverage classification.
{{/if}}

{{#if addons.domain_modeling}}
## Ubiquitous language conformance

{{#if addons.knowledge}}
Before sign-off, confirm that specs, design, and code reuse the durable
glossary's exact terms; the ubiquitous language is used consistently everywhere
and recorded in the authoritative glossary (`knowledge/terms/TERM-*.md`). Every
term the glossary does not hold, or any inconsistent reuse, is a finding: fix
the artifact and record the term in the authoritative glossary.

Check the structural model at its owner (`knowledge/` domain records). Assess
the structural impact: if the change altered the structure or an included
explanatory view, confirm the rendered diagram and boundaries/relationships
tables match the implementation. If not, leave the model unchanged; a no-op document edit is not evidence of maintenance.
{{else}}
Before sign-off, confirm that specs, design, and code reuse the durable
glossary's exact terms; the ubiquitous language is used consistently everywhere
and recorded in the authoritative glossary (`docs/glossary.md`). Every term the
glossary does not hold, or any inconsistent reuse, is a finding: fix the
artifact and record the term in the authoritative glossary.

Check the structural model at its owner (`docs/domain-model.md`). Assess the
structural impact: if the change altered the structure or an included
explanatory view, confirm the rendered diagram and boundaries/relationships
tables match the implementation. If not, leave the model unchanged; a no-op document edit is not evidence of maintenance.
{{/if}}

Do not write `REVIEW: PASS` while a language or structural finding remains.
When a term, schema, or governing rule changes, sweep README, glossary, ADRs,
docs, tests, and code symbols for old values; update them or mark them stale at
their entry point. Two unqualified definitions are a finding.
{{/if}}

## External contract conformance (mandatory)

When the change has an external service or protocol boundary, read every
adapter and its test double or fixture. Confirm the request matches the
authoritative contract named in `design.md`, and the double enforces the same
schema: it rejects selections, payloads, and enum values the provider rejects.
A green suite behind a permissive double is not contract evidence. When the
change has no external boundary, record "no issue found".

## Coverage

The implementation preflight measures coverage with the project's command and
the archive measures again against the committed candidate. Classify gaps from
the latest measured evidence and static inspection; never write "not measured"
as a substitute. If no evidence exists, say so and classify from inspection;
the archive receipt carries the measured result. The givn archive verification
and its Cobertura report are authoritative; an external reporter that cannot
execute the project runner is a measurement gap, not absent coverage.

Do not remove branch instrumentation to raise the line percentage. A line-only
report is a finding. Redundant unit tests already covered by a `.feature`
scenario through the black-box boundary are removed; the `.feature` file is the
source of truth. Each remaining classic unit test MUST protect a distinct
production path that Cucumber cannot reasonably reach; a classic test that
duplicates a scenario or only exercises test infrastructure is a finding, not a
coverage contribution.

## Classification (three buckets, no fourth bucket)

1. Dead code (YAGNI/KISS): delete.
2. Missing test coverage: add tests, implement, refactor, record the batch
   commit.
3. Legitimately hard to test (rare): concrete technical justification.

External-input validation is bucket 2 until a scenario or fault-injection test
covers it; it is never bucket 3. A fake boundary makes the case testable.
Example: a provider licence response whose id names another provider; the fake
returns that payload and the scenario asserts refusal.

These three buckets are exhaustive. **Any classification outside them is
itself an implementation-evidence finding, not a valid outcome** (for example
"acceptable for this iteration scope," "sufficient for current scope," "future
scope," "good enough for now," or a similar invented exception). A missing or
downgraded `@e2e` scenario always classifies as bucket 2. If a sentence excuses
a gap without naming one of the three buckets, stop and reclassify it.

## E2e coverage

Apply the canonical E2E policy from `givn instructions specs --change <id>`.
Review verifies the real-interface primary assertion, the actual driver, the
configured E2E command, and the normalized inventory-to-scenario mapping.
Missing, downgraded, or over-produced coverage is unfinished work. Before
accepting a non-browser classification, state the opposite classification (a
rendered page is a Web UI) and why it does not hold; a review that only restates
the author's classification is incomplete.

## Deferrals

A deferral of a mandatory check without a recorded operator decision fails the review.

## Use-case and Persona conformance

{{#if addons.knowledge}}
Read the owning use-case contract (`givn/specs/<usecase-id>/usecase.md`) and the
proposal's use-case context. Confirm the implementation preserves guarantees,
rules, typed relationships, capability ownership, and confirmed
Persona-relevant outcomes. Actors remain interaction roles; Persona biographies
remain review context. Record migration-ledger evidence where applicable. Do
not sign off invented or silently promoted Personas.
{{else}}
Read the owning use-case contract (`givn/specs/<usecase-id>/usecase.md`), the
proposal's use-case context, and any ideation seed. Confirm the implementation
preserves guarantees, rules, typed relationships, capability ownership, and
confirmed Persona-relevant outcomes. Actors remain interaction roles; Persona
biographies remain review context. Record migration-ledger evidence where
applicable. Do not sign off invented or silently promoted Personas.
{{/if}}

Record the Persona review for every confirmed Persona; when none is confirmed,
record the reason. A visual design contract for a rendered interface requires at least one confirmed Persona; `Interface: none` is exempt from the `PERSONAS:` gate. A
change with visible user or CLI text output names relevant Personas when they
inform the design, but records no artificial `PERSONAS:` entry for
`Interface: none`.

### Use-case scope rejection criteria

A review fails when any of these holds. Each criterion names the observable
document section that proves it.

- **Goal conjunction**: `## Goal` joins two verb phrases, or
  `## Success guarantee` names two outcomes.
- **Missing primary actor**: `## Actors` has no identifiable primary, or
  `## Trigger` does not name them.
- **Placement failure**: `## Capabilities` contains a capability that fails the
  placement test for this goal.
- **Mutation under an observing goal**: a capability's scenarios assert a state
  change while the guarantees declare observation.
- **Extension without a step reference**: `## Extensions` omits its main-flow
  step, or adds a new success outcome.
- **Inconsistent preconditions**: a precondition is established by the flow;
  the success guarantee is assumed; the trigger is a state or desire; an
  unqualified guarantee whose prerequisite is open (`(open: Q<N>)`).
- **Mechanism vocabulary**: `## Goal`, `## Trigger`, or the guarantees name a
  mechanism.
- **Component- or channel-shaped name**: a use-case or capability name names a
  technical component or channel.
- **Oversized leaf**: a leaf's `## Main flow` names three or more actor goals.
- **Relationship misuse**: `Extends` without a stated condition; an end-user
  goal placed as a fragment or vice versa.

## Visual review (conditional)

Run this when the design declares a visual interface (a
`## Visual Design Contract` whose `Interface:` is not `none`).

The feature is enabled by declared `web` or `tui`; `user-interfaces: [none]`
disables visual evidence and visual gates, and `cli` keeps the transcript
contract. With `web` or `tui`, visual evidence and the generated diff are
reviewed by default even when human approval is optional.

- For a declared `web` or `tui` project, visual evidence lives under
  `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png` for
  every `record visual reference` step. Screen references are PNG images
  only; SVG is refused. Validate every file is non-empty, has a valid PNG
  header, and matches the declared pixel size: viewport pixels for `web`, and
  the declared `pixels` mapped from `cells` for `tui` (for example `800x480`
  pixels for `80x24` cells, not `80x24` pixels). A mismatch names expected
  pixels, the `tui` cells when applicable, and actual pixels; read the
  generated `visual-diff.md` for every new, changed, and removed reference.
  The frozen `visual-approval` policy decides whether a human decision is
  required. It defaults to `optional`, so visual evidence and the generated
  `visual-diff.md` remain required without a human approval receipt. When it
  is `required`, run `givn visual request --change <id>`,
  show `visual-diff.md` (with its embedded before and after screenshots) to
  the human in the harness or ACP client in use, ask the human, and record the
  answer with `givn visual approve --change <id>` or
  `givn visual reject --change <id>`. The receipt records the decision,
  digest, request id, timestamp, `approval_channel` (`agent-mediated` by
  default; `tty` only from an interactive terminal command), and an optional
  note under the change verification directory. The approval flow is
  harness-neutral and agent-mediated; it records the channel and makes no
  cryptographic claim. The version 1 digest covers the deterministic
  `visual-diff.md`, `docs/design/design-system.md`, and
  `docs/design/screens/**/*.md`; it excludes binary screenshots, `tokens.json`,
  production source, tests, `review.md`, `design.md`, verification request and
  receipt files, and commit hashes, so an in-place screenshot change with
  unchanged Markdown does not invalidate it. Any change to `visual-diff.md` or
  the visual contract Markdown makes a request or receipt stale. When the
  policy is `optional` or absent, no Visual approval receipt is required;
  review still verifies completeness, the generated `visual-diff.md`, the
  `VISUAL-REVIEW: PASS` verdict, a confirmed Persona, and the listed removed
  references. A declared `cli` interface keeps the transcript contract and the
  same verdict and Persona requirements.
- Interaction review covers keymap, focus, overlay open or close, and reduced motion; those rules
  live in each Screen description and in `@e2e` assertions. No video evidence
  is required: an optional human-reviewed motion video is not required.
{{#if addons.ise}}
- When a rebuild produces a visual difference between fresh evidence and a
  canonical Screen reference, record exactly one `Rebuild finding` outcome
  before any fix: `spec gap`, `implementation bug`, `e2e test bug`, or
  `irrelevant deviation`. A visual difference with no recorded `Rebuild
  finding:` line blocks review naming `Rebuild finding`; canonical references
  stay frozen during a rebuild and are never overwritten. When the frozen
  `visual-approval` policy is `required`, an adopted rebuild requires the
  `Visual approval receipt`; a discarded rebuild may proceed with the visual
  diff report and no receipt. Archive promotes an adopted rebuild's fresh
  evidence to the new canonical Screen references and leaves a discarded
  rebuild unchanged.
{{/if}}
- The vision review runs in the recorded context: the reviewer sees the
  committed screenshots and judges, for each confirmed Persona, whether that
  Persona can reach its goal with what is shown. Record every finding with its
  outcome; never invent a Persona.
- Name the state screenshots the review saw for each declared UI state.
- End with `VISUAL-REVIEW: PASS` only when evidence is complete, the baseline
  holds, and every Persona finding has an outcome.
- Every finding names a contract rule or a failed Persona goal: no pixel-level
  or coordinate findings are accepted.
- A style improvement within the contract updates the contract in the same
  change; it is not a review failure, and code is never rolled back to a stale
  reference.
- When the harness cannot process images, record `VISUAL-REVIEW: UNVERIFIED`.
  That blocks until a human sign-off replaces it with `VISUAL-REVIEW: PASS`; it
  never silently passes.

## Deterministic gate classifications

For every shape match involving the change, complete the **Overlap
dispositions** table with one row per finding pair and one classification per
row. Use the exact heading `## Overlap dispositions`; the Decision column is
exactly `duplicate`, `variant`, or `boundary` (case-insensitive), and an empty or unrecognised word does not
clear the finding. For every scenario over the gate threshold, record a
**split-or-keep** decision under the exact heading `## Split-or-keep`, one row per long scenario,
each Decision either `split` or `keep` with a brief keep reason. A chosen split must be completed before sign-off.
For every removed+added pair, record whether the new scenario supersedes the
removed one or is unrelated. An overlap finding is advisory evidence until its classification is recorded; the recorded classification, not the finding's presence,
is the completed verification evidence.

{{#if addons.readme}}
## README impact decision

Record the machine-checkable decision; the gate refuses sign-off without it:

- `README-IMPACT: none`: the change did not touch the public face.
- `README-IMPACT: updated - <comma-separated sections>`: the named README
  sections (Description, Quick start, Prerequisites, Usage, Configuration,
  Contributing, License) were refreshed.

A user-visible change (command, flag, configuration, or consumer-observed
output) requires the named sections to be actually edited. An open placeholder
blocks archive regardless of this line.

{{/if}}
## Sign-off checklist

- Implementation evidence check clean or fully remediated; components exist;
  consumers use only declared Component interfaces; strict-mode proof present.
- Scenario evidence is recorded per scope in the verification receipt; review
  does not re-run. Both test levels are recorded (`non_e2e` and `e2e`) with
  zero failures and skips where required.
- Every coverage gap is classified under the three buckets; dead code deleted,
  missing tests added, hard gaps justified, redundant unit tests removed.
- Runner capabilities proven: Scenario Outlines with Examples, Background, data
  tables, shared step bindings across capabilities, and strict
  undefined/ambiguous/pending failure. No near-duplicate scenario that belongs
  in a Scenario Outline; no duplicate or dead step bindings.
- No `@wip` tags remain; no implementation detail in the spec.
- Canonical E2E policy was read; every normalized action has one `@e2e`
  scenario; variants are regular scenarios. Every E2E scenario has a
  real-interface assertion and the reviewed driver; browser UI is never
  replaced by HTTP/fetch.
- The exact file(s) `verify.e2e_command` invokes were read and the tree searched
  for a second `@e2e` file implementation.
- Design match: commands, file layout, and framework/driver match `design.md`;
  small adjustments are recorded there and substantive changes re-ran
  design-review.
- External adapters and their test doubles match the documented provider
  contract; a permissive double does not count as contract evidence.
- Interaction coverage maps every inventory entry to a matrix row, an existing
  `@e2e` scenario, and step definitions using the promised driving mechanism.
- The local run command starts the full stack (including digital twins) cleanly.
- No finding was excused outside the three buckets.

{{#if addons.outline}}
## Advisory outline evidence

With the outline addon enabled, the report supports substantive, source-confirmed architecture review. It is advisory: no verdict,
no metric waiver, no forced reviewer context, and no authority to block review or archive. A report produced during implementation is reused unless structural changes have made its relevant evidence stale; only structurally stale relevant evidence requires rerunning the outline. Nonstructural edits alone do not require a rerun.

Disclose which languages and components it covers and which it omits.
Unsupported components receive direct source assessment using the same responsibility, interface, dependency-direction, and decomposition questions; unavailable support is not a failure and needs no waiver.

Before the architecture questions, reconstruct each changed unit from its outline: state its responsibility in one sentence and its ordered call flow, without reading bodies or comments. The unit and type names, method names, parameter names and types, return types, and called type names must state the domain operation in the project's vocabulary. A generic or machinery name where a domain noun exists is a readability finding. If the outline cannot carry the story, record a substantive readability finding and reject PASS until the unit is made readable.

Ask whether responsibilities are cohesive, interfaces narrow, dependencies
correctly directed, and decomposition understandable. Confirm suspected problems
against source. The outline is structural evidence, not a runtime trace, and
uncertain or omitted edges limit the conclusions.

The outline alone cannot block review or archive; the report supplies no
verdict. A substantive readability finding about the changed code can reject
PASS.
{{/if}}

## Result

Record the review context outside any code fence before the final marker:

```text
Review kind: self-review | independent
Author: <author id>
Reviewer context: <reviewer id>
```

End the file with `REVIEW: PASS` or `REVIEW: FAIL`. The archive gate reads this
marker.
