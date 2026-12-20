<!-- givn:base-sha256:1a599fae16610b2e281bad3952aab93623c5fb97301aada81e6ae30f08b88682 -->
# Use case: create-change

## Level

!

## Actors

- Developer
- Supporting: Authoring agent

## Goal

Create a change ready to carry from intent to executable specification.

The delta: an undeclared project is refused by the design gate and receives
only the declared visual contract guidance with a missing-declaration notice.

The delta: with the `clean-trunk` addon enabled, a new change starts on the default
branch, creates `givn/<slug>`, and a refused start names the blocking condition
and next action.

## Trigger

The developer starts a new change.

## Preconditions

- The project is initialized as a Givn project.
- With `clean-trunk` enabled, the project is a Git or Fossil checkout on the default branch with no uncommitted changes and no unarchived change on the default branch.
- For a corrective change, an observed difference between the frozen `End-to-end (E2E) test` result and the declared `Specification` exists and is available for classification.

## Main flow

1. The developer starts a change; when `clean-trunk` is enabled the system requires the default branch with no unarchived change, creates and switches to branch `givn/<slug>`, and then the system writes the scaffold with a stable identity and records the effective add-on set with the change.
2. The developer records the change's authoring decisions: the Ise rebuild
   decision when the change rebuilds, and, when the change responds to an
   observed difference, exactly one `Rebuild finding` outcome before any fix;
   the system requires the decision as the design's decision-ledger entry and
   keeps the classification with the corrective change.
3. The developer reads the artifact guidance; the system keeps one canonical
   policy per topic, states the declared E2E package boundary there, and
   points derived guidance at it.

## Extensions

- 1: the requested identity is invalid → the system rejects it and leaves the project unchanged; protects the minimal guarantee.
- 1: with `clean-trunk` enabled, the checkout is on another branch, has uncommitted changes, has an existing `givn/<slug>` branch, has no version control, or the default branch carries an active change or an unproven archive candidate → the system refuses before creating a branch or change directory, names the blocking condition and offending change or branch, and gives guidance for humans and the agent; protects the minimal guarantee.
- 2: the `Rebuild finding` outcome is `implementation bug` → the change's proposal carries no corpus or E2E suite edit and the difference returns to the agent inside the working-tree rebuild; recovers the classification without a corpus edit.

## Rules

