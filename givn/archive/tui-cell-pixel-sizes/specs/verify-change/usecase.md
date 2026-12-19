<!-- givn:base-sha256:3580f98986f747b0dd74b3efd6fe4c96cd64d12a8fb3cd13fafdb0b0ad008e40 -->
# Use case: verify-change

## Level

!

## Actors

- Developer
- Supporting: Reviewer

## Goal

Check a change for structural validity, applicable verification evidence, and completed review without treating advisory structural matches as proof or blockers.

The delta: the visual gates refuse an undeclared legacy project; the review
gate's E2E smoke and guidance cover the declared path only.

## Trigger

The developer requests verification of a change, records a visual approval decision, or runs the project-health check.

## Preconditions

- The change artifacts and active specifications are available.
- When the `ise` addon is effective, the project declares its `keep:` and `e2e:` entries and replaceable `source:` roots (`configure-ise`).

## Main flow

1. The developer selects an explicit check; the system reads its applicable
   specifications and workflow artifacts and, when the `ise` addon is
   effective, the project's declared Specification.
2. The system collects independent cheap structural, identity, integrity,
   relationship, and capability-routing failures; checks depending on failed
   prerequisites are reported as not performed. When the `ise` addon is
   effective, this pass also holds the declared `e2e` boundary: every declared
   `e2e` entry must be disjoint from every `source:` entry.
3. For changed-scenario verification, the system clears prior runner output and
   captures the revision, selected delta features, runner command, and relevant
   inputs before execution.
4. The system requires fresh valid passing results and stable inputs after
   execution before issuing a bound receipt. An explicitly declared
   no-behavior-change change without deltas records changed-scenario
   verification as not applicable.
5. Completed-review checks inspect the review and applicable existing
   verification evidence, report blocking findings and the net delta, and
   execute no verification suite.
6. A bare check instead prints non-executing guidance to explicit checks,
   labeling which commands execute runners; it executes neither configured
   hooks nor runners.

## Extensions

- 1: the `ise` addon is effective and the declared Specification is absent or unreadable → the checks that read it are reported as not performed and the missing Ise configuration is named; protects the minimal guarantee.
- 1: the developer selects the specification-health check and the `ise` addon is effective → the three Ise-configuration findings are reported as advisory and the lint exit code is unchanged; protects the minimal guarantee.
- 2: a structural or integrity prerequisite fails → independent cheap errors are reported together and dependent checks are marked not performed; protects the minimal guarantee.
- 2: the declared `e2e` boundary overlaps `source:` in either direction → the check refuses, names the overlapping path and the declared entry, and issues no receipt; protects the minimal guarantee.
- 2: the Ise configuration cannot be read → the check refuses because the boundary cannot be proven, names the Ise configuration, and issues no receipt; protects the minimal guarantee.
- 3: tested inputs change during execution → no passed receipt is issued for those changed inputs; protects the success guarantee.
- 4: fresh output is missing, malformed, has unreconciled or zero counts, or reports failures → verification fails without a passed receipt; protects the success guarantee.
- 4: no delta exists without an explicit no-behavior-change declaration → verification refuses without substituting a permanent full-suite run; protects the success guarantee.
- 5: a required long-scenario disposition, actual review verdict, or README-impact decision is missing or invalid → completion is blocked; protects the success guarantee.
- 5: applicable verification evidence is missing or stale → completion is blocked; protects the success guarantee.
- 5: the frozen `visual-approval` policy is `required` and the `Visual approval receipt` is missing, rejected, or stale → completion is blocked and an agent-written `VISUAL-REVIEW: PASS` is insufficient; protects the success guarantee.
- 5: a required approval request or receipt is malformed or carries an unsupported digest version → completion is blocked; protects the minimal guarantee.
- 5: visual approval is not required, the change records `Visual change: none`, or the project declares `none` or `cli` → no approval receipt is required; an undeclared legacy project is refused by the visual review gate instead; protects the minimal guarantee.

## Rules

