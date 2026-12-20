---
status: accepted
date: 2026-06-19
decision-makers:
  - givn maintainers
consulted:
  - configuration and upgrade design record
informed:
  - contributors and users
---

# Version the project scaffold and preserve overrides on upgrade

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

- [x] **Hard to reverse** - changing upgrade precedence or version markers can damage project-owned configuration across releases.
- [x] **Shapes quality attributes** - preservation and reviewable upgrades protect maintainability and upgradeability.
- [x] **Structural** - `givn upgrade` owns the scaffold merge boundary while project values remain outside it.
- [x] **Must be shared** - users and tooling must know which lines may be rewritten.

## Context and Problem Statement

The embedded configuration documentation evolves with the binary, while project overrides must survive. Without a version marker and upgrade path, users must manually compare old scaffolds.

## Decision Drivers

- preserve user values
- refresh managed documentation
- make upgrades reviewable in git
- keep migration work visible and ordered

## Considered Options

- Version the scaffold and merge upgrades while preserving uncommented values.
- Replace the project config wholesale on upgrade.
- Never update generated configuration.

## Decision Outcome

Chosen option: **Use `givn_config_version` and a preservation-oriented managed
upgrade**. The implementation re-renders the scaffold, retains uncommented
blocks, synchronizes generated integrations, and commits only an explicit
Givn-owned path allowlist when files changed. Ignored generated paths are
force-staged only as individual allowlisted paths; no directory or complete
worktree is force-staged. Addon enablement remains explicit.

A later refinement added the embedded migration catalog. A declared route is
resolved from the active config version to the installed package version,
including compatible skipped patch releases. The managed preparation is the
first revision; the catalog bundles are then combined into one visible aggregate
maintenance change and committed as the second revision. The aggregate metadata
records every bundle in source-to-target order, and the plan contains no
synthetic product feature. Dirty projects and projects without a usable backend
are refused before any write; an active aggregate plan is detected through its
visible `migration.yaml` and is preserved.

**Current amendment (prepare-0-9-10).** The managed upgrade runs through the
Git/Fossil selection seam on both backends, captures a checkpoint revision, and
stages only the calculated allowlist. The supported migration baseline is 1.0.
The shipped catalog is empty, so no pre-1.0 route is selected; retired 0.x
configuration is refused with a manual-transition message and no alias. Future
routes keep the same bundle contract and resolver. On failure the command
reports the checkpoint, completed writes, revisions actually published,
best-effort restoration, remaining partial state, and pending work; it performs
no reset or history rewrite. `givn commit` separately requires explicit paths on
both backends.

**Current amendment (enforce-config-version-gate).** Every project command
compares the active `givn_config_version` with the installed release before the
history recorder or dispatch runs. Matching versions proceed; an older
configuration or missing/unreadable marker refuses every project command except
`givn upgrade`; a newer configuration refuses every command including
`givn upgrade` and never lowers the marker. Help, version output, shell
completions, and hidden attribution helpers are exempt. A refusal names both
versions and writes no file, revision, or development-record entry; `givn
upgrade` advances an older marker through the existing managed upgrade flow.

**Current amendment (migrate-visual-contract).** Givn advances to version
`1.1.0`. Pending release `migration.yaml` detection and release catalog routes
remain authoritative. On the migration-free managed upgrade path, a
configuration version below `1.1.0` prepares one normal visual migration change
`migrate-visual-contract-1-1-0` with `visual-migration.yaml` (schema version 1,
kind `visual-contract`, source/target/tool versions, actual `upgrade_commit`),
an honest proposal, and `config-lock.yaml` in a separate commit after the managed
revision. The visual marker is distinct from `migration.yaml` so release pending
detection and idempotence stay intact. Repeated upgrade or an existing prepared
change preserves it byte-for-byte, reports the existing change, and creates no
second commit; a preparation failure reports the published managed revision,
partial change state, and checkpoint recovery. Preparation creates or rewrites
no `docs/design/` file, token, screen description, reference step, or project
specification. Upgrade prints a strong action-required hint, preserves
project-authored visual files byte-for-byte, and reports missing
`docs/design/**` `keep:` coverage or missing visual artifacts as advisories
without rewriting `givn/ise.yaml`. Alternatives were reusing `migration.yaml`
(rejected: collides with release pending detection), scaffolding design content
(rejected: invents project design values), and advisory-only upgrade (rejected:
no concrete change or idempotence signal).

### Consequences

- Users review the resulting files and managed/migration revisions with their backend diff (`git show` or `fossil diff`).
- Ejected facets are not automatically upgraded; they remain project-owned.
- Line-based preservation is intentionally conservative and can leave legacy keys for manual review.
- The config marker records the managed scaffold version; it does not mean that the aggregate project migration was reviewed or archived.
- A transition with no catalog route creates no release migration change, while its managed files still receive one allowlist-only commit when changed. At the 1.0 baseline there is no pre-1.0 route. Below Givn 1.1.0 the migration-free path also prepares one normal visual migration change with a strong hint; the visual marker `visual-migration.yaml` is separate from the release `migration.yaml`.
- The configuration marker is a dispatch compatibility boundary, not proof that the configuration format or migration state is valid: project commands refuse a mismatch, older binaries or manual marker edits can still bypass the check, and `givn upgrade` remains the only supported transition (R-185).

### Confirmation

Upgrade tests assert version replacement, valid YAML, idempotent rendering for the same version, preservation of user overrides, refusal of retired/misplaced settings, catalog path ordering, skipped-patch resolution, managed-only refresh, aggregate plan creation for synthetic future routes, and the empty shipped 1.0 catalog. The `apply-a-managed-upgrade` delta scenarios assert older, newer, unreadable, and matching configuration versions, the upgrade-only exception, global commands, and that a refusal changes no file, revision, or development-record entry.

## Pros and Cons of the Options

### Preserve overrides while refreshing scaffold

- Good, because defaults and documentation improve without clobbering project intent.
- Bad, because merge behavior must handle old and new block layouts.

### Replace wholesale

- Good, because implementation is simple.
- Bad, because project values and local decisions can be lost.

### Never update

- Good, because the file is stable.
- Bad, because new supported settings remain undiscoverable and old guidance persists.

## More Information

See [chapter 8.10](../08-crosscutting-concepts.md#810-configuration-versioning-and-command-files), [chapter 6.13](../06-runtime-view.md#613-givn-upgrade-and-the-migration-baseline), [chapter 6.25](../06-runtime-view.md#625-command-version-gate), the [migration catalog](../../../assets/migrations/catalog.yaml), and [ADR-005](ADR-005-facet-cascade.md).