- Change identities are stable kebab-case values.
- Generated thin skills are synchronized from canonical source assets; detailed rules have one served owner per topic, with no separately generated command surface.
- Managed bootstrap owns loading the effective dialog policy before the first user-facing question once per context, independently of optional addons and named workflows; reload it if lost. Skills contain no repeated policy-loading, handoff, or delegation boilerplate.
- Before the first question of an indexed type in a context, read its companion regression examples: scope approval, target selection, behavior choice, persistent-format commitment, or discoverable diagnosis. Ask one question at a time; retained policy and examples need not be reread for every question.
- Project-owned skill replacements stay authoritative without injected policy text; user-owned legacy command files are neither generated nor mutated.
- Dialog supplies decision-critical facts, concrete consequences, material revision costs, and proportional clarification; discoverable facts are researched rather than delegated to the user as questions.
- A change proposal carries one release note. Plan coherent named behavior batches with scenarios, validation, and intended commit boundaries; each completed batch's explicit-path revision uses the release note as subject and identifies the batch in the body, or the scenario title for a single-scenario batch.
- Actual behavioral RED runs before production edits; actual GREEN and REFACTOR checks are recorded compactly. Existing-behavior regressions may pass immediately without a production edit for that requirement; skipped RED is admitted, never reconstructed. Record the actual completed batch revision before checking off its scenario tasks.
- Regular and E2E executions use two commands: `verify.command` runs the `non_e2e` test level and `verify.e2e_command` runs only `@e2e`. The E2E execution runs the declared `e2e` package and links no production source. Equal counts or command strings do not invalidate honest isolation; required executions still require zero failures and skips without an extra isolation run.
- Justified E2E reclassification aligns inventory, tasks, and review reasons and retains exactly one smoke for each real action; tags are never removed merely to evade verification.
- Evidence matches the actual product interface: a real browser may render static content without invented state changes; a library's public API may be called in-process only from the declared `e2e` package; a call that needs production source becomes a component scenario; CLI uses the binary and services their public protocol. Isolation, twins, and full-stack infrastructure are required only for dependencies that exist. Preserve applicable visual contracts, baselines, screenshots or transcripts, and honest obstacle reporting.
- The scaffold records the effective add-on set with the change, so a change started while `ise` is off carries `ise: false` and no `ise` gate appears halfway through.
- A change that rebuilds records one `Ise rebuild decision` with the three axes `Rebuild scope` (`component` or `system`), `Rebuild access` (`working-tree` or `clean-room`), and `Rebuild outcome` (`adopt` or `discard`); a change that does not rebuild records no Ise rebuild decision and no rebuild axis.
- The decision is the design's existing `Decides D<n>` entry; it names the affected consumers, the persisted state, and the rebuild boundary, and it adds no mandatory design field; a rebuilding change also records one `Rebuild execution` value of `fresh context` or `same context`, following the configured fresh-subagent default unless the human requests otherwise, with the reason when a requested fresh context cannot start, and that value is not an axis.
- When the project has `ise` enabled, the change lock does not record `ise:false`, and `guidance.default_rebuild` is true, the design also records a distinct `Decides D<n>` entry named `Rebuild decision: rebuild` with a non-empty `Rebuild targets` list, or `Rebuild decision: skip` with a non-empty `Rebuild skip reason`. The existing three-axis `Ise rebuild decision` remains the rebuilding record: a rebuild records both the three-axis record and the enforced `Rebuild decision`, while a skip records only the enforced record and no rebuild axis. Every target is a project-relative path under a configured `source:` entry and outside every `keep:` and `e2e:` entry. The enforced record is not required when the project is off, the change lock is `ise:false`, or `default_rebuild` is false, absent, missing, or invalid; with the project off or the lock false the new code reads no Ise file, and with the inactive forms the existing design output, history, and instruction surfaces are unchanged.
- A `Rebuild decision: skip` is an exception for a change that cannot or must not rebuild. The reason names the actual scope; a skip is confirmed in design-review.md and review.md with a matching `Rebuild skip confirmed: <reason>`. Design review keeps a skip without the confirmation a finding.
- The design and design-review guidance carry the short enforced section with the effective `scope`, `fresh_subagent`, and `default_rebuild` values, the decision fields, and the two evidence commands. A rebuild with `fresh_subagent` true records the same `Rebuild execution: fresh context` in design.md and review.md, and review.md carries a matching recorded session or subagent reference for the change. A session reference matches a change-scoped reported session title; a subagent reference matches a change-scoped subagent name. A name-only session entry, or a same-named entry from another change, is not a match; a fresh-context claim without that matching reference is a finding. The record is evidence of the context, not technical isolation or non-tampering.
- An explicit human request overrides the configured fresh-subagent default in either direction without editing `givn/ise.yaml`; design review reports an edit made to record a one-off request as a finding.
- An unresolved or unrecorded Ise rebuild decision, or a rebuilding change with a missing axis, is a design-review finding, not a missing artifact.
- A single-component rebuild with `Rebuild access: working-tree` and `Rebuild outcome: adopt` writes the updated Specification as the active change's delta, keeps the previous implementation in revision history, removes that Component's Source code and coupled unit tests from the project working tree, rebuilds the replacement there without consulting that history, verifies it against the active delta and the applicable End-to-end (E2E) scenarios, commits the replacement, and archives once; no rebuild directory, candidate revision, early archive merge, generated rebuild lockfile, repository view that hides history, or sandbox is required.
- A passing working-tree verification proves the replacement's tested behaviour, not that the Specification alone was sufficient, because the previous implementation stays accessible in history; the review states that limitation.
- If the Specification or the End-to-end (E2E) suite changes after the rebuild starts, the change records a new frozen revision and reruns the relevant verification against it.
- Prose writes `Ise rebuild decision` in full, and says `single-component rebuild` or `whole-system rebuild`; a bare `decision` names no domain decision.
- A `Rebuild finding` record holds exactly one of `spec gap`, `implementation bug`, `e2e test bug`, or `irrelevant deviation`, recorded before any fix.
- The record names the artifact that is wrong, not who found it.
- Only `spec gap` is a gap in the Specification; an `e2e test bug` is a gap in the test, an `implementation bug` is a gap in the build, and an `irrelevant deviation` is no gap at all.
- A corrective proposal names the record and its outcome: an outcome of `spec gap` or `e2e test bug` carries the corpus or E2E suite edit in that change; `implementation bug` returns to the agent inside the working-tree rebuild; `irrelevant deviation` is recorded in the corpus.
- A `Rebuild finding` of `e2e test bug` recorded during a rebuild stops that rebuild, and the rebuild restarts after the E2E test is corrected. The `e2e` package is part of the Specification, so the corrected test is a Specification correction, not an exception to the freeze.
- No difference is closed as silent drift.
- The `specs` instruction owns the canonical `@e2e` policy; the design, steps, and review instructions point at it and do not restate it.
- With `ise` effective, the canonical `@e2e` policy states that the declared `e2e:` entries hold the runner and every `@e2e` step definition; that package links no production source, `verify.e2e_command` runs it, and an unbound or skipped step fails the run.
- Feature files stay shared, so an `@e2e` scenario and a component scenario may live in one `.feature` file; no phrase-uniqueness rule applies, because a step definition in the declared package cannot reach production source.
- Component scenarios stay in the Specification unchanged; only their step definitions, fakes, and harness are implementation, and a new feature's step bindings are expected.
- Only the `End-to-end (E2E) test` package, as the declared `e2e:` entries resolve it, is frozen as acceptance authority during a rebuild.
- The `ise` instruction states the same two-layer test boundary: `@e2e` scenarios run from the declared package and survive a rebuild, while component scenarios stay in the Specification and only their step definitions and fakes are replaceable.
- The `ise`-effective policy content, the `ise`-off allowance, and the `ise` instruction's two-layer wording are variants of the canonical-guidance action; they add no interaction-inventory entry and are regular scenarios.