- Structural failures outrank advisory findings; use-case schema and capability-routing failures are reported in one pass with the root cause first.
- Typed relationships resolve only within their declared use-case or fragment namespace. Extends cannot target a fragment; use-case Includes and Extends edges participate in cycle detection, while fragment inclusion does not invent a use-case edge.
- Interaction coverage matches capability plus scenario identity, including declarations owned by fragments; a same-titled scenario in another capability is not evidence.
- Shape matches are explicit advisory discovery only, with no mandatory disposition table and no review or archive veto. Outline reports likewise require no verdict, metric waiver, or fresh reviewer context.
- A scenario exceeding the length limit requires an explicit split or keep decision. Keep needs a brief reason; a chosen split must be completed before sign-off.
- Each checked scenario records its actual reachable batch revision containing its implementation or regression test. Multiple scenarios may share that revision; task-only, tag-only, and comment-only revisions are not behavior evidence.
- Plan a coherent named behavior batch and record actual RED, GREEN, and REFACTOR checks as they happen. No separate phase revisions, per-scenario production diff, retrospective commit-shape gate, or reconstructed TDD history is required.
- Implementation verification supplies evidence before review is written. Review consumes that evidence and records findings and a verdict; completed-review checks require neither an unwritten review during implementation nor a future archive receipt, and rerun no suites.
- A review PASS requires current green change-scoped evidence when applicable; an explicit no-behavior-change result without deltas is not applicable instead. Identity and integrity checks remain applicable independently of delta paths, and archive retains its merged-candidate verification.
- Receipts bind inputs captured before execution, not inputs first observed afterward. Relevant executable changes make evidence stale; documentation-only or evidence-only revisions can reuse unchanged tested inputs. This contract does not authenticate arbitrary runner honesty.
- Actual verdict declarations are parsed consistently: comments and fenced examples are ignored, conflicting actual verdicts fail, and negated or substring PASS prose is not a verdict.
- The README-impact decision remains a blocking completed-review requirement.
- Expensive execution remains fail-fast; collecting independent cheap diagnostics adds neither new gates nor extra verification runs.
- The declared `e2e` entries and `source:` entries are disjoint by project-relative path and glob: no matched `e2e` path lies under a `source:` entry, and no matched `source:` path lies under an `e2e` entry. The root path `.` covers every path beneath it.
- Feature files stay shared, so an `@e2e` scenario and a component scenario may live in the same `.feature` file; the tag is the acceptance scope, not a file boundary.
- With the `ise` addon effective, the change check requires `givn/ise.yaml` to load and the `e2e:` and `source:` entries to be disjoint. It reads no package manifest, dependency graph, import, or runner-token shape.
- The overlap comparison is lexical and static: it matches declared paths and globs against the project tree. A declared entry that matches no path is an advisory on the specification-health check and no refusal on the change check.
- The three Ise-configuration findings are advisory on the specification-health check: a declared `keep:` or `e2e:` path missing from the tree, a `.feature` file outside the `keep:` globs, and an `e2e:` path that overlaps `source:` in either direction. The feature-retention scan excludes the active-change tree and the archive, so only permanent behavior is compared.
- One Ise-configuration reader owns the condition text. The specification-health check renders the project-level placement conditions as advisory findings and vetoes nothing; the change-scoped tasks check renders the change-level overlap conditions as refusals. A malformed Ise configuration remains its own blocking error.
- Advisory findings are rendered with `Severity::Advisory` and never change the lint exit code; checks that refuse on blocking findings keep their refusal.
- The specification-health check reports the project-level Ise-configuration state and vetoes no change, review, or archive. The change-scoped tasks check reads the Ise configuration only while the change's locked add-on set has `ise` effective.
- When the project has `ise` enabled, the change lock does not record `ise:false`, and the present Ise configuration resolves `guidance.default_rebuild` to `true`, the change checks enforce the distinct `Rebuild decision`; the three-axis `Ise rebuild decision` remains a separate rebuilding record. `givn check design` evaluates the project guard and change-lock guard first: with the project `ise` off or the lock `ise:false` it returns before reading or validating `givn/ise.yaml`; with the guards passed and missing, invalid, false, or absent configuration it keeps its current result. Only when active does `check design` call the strict preflight and require exactly one `Rebuild decision: rebuild` or `Rebuild decision: skip`; the preflight refuses either shape while `source:` is empty, before either decision is accepted. A rebuild requires a non-empty `Rebuild targets` list of project-relative paths under a configured `source:` entry and outside every `keep:` and `e2e:` entry, plus `Rebuild execution: fresh context` or `Rebuild execution: same context`. A skip requires a non-empty `Rebuild skip reason`. The preflight is a declaration check only: the planned and actual path review behind a skip remains a manual review duty.
- `givn check review` additionally requires Givn-recorded targeted evidence for a successful `givn ise clean` that removed a matching path for every declared target and removed at least one file, and a later successful `givn ise check --since` with the same base revision and both frozen sets at `match`. Each targeted entry must have a successful command entry with the same process-local `invocation`; the check entry's declared targets must equal the latest clean's declared targets, and an empty check set cannot cover a non-empty clean. A skip requires a matching `Rebuild skip confirmed: <reason>` in both design-review.md and review.md. A `fresh context` claim requires the same `Rebuild execution` value in review.md and design.md plus a matching change-scoped reported session title or subagent name; a name-only session or a same-named entry from another change does not match.
- The enforcement refuses with a clear error naming the missing field, target, evidence, or source, and exits non-zero. It never rewrites design.md or review.md and never runs `givn ise clean` or `givn ise check`.
- With the project off or the change lock false, the new enforcement check reads no Ise file and the existing check behavior is unchanged; with the guards passed and `default_rebuild` false, absent, missing, or invalid, the new gate stays inactive. The old lock-authoritative ISE preflight keeps its current errors. A malformed or absent Ise configuration on an `ise`-effective change is a named refusal on the existing paths, not an inactive new gate.
- A malformed Ise configuration is an error of the Ise configuration's own contract: the check names the offending key or path and exits nonzero. It is not one of the three advisory findings.
- An empty entry list retains nothing and produces no finding. A project or change with `ise` off never reads the Ise configuration, even when a file is present.
- An `ise`-effective project whose Ise configuration is absent or unreadable receives a blocking Ise-configuration error naming the path on the existing `givn lint`, `check tasks`, and `check review` paths; the Ise configuration checks are reported as not performed and no advisory finding is computed from a partial entry set. The load runs before the empty-feature early return, so a project with no `.feature` file still reports it. `givn check design` is not one of those paths: it uses the lenient opt-in read, and an inactive missing or invalid file adds no error.
- A change whose locked add-on set has `ise` off writes the same receipt fields as an `ise`-effective change, including both delta test-level outcomes. No E2E identity field exists; legacy receipts that carry one remain readable because unknown fields are ignored.
- The change receipt binds the `non_e2e` and `e2e` delta test levels, their command digests, and their `test_level_evidence`. A test level without a delta scenario is recorded as not applicable. Archive applies the same two test levels to the merged corpus.
- The declared `e2e` paths are the project's acceptance authority. The paths are project-relative and may name a directory, a file, or a glob; no manifest, package name, or language-specific convention is required.

