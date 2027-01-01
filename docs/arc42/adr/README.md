# Architecture Decision Register

This directory is the Arc42 chapter 9 register. One architecturally significant decision is one ADR file. The active register is numeric and preserves historical identifiers.

## Current Contract

Only ADRs with `status: accepted` and no supersession relationship are the current architecture contract. `proposed` records are not accepted constraints; `deprecated` and `superseded by ADR-NNNN` records are historical context.

## Qualification Rule

The complete qualification procedure, LLM verdict schema, routing values, and MADR template are owned by [8.15 ADR Qualification and Canonical Sources](../08-crosscutting-concepts.md#815-adr-qualification-and-canonical-sources). This register records status, relationships, and links; it does not duplicate the procedure. New records start from [adr-template.md](adr-template.md).

## Active Register

The active register contains only independent durable architecture decisions:
34 accepted records and no proposed records. ADR-076 and ADR-078 have no record:
both were discarded before acceptance and their numbers are not reused. The semantic-engine records were superseded by [ADR-069](ADR-069-single-feature-free-binary.md) and are not retained in this checkout.

| ID | Status | Decision |
|---|---|---|
| [ADR-001](ADR-001-standalone-tool.md) | accepted | Build givn as a standalone tool |
| [ADR-002](ADR-002-rust-implementation.md) | accepted | Implement the CLI in Rust |
| [ADR-004](ADR-004-single-static-binary.md) | accepted | Ship one native binary without runtime prerequisites |
| [ADR-005](ADR-005-facet-cascade.md) | accepted | Resolve project facets through a cascade |
| [ADR-008](ADR-008-visible-givn-directory.md) | accepted | Keep configuration in visible `givn/` |
| [ADR-009](ADR-009-yaml-manifest.md) | accepted | Use YAML for the artifact manifest |
| [ADR-010](ADR-010-manifest-overlay.md) | accepted | Customize the manifest through an overlay |
| [ADR-011](ADR-011-feature-is-spec.md) | accepted | Make `.feature` the specification |
| [ADR-013](ADR-013-agent-integration.md) | accepted | Generate skills and preserve user-owned `AGENTS.md` content |
| [ADR-014](ADR-014-filesystem-derived-state.md) | accepted | Derive lifecycle state from the filesystem |
| [ADR-015](ADR-015-manifest-test-runner.md) | accepted | Declare the test runner explicitly |
| [ADR-017](ADR-017-openspec-clean-break.md) | accepted | Keep a clean break from OpenSpec |
| [ADR-020](ADR-020-givn-delta-namespace.md) | accepted | Use the `@givn.*` delta namespace |
| [ADR-023](ADR-023-versioned-config-upgrade.md) | accepted | Preserve overrides during versioned upgrade |
| [ADR-024](ADR-024-configurable-artifact-graph.md) | accepted | Represent workflow as a configurable artifact graph |
| [ADR-026](ADR-026-arc42-addon.md) | accepted | Provide durable Arc42 documentation as an addon |
| [ADR-028](ADR-028-hooks-and-mandatory-checks.md) | accepted | Separate post hooks from mandatory checks |
| [ADR-037](ADR-037-deterministic-overlap-fingerprint.md) | accepted | Use deterministic fingerprints for structural overlap |
| [ADR-048](ADR-048-instruction-json-contract.md) | accepted | Keep effective policy and instruction metadata explicit |
| [ADR-067](ADR-067-givn-declares-and-executes-the-product-start.md) | accepted | Declare and execute the product start in the same tool |
| [ADR-069](ADR-069-single-feature-free-binary.md) | accepted | Ship one feature-free binary without the semantic retrieval engine |
| [ADR-070](ADR-070-forward-only-archive-proof.md) | accepted | Publish archives forward-only and bind proof to a committed candidate |
| [ADR-071](ADR-071-scm-backend-selection.md) | accepted | Select the SCM backend from project markers through one seam |
| [ADR-072](ADR-072-witness-bounded-publication.md) | accepted | Publish revisions through the SCM seam with witness-bounded commits |
| [ADR-073](ADR-073-development-record-ownership.md) | accepted | Own the development record and report harness activity through one intake interface |
| [ADR-074](ADR-074-neutral-source-analyzer-port.md) | accepted | Analyze source code behind a neutral `SourceAnalyzer` port with a `syn` adapter |
| [ADR-075](ADR-075-projected-interaction-integrity.md) | accepted | Enforce the projected interaction inventory before accepting a change |
| [ADR-077](ADR-077-stack-instructions.md) | accepted | Serve stack mechanics on demand from per-stack instructions |
| [ADR-079](ADR-079-standalone-acceptance-package.md) | accepted | Keep the black-box acceptance suite in a standalone workspace package |
| [ADR-080](ADR-080-addon-materialization-declaration.md) | accepted | Declare each addon's materialization on its registry entry |
| [ADR-081](ADR-081-worktree-first-ise-rebuild.md) | accepted | Rebuild replaceable source in the project working tree and confirm the frozen Specification |
| [ADR-082](ADR-082-clean-trunk-branch-boundary.md) | accepted | Enforce the clean-trunk branch boundary through a default-enabled addon |
| [ADR-083](ADR-083-knowledge-vault-contract.md) | accepted | Govern the shared knowledge vault through one stored link direction and shared vocabulary ownership |
| [ADR-084](ADR-084-vaultdb-core-knowledge-graph.md) | accepted | Resolve knowledge coverage selectors through the vaultdb-core link graph |

## Relationships

| Edge | Records |
|---|---|
| supersedes | ADR-069 supersedes the semantic-engine records (ADR-039, 041, 044-047, 052, 054-061, 063, 064, 066, 068). ADR-072 generalizes ADR-070's publication consequence. |
| amends | ADR-010, ADR-013, ADR-023, ADR-028, ADR-070, ADR-071, ADR-083; chapter 9 lists the current amendments. |
| related | ADR-073 to ADR-013, ADR-014, ADR-028. ADR-075 to ADR-011, ADR-028, ADR-070, ADR-072. ADR-081 to ADR-010, ADR-070, ADR-071. ADR-082 to ADR-010, ADR-071, ADR-080. |
| retired | ADR-019 to retired ADR-027; the lint naming contract lives in `givn/specs/verify-change/`. |

## Evidence

| Area | Current checkout evidence |
|---|---|
| Manifest, addons, hooks | [`src/config/overlay.rs`](../../../src/config/overlay.rs), [`src/config/manifest.rs`](../../../src/config/manifest.rs), [`src/cli/init.rs`](../../../src/cli/init.rs), [`src/hooks.rs`](../../../src/hooks.rs), [`src/cli/check.rs`](../../../src/cli/check.rs), [`givn/commands.yaml`](../../../givn/commands.yaml) |
| Archive proof and SCM | [`src/scm.rs`](../../../src/scm.rs), [`src/fossil.rs`](../../../src/fossil.rs), [`src/clean_trunk.rs`](../../../src/clean_trunk.rs), [`src/proof.rs`](../../../src/proof.rs), [`src/cli/archive.rs`](../../../src/cli/archive.rs), [`src/cli/migration.rs`](../../../src/cli/migration.rs), [`givn/specs/fragments/detect-the-project-repository.feature`](../../../givn/specs/fragments/detect-the-project-repository.feature) |
| Agent ownership and migration | [`src/skills/targets.rs`](../../../src/skills/targets.rs), [`src/cli/agents_block.rs`](../../../src/cli/agents_block.rs), [`src/cli/project_hint.rs`](../../../src/cli/project_hint.rs), [`assets/migrations/catalog.yaml`](../../../assets/migrations/catalog.yaml), [`docs/migrations/README.md`](../../migrations/README.md) |
| Development record and report | [`src/history.rs`](../../../src/history.rs), [`src/cli/history.rs`](../../../src/cli/history.rs), [`src/cli/timeline.rs`](../../../src/cli/timeline.rs), [`assets/timeline/report.html`](../../../assets/timeline/report.html), [`assets/agent-integrations/omp/givn-timeline.js`](../../../assets/agent-integrations/omp/givn-timeline.js) |
| Outline and projection | [`src/outline/`](../../../src/outline/), [`src/cli/outline.rs`](../../../src/cli/outline.rs), [`src/spec/projection.rs`](../../../src/spec/projection.rs), [`src/spec/merge_plan.rs`](../../../src/spec/merge_plan.rs), [`givn/specs/assess-code-structure/outline-report.feature`](../../../givn/specs/assess-code-structure/outline-report.feature) |
| Shared knowledge vault | [`src/cli/knowledge.rs`](../../../src/cli/knowledge.rs), [`src/coverage/knowledge.rs`](../../../src/coverage/knowledge.rs), [`assets/addons/knowledge/`](../../../assets/addons/knowledge/), [`givn/specs/govern-knowledge-base/usecase.md`](../../../givn/specs/govern-knowledge-base/usecase.md) |

## Archive Rule

The archive contains only genuinely architectural decisions that were superseded by an explicit replacement. Non-ADR records are not retained there. No archived ADR files remain in this checkout; the relationships table above keeps their identifiers.

## Reserved IDs and ID History

`ADR-050` and `ADR-051` are reserved and unassigned. The original register assigned ADR-029 and ADR-030 to design-constraints and design-review decisions; a later coverage change reused both numbers. Both duplicate records are removed.

*[Architecture documentation index](../README.md)*
