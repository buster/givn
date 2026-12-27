# Instruction: design-review

Stress-test the plan before the task list is written.

This review runs after design is complete and before tasks are written. Existing
code from earlier changes is expected and is context only: review the plan and
the expected components in `design.md`, never the as-built structure. If an
implementation already exists, ignore it for the architecture verdict; code that
contradicts the plan is a finding, not a design input.

Do not write `tasks.md` before this review signs off. The task list follows the
reviewed plan.

## Mandatory, non-skippable

Never skip this step. By default, perform it in the current context. If the
change records `Review kind: independent`, perform it in the one review context
described by `givn instructions review`; the same context also performs the
final review when it can be reused. When the first context cannot be resumed, a
replacement fresh context performs the final review and its context is recorded.
The gate checks the recorded review kinds, not the recorded context strings.
Do not start a separate design-review context.

Record the review context at the top of `design-review.md`, outside any code
fence:

```text
Review kind: self-review | independent
Author: <author id>
Reviewer context: <reviewer id>
```

## Small technical adjustments after sign-off

A small technical detail adjustment during implementation (a changed
step-definition file path, a renamed internal helper, an equivalent command
flag) that leaves observable behavior, external contracts, and component
interfaces unchanged is updated directly in `design.md` and checked by the final
review. It does not un-gate this review.

Re-run design-review only when the plan changes in substance: observable
behavior, external contracts, component interfaces, architecture boundaries, or
the test framework or strategy. Update `design.md` first, then re-run this
review (and reassess the arc42 chapters the change affects).

**Two phases, both required:**

### 1. Design review — relentless interrogation of the plan

A reviewer reads the full plan and produces a ranked list of questions with
recommended answers. The author then presents the questions to the user one at
a time, waits for each answer, and records the outcome.

Required branches — cover every one (or explicitly record "no issue found"):

- **Scope** — does the spec contain exactly what the proposal asked for? Nothing
  extra, nothing missing? Is "done" unambiguous?
- **Tech choices** — is the stack in design.md the right fit for the scenarios?
  Are there simpler alternatives that still satisfy all observable behaviours?
- **Missing scenarios** — are there observable behaviours implied by the proposal
  but absent from the spec? Error paths? Boundary conditions?
- **External contracts and test doubles**: identify every external service or
  protocol boundary. Verify that `design.md` names the authoritative contract
  source and the exact operations and fields used, and maps them to domain
  values. Verify that the test double is schema-faithful: it does not invent
  fields, combined shapes, or enum values the provider forbids, and it rejects
  requests the provider would reject. A design that relies on a permissive
  double, cannot cite the contract source, or has no malformed-request coverage
  is a finding. When there is no external boundary, record "no issue found".
- **Testability** — can every scenario actually fail in RED with no production
  code? Do the Then-steps assert concrete observable values, not just "it ran"?
  Does the design name a concrete strict-mode mechanism, a not-implemented stub
  pattern, and a single-scenario run command? Missing or vague on any of the
  three is a finding — it is the root cause of fabricated changes.
- **Test-suite shape:** reject a design whose runner lacks Scenario Outlines
  with Examples, Background, data tables, shared step definitions across
  capabilities, or strict undefined/ambiguous/pending failure. Reject a test
  plan whose classic unit tests duplicate behavior observable through Cucumber
  or lack a named production path that Cucumber cannot reasonably reach. Reject
  copied common step bindings per capability or a scenario-per-data-variant
  plan.