- For a declared `web` or `tui` project, visual evidence lives under `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png`; completeness validates every visual reference step, the PNG header and dimensions against the declared pixel size (viewport pixels for `web`, mapped `pixels` for `tui` cells), and duplicates; a dimension mismatch names the expected pixels, the `tui` cells when applicable, and the actual pixels; an SVG screen reference path is refused as malformed; `givn check review` generates `visual-diff.md` with new, changed, and removed pairs.
- `visual-diff.md` embeds the before canonical Screen reference through a relative link from `../../../docs/design/screens/...` and the after visual evidence through `evidence/visual/screens/...`; a new entry embeds only after, a removed entry embeds only before, and the report stays deterministic.
- The `visual-approval` policy is the top-level scalar key in `givn/config.yaml` with accepted values `required` and `optional`; an absent key resolves `optional` and never requires a receipt, and an invalid value is refused by name without rewriting the file. `givn/ise.yaml` never carries the key; the strict Ise configuration refuses it as an unknown key. The resolved policy is frozen in the change `config-lock.yaml` when the change starts, so a mid-change edit cannot disable or enable it for that change; a lock without the field resolves `optional`. Existing declared projects and legacy projects without the key remain not required. The policy and generic approval mechanism are core visual contract and work without the `ise` addon; ISE-specific rebuild approval rules, gates, and guidance appear only while `ise` is effective for the change.
- `givn visual request --change <id>` refreshes the deterministic `visual-diff.md`, computes the versioned visual approval digest, and writes a pending `Visual approval request` at `verification/visual-approval-request.json` under the change directory with `schema`, `change`, `request_id`, `status: pending`, `digest_version`, `digest_algorithm`, `digest`, and `requested_at`. The request refuses a legacy, `none`, or `cli` change and a change with no visual diff.
- The approval flow is harness-neutral and agent-mediated. The agent shows `visual-diff.md` (with its before and after screenshot embeds) to the human in the harness or ACP client in use and asks for approval; instructions and skills serve that human question and Givn builds no harness-specific plugin. `givn visual approve --change <id>` and `givn visual reject --change <id>` record the answer in `verification/visual-approval-receipt.json` with `schema`, `change`, `decision` (`approved` or `rejected`), `digest_version`, `digest_algorithm`, `digest`, `request_id`, `timestamp`, `approval_channel` (`agent-mediated` by default; optionally `tty` only from a human terminal command requiring an interactive terminal), and an optional `note`. Writing the request or receipt never invalidates change verification because the change `verification/` directory is an evidence path; no cryptographic unforgeability is claimed.
- The visual approval digest is version 1 SHA-256 over a canonical length-delimited byte stream with a version prefix covering the deterministic `visual-diff.md` content, `docs/design/design-system.md`, and sorted `docs/design/screens/**/*.md` path-and-content records. It excludes all binary screenshot files, `docs/design/tokens.json` in version 1, production source, tests, `review.md`, `design.md`, verification request and receipt files, and commit hashes. A missing or unsupported digest version is refused.
- A request is stale when the recomputed digest differs from the request digest; an approval or rejection without a pending request or with a stale request refuses and writes no receipt. A receipt is stale when the recomputed digest differs from the receipt digest or its digest version is unsupported; a malformed receipt refuses. Rerunning tests with the same screenshot paths and unchanged visual Markdown keeps the request and receipt valid; changing `visual-diff.md`, `docs/design/design-system.md`, or a `docs/design/screens/**/*.md` file invalidates them. Version 1 accepts the limitation that an in-place screenshot pixel change with unchanged visual Markdown does not invalidate the receipt.
- When the frozen policy is `required`, `givn check review` and `givn archive` (fresh archive and archive resume) refuse a missing, rejected, or stale `Visual approval receipt`, and an agent-written `VISUAL-REVIEW: PASS` alone is insufficient. When the policy is `optional` or absent, no receipt is required. A backend-only declared change with `Visual change: none` has no visual diff and needs no receipt. An undeclared project is refused by the visual review gate and archive with the named legacy-path refusal; declared `none` and `cli` keep their existing contracts. For an ISE rebuild, `Rebuild outcome: discard` may proceed with the visual diff report and no receipt; `adopt` and archive promotion follow the policy.
- An undeclared project's `givn check design`, `givn check review`, and `givn archive` refuse the legacy visual path with one named refusal naming `user-interfaces` and Givn 1.1.0; `givn status` remains a readable report and historical archived changes stay readable and untouched.
- Served visual guidance for an undeclared project serves the declared contract form with a missing-declaration notice and never the legacy form.
- Review guidance serves the agent-mediated request, approve, and reject commands, the digest scope and staleness rule, and the `optional`/`absent` no-receipt rule in the declared visual branch; the ISE rebuild approval rules appear only inside the effective `ise` condition.
## Examples

