# Design: relax-review-context-check

## Overview

The completed-review gate in `src/review_context.rs` stops comparing recorded
reviewer-context values. Every other review-record rule stays: `Review kind`
parsing and its accepted vocabulary, the legacy bypass when neither the
proposal nor the review records a kind, the proposal-versus-review kind check,
the required `Author:` and `Reviewer context:` lines in `review.md`, the
required `Reviewer context:` line in `design-review.md` when that file records a
kind, and the design-review-versus-review kind consistency checks.

The two design-review branches collapse into one block: it compares the recorded
kinds, then requires the design review's reviewer context when that record names
a kind. No recorded context value is compared with another. The `ReviewRecord`
shape, the marker parser, and the marker syntax are unchanged.

The relaxation reaches the served guidance in `assets/instructions/review.md`
and `assets/instructions/design-review.md`, and it reaches the durable
constraints in `docs/arc42/02-architecture-constraints.md` (TC-44) and
`docs/arc42/08-crosscutting-concepts.md` (§8.26b).

KISS precedence applies: one module, one external dependency (the files of one
change directory), no complex business rules. The change declares no Component
interface and no adapter, and deletes the Component interfaces subsection.

## Decisions

No proposal `D<n>` question exists: the proposal records none.

- **Decides D1: the Ise rebuild decision is a single-component rebuild of the
  review-context gate.**
  Rebuild scope: component
  Rebuild access: working-tree
  Rebuild outcome: adopt

  Consumers: `givn check review` through `src/integrity_hook.rs`
  (`run_integrity_hook` calls `review_context::check`) and `givn archive`
  through `src/cli/archive.rs`. Persisted state: none; the gate reads no record
  it writes and `ReviewRecord` stays a three-field optional record. Rebuild
  boundary: `src/review_context.rs` plus the instruction-content bindings in
  `tests/steps/workflow_enforcement_steps.rs`. The instruction assets,
  `docs/arc42/02-architecture-constraints.md`, and `givn/specs/**` are `keep:`
  entries: they are Specification, committed at the base revision, and the
  rebuild does not replace them. `docs/arc42/08-crosscutting-concepts.md` is
  outside every `source:` entry and is not a rebuild target; a change to it
  after the base revision appears in the outside-scope report as advisory. The
  rebuild is a working-tree rebuild, so green verification proves tested
  behaviour, not that the Specification alone was sufficient.

- **Decides D2 (enforced record): this change rebuilds.**
  Rebuild decision: rebuild
  Rebuild targets: src/review_context.rs, tests/steps/workflow_enforcement_steps.rs
  Rebuild execution: same context

  Inspected paths: the planned work touches `src/review_context.rs`,
  `tests/steps/workflow_enforcement_steps.rs`, `assets/instructions/review.md`,
  `assets/instructions/design-review.md`,
  `docs/arc42/02-architecture-constraints.md`,
  `docs/arc42/08-crosscutting-concepts.md`, and the permanent feature
  `givn/specs/verify-change/givn-workflow-enforcement.feature`. `source: src/**`
  and `source: tests/**` in `givn/ise.yaml` cover the first two, so a skip is
  void. The remaining paths are outside every `source:` entry and are edit-only
  work (`keep:` Specification and project documentation), not rebuild targets;
  they appear in the `givn ise check` outside-scope report as advisory. The
  rebuild runs in one context holding the change id, the Specification paths,
  the test commands, and `givn instructions ise`; `review.md` records the same
  execution value. The harness running this change exposes no subagent launcher
  and no separate session, so it cannot start the fresh context the default
  asks for: `design.md` and `review.md` record `Rebuild execution: same context`
  with this reason and the rebuild continues in the implementing context, which
  reads the Specification rather than the deleted file contents.

  Implementation deviation, recorded for review: the clean removed both targets
  and `givn ise check` reports the frozen Specification, but only
  `src/review_context.rs` was rebuilt from the Specification. The second target,
  `tests/steps/workflow_enforcement_steps.rs`, was restored from the base
  revision and edited directly (the four instruction bindings), because the
  file is the 3,606-line fixture surface for the whole verify-change corpus and
  the implementing context cannot regenerate it here. The step file therefore
  carries no rebuild evidence beyond the clean; the review must treat this as an
  open `Rebuild finding` rather than an adopted rebuild of both targets.

