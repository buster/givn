---
status: accepted
date: 2026-09-10
decision-makers:
  - givn maintainers
consulted:
  - archive-proof proposal, executable specs, and design
informed:
  - consumer projects that publish completed changes with `givn archive`
  - reviewers relying on review evidence and verification receipts
---

# Publish archives forward-only and bind proof to a committed candidate

Amended 2026-11-19 by `ise-ship-component-test-tier`: an `ise`-effective change
whose design records `Rebuild outcome: adopt` and whose `givn/specs/**` declares
a component execution unit requires the retained component test level; the
receipt records the executed subject and an optional component result.

## Qualification

ADR-QUALIFICATION: PASS

### Qualification verdict

qualification: QUALIFIED
alternatives: PASS
architectural_impact: PASS
durable_consequence: PASS
lower_level_artifact: PASS
existing_adr_check: PASS
must_be_shared: SUPPORTING
routing: NEW_ADR
canonical_artifact: null
target_adr: null
replacement_adr: null

### MADR checklist evidence

- [x] **Hard to reverse** - the permanent corpus becomes append-only and its
      provenance moves into a receipt file; reverting to transactional
      rollback later would strand existing pending/proven archives and force
      a migration of the publication boundary.
- [x] **Shapes quality attributes** - fail-closed verification and a durable
      receipt raise recoverability and auditability of the publication
      boundary without weakening the green-corpus guarantee.
- [x] **Structural** - it defines who owns verification (the archive, once,
      against a committed candidate) and changes the permanent-corpus
      writer boundary from "mutate then restore" to "commit then prove".
- [x] **Must be shared** - without this record an implementer would
      re-derive rollback semantics or treat the pending receipt as
      optional; supporting only, never a gate.

- **alternatives**: three materially different options recorded below
  (transactional rollback with backups, a dual-mode rollback/forward flag,
  forward-only candidate plus verification receipt).
- **architectural_impact**: a Git-backed publication boundary, a new Git
  wrapper and proof module, a receipt data model, and a changed archive
  runtime contract; permanent specs gain a single responsible writer.
- **durable_consequence**: `givn/archive/<id>/verification.json` becomes
  durable project data; consumers and tooling may read it, and changing the
  semantics later requires migration rather than a code edit.
- **lower_level_artifact**: the candidate/proven state machine and the
  fail-closed result contract are executable behaviour owned by the
  `archive-proof` capability specs and the design; the ADR records only the
  irreversible boundary (forward-only publication) and the ownership of
  verification.
- **existing_adr_check**: searched the active and archived register:
  ADR-014 (filesystem-derived state), ADR-015 (declared runner), and
  ADR-028 (hooks versus mandatory checks) constrain adjacent boundaries but
  no record owns archive transactionality or proof. Route: `NEW_ADR`.

## Context and Problem Statement

Archiving mutated the permanent specification corpus and then executed the
full suite, e2e test level, and coverage against the mutation. On failure the
archive restored the pre-archive corpus and deleted the exact state that
produced the failure, so the developer had to recreate the merge and
rediscover the failure. Publication left no durable evidence of which commit
was tested, and the suite ran at review as well as at archive. The problem is
to make publication auditable and repairable without letting an unverified
tree masquerade as complete.

## Decision Drivers

- The permanent corpus must never be reported as green without executed,
  reconciling verification evidence.
- A failed publication must be recoverable in place; the tested state must
  survive the failure.
- One stable command must own publication; verification must not be
  duplicated across review and archive.
- The state must survive process restarts and be observable by developers and
  automation without a database (ADR-014).

## Considered Options

- Transactional rollback: keep the backup/restore pipeline and add receipts.
- Dual-mode publication: a flag selects rollback or forward-only behavior.
- Forward-only candidate: commit the merged tree, verify it, and finalize
  with a receipt.

## Decision Outcome

Chosen option: "Forward-only candidate", because keeping the tested tree
committed makes the failure state itself the repair input, and a receipt
bound to that commit makes the green-corpus claim falsifiable.

### Consequences