- A declared `web` or `tui` project change carries a fail-closed `Visual Design Contract`; a backend-only change records `Visual change: none` with a reason once the durable visual structure exists, a fresh UI change establishes that structure, and an ISE rebuild never records `Visual change: none`.
- A project that starts as a library may declare `user-interfaces: [none]` and later change the declaration to `web` or `tui`; from that point its first UI change triggers the same structure requirement.
- A `Visual reference step` is the explicit `@e2e` step `record visual reference "<canonical path>"` naming `docs/design/screens/<screen>/<screen-capture-size>--<state>.png`; the path key is the viewport pixel size for `web` and the terminal cell grid for `tui`, and the PNG dimensions equal the declared pixel size (viewport pixels for `web`, mapped `pixels` for `tui` cells); every affected screen state named in the design has one, duplicate targets refuse, and removed canonical references are listed by the change.
- Served design, steps, specs, and review guidance prescribes PNG screen references only at `docs/design/screens/<screen>/<screen-capture-size>--<state>.png` and `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png`; it never presents SVG or a format placeholder as an option, and it distinguishes terminal cells from PNG pixels with a TUI token example such as `cells` `80x24` and `pixels` `800x480`.
- Served visual contract guidance serves only the declared form: a declared project (using the effective declaration for `--change`) receives `Interface: web | tui | cli | none`, `Screens:`, `Removed references:`, `Visual change: none`, and `Visual change reason:`; an undeclared project receives the same declared form plus a notice that the legacy visual path is rejected in Givn 1.1.0 and names `user-interfaces`. The legacy form never appears in rendered guidance.
- An undeclared project running `givn check design` is refused with the named missing `user-interfaces` declaration and the Givn 1.1.0 legacy-path rejection; no legacy `Interface: web | terminal | none` contract is accepted.
- An undeclared project's served design, steps, specs, and review guidance shows the declared form with a missing-declaration notice and never the legacy `Viewports:`, `States:`, or `Design system:` form.
- A declared project still refuses `Viewports:`, `States:`, `Design system:`, and `Interface: terminal` with the named declared replacement.
- An undeclared project is refused by `givn check design` with the shared legacy-path refusal naming `user-interfaces` and Givn 1.1.0; its design is never accepted through a legacy contract.
- With the `clean-trunk` addon disabled, new-change behavior is unchanged and no branch is created.
- With `clean-trunk` enabled, a new change runs from the default branch on a clean checkout; Git resolves the default branch from the repository (`main` or `master` when no remote default is recorded) and Fossil uses `trunk`.
- With `clean-trunk` enabled, the change branch is `givn/<slug>` from the change identity; an existing branch of that name refuses the start.
- With `clean-trunk` enabled, an active change under `givn/changes/` and an archive candidate under `givn/archive/` without a proven archive on the default branch are unarchived and block a new change; proven and legacy archives do not block.
- A clean-trunk refusal names the blocking condition, the offending change identity or branch, and the next action: switch to the default branch, commit or stash, finish or resume the archive on its branch, or remove the existing branch.

## Examples