- **Decides D3: keep the design review's reviewer-context requirement, gated on
  its kind.** `review.md` requires `Author:` and `Reviewer context:` whenever it
  records a kind. `design-review.md` requires `Reviewer context:` when
  `design.kind` is present, for both kinds and only then; a design review with
  no kind keeps its current result. Rejected: dropping the design-review
  requirement entirely. The proposal keeps "an independent review still requires
  the design review to record its reviewer context", and the design-review
  template records it; only the value comparison goes. Realized in
  `src/review_context.rs`.

- **Decides D4: one ordered check with one kind-consistency block.** The order
  is: parse `review.md` (absent file returns `Ok`), parse the proposal, parse
  `design-review.md` when present, apply the legacy bypass, apply the
  proposal-versus-review kind rule, require the review's `Author:` and
  `  Reviewer context:`, then run one design-review block. The block refuses a
  proposal-requested independent review whose design review records no kind or
  records another kind, refuses a design review recording independent when the
  final review records self-review, and accepts every same-kind pair. Refusal
  text for those remaining refusals is unchanged. `required` returns
  `Result<()>`; it no longer yields the value, so no value can be compared by
  accident. Deleted with their tests: the independent-review author comparison,
  the self-review author comparison, and both design-review-versus-review
  context comparisons (independent and self-review).

- **Decides D5: the served guidance names the kind rule and the replacement
  context.** `assets/instructions/review.md` keeps "exactly one fresh context",
  "One context covers both the design-review and final-review obligations when it
  can be reused", and "must not be the author"; it states that a replacement
  fresh context is used and recorded when the first context cannot be resumed,
  and it stops saying a reviewer context must differ from the author.
  `assets/instructions/design-review.md` says the one fresh context performs the
  final review when it can be reused, that a replacement context is recorded
  there when the first cannot be resumed, and that the gate checks the recorded
  review kinds, not the recorded context strings. Both assets carry a served-text
  scenario: the modified review-instruction scenario and the added
  design-review-instruction scenario. The design-review asset names no
  subagent at all: the guidance-asset scan accepts only
  `assets/instructions/ise.md` and `assets/instructions/review.md` as guidance
  files that mention a subagent.

- **Decides D6: the pre-merge permanent corpus stays green by adapting the three
  superseded scenarios in place.** With an adopted rebuild, `givn check tasks`
  runs the whole retained corpus before the archive merge. Two retained
  scenarios assert the removed refusals, and one asserts the old instruction
  wording, so the corpus cannot stay green against the relaxed binary as
  written. The batch replaces their bodies in place, keeping their titles, with
  the post-merge content: the instruction scenario takes the delta's modified
  Then list, and the two refusal scenarios take the matching acceptance body.
  The archive merge then deletes the two titles (`@givn.removed`) and replaces
  the instruction scenario with identical text (`@givn.modified`). The two
  temporary duplicates are recorded as `duplicate` in the review's Overlap
  dispositions table. Rejected: deleting the two titles from the permanent
  feature (the strict merge refuses a removed title that no longer exists),
  tagging them `@givn.removed` in the permanent feature (the runner excludes
  them while the declared component count still counts them, so
  `component_executed` refuses), and leaving them failing (the component level
  is a blocking preflight). The two titles describe the removed refusals for the
  pre-merge window only; the delta is the record of their removal.

- **Decides D7: the durable constraints state the relaxed rule.** TC-44 reads:
  the review context record (`Review kind`, `Author`, `Reviewer context`) is
  mandatory when a review names a kind, the gate compares recorded review kinds
  and never recorded context values, and a self-review is never upgraded by
  inference. In §8.26b the independent row requires `Review kind: independent`
  and a recorded `Reviewer context` on both records with no value comparison,
  and the prose states that a replacement fresh context may be recorded and that
  the gate compares kinds, not context strings. Realized in
  `docs/arc42/02-architecture-constraints.md` and
  `docs/arc42/08-crosscutting-concepts.md`.

- **Decides D8: unit-test disposition.** The four unit tests that assert the
  removed comparisons are deleted; the delta scenarios cover the accepted cases
  through `givn check review`. Three unit tests are added for retained rules no
  scenario covers, each of which the refactor could drop silently: a review that
  names a kind without `Author:` or without `Reviewer context:` is refused, a
  design review that names a kind without `Reviewer context:` is refused, and an
  independent proposal whose present `design-review.md` names no kind keeps the
  "design review and final review share one review context" refusal. The
  mirrored kind-consistency refusal (an independent design review with a
  self-review final review) also has no scenario today, so the delta adds one
  regression scenario for it; it passes before and after the refactor.

## Architecture Impact