- A project's `keep:` globs miss `tests/features/extra.feature`: `givn lint` prints an advisory finding naming the file, and the exit code stays 0.
- The developer declares `docs/performance.md` under `keep:` while that file does not exist; `givn lint` reports the missing path as advisory and still exits 0.
- One path is declared twice under `keep`; the strict loader refuses the repeated key. A path declared once is not reported as a duplicate.
- A Python project declares `e2e: ["tests/e2e"]` and `source: ["src/**"]`, holds no `Cargo.toml`, and `givn lint` reports no advisory.
- The developer declares `e2e: ["tests/e2e"]` and `source: ["tests/**"]`; `givn lint` reports that the e2e path sits under a source root, and still exits 0.
- A project deletes `givn/ise.yaml` while `ise` is effective; `givn lint` exits nonzero, names the path, and reports the Ise-configuration checks as not performed instead of computing advisory findings.
- The same project runs `givn check review --change <id>`: no Ise-configuration finding becomes a blocking review finding unless the change's locked add-on set has `ise` effective.
- An `ise`-effective change declares `e2e: ["tests/e2e"]` and `source: ["tests/**"]`: `givn check tasks` refuses, names `tests/e2e` and `tests/**`, and writes no receipt.
- An `ise`-effective change declares `e2e: ["."]` and `source: ["src/**"]`: `givn check tasks` refuses because the source root sits under the declared e2e path.
- A TypeScript project declares `e2e: ["tests/e2e"]`, has no package manifest, and configures `verify.e2e_command`; a delta without `@e2e` scenarios records the `e2e` test level as not applicable and still passes.
- The declared `e2e:` entry matches no project path; `givn lint` reports the missing path as advisory, and `givn check tasks` does not refuse.
- A legacy archived receipt still carries `e2e_identity` and `e2e_scope`; the current reader ignores both unknown fields without a parse error.
- Two checked scenarios share one reachable revision containing their regression tests; no separate production edit or phase commit is demanded.
- A long atomic import scenario records keep with a brief reason; a shape-matching short scenario needs no disposition.
- `givn check` explains that no checks ran and distinguishes static checks from runner-executing checks.
- A declared web change under a required policy writes a pending request, the human approves through the agent, the receipt records `approved` with the `agent-mediated` channel, and `givn check review` passes.
- A legacy project runs `givn check review` or `givn archive`: the command exits non-zero, names `user-interfaces` and that the legacy visual path is rejected in Givn 1.1.0, and leaves the change and archived history untouched.
- A human rejects the pending request; the receipt records `rejected` and `givn check review` refuses even with `VISUAL-REVIEW: PASS`.
- A screen description changes after approval; the recomputed digest differs and `givn check review` refuses the stale receipt.
- Tests rerun with the same screenshot paths and unchanged visual Markdown; the approval receipt stays valid, while an in-place screenshot pixel change with unchanged Markdown also keeps the version 1 receipt valid.
- A project sets `visual-approval: required`, starts a change, and later edits the key; the change keeps its frozen policy and the next change resolves the edited value.