- A formatting fix records no Ise rebuild decision; tasks 2 and 3 realize it, and no rebuild runs.
- A clean-trunk project on `main` runs `givn new add-user-auth`: Givn creates and switches to `givn/add-user-auth` and writes the change scaffold there; running the same command on another branch or with an active change on `main` exits non-zero with guidance and creates nothing.
- A key-parser swap records `Decides D4` with `Rebuild scope: component; Rebuild access: working-tree; Rebuild outcome: discard`; tasks 3 to 5 realize it, and neighboring Component interfaces keep their wording.
- A whole-system rewrite records `Decides D1` with `Rebuild scope: system; Rebuild access: working-tree; Rebuild outcome: adopt`; tasks 2 to 9 realize it.
- A parser swap recorded as `Rebuild scope: component; Rebuild access: working-tree; Rebuild outcome: adopt` updates the parser's scenarios in the active delta, removes `src/parse.rs` and its unit tests from the working tree, rebuilds the file there, passes the delta and E2E scenarios, commits the replacement, and archives once; the review states that the passing checks prove behaviour, not that the Specification alone was sufficient.
- A rebuild reports a missing exit code that the Specification never named: the record reads `Rebuild finding: spec gap`, and the corrective change adds the rule to the corpus. If the Specification named the exit code, the record reads `Rebuild finding: implementation bug`, and the builder fixes it in the working tree with no corpus edit.
- An undocumented column-spacing change that no consumer depends on records `Rebuild finding: irrelevant deviation` and is added to the corpus.
- A project whose `e2e` package imports a production module violates the canonical policy; the step moves to a component scenario or drives the product through its real interface. An `@e2e` scenario and a component scenario may stay in one `.feature` file, because the package boundary, not the file, decides what the E2E runner executes.
- A served `ise` instruction that called component scenarios implementation is corrected: component scenarios stay in the Specification unchanged, and only their step definitions and fakes may be rewritten inside the component boundary.
- A change started while `ise` is off records `ise: false`; enabling `ise` during that change is refused as an add-on change until the change ends.
- A developer creates a multi-word change without manual scaffolding.
- An author entering through a skill relies on managed bootstrap to load dialog once before the first question and reads the relevant indexed companion examples; the skill does not carry a duplicate policy block.
- Two scenarios in one behavior batch share its actual implementation or regression-test revision; a maintenance batch with no behavior change does not invent delta scenarios.
- A static browser page is verified in a real browser, while a library without a service is exercised through real public API calls from the declared E2E package without inventing server infrastructure.

## Minimal guarantee

The project remains unchanged when an invalid identity is rejected.

## Success guarantee

The project has the requested change, ready to carry from intent to
executable specification; the change's authoring contract requires one Ise
rebuild decision in the design ledger when it rebuilds, a corrective change
names one `Rebuild finding` outcome, and the canonical `@e2e` policy states the
declared package boundary.

## Personas

- developer--primary-user
- agent--technical-role
- givn-maintainer--owner

## Capabilities

- visual-reference-step
- change-release-note
- ise-rebuild-decision
- create-a-change
- prose-consolidation
- rebuild-finding
- visual-design-contract

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| prose-consolidation | request canonical E2E guidance | Canonical E2E policy is emitted by specs instructions |
| prose-consolidation | synchronize and inspect generated E2E guidance | Generated guidance points to the canonical E2E policy |
| visual-design-contract | request the design guidance for a visual interface | Author requests the visual design contract guidance |
| visual-design-contract | read the synchronized design and step guidance | Synchronized guidance defines the contract approval and capture mechanics |
| change-release-note | create a change | A new change's proposal carries the release-note field |
| change-release-note | read the proposal guidance | The proposal guidance requires a release note |
| change-release-note | read the generated implementation guidance | The generated implementation guidance shares the release note |
| ise-rebuild-decision | read the design guidance for a rebuilding change (design-review guidance and the three axes are variants) | The design guidance requires one Ise rebuild decision for a rebuilding change |
| rebuild-finding | read the review guidance after a rebuild (the proposal guidance and the four outcomes are variants) | The review guidance requires one rebuild finding outcome before any fix |

| visual-reference-step | add a visual reference step mid-scenario | Consumer records a visual reference step and validates its canonical path |
| create-a-change | start a change on the default branch (clean-trunk enabled; blocked preconditions are variants) | Consumer starts a change on the default branch and Givn creates the change branch |

## Includes

- fragment: support

## Extends

- none

## Out of scope

Implementing the change's product behavior; archiving the change
(`archive-change`); managed upgrade (`maintain-project`); the `@e2e` boundary
gate and the verification receipt (`verify-change`); declaring the
`keep:`, `e2e:`, and `source:` entries (`configure-ise`).

## Diagram

```mermaid
flowchart LR
  Dev((Developer)) --> New[[Create change]]
  New --> Strategy[[Record the Ise rebuild decision]]
  New -->|corrective change| Gap[[Name one Rebuild finding outcome]]
  Strategy --> Guidance[[Read canonical guidance]]
  Gap --> Guidance
```