- **Two-test-level runner coverage** — read the design's runner command and confirm
  it executes the retained `givn/specs/**` component corpus, not only unit
  tests or the frozen `@e2e` package.
{{#if addons.ise}}
  When a `source:` root is replaced, its coupled step definitions, fakes, and
  fixture builders are rebuild work.
{{/if}}
  A design that leaves the component corpus without a runner is a finding, even
  when the change records `Behavior change: none` and skips delta specs.
- **E2E fidelity** — read the spec instruction served by
  `givn instructions specs --change <id>` and verify its normalized action
  scope, interface type, real driver, and primary-assertion rules are applied
  without redefinition. A silent redefinition, an HTTP/fetch plan for a
  browser UI, or duplicate coverage of one action is a finding.
- **Interaction Coverage** — the interaction inventory lives in the owning
  use-case document (`givn/specs/<usecase-id>/usecase.md` §Interactions), never in a `.feature` comment
  block. Every inventory entry must appear as a row in the design's
  Interaction Coverage Matrix; an entry without a matching row is a finding.
- **Risk** — what is the single most likely way this plan fails during
  implementation? What is the mitigation?
- **Use-case and Persona context** — confirm use-case identity, contract,
  capability ownership, typed relationships, confirmed Persona coverage, and
  explicit Persona reviews. Run the use-case scope rejection criteria from the
  review instruction (`givn instructions review`) against the use-case
  contract. Reject invented or silently promoted Personas and any use of
  Persona biographies as Gherkin actors.
- **Decision ledger** — verify that every proposal question ID (`D<n>`)
  resolves in the design's `## Decisions` ledger or is explicitly carried
  with a named owner, and that a seed-sourced question keeps its seed
  reference (`D2 (seed Q5)`). An unresolved, unrecorded item is a finding.
- **Component interfaces and Components** — apply `givn instructions
  architecture-principles` and check the design's `Component interfaces and
  Components` table. Every consumer use case touched by this change has a
  Component interface and exactly one implementing Component. One Component
  implements one Component interface and one named responsibility; a unit that
  implements more than one Component interface, capability, or external
  adapter is a finding. The Component interface is consumer-shaped: no
  implementation or framework types, no methods the consumer does not use, no
  future-use-case methods. Every Component interface can be replaced by a
  separate implementing Component later without changing its consumers. No
  consumer is planned to import a Component's implementation; the composition
  root and implementation tests are the only exceptions. A Component with a
  named responsibility and a consumer outside itself but no Component interface
  is a finding; an internal helper with no Component interface is correct. When
  the change has an external service or more than one external boundary, the
  design names each Component interface and adapter. A single-file
  implementation is accepted only for one external dependency and simple
  business rules; a complex change implemented as one unit is a finding.
- **Decision timing** — apply `givn instructions architecture-principles` to
  the change's open questions. A foundational question answered by usage
  is a finding. A carried question without default, trigger, switch cost, and
  owner is a finding. A scenario that depends on a carried answer is a finding.
  A speculative abstraction built for a carried or out-of-scope question is a
  finding. Component interfaces are current requirements and are never carried;
  a Component interface treated as an open question is a finding.
{{#if addons.ise}}
- **Ise rebuild decision** — run `givn instructions ise --change <CHANGE>` and
  apply its rules to these checks:
  {{#if ise.default_rebuild}}
  - **Skip source policy** — verify that a skip is valid only when the change
    has no planned and no actual path under `source:`. Inspect the planned
    paths in `proposal.md` and `design.md` and the actual change paths:
    committed, pending, and untracked changes; added, edited, and deleted
    paths; and both the old and the new path of a rename. A path is under
    `source:` when the
    existing `source:` matching in `givn/ise.yaml` covers it. The path name,
    the file extension, and the way the path is presented do not decide, and
    this rule adds no exception to that matching. An empty diff before
    implementation is no evidence, and a previous rebuild, green tests, or a
    rationale is not an exception. A concrete hit names the hit and forbids the
    skip. Unclear or contradictory evidence names the missing evidence and
    forbids the skip. Only a traceable no-hit finding permits the reviewed skip
    confirmation. Record the inspected paths and the concrete hit or the
    missing evidence in `design-review.md` as prose on a line separate from the
    exact `Rebuild skip confirmed: <reason>` marker line, and record the path
    finding in `design.md` under the enforced `Rebuild decision` record as
    prose separate from the `Rebuild skip reason:` line. Do not write
    `DESIGN-REVIEW: PASS` while this rule is open.
  {{/if}}
  - **Source boundary** — verify that the change maintains `source:`. Every
    path it adds, moves, or reveals inside a clearly evidenced replaceable
    boundary has a matching `source:` entry in `givn/ise.yaml`; a missing
    entry with a clear boundary is a finding, and Givn never infers one. A
    destructive root that the project and the change do not clearly evidence,
    added without human confirmation, is a finding, and so is a removed
    `keep:` or `e2e:` entry or an `e2e:`/`source:` overlap. An empty or stale `source:` is not a `skip` reason; using one to
    justify a skip is a finding. `guidance.default_rebuild` is a project
    setting, not a per-change `skip` switch, and editing it to avoid a
    decision is a finding.
  - With `ise` effective, verify that a rebuilding change records exactly one
    `Ise rebuild decision` as a `Decides D<n>` entry with one value on each
    axis: `Rebuild scope`, `Rebuild access`, and `Rebuild outcome`. An
    unresolved or unrecorded decision is a finding. A rebuilding change with a
    missing axis line is a finding, and a change that records a rebuild axis
    without rebuilding is a finding.
  - With `ise` effective, a rebuilding change without a `Rebuild execution`
    value is a finding, and a change that edits the configured fresh-context
    default to record a one-off rebuild request is a finding.
{{/if}}
- **Visual design contract** — for a change that introduces or visibly changes
  a screen, `design.md` must contain the `## Visual Design Contract` section
  with its `Interface:` line and `Screens:` line, or `Visual change: none` with
  a reason. When no approved design exists,
  the agent must propose two or three rendered options (style tiles or an
  equivalent rendered reference) and the user approves one; the approved
  direction is recorded in `design.md`. Without an approved contract,
  design-review does not sign off.
- **Deferrals** — a mandatory check may be deferred only after an operator question; record the operator's decision, otherwise do not sign off.
- **Persona review** — record, per persona, the relevance and evidence. A visual design contract for a rendered interface requires at least one confirmed Persona; `Interface: none` is exempt from the `PERSONAS:` gate. When no persona is confirmed, record the reason. A change with visible user or CLI text output names relevant Personas when they inform the design, without an artificial `PERSONAS:` entry for `Interface: none`.
- **Interface classification** — test the opposite classification before accepting a non-browser interface: a screen rendered in a browser is a Web UI, so a design that declares no browser driver must say why the opposite does not hold.
- **ADR qualification** — use the concise qualification recorded once in the
  change assessment (`arc42.md`) and delegate the full policy to the canonical
  Arc42 addon instruction (`givn instructions arc42-docs`). Check
  whether the recorded architectural commitment, real alternatives, durable
  consequence, and existing-decision search belong in an ADR or in an existing
  lower-level artifact. For every proposed `NEW_ADR`, require the explicit
  cheaper home: name the specific canonical artifact (feature specification,
  `design.md`, Arc42 chapter, process documentation, project documentation, or
  code) that would own the rationale instead. A missing cheaper home for a
  proposed `NEW_ADR` is a finding. A refinement amends an existing ADR; a
  replacement supersedes it. `Must be shared` is supporting evidence only.
  Do not demand a duplicate qualification worksheet or a second structured
  verdict: the assessment is recorded once, the ADR owns its rationale,
  alternatives, and consequences, and this review checks the recorded result.
  This policy is authoring guidance, not runtime enforcement, and this artifact
  must not copy the complete procedure.
{{#if addons.arc42}}
- **Architecture documentation (arc42)** — check the recorded assessment once
  and open only the affected chapters:
  1. Read `arc42.md`'s full 12-row impact assessment and the change's
     proposal.md/specs/design.md. Confirm every row has an explicit Yes/No and
     a reason. A missing row or a "No" with no reason is a finding. This is the
     single assessment; do not re-derive a second 12-row table.
  2. For every chapter marked "Yes": open the chapter file and confirm the
     content matches design.md, not placeholder text or a stale contradiction.
     A chapter file still byte-identical to the scaffold is a finding.
     - **Scan each opened chapter for ASCII art diagrams:** search for Unicode
       box-drawing characters (`┌┐└┘│─├┤┬┴┼╔╗╚╝║═╠╣╦╩╬╭╮╰╯`) and for
       multi-line blocks where lines begin with `+` or `|` and contain
       `---` or `===` (non-table pseudo-diagrams). If any are found, the
       content violates the diagram policy — treat this as a finding and
       require the diagram to be converted to Mermaid.
  3. Confirm the design contains no architecture fact that requires a chapter
     `arc42.md` marks "No"; an omission is a finding. Chapters marked "No" need
     no file inspection.
  4. Confirm every qualified ADR candidate in design.md has a MADR entry in
     chapter 09, and that any actionable, unresolved downside of that decision
     is reflected in chapter 11. Absence of a MADR for a non-qualifying design
     choice is correct when its canonical destination is recorded. Do not copy
     the canonical qualification procedure into this review instruction.
  5. The first completed change that introduces arc42 establishes all twelve
     chapters. Later changes verify only the affected chapters once; unchanged
     chapters need no repeated whole-baseline approval.
  `arc42.md`'s `STATUS: DONE` is a self-report from the same agent that
  wrote the docs — not verification; treat any mismatch, including a
  missing row, as a finding.
{{/if}}
{{#if addons.domain_modeling}}
{{#if addons.knowledge}}
- **Ubiquitous language** — confirm that the ubiquitous language is used consistently and recorded in the authoritative glossary (`knowledge/terms/TERM-*.md`) before sign-off. If the design introduces a term the glossary does not hold, or reuses an existing term inconsistently, raise it as a question — do not sign off.
- **Structural model** — confirm the structural owner (`knowledge/` domain records) reflects the design's boundaries and relationships, and that this change assessed its structural impact. A no-op document edit is not evidence of maintenance.
{{else}}
- **Ubiquitous language** — confirm that the ubiquitous language is used consistently and recorded in the authoritative glossary (`docs/glossary.md`) before sign-off. If the design introduces a term the glossary does not hold, or reuses an existing term inconsistently, raise it as a question — do not sign off.
- **Structural model** — confirm the structural owner (`docs/domain-model.md`) reflects the design's boundaries and relationships, and that this change assessed its structural impact. A no-op document edit is not evidence of maintenance.
{{/if}}
{{/if}}

If a question can be answered by exploring the existing codebase, explore it
and record the finding — do not burden the user with it.

### 2. Design updates — fix what design review found

After all questions are answered, the author applies the decisions:

- Update `design.md` if any tech decisions changed.
- Add missing scenarios to `specs/**/*.feature` with `@givn.added @wip` if any
  were identified; run `givn lint --change <id>` to confirm exit 0 or 2.
- **Never remove `@e2e` tags** from any scenario. If the e2e infrastructure is
  not buildable yet, record a tracked open question in `design-review.md` with
  a concrete date or condition for resolving it — never a tag removal. An
  `@e2e` scenario with an unconfigured runner is an unenforced gap; tag
  removal only hides it.
- Do not write `tasks.md` — that is the next artifact.
- Do not change the proposal unless design review revealed a fundamental scope
  mismatch and the user decided to fix it — flag that as a blocker instead.

**Rules:**
- Do not rubber-stamp. If the plan looks clean on first read, look harder.
- Design review is complete only when every branch has been walked and every
  question answered or flagged as a blocker.
- Sign off by writing `DESIGN-REVIEW: PASS` at the end of `design-review.md`
  only when every plan-review question is resolved, the review context is
  recorded, and all design updates are applied.
  Also require every carried decision to record its default, trigger, switch
  cost, and owner, and every declared Component interface to pass the
  Component checks. Write `DESIGN-REVIEW: FAIL` if any plan-review question
  remains unresolved, any carried decision is unrecorded, or any Component
  interface fails the Component checks.