- Good, because a failing archive leaves one committed candidate that the
  developer repairs with ordinary commits and reruns; no work is recreated or
  silently discarded.
- Good, because the receipt binds a proven archive to a tested commit, so
  `git show` and the receipt together answer what was verified.
- Good, because review no longer executes the suite; the archive is the single
  full-suite authority.
- Bad, because review-time coverage classification loses its fresh
  instrumented run until an archive receipt exists (chapter 11, R-54).
- Bad, because archive now requires a version-controlled project and writes
  revisions, adding a hard prerequisite and hook interaction to the
  publication path (chapter 11, R-55). The Git-specific wording of this
  consequence is generalized by ADR-072, which puts the publication on the
  backend seam.
- Neutral, because legacy archives without a receipt keep the existing
  already-archived behavior and are never re-published.

### Confirmation

The executable `archive-proof` scenarios confirm the contract: a dirty
worktree blocks and names files; a suite failure leaves a committed candidate
with a pending receipt; a repair rerun proves the candidate without repeating
the merge; a missing, failed, skipped, zero, malformed, or non-reconciling
test-level result blocks proof; finalization refuses a tested-tree change. The
archive gate verifies the receipt status and the finalization guards; the
change review independently checks the step-definition table, fabrication
audit, and arc42 conformance.

## Pros and Cons of the Options

### Transactional rollback with receipts

- Good, because it preserves the existing failure semantics and fixtures.
- Bad, because rollback destroys the failing state, forcing re-creation of the
  exact merge and failure before repair.
- Bad, because the backup pipeline adds a third state (restored) that no
  consumer can observe and no receipt can describe.

### Dual-mode rollback/forward flag

- Good, because it allows an incremental migration.
- Bad, because two publication semantics must be specified, tested, and
  documented forever; the flag becomes a compatibility surface for a
  transient concern.
- Bad, because the corpus can be green under two different procedural
  meanings, which weakens the audit claim.

### Forward-only candidate plus receipt

- Good, because publication is a linear, resumable state machine: candidate,
  verification, receipt, finalization.
- Good, because Git already provides history and recovery, so Givn does not
  reimplement rollback.
- Bad, because Git becomes a hard prerequisite and archives create commits.
- Bad, because unproven candidates are visible project state and must be
  surfaced by status and instructions.

## Amendment: tested-content receipt binding (review-friction-hardening)

Amended by the `review-friction-hardening` change on 2026-10-21. This is a
refinement of the existing durable receipt contract, not a new record.

### Qualification

qualification: QUALIFIED
alternatives: PASS
architectural_impact: PASS
durable_consequence: PASS
lower_level_artifact: PASS
existing_adr_check: PASS
must_be_shared: SUPPORTING
routing: AMEND_ADR
canonical_artifact: null
target_adr: ADR-070
replacement_adr: null

- **alternatives**: proposal D2 compared a closed documentation/evidence
  allowlist with treating every Markdown file as documentation and with
  classifying an SCM diff; D3 compared a tested-content digest with a history
  diff and with refreshing the receipt head; D6 compared a schema 2 receipt
  with a schema 1 fallback against a permissive fallback and against rejecting
  every schema 1 receipt.
- **architectural_impact**: the receipt contract now fixes what review and
  archive may reuse without rerunning the change suite, across both SCM
  backends.
- **durable_consequence**: receipts are durable project data; the schema
  number and `change-proof/v1` scope are compatibility commitments, so a later
  boundary change needs a new scope rather than a reinterpretation.
- **lower_level_artifact**: the observable current, documentation-only, and
  stale behavior is owned by the `verify-change` and `archive-change` specs and
  the change design. This record gains only the durable binding and
  compatibility boundary.
- **existing_adr_check**: the active and archived registers were searched. No
  record mentions `givn/changes/<id>/verification/tasks-verification.json`;
  ADR-070 owns the archive proof and its driver requires that "verification
  must not be duplicated across review and archive", which this pre-publication
  receipt implements. ADR-028 owns the mandatory-check boundary and is not
  affected. Route: `AMEND_ADR`.

