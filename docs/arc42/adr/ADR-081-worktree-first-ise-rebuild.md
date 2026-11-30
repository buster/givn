---
status: accepted
date: 2026-11-28
decision-makers: project maintainer
consulted: none
informed: none
---

# Rebuild replaceable source in the project working tree

## Context and Problem Statement

Givn's `ise` addon prepared a rebuild in a plain directory outside the checkout,
compared that directory with a versioned lockfile, then executed a generated
verification plan. The copy, the lockfile, the plan, and the verification result
were four record shapes that existed only to prove a rebuild happened away from
the project. Meanwhile the addon required `Cargo.toml` discovery, dependency-edge
analysis, and a runner flag from consumer projects, so a non-Rust project or a
project that rebuilds in place could not use it without shaping its commands
file around the addon.

## Decision Drivers

- A rebuild must happen where the product lives: the project working tree.
- Version control must be the only protection of the previous state.
- The addon must not require a record or a command key from a consumer project.
- The addon must work identically on Git and Fossil and in every language stack.

## Considered Options

- Working-tree removal with a frozen-Specification check.
- An external rebuild directory with a lockfile and a verification plan.
- A dedicated version-control branch or worktree per rebuild.

## Decision Outcome

Chosen option: "Working-tree removal with a frozen-Specification check", because
version control already protects the previous state, so a second directory adds a
record burden without adding evidence.

### Consequences

- Good, because the two commands operate on project-relative paths and the SCM
  seam, so no language, package manifest, or product binding participates.
- Good, because the addon no longer writes a lockfile, a verification plan, or a
  verification result, and `givn/commands.yaml` keeps only the testrunner protocol.
- Bad, because a working-tree rebuild leaves the previous implementation in
  accessible history, so a green result proves tested behaviour rather than that
  the Specification alone was sufficient. A clean-room audit stays a manual
  `git archive` or `fossil tarball` practice outside Givn.

### Confirmation

The `rebuild-in-working-tree` scenarios `Developer cleans the whole replaceable
source from the working tree` and `Verifier confirms the Specification stayed
frozen during the rebuild` drive the built binary against real Git and Fossil
checkouts, and `clap` refuses the retired command names as unknown subcommands.

## Pros and Cons of the Options

### Working-tree removal with a frozen-Specification check

- Good, because the previous state is protected by the same revision the change
  already commits.
- Good, because the operation is two path queries and one deletion pass.
- Bad, because specification sufficiency is not proven without a manual
  clean-room audit.

### An external rebuild directory with a lockfile and a verification plan

- Good, because the copy is isolated from the checkout byte for byte.
- Bad, because four record shapes and a generated plan must be maintained for a
  claim the repository history already supports.
- Bad, because the commands file must carry a rebuilt-product path and a
  subprocess declaration.

### A dedicated version-control branch or worktree per rebuild

- Good, because the previous state is reachable without restoring.
- Bad, because a branch or worktree carries history and, for Fossil, the
  repository database into the rebuild surface.
- Bad, because the addon would have to own branch and worktree lifecycle instead
  of path arithmetic.

## More Information

This record replaces the retired external-rebuild design.
Related: [ADR-010](ADR-010-manifest-overlay.md) owns the Ise configuration,
[ADR-071](ADR-071-scm-backend-selection.md) owns the revision read, and
[ADR-070](ADR-070-forward-only-archive-proof.md) owns the change verification
receipt.
