---
status: accepted
date: 2026-07-16
decision-makers:
  - givn maintainers
consulted:
  - hook implementation and gate tests
informed:
  - contributors and users configuring lifecycle checks
---

# Separate configurable post hooks from mandatory gate checks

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

- [x] **Hard to reverse** - gate ordering and failure semantics affect every project lifecycle.
- [x] **Shapes quality attributes** - fail-closed verification and integrity checks protect correctness.
- [x] **Structural** - the binary's mandatory checks and manifest `post` hooks are distinct execution paths.
- [x] **Must be shared** - users must not mistake a removable hook for a non-deactivatable review requirement.

## Context and Problem Statement

The project needs to run project commands at lifecycle gates while preventing a configuration overlay from disabling core safety checks. The current implementation evolved from hook-based verification to a split: mandatory checks are in `cli::check`, and `post` is additive.

## Decision Drivers

- mandatory review safety
- project-specific additional commands
- explicit `GIVN_FEATURES` propagation
- useful failure and `allow_failure` semantics

## Considered Options

- Put every check in user-configurable `post` lists.
- Hardcode every project command and disallow customization.
- Keep binary mandatory checks and allow additive manifest hooks.

## Decision Outcome

Chosen option: **Keep mandatory checks in the binary and use `post` for additional hooks**. `givn check tasks` always runs WIP protection and change verification. `givn check review` always runs `integrity`, the run declaration, change-scoped lint, overlap/retirement/routing, the verification receipt, and scenario-commit checks. Scenario execution is proven by the receipt and by archive's merged test levels, not re-run in review. These mandatory checks are not disabled by removing or marking a `post` entry. Configured `post` hooks run separately; built-in names (`lint`, `integrity`) cannot be downgraded with `allow_failure`, while custom shell commands can.

**v1.0:** the `verify` and `verify-e2e` hook names are removed. `givn check tasks` executes `verify.command`; `givn archive` executes `verify.command` and `verify.e2e_command` directly per merged test level and records the result in the receipt. A bare `givn check` executes no built-in verification, and `givn check review` validates the receipt instead of re-running the suite.

The original record listed `verify` and `verify-e2e` as review members. The
verification split moved change-suite execution to `givn check tasks` and merged
suite execution to `givn archive`; review validates the receipt. The
non-deactivatable boundary and the hook-versus-check separation are unchanged.

The `run-command`, `visual-ui-review`, `web-ui-verification-hardening`, and
`persona-identity-reuse` changes each amended this decision by adding a member
to the integrity mandatory check: the run declaration, the visual verdict and
evidence, the persona disposition with state evidence and deferral pair, and
the persona-ID resolution respectively. The register in
[`../09-architecture-decisions.md`](../09-architecture-decisions.md) records
the amendments.

**Retired amendment.** The `add-readability-review-gate` change once added a
conditional readability/outline member with `READABILITY: FIXED` /
`READABILITY: JUSTIFIED` markers. That member is retired. `givn check review`
performs no readability or outline analysis, requires no `OUTLINE` or
`READABILITY` verdict, and accepts no metric waiver. The outline addon is
advisory only. The record's original non-deactivatable-check boundary remains
current; the retired member and its markers are historical.

The `prepare-0-9-10` change confirms the current members: integrity (including
the visual/persona checks), run declaration, change-scoped lint,
overlap/retirement/routing, verification receipt, and scenario commits. None can
be removed by a `post` entry.

The `ise-default-rebuild-enforcement` change adds the enforced rebuild-decision
member to `givn check design`, `givn check tasks`, `givn check review`, and
`givn archive`. When `ise` is effective and `guidance.default_rebuild` is true,
the member requires the recorded `Rebuild decision`, valid targets or a reviewed
skip confirmation, the successful clean and downstream check records, and the
matching session or subagent record for a fresh-context claim. It is
non-deactivatable like the other members; with `ise` off or `default_rebuild`
false it reads no Ise guidance.

The `visual-interface-contract` change adds the declared visual contract member
to the integrity mandatory check: for a declared `web` or `tui` project,
`givn check design`, `givn check review`, and `givn archive` enforce the
fail-closed Visual Design Contract, the durable `docs/design/` contract, the
affected-state reference steps, evidence headers and dimensions, the
`VISUAL-REVIEW: PASS` verdict and confirmed Persona, removed references, and
rebuild visual completeness; the legacy path for undeclared projects stayed
unchanged (superseded by the migrate-visual-contract amendment below). The
member is non-deactivatable like the other members; no approval policy or
receipt is added in this change.

The `visual-approval` change adds the visual approval member to the integrity
mandatory check and to `givn archive` (fresh and resume): when the change's
frozen `visual-approval` policy is `required`, a declared `web` or `tui` visual
change or adopted ISE rebuild requires an approved `Visual approval receipt`
matching the version 1 visual approval digest. An agent-written
`VISUAL-REVIEW: PASS` is insufficient when required; optional or absent policy,
`Visual change: none`, declared `none`, `cli`, and a discarded ISE rebuild
require no receipt. The member is non-deactivatable like the other members.

The `migrate-visual-contract` change replaces the legacy visual/persona member
with the shared missing-declaration refusal for undeclared projects in `givn
lint`, `givn check design`, `givn check review`, and `givn archive` (fresh and
resume); historical archives remain readable. The member is non-deactivatable
like the other members.

### Consequences

- The embedded default manifest has empty `post` lists for `tasks` and `review`; older comments claiming default `post: [verify]` are not the effective runtime contract.
- `givn check` without an artifact runs only configured `post` hooks for applicable outputs; it does not invoke the artifact-specific mandatory path and runs no built-in verification. `givn check tasks` and `givn archive` execute the configured runner commands directly; the removed `verify`/`verify-e2e` hook names are not accepted.
- `givn archive` runs configured hooks of `apply.requires`, then performs its own hard-coded structural gates, candidate publication, per-test-level verification, optional coverage, and finalization stages.
- `verify.command` and coverage commands are read from `givn/commands.yaml` through its dedicated executable schema after the `givn/config.yaml` policy overlay.

### Confirmation

Hook and gate tests assert mandatory checks, non-degradable built-ins, custom `allow_failure`, feature-path propagation, archive hooks, and post-merge verification.

## Pros and Cons of the Options

### Mandatory checks plus additive hooks

- Good, because a project can extend checks without weakening the core gate.
- Bad, because users must understand two execution paths.

### All checks configurable

- Good, because the manifest is uniform.
- Bad, because an overlay could remove the checks that protect review integrity.

### All checks hardcoded

- Good, because behavior is simple to reason about.
- Bad, because projects cannot add their own validation or choose custom commands.

## More Information

The current execution split is documented in [chapter 8.12](../08-crosscutting-concepts.md#812-hooks-command-execution-and-mandatory-checks) and [chapter 6](../06-runtime-view.md).