D2 (the documentation/evidence boundary) and D3 (the tested-content digest)
are one binding decision; D6 is its schema-1 migration rule. They are recorded
together because splitting them would leave an unbound receipt or a scope
without a compatibility rule.

### MADR checklist evidence

- [x] **Hard to reverse**: the schema number and `change-proof/v1` scope are
      durable compatibility commitments; changing them later requires a new
      scope and a receipt migration, not a silent reinterpretation.
- [x] **Shapes quality attributes**: the binding keeps the review/archive
      audit guarantee while removing a full test rerun after documentation
      edits; the tested bytes remain the unit of proof.
- [x] **Structural**: it fixes what review and archive may reuse and keeps the
      SCM seam as the single content-path authority on Git and Fossil.
- [x] **Must be shared**: supporting only: an implementer must not infer
      docs-only reuse from a diff or treat an unbound receipt as reusable.

### Context and Problem Statement

The original receipt bound the tested revision but not the tested content.
A commit that touched only review, proposal, design, tasks, Arc42, evidence, or
the receipt itself changed the revision and invalidated a proof that still
held, forcing a full change-suite rerun with no new evidence.

### Considered Options

- Bind the receipt to a tested-content digest plus a versioned scope.
- Derive reuse from the SCM diff between the receipt revision and `HEAD`.
- Refresh the receipt head on a documentation-only edit without rerunning.

### Decision Outcome

Chosen option: bind the receipt to a tested-content digest plus the
`change-proof/v1` scope, because the receipt itself must prove what was tested.
Schema 2 writes the digest; schema 1 keeps strict revision equality; unknown
schemas are refused.

### Consequences

- Good, because a documentation-only revision reuses a green proof and no
  change-suite test runs.
- Good, because code, tests, configuration, delta features, the verify command,
  and every other tested path still stale the receipt, and the refusal names
  every changed boundary.
- Bad, because a change already in flight with a schema 1 receipt needs one
  rerun (R-117).
- Bad, because the documentation allowlist is a trust boundary: a future test
  that reads an allowlisted path would need a new scope (R-116).

### Confirmation

The `verify-change` and `archive-change` delta scenarios assert the single-pass
review report, proof reuse after documentation-only edits, and refusal after a
delta-feature, verify-command, or source-code change. Receipt unit tests cover
digest stability, schema 1 strict equality, and unknown-schema refusal.

## Amendment: fresh stable witness and lean scope reuse (prepare-0-9-10)

Amended by the `prepare-0-9-10` change on 2026-10-29. This refines the receipt
and recovery contract; it does not replace the forward-only publication
boundary.

### Qualification

qualification: QUALIFIED
alternatives: PASS
architectural_impact: PASS
durable_consequence: PASS
lower_level_artifact: PASS
existing_adr_check: PASS
must_be_shared: SUPPORTING
routing: AMEND_ADR
canonical_artifact: null
target_adr: ADR-070
replacement_adr: null

- **alternatives**: stale receipts accepted after launch, arbitrary source-path
  exemptions, fine-grained dependency inference, and blanket retry
  revalidation were rejected in favor of a captured execution witness and
  conservative shared input digests.
- **architectural_impact**: the receipt now binds the stable inputs captured
  before launch and the equality checked after launch, and a no-behavior-change
  declaration stores applicability instead of a fabricated green result.
- **durable_consequence**: archive test-level evidence becomes durable per scope;
  a later input-identity change needs a new witness scope rather than a silent
  reinterpretation.
- **lower_level_artifact**: the observable freshness, applicability, and
  retry behavior is owned by the verify-change and archive-change specs.
- **existing_adr_check**: the receipt and forward-only boundary remain owned
  by ADR-070. ADR-072 owns witness-bounded publication and is unchanged. Route:
  `AMEND_ADR`.

### Current consequences

- A change verification receipt captures current revision, selected-feature
  digest, command digest, relevant content digest, and declared scope before
  launch, and requires equality after the run. A launch, result, or stability
  failure leaves no green receipt.
- `Behavior change: none` with skipped specs and no delta features reports
  changed-scenario verification as not applicable. It stores applicability, not
  a fabricated runner result.