## Minimal guarantee

An invalid explicit check cannot pass; a bare check never implies verification
success or executes hooks or runners; an advisory finding never converts a
satisfiable request into a refusal.

## Success guarantee

The developer receives applicable, fresh, input-bound verification evidence or
actionable failures, with advisory findings and not-applicable checks
distinguished from completed proof. With the `ise` addon effective, the
specification-health check names the state of every declared entry, the tasks
check refuses a path or glob overlap between `e2e` and `source:`, and the
evidence carries no language-specific identity.

## Personas

- developer--primary-user
- agent--technical-role
- givn-maintainer--owner

## Capabilities

- visual-approval
- visual-diff-report
- validate-artifact-ids
- spec-overlap-gates
- review-disposition-gates
- resolve-change-directories
- givn-workflow-enforcement
- check-specification-health
- visual-review-gate

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| validate-artifact-ids | check an unknown artifact | Consumer invokes givn check with an unknown artifact and gets a helpful error |
| visual-review-gate | run the review check on a visual change | A declared visual change with complete screen references passes review |
| visual-review-gate | read the visual review guidance | Review guidance requires the visual verdict and persona lenses |
| spec-overlap-gates | detect a duplicate title | A duplicate title across two permanent spec files is a hard error |
| spec-overlap-gates | inspect duplicate JSON | The json output reports duplicate-title findings machine-readably |
| resolve-change-directories | run integrity in a change | Consumer runs the integrity check on a change inside givn/changes and the correct directory is detected |
| resolve-change-directories | reject placeholder commit evidence | Integrity check detects a placeholder COMMIT hash in tasks.md and fails |
| check-specification-health | lint the specification corpus (the three Ise-configuration findings are data variants of this action) | All clean .feature files report a clean summary on stdout |
| givn-workflow-enforcement | run the change-scoped checks | Consumer runs check tasks and receives a change verification receipt |
| givn-workflow-enforcement | run the design check on an enforced change | Consumer runs check design on an enforced change and is blocked without a decision |
| givn-workflow-enforcement | run the review check on an enforced rebuild | Consumer runs check review on an enforced rebuild and receives the evidence failure |
| givn-workflow-enforcement | request bare-check guidance without execution | Consumer invokes bare check and receives explicit non-executing guidance |
| givn-workflow-enforcement | write a runner result | The result helper writes four counts without a scope |
| givn-workflow-enforcement | run the review check on a change with use-case schema errors | Consumer runs review and receives every use-case schema problem in one pass |

| visual-diff-report | read the generated visual diff report for an affected screen state | Consumer reads the generated visual diff report for an affected screen state |
| visual-approval | request visual approval for a visual change | Consumer requests visual approval and receives a pending request |
| visual-approval | approve a pending visual approval request | Consumer approves a pending visual approval and receives a receipt |
| visual-approval | reject a pending visual approval request | Consumer rejects a pending visual approval and receives a rejection receipt |
## Includes

- fragment: support

## Extends

- none

## Out of scope

Changing implementation code; automatic test execution from a bare check,
status, or completed-review inspection; retrospective reconstruction of
test-first history; running the working-tree rebuild (`rebuild-in-working-tree`); declaring the
entries (`configure-ise`); publishing (`archive-change`).

## Diagram

```mermaid
flowchart LR
  Developer((Developer)) --> Check[[Run verification]]
  Check --> Health[[Report Ise-configuration health]]
  Check --> Boundary[[Check e2e/source overlap]]
  Check --> Findings[[Resolve findings]]
  Boundary --> Receipt[[Bind tested inputs]]
  Check --> Approval[[Request and verify visual approval receipt]]
  Approval --> VisualDiff[[Show visual-diff.md with before and after screenshots]]
```
