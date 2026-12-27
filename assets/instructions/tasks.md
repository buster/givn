# Instruction: tasks

Write the implementation task breakdown as coherent behavior batches. The
design and tasks guide the test-first order; the implementer follows it. Do not
record TDD order, RED proofs, or test-first evidence in the task list.

## Preconditions (before writing any task)

- **`design-review` must be done.** If `design-review` appears in the artifact
  sequence (`givn status --change <id> --json`), it must have status `done`
  before tasks are written. Never write tasks around a missing or skipped
  design-review.
- **Interaction coverage pre-flight.** Cross-check the interaction inventory in
  each owning use-case document (`givn/specs/<usecase-id>/usecase.md`
  §Interactions; never a `.feature` comment block) against the design's
  Interaction Coverage Matrix.
  Every inventory entry needs a matrix row *and* an existing `@e2e` scenario.
  Any gap is a finding: report it before writing tasks. Never write task
  entries for `@e2e` scenarios that do not exist yet.

## Setup task (first task, always)

{{#if addons.knowledge}}
Before writing scenario tasks, read the owning use-case contract
(`givn/specs/<usecase-id>/usecase.md`) and its generated index record
(`knowledge/usecases/UC-*.md`), its guarantees and rules, and confirmed Persona
references. The use-case document stays the authoritative context: each
scenario task names its owning the contract instead of copying the guarantees
or rules verbatim.
{{else}}
Before writing scenario tasks, read the owning use-case contract
(`givn/specs/<usecase-id>/usecase.md`), its guarantees and rules, confirmed
Persona references, and any ideation seed. The use-case document stays the
authoritative context: each scenario task names its owning the contract instead
of copying the guarantees or rules verbatim.
{{/if}}

- Install/configure the Gherkin runner from design.md. It MUST execute
  `.feature` files under `givn/specs/` and the change's `specs/`; a bare
  unit-test runner is not sufficient. The runner protocol is owned by
  `givn instructions testrunner`.
{{#if addons.ise}}
  A change with `Behavior change: none` and a `.givn-skip` entry for `specs`
  still installs and runs the retained component corpus when it replaces a
  source root that owns its step definitions or fakes.
  The skip removes the change's delta scenario batch, not the permanent corpus runner.
{{/if}}
- Configure strict mode: undefined/pending steps FAIL the build, never
  silently pass or skip.
- Set `verify.command` in `givn/commands.yaml` to the exact runner invocation.
- Create the runner test binary and step-definition skeleton, **one file per
  capability** (e.g. `CompanyOnboardingSteps`). Never one file for everything.
- Create the shared step module and load it for every capability. Do not copy
  common bindings into each capability step file.
- Run the proof-of-strictness check (below). Do not proceed until it passes.
- **End state**: after the proof, remove or fix the probe and re-run the runner
  so it exits 0 again, back to a passing baseline with the real scenarios
  still `@wip`.

{{#if addons.ise}}
## Rule: the rebuild batch starts with the fresh context

When the design records `Rebuild execution: fresh context`, the first task of
the rebuild batch is starting the fresh context with the handover rule from
`givn instructions ise`.
{{/if}}

## Rule: prove strict mode once, with evidence

Empty/undefined steps silently reporting PASS is the failure mode that makes
GREEN meaningless. Prove the runner rejects them before writing any scenario:
`givn instructions steps` maps the project's runner to the stack instruction
that carries the stub and the strict mechanism.

1. Write one step using the not-implemented stub the stack instruction names,
   or leave it undefined.
2. Run the runner.
3. Confirm non-zero exit.
4. If it exits 0, enable the strict flag or mechanism the stack instruction
   names for the project's runner. If that runner cannot fail on
   undefined/pending via config alone, the step-body discipline below is the
   enforcement mechanism and a mechanical check catches empty bodies.
5. Paste the command and non-zero-exit output into the setup task.

## Rule: test-suite shape

- Before writing a step definition, search the shared step module for an
  existing or parameterizable step; add a definition only when reuse is
  impossible. Keep one literal binding per step phrase.
- When scenarios differ only in data, write one Scenario Outline with Examples;
  do not duplicate scenarios.
- Add a classic unit test only for a design-approved production path Cucumber
  cannot reach; never add one for behavior observable through the real
  interface.

## Rule: step body is never empty

`{}`, bare `pass`, bare `return` — all indistinguishable from PASS. Banned
at every phase, not just RED. Unimplemented steps use the stub the stack
instruction names for the project's runner; never `{}`, a bare `pass`, or a
bare `return`.

A step body is exempt only once it has a real assertion (GREEN) or performs
a real reused setup action. Reuse is never an excuse for a new step to be empty.

## Resident rules (project-start block)

The managed project-start block (`AGENTS.md`) renders the section between the
`givn:resident-rules` markers verbatim; it is part of this served instruction,
so the text has exactly one home.

<!-- givn:resident-rules:begin -->
- Tick off each scenario task when its batch is complete, not when the code
  merely compiles. Never batch-check boxes at the end.
- One atomic `givn commit` per coherent behavior batch, not per scenario. The
  revision message carries the release note as its message subject and names the batch
  in the body. For a single-scenario batch, the scenario title goes in the message body.
  A raw Git commit is stamped by the hook, a raw Fossil check-in is
  not.
- Each checked scenario records the batch `COMMIT:` revision. The commit must
  contain the scenario's implementation or regression test; a comment-only,
  tag-only, task-only, or feature-only change is not evidence.
- Tests may pass immediately when they protect a distinct requirement. Do not
  force a production diff per scenario. Deduplicate or parameterize genuine
  repetition.
<!-- givn:resident-rules:end -->

## Behavior batches — non-@e2e

Group related scenarios into one behavior batch (for example, certificate
issuance and its refusals). Work the batch, not one scenario at a time.

- Follow the test-first order the design and tasks describe. The implementer
  writes the tests and production code in that order; the task list records the
  batch commit, not the order.
- All steps must be bound. Given establishes real preconditions, When invokes
  the intended boundary, Then asserts the observable result.
- A test may pass immediately when it protects a distinct requirement. Merge,
  parameterize, or delete genuine duplication. Do not change production code
  merely to force a failure.
- Run the full batch. It must exit zero before the batch is committed.
- One batch commit, e.g. `feat(<capability>): <release note>`. The message
  carries the release note as its message subject and names the batch in the body.
  Scenarios record it as `COMMIT: <hash> -- Batch: <batch-name>`.

## Rule: @e2e tags are never removed to evade verification

Do not remove an `@e2e` tag merely to bypass a gate. `givn lint --change <id>`
detects unexplained tag removal by cross-referencing tasks.md content, and
review checks the same evidence. If e2e is blocked by
infrastructure, configure `verify.e2e_command` instead. A justified
reclassification is allowed only when the scenario is shown to be a variant
rather than a distinct user action: record the reason and align the interaction
inventory, tasks, and review records, while every retained real user action
still has exactly one `@e2e` smoke scenario and regular scenarios protect
requirements distinct from that smoke.

## Behavior batches — @e2e

Same batch loop with the e2e runner (`verify.e2e_command`), e2e step location,
and e2e infrastructure setup from design.md. Before writing or reviewing E2E
steps, read the canonical policy with `givn instructions specs --change <id>`.
It owns action normalization, real-interface assertions, and driver fidelity.
The Then step must assert the real external interface; never substitute an
internal stub for a browser or CLI E2E. Scenarios record the batch commit as
`COMMIT: <hash> -- Batch: <batch-name>`.

## E2e setup task

Before the first `@e2e` scenario:
- Bring up the local environment from design.md's Local Runnability
  section: run the local run command (docker-compose or equivalent), every
  dependency and every digital twin for external services, in the isolated
  network. Confirm it starts cleanly.
- Install the e2e framework, create e2e step skeletons in the exact
  location(s) design.md's "Step Definition Locations" section names — one
  file per capability, separate from non-@e2e steps. If design.md names
  distinct files (e.g. `foo_steps.rs` vs `e2e_steps.rs`) and reality ends up
  with one shared file instead, record the adjusted path in design.md under
  "Rule: small technical adjustments" below; a substantive plan change still
  needs design-review again.
- Configure and prove strict mode for the e2e runner (same procedure as
  above), set `verify.e2e_command` using the exact command design.md names
  in its "E2E Test Infrastructure" section: the stack instruction's runner
  command plus the e2e tag filter or env var (`--tags @e2e`,
  `GIVN_CUCUMBER_TAGS`, etc., from `design.md`/arc42 ch.4).
- **Two test levels.** `verify.command` runs `non_e2e` and excludes `@e2e`;
  `verify.e2e_command` runs only `@e2e`; both receive the same
  `GIVN_FEATURES` path. Record each level's execution evidence with zero
  failed or skipped tests. The result-file and isolation contract is owned by
  `givn instructions testrunner`.
- Confirm the e2e runner can reach the running local environment (health
  check, or a trivial smoke request) before writing any scenario steps.

## Closeout: merged step definitions

Before declaring the change archive-ready, check that every step phrase bound by
the delta step files is also bound in the permanent test tree. `givn archive`
enforces the same condition before mutation and refuses with the
project-relative delta file and the missing phrases (bounded, then `+N more`);
the closeout check catches the gap while the tasks are still open, and it never
replaces the archive gate. A delta step copy is history — the definitions are
merged into the permanent per-capability step file, never moved by archive.

## Rule: small technical adjustments stay in design.md

Tasks execute what design.md decided — they do not re-decide it. A small
technical detail adjustment during implementation may be applied directly when
it leaves observable behavior, external contracts, and component interfaces
unchanged. Examples: a changed step-definition file path, a renamed internal
helper, or an equivalent runner flag.

1. Update `design.md` with the corrected decision, naming the exact
   mechanism/command/file, not "TBD" or "similar to below".
2. Update any scenario task's Design constraints block that referenced the old
   detail, so the implementer still sees the corrected decision.
3. Continue implementation against the corrected `design.md`.
4. The final review checks the adjustment. See review.md implementation
   evidence.

A full `design-review` restart is required only when the plan changes in
substance: observable behavior, external contracts, component interfaces,
architecture boundaries, or the test framework or strategy. For those, stop,
update `design.md`, re-run `design-review` (and reassess the arc42 chapters the
change affects), then resume the task against the corrected design.md.

An unrecorded shortcut that never touches design.md remains an unreviewed
design decision made by the wrong artifact. Reviewers (see review.md
implementation evidence check) diff actual implementation against design.md's
stated commands/files/approach specifically to catch that.

## Distinctions

- `givn lint`: static check, no tests.
- `verify.command`: confirms GREEN for non-@e2e — only once strict mode is proven.
- `verify.e2e_command`: confirms GREEN for @e2e, scoped down to `@e2e`
  scenarios only via the runner's own tag-filter mechanism. It may share the
  runner with `verify.command`, but never its unfiltered invocation. See
  "Rule" above.
- Never conflate the three.

## Tasks file format

- `[ ]`/`[x]` checkboxes. One section per scenario, grouped into behavior
  batches. Do not add TEST-FIRST, RED, or test-order fields.
- Every scenario task names the owning use-case contract; its guarantees and rules
  stay there and are not copied verbatim into the task.
- Every scenario task carries a populated **Design constraints** block copied
  from `design.md` — the implementer may not read design.md, so the task must
  carry every decision it needs. Never leave the block empty or generic.
  When the scenario touches a Component, the block names the Component
  interface it uses; the implementer never imports the Component's
  implementation.
- Each scenario records the batch `COMMIT:` revision with a `Batch: <name>`
  label. A shared batch revision is allowed.
- Before generating many task sections, validate one through the real parser.
  Fix the format on one, then generate the rest.
- Examples:
  - `COMMIT: <hash> -- Batch: certificate-issuance`
- Non-@e2e scenarios first, @e2e last.
- Check `[x]` only when the batch commit is filled in. An empty field is
  incomplete.
- **tasks.md must always be up-to-date.** Check each scenario's box
  immediately after completing it — before starting the next scenario.
  An unchecked box means that scenario is not done. Never leave all boxes
  unchecked then batch-check them at the end. Using `sed` or any
  text-replacement tool to mass-check boxes without a commit hash is
  prohibited.
- Done when: all boxes checked, every scenario records its batch commit, both
  `verify.command` and `verify.e2e_command` exit 0 on the full suite, and the
  e2e setup task's test-level proof is pasted: the `non_e2e` command reports the
  non-`@e2e` units and the `e2e` command reports the `@e2e` units against the
  same `GIVN_FEATURES` path, or an explicit "all scenarios are @e2e" statement.

## Step orchestration (implement)

**Audience: the agent running the implement step.** This section is the
served instruction the implement files route to; artifact authors follow the
task-list rules above.

**Step mechanics: `givn instructions steps`.** Read that instruction before
writing or running any step. It owns the RED/GREEN/REFACTOR loop, step reuse,
and the REFACTOR outline obligation. This section owns batch sequencing,
verification, and commit evidence.

Work the task list in the current context. The user or harness may split it into
behavior batches across sessions; the artifacts remain the handoff, and no step
requires or forbids that topology. Follow the test-first order described by the
design and tasks. Finish one batch before starting the next.

**Verify every batch yourself.** A checked box is not proof: a batch has
previously been checked off while every step was an empty stub and the runner
silently reported GREEN. Verify every batch — never a spot-check:

1. Re-run the relevant scenarios yourself and confirm zero exit.
2. Inspect the batch commit. It may cover several scenarios; it must not be a
   comment-only, tag-only, task-only, or feature-only change presented as
   behavior evidence.
3. Grep the step files for empty bodies (`{}`, bare `pass`/`return`) — any
   match rejects the batch.
4. Confirm each scenario records its batch `COMMIT:` reference, not just a
   checked box.
5. For every `@e2e` scenario, confirm at least one Then step asserts on the
   named real interface's output — never repository-only state, and never an
   internal stub substituted for a browser or CLI E2E.
6. For high-risk rules (identity, omitted alternative, boundary, lifetime
   limit, precedence), the author may add a discrimination proof: revert
   or mutate the production behavior and confirm the test fails. It is a
   risk-based check, not a required TDD record.

**GREEN requires all three**: the scenarios pass, the implementation matches
the design, and independent verification confirms it. A batch that deviates
from the design is rejected even when its tests pass. On any failure: uncheck
the affected scenarios, name the failure, and redo the batch.

**Never claim PASS without re-checking.** No empty or no-op stubs may remain,
the production files touched must be listed, and the zero exit must come from
a run you performed — never an inference from whole-suite output.