```mermaid
flowchart LR
  P["proposal.md Review kind"] --> G["review_context::check"]
  R["review.md kind, Author, Reviewer context"] --> G
  D["design-review.md kind, Reviewer context"] --> G
  G --> I["integrity hook: givn check review"]
  G --> A["givn archive"]
  G --> IO["stdout/stderr refusal or success"]
```

| Location | Change |
|---|---|
| `src/review_context.rs` | Drop the four reviewer-context comparisons; unify the design-review kind block; `required` returns `Result<()>`; delete four unit tests; add the two missing-field unit tests and the design-review-no-kind refusal test |
| `tests/steps/workflow_enforcement_steps.rs` | Update the shared-context Then assertion to the new step text; delete the `forbids more than one review context` binding; add bindings for the replacement-context and no-context-comparison Then steps |
| `assets/instructions/review.md` | Review-context paragraph: one context reused when possible, one recorded replacement context when it cannot be resumed, the gate compares kinds; remove the author-comparison sentence |
| `assets/instructions/design-review.md` | Mandatory section: the one fresh context, the recorded replacement context, and the kind-only comparison |
| `givn/specs/verify-change/givn-workflow-enforcement.feature` | Pre-merge corpus adaptation of the three superseded scenarios (Decides D6). Archive owns the final merged text |
| `docs/arc42/02-architecture-constraints.md` | TC-44 states the kind-only comparison and the required record |
| `docs/arc42/08-crosscutting-concepts.md` | §8.26b table row and prose state the replacement context and the kind-only comparison |

No module is added, no dependency changes, and no runtime interface changes.
The `arc42-docs` artifact still completes separately; editing the two chapters
does not mark it done.

### Component interfaces and Components

Deleted. This change declares no Component interface: one module with one
external dependency and no complex business rules.

## Data Model Changes

None. `ReviewRecord` keeps the three optional fields (`kind`, `author`,
`reviewer`), the marker syntax is unchanged, and no configuration key,
persisted record, glossary term, or domain-model relationship changes.
`docs/glossary.md` and `docs/domain-model.md` stay unchanged.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `givn-workflow-enforcement` | `tests/steps/workflow_enforcement_steps.rs` | `tests/steps/workflow_enforcement_steps.rs` |

Bindings in `tests/steps/workflow_enforcement_steps.rs`:

- `a givn project with a change that has passed design-review`, the
  proposal/design-review/review record steps, the run-declaration step, the
  `givn check review` invocation and exit assertions: unchanged.
- `the review instruction says one context covers design review and final review`:
  text becomes `... when it can be reused`; the assertion matches `One context
  covers both the design-review and final-review obligations when it can be
  reused`.
- `the developer reads the design-review instruction` and the three
  `the design-review instruction ...` Then steps: new; they assert the reused
  context, the recorded replacement context, and the kind-only comparison in the
  served `design-review` instruction.
- `the review instruction forbids more than one review context`: deleted with the
  sentence it asserted; the merged scenario no longer carries the step.
- `the review instruction permits a recorded replacement context when the first
  context cannot be resumed`: new; the assertion requires the served text
  `record the replacement context`.
- `the review instruction does not say the reviewer context must differ from the
  author`: new; the assertion is the negative of `must differ from the author` on
  the served text.

## Test Strategy

- **Test runner.** `verify.command` is `./run-tests.sh --non-e2e`; it executes
  the delta feature through `tests/features_runner.rs`. `verify.e2e_command` is
  `./run-tests.sh --e2e`. The delta adds no `@e2e` scenario, so the `e2e` level
  is not applicable to the delta; archive still runs both levels on the merged
  corpus.
- **Strict mode.** `tests/features_runner.rs:58` calls `.fail_on_skipped()`; an
  undefined or pending step fails the run. A new delta scenario whose binding
  does not exist yet keeps `@wip` until it does. New step bodies start as
  `unimplemented!("TODO")` during RED and are replaced before GREEN; no step
  body is left empty.
- **Single-scenario command:**
  ```sh
  GIVN_FEATURES="$PWD/givn/changes/relax-review-context-check/specs" \
    cargo test --locked --test features_runner -- \
    --name "Independent review accepts a reviewer context matching the author"
  ```
- **Component corpus.** The change records an adopted rebuild, so
  `givn check tasks` also runs `verify.command` over `givn/specs` and requires
  the executed count to equal the declared unit count with no failure. The three
  superseded scenarios are adapted in place before that run (Decides D6). A
  probe with the comparisons temporarily removed confirmed the split: the
  delta's five behavioral scenarios pass, and the two retained refusal scenarios
  are the only failures in `givn/specs/verify-change`. The pre-merge adaptation
  is the only corpus change this design adds.
