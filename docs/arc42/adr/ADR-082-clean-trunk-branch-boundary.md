---
status: accepted
date: 2026-12-20
decision-makers: buster (project owner)
consulted: none
informed: none

---

# Enforce the clean-trunk branch boundary through a default-enabled addon

## Context and Problem Statement

A project can leave an active change under `givn/changes/` on the default
branch and start another change beside it. The default branch then accumulates
unarchived changes, and revisions stop showing which change they serve. Givn
needs one boundary that keeps changes on their own branch while leaving merge
policy to the developer or agent. The CLI commands `givn new` and `givn archive`
cross that boundary through the selected SCM backend (`src/scm.rs`).

## Decision Drivers

- The default branch never carries an unarchived change.
- A new change starts from a clean default branch on a recognizable branch
  named after the change.
- Refusals are actionable for both a human and an agent and occur before
  mutation.
- Git and Fossil share one boundary and one refusal contract.
- The policy is configurable as an addon and disabled behavior stays unchanged.
- The developer or agent keeps control of rebase and merge.

## Considered Options

- Default-enabled `clean-trunk` addon enforced at `givn new` and `givn archive`
  through the SCM branch interface.
- Opt-in addon enforced at the same command boundaries.
- VCS commit hooks that reject change files on the default branch.
- Automatic rebase and fast-forward merge inside `givn archive`.

## Decision Outcome

Chosen option: "Default-enabled `clean-trunk` addon enforced at `givn new` and
`givn archive` through the SCM branch interface", because it makes the branch
boundary the default for new projects while keeping the policy visible,
configurable, testable through the CLI, and identical across Git and Fossil.
The developer or agent still rebases the change branch on the default branch,
runs `givn archive` on `givn/<slug>`, and fast-forward merges into the default
branch.

### Consequences

- Good, because `givn new` refuses on another branch, a dirty checkout, an
  active change or unproven archive on the default branch, or an existing
  `givn/<slug>` branch, and every refusal names the condition and next step.
- Good, because `givn archive` refuses outside `givn/<slug>` before mutation on
  fresh archive and resume, so the default branch cannot carry an unarchived
  change through the archive step.
- Good, because Git and Fossil branch operations stay behind the existing SCM
  seam, and `givn addons disable clean-trunk` restores the previous behavior.
- Bad, because no commit hook stops an agent from committing change artifacts on
  the default branch or merging a change branch before archive; the next start
  guard or archive guard reports the state (R-184).
- Bad, because projects created before 1.2.0 gain the addon through default
  resolution unless they set `clean-trunk: false`, and pre-existing unarchived
  changes on the default branch need a change branch before archiving.

### Confirmation

The `create-a-change` and `archive-proof` delta scenarios drive the compiled CLI
on Git (`main`, `master`) and Fossil (`trunk`) fixtures: the happy-path outline
asserts `givn/<slug>` creation, refusal scenarios assert exit status, guidance,
and that no branch or change directory is created, and the disabled scenarios
assert unchanged branch behavior. `givn addons list` and initialization scenarios
assert the default-enabled setting.

## Pros and Cons of the Options

### Default-enabled addon at command boundaries

- Good, because new projects get the invariant and the policy can still be
  disabled explicitly.
- Good, because both SCM backends share one seam and one refusal wording.
- Bad, because the rule is enforced at two commands rather than every commit.

### Opt-in addon at command boundaries

- Good, because existing projects see no behavior change.
- Bad, because accidental accumulation continues by default and projects must
  discover and enable the guard.

### VCS commit hooks

- Good, because a commit on the default branch could be refused at the hook.
- Bad, because hooks differ between Git and Fossil and are bypassable or absent
  on Fossil; the policy would leave the SCM seam.

### Automatic rebase and merge inside `givn archive`

- Good, because one command would complete the whole flow.
- Bad, because archive would need conflict resolution and a merge strategy, and
  a default-branch conflict would leave proof publication half-complete.

## More Information

- Proposal: `givn/changes/clean-trunk/proposal.md` (D1-D6).
- Specifications: `givn/specs/create-change/usecase.md`,
  `givn/specs/archive-change/usecase.md`, and
  `givn/specs/initialize-project/usecase.md`.
- Related records: ADR-010 (manifest overlay and addon configuration), ADR-071
  (SCM backend seam), ADR-080 (addon materialization declaration).
