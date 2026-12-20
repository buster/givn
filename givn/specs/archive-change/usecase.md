<!-- givn:base-sha256:63a03056ce16a36f38449df540251616a6ecc4c1405ba507df5d833ca004c4d6 -->
# Use case: archive-change

## Level

!

## Actors

- Developer

## Goal

Archive a completed change with proven publication.

The delta: archive and archive resume refuse an undeclared legacy project before
any mutation while historical archives stay readable and untouched.

The delta: with the `clean-trunk` addon enabled, archive runs only on the change
branch `givn/<slug>` and refuses the default branch or another branch before
mutation.

## Trigger

The developer archives a reviewed change.

## Preconditions

- The change has passed its required workflow gates.
- For a declared `web` or `tui` change and an adopted ISE rebuild whose frozen `visual-approval` policy is `required`, a current approved `Visual approval receipt` matches the visual approval digest.
- The active version-control system is selected and its clean-state witness is available.
- The system can publish a subset of paths as a revision.
- The permanent corpus is available for update.
- While `ise` is effective, `givn/ise.yaml` is readable through the one strict Ise-configuration loader.

## Main flow

1. Run the archive gates (including, while `clean-trunk` is effective, the current-branch requirement for the change's `givn/<id>` branch, the visual gate and, when required, the `Visual approval receipt` on fresh archive and archive resume), confirm the project state is clean in the active version-control system (only resolved evidence paths may be dirty), validate the current green change-scoped verification receipt when applicable or the explicit no-behavior-change exemption, and compare the step phrases bound by the change's delta step-definition files with the phrases bound by the permanent test tree (the project root minus the change, archive, history, version-control, build, and cache trees), and, while `ise` is effective, refuse an Ise configuration whose retained path the move would orphan, all before any mutation; validate every delta for supported executable content and compatible inherited setup before moving the change or writing a receipt. A revision that changed only documentation or evidence keeps the receipt current.
2. Write the pending receipt and move the active change into the archive location as one state transition; the receipt marks the archive unproven.
3. Merge the accepted behavior and use-case documents (delta merge with base-revision match, retirement and grouping rules).
4. Resolve the evidence set: the archive directory, the README when the readme addon is on, and the configured coverage outputs.
5. Publish the merged state as the archive candidate revision, containing exactly the merged corpus paths and the pending receipt (unbound, marking the archive unproven).
6. Run each applicable test level once against the candidate and check fresh valid reported scenario counts and stable relevant inputs; persist successful test-level evidence for reuse on retry.
7. Measure applicable coverage once and publish it; persist valid measurement evidence for reuse while its relevant inputs remain unchanged.
8. Check the candidate revision binding and the unchanged relevant inputs of any reused test-level evidence, refresh the README managed blocks, record the proven receipt, and publish the evidence-only finalization revision.
9. Report the archive as proven.

## Extensions

- 1: uncommitted work outside the resolved evidence → the archive is blocked and names the offending files; protects the minimal guarantee.
- 1: with `clean-trunk` enabled, the current branch is the default branch or another branch than `givn/<id>` → the archive refuses before mutation, names the clean-trunk addon, the current or default branch, the change branch, and the fast-forward merge step; protects the minimal guarantee.
- 1: an applicable change-scoped verification receipt is missing or stale → the archive is refused before mutation; protects the success guarantee.
- 1: the frozen `visual-approval` policy is `required` and the `Visual approval receipt` is missing, rejected, or stale → fresh archive and archive resume refuse before promotion, and an agent-written `VISUAL-REVIEW: PASS` is insufficient; protects the success guarantee.
- 1: the approval policy is `optional`, absent, the change records `Visual change: none`, or the project declares `none` or `cli` → no approval receipt is required; an undeclared legacy project is refused by the visual and archive gate instead; protects the minimal guarantee.
- 1: the project has no `user-interfaces` declaration → fresh archive and archive resume refuse the legacy visual path before any mutation, name `user-interfaces` and Givn 1.1.0, and leave the active change or unproven candidate untouched; protects the minimal guarantee.
- 1: a delta step definition phrase has no permanent definition → the archive is refused before mutation, names the project-relative delta file, and lists the missing phrases (a bounded list followed by a remainder count); protects the success guarantee.
- 1: with `ise` effective, a `keep:` or `e2e:` entry matches a path the archive will move and resolves nowhere after it → the archive is refused before mutation, names the entry, the moved path, and the archived path to declare instead; protects the success guarantee.
- 1: with `ise` effective, the Ise configuration cannot be loaded → the archive is refused before mutation and names the Ise configuration with the loader's reason; protects the success guarantee.
- 6: an unproven candidate's permanent test tree still lacks a delta step phrase → the candidate is refused before its test levels run again and stays unproven; protects the minimal guarantee.
- 2: the archive move is interrupted → either the active change with its pending receipt or the pending candidate remains, and a rerun re-runs the gates and retries the move; protects the minimal guarantee.
- 3: the delta merge is interrupted → the pending candidate records the merge as incomplete and a rerun completes the merge idempotently; protects the minimal guarantee.
- 6: a test level fails or lacks fresh valid passing output, or relevant inputs change during execution → the candidate stays published and repairable, retaining unaffected successful test-level evidence; protects the minimal guarantee.
- 8: finalization publication fails → retain the successful test-level results and coverage measurement; unchanged relevant inputs allow retry without repeating those executions; protects the minimal guarantee.
- 8: the tested tree changed outside the resolved evidence → finalization refuses; protects the success guarantee.
- 5: a version-control hook rejects the candidate revision → the archive stays unproven and repairable, and the exact intermediate state is version-control-specific; protects the minimal guarantee.
- 1: no version-control system is selected → the archive is refused by name before any mutation; protects the minimal guarantee.
- 1: the archive is already proven → another run is refused; protects the success guarantee.
- 1: the archive has no receipt → another run is refused; protects the success guarantee.
- 1: the active change and an archive directory without a receipt → both exist and the archive is refused as corrupt; protects the success guarantee.
- 1: the active change and a pending archive candidate conflict → the archive is refused as corrupt and names the conflict; protects the success guarantee.
- 1: the active change and a pending archive candidate are identical → the duplicate active change is removed and the archive resumes; protects the minimal guarantee.

## Rules

- A use-case replacement must match its recorded base revision.
- Feature behavior is never silently dropped. Supported English Gherkin preserves Background setup, inherited execution tags, steps, docstrings, data tables, and every Scenario Outline Examples block and its tags. Only delta-operation tags are stripped.
- 0.9.10 supports English Gherkin only. Unsupported Rule constructs and explicit non-English dialects are named with their feature path and refused before any active-change move, archive receipt write, or permanent-spec mutation. A conflicting Background replacement is likewise refused rather than silently changing setup for modified or unaffected scenarios.
- Existing capabilities resolve to exactly one use-case or fragment owner; EXTEND uses that owner, NEW conflicts with an existing owner, and ambiguous owners or missing required routing refuse the entire merge before mutation. Routing refusals and multi-file variants of archiving a new capability are regular acceptance cases, not separate consumer actions.
- Only a proven archive is complete; an unproven candidate is never reported as proven.
- A rerun resumes an unproven candidate and refuses a proven archive.
- Archive validates the current green change-scoped receipt when applicable before merging and does not rerun the change suite. A proposal declaring `Behavior change: none`, an explicitly skipped specs artifact, and no delta feature files make changed-scenario verification not applicable, not passed. Applicable identity, integrity, review, and merged-candidate verification remain required; no invented scenario or changed-scenario receipt is required. Contradictory executable deltas or a missing explicit specs skip refuse before mutation.
- A receipt stays current across revisions that change only documentation or evidence; archive reuses it and still runs the merged suite once.
- A receipt whose relevant tested content changed outside existing evidence exemptions is stale and archive refuses before mutation.
- The candidate revision contains exactly the merged corpus paths.
- The finalization revision contains only resolved evidence paths.
- Newly executed test-level evidence binds the published candidate revision and inputs captured before execution and checked afterward. Persisted successful test levels and coverage may be reused for a repaired candidate only when their relevant inputs remain unchanged; the proven receipt records the repaired revision and reused evidence. Rerun only failed or invalidated test levels, not completed merging or unchanged accepted review. Cheap revision and relevant-content checks do not add blanket retry review, a full-suite rerun, or narrower evidence-output allowlists.
- Archive-directory evidence exemptions remain broad during proof reuse. Report that executable changes inside exempt paths may escape cheap input checks; this does not claim semantic equivalence or authenticate arbitrary runner honesty.
- A file the version-control system would not publish still counts as dirty and blocks the archive outside the resolved evidence paths: untracked and extra files both block. Plain-text CLI and interaction transcripts under the change's `evidence/` tree are declared evidence.
- Givn publishes the candidate revision and the finalization revision on both supported systems; the developer's coherent behavior-batch revisions remain theirs.
- The hook-rejection promise is "unproven and repairable", not an identical internal state.
- The active change and a pending archive candidate whose active artifacts are byte-identical are reconciled; a conflicting pair is corrupt.
- The active change moves into the archive location as one transition; an interrupted transition leaves either the active change with its pending receipt or an unproven candidate, never a partial copy.
- A resumed candidate repeats the delta merge only when the receipt records that the merge did not complete.
- Archive refuses before mutation when a step phrase bound by the change's delta step-definition files has no binding in the permanent test tree; the refusal names the project-relative delta file and lists the missing phrases, bounded with a remainder count.
- Delta step definitions are durable project source: the archive merges feature files and use-case documents only, and it never copies, moves, or deletes a step definition.
- A delta step-definition copy may stay under the change's spec tree as history once every phrase it binds is also bound in the permanent test tree.
- A resumed unproven candidate repeats the step-definition comparison before its test levels run again.
- While the project has `ise` enabled, the change lock does not record `ise:false`, and `guidance.default_rebuild` is true, archive applies the new rebuild-decision gate before any mutation. The existing lock-authoritative retained-path guard is unchanged. It refuses a change without the recorded `Rebuild decision`, a rebuild without valid `Rebuild targets` or `Rebuild execution`, a rebuild whose Givn-recorded evidence lacks the latest successful `givn ise clean` with a matching removed path for every declared target and a later successful `givn ise check --since` against its base, or a skip without a matching `Rebuild skip confirmed: <reason>` in both design-review.md and review.md. The two targeted evidence entries and the change-instance token must agree; evidence from an archived change with the same id is refused.
- The archive refusal names the missing decision, target, execution value, or evidence, exits non-zero, and leaves the active change under `givn/changes/`. The gate reads the same decision and evidence as `givn check review`; it never runs the rebuild commands and never rewrites the change artifacts.
- With the project off or the change lock false the new code does not read or validate `givn/ise.yaml` for this gate; the existing archive Ise-configuration path and errors are unchanged. With the guards passed and `default_rebuild` false, absent, missing, or invalid, the new gate stays inactive and the existing behavior is unchanged. Only the additional opt-in active runs the new decision and evidence gate.
- A declared retained path must survive the move: while `ise` is effective, archive refuses before mutation when a `keep:` or `e2e:` entry matches a content path under `givn/changes/<id>/` that this archive moves, matches no content path outside that move, and matches none of the archived `givn/archive/<id>/` counterparts of the content paths it matches. The refusal names the entry, the moved path, and the archived path to declare instead.
- Entry matching uses the Ise configuration's path patterns, so a glob that spans the change tree is refused like a literal entry, and an entry that still resolves after the move (through a surviving content path or an archived counterpart) is unaffected. The advice keeps the entry's shape: a literal entry is answered with its archived literal path, and a wildcard entry with the same pattern under `givn/archive`.
- The retained-path guard runs on the fresh move only, against the active change directory; a pending candidate is resumed without it because the guarded transition already completed.
- The guard reads `givn/ise.yaml` through the one strict Ise-configuration loader and only while `ise` is effective; an Ise configuration the loader refuses blocks the archive by name, and a project with `ise` off reads no Ise configuration.

- For a declared `web` or `tui` project, archive requires the passing visual gate and, when the frozen `visual-approval` policy is `required`, an approved `Visual approval receipt` matching the current visual approval digest; it promotes evidence references to `docs/design/screens/<screen>/<screen-capture-size>--<state>.png` using the canonical path key (viewport pixels for `web`, terminal cell grid for `tui`), keeps its archived copy, removes canonical references listed as removed by the change, and refuses an orphan or dead link before mutation.
- Archive resume enforces the same visual gate and required approval receipt as fresh archive before applying promotion or rerunning verification; a stale or missing receipt leaves the unproven candidate in place.
- An ISE rebuild keeps canonical Screen references frozen during comparison, so a visual difference is a `Rebuild finding` before any fix. After a successful archive of an adopted rebuild, the approved rebuild evidence is promoted to the new canonical Screen references like a normal change; a discarded rebuild leaves canonical references unchanged and may proceed with the visual diff report.
- With the `clean-trunk` addon enabled, archive runs only on the change branch `givn/<id>`; the default branch and any other branch are refused before mutation with guidance to archive on the change branch and fast-forward merge it into the default branch. With `clean-trunk` disabled, archive branch behavior is unchanged.
- Givn does not rebase or merge the change branch; the developer or agent rebases on the default branch, archives on the change branch, and fast-forward merges into the default branch.
- The approval receipt decision must be `approved`; a `rejected`, missing, malformed, unsupported-version, or stale receipt refuses. Optional or absent policy, a backend-only `Visual change: none` change, and declared `none` and `cli` require no approval receipt. An undeclared legacy project is refused by the visual gate before archive mutation and on resume; historical archived changes stay readable and untouched.
## Examples

- Git candidate: a change with merged specs and a clean worktree publishes candidate `a1b2c3d4e5f6...`; both test levels pass; the finalization revision contains the archive directory and the README; the proven receipt records `tested_revision: a1b2c3d4e5f6...`.
- Clean-trunk branch: on `givn/add-user-auth`, `givn archive --change add-user-auth` proceeds to a proven archive; the agent then fast-forward merges `givn/add-user-auth` into the default branch. Running it on `main` refuses before mutation and names `givn/add-user-auth`.
- Fossil candidate: the same change in a Fossil checkout whose `EXTRA` files are clean publishes a candidate check-in; both test levels pass; the finalization check-in contains the archive directory; the proven receipt binds the candidate check-in.
- Failed test level: the candidate stays published; `givn status` reports the unproven candidate; a repair changes only end-to-end inputs, so the retry reuses the persisted non_e2e result and reruns only the e2e test level without repeating the merge.
- Failed finalization: both test levels and coverage succeeded before publication failed; unchanged relevant inputs allow retry to publish proof without another suite or measurement.
- No behavior change: `Behavior change: none`, explicitly skipped specs, and no delta features allow archive without a changed-scenario receipt; applicable merged-candidate verification still runs.
- Interrupted move: the process stops after the receipt write but before the rename; the active change carries the pending receipt, the rerun re-runs the gates, retries the rename, and continues from the merge.
- Interrupted merge: the process stops after the rename but before the merge completes; the pending receipt records `merge_completed: false`, and the rerun re-applies the delta file that was in flight without adding a duplicate scenario.
- Restored duplicate: a recovery reset restores the active change beside the pending candidate; the two copies are identical, so the rerun removes the active duplicate and publishes the resulting candidate.
- Hook rejection, Git: a commit hook exits non-zero; the merge stays staged; the archive is unproven.
- Hook rejection, Fossil: a commit hook exits non-zero; the merged state stays in the checkout uncommitted; the archive is unproven.
- No SCM: `givn archive --change multi-scm-support` in a plain directory exits non-zero with a named refusal and mutates nothing.
- Unmerged step definition: a change's `specs/steps/catalog_steps.py` binds `an imported catalog`, while the permanent step files bind no such phrase; the archive exits non-zero before the move, names the project-relative `givn/changes/<id>/specs/steps/catalog_steps.py` and "an imported catalog", and the change stays under `givn/changes/`.
- Merged step definition: the same phrase is bound in `tests/steps/catalog_steps.py` (or in a permanent step file under `givn/specs`); the archive proceeds, the change moves to `givn/archive/`, and the delta step file stays there as history.
- Declared change artifact: an `ise`-effective project declares `keep: givn/changes/catopia-certification-authority/design.md` and runs `givn archive --change catopia-certification-authority`; the archive exits non-zero before the move, names the `keep` entry, `givn/changes/catopia-certification-authority/design.md`, and `givn/archive/catopia-certification-authority/design.md`, and the change stays active.
- Surviving entries: `keep: givn/archive/<id>/design.md`, `keep: docs/arc42/02-architecture-constraints.md`, and `keep: givn/**` are unaffected because each still resolves after the move; the archive proceeds.
- ise off: a project with `ise` off and an Ise configuration naming `givn/changes/<id>/design.md` archives normally because no Ise configuration is read.
- Unreadable Ise configuration: with `ise` effective and `givn/ise.yaml` holding an unknown key, the archive exits non-zero before the move and names the Ise configuration with the loader's reason.
- Required approval missing: a declared visual change under a required policy archives without a receipt; the archive refuses before mutation, names the missing `Visual approval receipt`, and keeps the change under `givn/changes/`.
- Stale approval: a screen description or `visual-diff.md` changes after approval; the archive refuses with `stale` and promotes nothing.
- Adopted rebuild promotion: an adopted ISE rebuild with fresh differing evidence and a recorded `Rebuild finding` archives successfully; the canonical Screen references become the fresh rebuild evidence and the archive keeps its evidence copy.
- Discarded rebuild: a discarded ISE rebuild with a recorded `Rebuild finding` may archive under a required policy without a receipt; canonical Screen references stay unchanged.
- Archive resume: an unproven declared visual candidate whose required receipt is missing or stale refuses on rerun and stays unproven.
- Legacy archive refusal: a project with no `user-interfaces` declaration runs `givn archive --change legacy-change`; the command exits non-zero before mutation, names `user-interfaces` and that the legacy visual path is rejected in Givn 1.1.0, the change stays active, and `docs/design/screens` stays untouched.
- Historical archive: a previously proven legacy archive remains readable through `givn status` and is never rewritten or deleted.

## Minimal guarantee

A failed archive is never reported as proven, and its candidate remains repairable in place.

## Success guarantee

The permanent corpus contains the accepted change, bound to a verification receipt identifying the proven candidate revision and every applicable passing test level, including reusable successful evidence whose relevant inputs remain unchanged. A required visual approval receipt holds for the accepted visual change or adopted ISE rebuild, and the canonical Screen references reflect the accepted change.

## Personas

- developer--primary-user
- agent--technical-role
- givn-maintainer--owner

## Capabilities

- screen-reference-promotion
- archive-proof
- grouped-merge-for-new-capabilities
- preserve-scenario-docstrings
- extract-coverage-gate
- enforce-post-merge-e2e-gate
- require-merged-step-definitions
- require-durable-retained-paths

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| archive-proof | archive a completed change | Consumer archives a completed change and receives a proven archive |
| archive-proof | repair a blocked archive | Consumer repairs a blocked archive and the rerun proves it |
| archive-proof | inspect an unproven archive candidate | Consumer inspects an unproven archive candidate |
| archive-proof | archive a change after documentation-only review edits | Consumer archives a change after documentation-only review edits and the proof is reused |
| grouped-merge-for-new-capabilities | archive a new capability | Consumer archives a new capability and the merged spec lands in its declared use case |
| preserve-scenario-docstrings | archive a modified scenario | Consumer archives a modified scenario and the permanent spec keeps the docstring |
| extract-coverage-gate | archive with coverage | Consumer archives a change with coverage enabled and the coverage summary appears in README |
| enforce-post-merge-e2e-gate | archive an E2E delta | Consumer archives a delta that adds e2e scenarios and is blocked without a configured runner |
| require-merged-step-definitions | archive a change whose delta step definitions are already in the permanent test tree | Consumer archives a change whose delta step definitions are already in the permanent test tree |
| require-durable-retained-paths | archive a change whose declared retained paths survive the move (the refusal cases are regular variants) | Consumer archives a change whose declared retained paths survive the move |

| screen-reference-promotion | archive a visual change and promote the approved references | Consumer archives a visual change and the approved references are promoted |
## Includes

- fragment: support

## Extends

- none

## Out of scope

Reviewing implementation design or inventing new behavior during archive.

## Diagram

```mermaid
flowchart LR
  Actor((Developer)) --> Gate[[Run archive gates]]
  Gate --> Move[[Write pending receipt and move change]]
  Move --> Merge[[Publish specifications]]
  Merge --> Candidate[[Publish candidate]]
  Candidate --> Proof[[Run test levels and record receipt]]
  Proof --> Archive[[Finalize archive]]
```