- A successful archive scope is persisted immediately with its inputs, command
  digest, result digest/status, and tested revision. A retry reuses it only when
  the inputs and result still match.
- Shared source/spec/helper/coverage/runtime-setting changes invalidate both
  test levels. Only a change confined to one verify command can invalidate that
  test level alone. Formatting-only settings changes preserve canonical equality.
- No arbitrary source-path exclusion or blanket retry re-review is introduced.

The original tested-content binding (the `review-friction-hardening`
amendment) remains in force; this amendment adds the stable execution witness
and the lean per-test-level recovery rule.

## Amendment 2026-11-19: the retained component corpus for an Ise ship

Amended 2026-11-19 by `ise-ship-component-test-tier`: the applicability rule now
excludes an `ise`-effective change whose design records `Rebuild outcome: adopt`
while `givn/specs/**` declares at least one component execution unit. Such a
change is not not-applicable. `givn check tasks` executes the retained corpus
with `GIVN_RESULT_FILE`, requires exactly the declared component units with zero
failed and zero skipped, and records the executed subject and result in the
receipt. `givn check review` and `givn archive` read that component evidence
through the same freshness rule, before any archive mutation.

The schema-4 receipt keeps the change delta in the top-level `features_path`
and `features_digest`, and the optional `component` object carries the retained
corpus result (`features_path`, `features_digest`, `result`) together with
`test_level_evidence["component"]` when the delta also ran. A `Rebuild outcome:
discard` change and a change with no declared component unit keep the
applicability rule stated above.

### Amendment Decision Outcome

Chosen option: **extend the change verification receipt instead of adding a
second ship command**. The change-scoped command already honours
`GIVN_FEATURES`; the retained corpus is one more subject, and
`component_executed=<executed>/<declared>` already names the rebuild verification refusal. A
`givn ise verify-ship` command would duplicate the receipt and freshness rules
for the same evidence.

**Bad, because** the change test-level evidence is count-based: a runner can report
the declared count without binding the scenario titles. The rebuild verification gate names
titles; the change-scoped gate compares counts and the corpus digest. ADR-081
owns the working-tree rebuild, and R-174 records the limit.

### Amendment Confirmation

`A whole-system Ise ship executes the retained component corpus`,
`An Ise ship with a delta also executes the retained component corpus`,
`A whole-system Ise ship without a runner result is refused`, and
`A whole-system Ise ship that executes fewer component scenarios is refused`
drive the compiled binary through the real change check.

## Amendment 2026-11-29: schema 4 and the four-count testrunner protocol

The v1.0 receipt is schema 4. It records `non_e2e` and `e2e` under `test_levels` and
`test_level_evidence`, keeps `features_path`/`features_digest` bound to the change
delta, and adds the optional `component` object with
`test_level_evidence["component"]` for an adopted rebuild.

The runner result is four integer counts: `total`, `passed`, `failed`, and
`skipped`. Unknown fields, including the `scope` an older runner wrote, are
ignored. `GIVN_RESULT_SCOPE` and the single `change` scope are retired; the
`non_e2e` and `e2e` test-level commands run against the same `GIVN_FEATURES` path, and
`givn check tasks` selects the test level from the delta's tags. See [the migration
notes](../../reference.md#v10-migration-notes-for-test-runners).

## More Information

- Amendment design: `givn/changes/review-friction-hardening/design.md` and
  `givn/changes/review-friction-hardening/arc42.md`.
- Executable specs: `givn/changes/archive-proof/specs/archive-change/`
  (`archive-proof`, `extract-coverage-gate`, `enforce-post-merge-e2e-gate`)
  and `specs/verify-change/givn-workflow-enforcement.feature`.
- Design: `givn/changes/archive-proof/design.md`.
- Related decisions: ADR-010 (configuration authority; the declaration),
  ADR-014 (filesystem-derived state), ADR-015 (declared runner), ADR-028
  (hooks versus mandatory checks), ADR-069 (feature-free binary; the receipt
  and result formats use the existing JSON dependency).
- Risk records: chapter 11 R-5, R-53, R-54, R-55, R-139.