- **RED/GREEN.** The delta's three acceptance scenarios are written first: they
  fail against the current binary (it refuses the matching and differing
  contexts) and pass after the comparisons are deleted. The two inconsistent-kind
  scenarios are regression witnesses: both pass before and after, so they protect
  the two retained kind-consistency refusals. The instruction-content bindings
  fail RED on the current served text for the two new Then steps and pass once
  the assets are updated. The design-review instruction scenario (added under
  review remediation) asserts three sentences the previous asset does not carry,
  so it fails against the base-revision asset and passes against the current one.
- **Unit level.** `named_kind_requires_author_and_reviewer_context`,
  `design_review_with_a_kind_requires_a_reviewer_context`, and
  `independent_proposal_rejects_a_design_review_without_a_kind` fail against a
  block that drops the requirement each protects and pass with it; the four
  deleted tests name only removed behavior. The third test was added under review
  remediation.

### External boundary cases

The boundary is one change directory's files on disk. The adversarial cases that
must exist:

| Case | Evidence |
|---|---|
| malformed `Review kind` value | existing `invalid_kind_is_named` |
| missing `Author:` / `Reviewer context:` in `review.md` | new `named_kind_requires_author_and_reviewer_context` |
| missing `Reviewer context:` in a design review that names a kind | new `design_review_with_a_kind_requires_a_reviewer_context` |
| absent `review.md`, absent `design-review.md` | existing `missing_review_file_is_ignored` and the no-kind paths |
| kind copied from a fenced example | existing `fenced_examples_are_ignored` |
| independent proposal with no recorded review kind | existing `independent_proposal_rejects_a_review_without_a_kind` |
| independent proposal whose present design review names no kind | new `independent_proposal_rejects_a_design_review_without_a_kind` |
| design review and final review recording different kinds | delta scenario `A design review recording self-review while the final review records independent is refused` |

## Interaction Coverage Matrix

| Inventory entry | `@e2e` scenario | Real interface | Driving mechanism | Change evidence |
|---|---|---|---|---|
| `givn-workflow-enforcement`: run the review check on a change with use-case schema errors | Consumer runs review and receives every use-case schema problem in one pass | CLI | `givn check review --change <id>` through the built binary | The permanent `@e2e` scenario is unchanged. The delta's regular scenarios are variants of the same completed-review action (recorded review kind and recorded context values), so no new `@e2e` scenario is added; the acceptance assertion is the exit status and the refusal text. |

## Use-Case Traceability

Owning use case: `givn/specs/verify-change/usecase.md`.

| Use-case contract element | Technical decision | Capability evidence |
|---|---|---|
| Main flow 5: completed-review checks inspect the review and report blocking findings without executing a suite | Kind consistency and the required record stay; value comparisons go | Delta scenarios and the retained refusal scenarios |
| Rule: actual verdict declarations are parsed consistently; fenced examples are ignored | Parser untouched; fenced-block stripping keeps applying | Existing `fenced_examples_are_ignored` unit test |
| Success guarantee: actionable failures, not refusals of valid work | A matching or differing recorded context is no longer a refusal | `Independent review accepts a reviewer context matching the author`, `Design review and final review may record different reviewer contexts`, `Recorded self-review accepts a reviewer context that differs from the author` |
| Extension 5: a missing required review verdict blocks completion | Independent review still needs an independent design review and both records | `A design review recording self-review while the final review records independent is refused` and `A design review recording independent while the final review records self-review is refused` |
| With `ise` effective, the change check requires the declared boundary | Adopted rebuild with declared targets and the component corpus | `givn check design` and the component corpus receipt |

### Persona disposition

`Interface: none` exempts the change from the `PERSONAS:` gate, so no artificial
`PERSONAS:` entry is recorded. The affected use case's existing confirmed
Personas are review lenses for the CLI text this change alters.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Stops receiving a refusal of valid work when the recorded reviewer context matches the author or differs between the two records. | The three acceptance scenarios and the changed completed-review path. |
| `agent--technical-role` | Performs the review, records the review context, and follows the served guidance that now allows a recorded replacement context. | Decides D3 and D5; the delta instruction scenario. |
| `givn-maintainer--owner` | Keeps the gate, its constraints, and its chapter consistent across changes. | TC-44 and §8.26b updates. |

## Visual Design Contract

- Interface: none
- Viewports: not applicable
- Design system: not applicable

The change adds no rendered screen. The remaining refusal text is unchanged.
