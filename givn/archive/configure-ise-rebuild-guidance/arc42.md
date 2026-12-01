# arc42 impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | FR-50 and the quality goals already describe the working-tree rebuild and its advisory guidance; this change adds no requirement, quality goal, or stakeholder. | |
| 2 | 02 architecture-constraints | Yes | The Ise configuration is a third configuration authority; the optional `guidance:` key and its strict refusals extend that constraint. | Added TC-54 for the optional `guidance:` mapping, its defaults, its refusals, and its advisory, non-gating role. |
| 3 | 03 context-and-scope | Yes | The `givn/ise.yaml` interface row says Givn scaffolds the file once and never rewrites it, which the default-guidance backfill falsifies. | Changed the `givn/ise.yaml` direction to in/out and named the one-time append-only backfill. |
| 4 | 04 solution-strategy | No | The existing working-tree rebuild and guidance strategies cover the change; no new technical strategy, dependency, or boundary appears. | |
| 5 | 05 building-block-view | Yes | `config::ise` already owns the strict Ise loader; it gains the `IseGuidance` value and the `backfill_guidance` transform. | Extended the `config::ise`, `cli::instructions`, and `cli::migration` responsibilities. |
| 6 | 06 runtime-view | Yes | `givn instructions` and `givn upgrade` gain ordered steps. | Added the configured-guidance append to section 6.3 and the default-guidance backfill to section 6.13. |
| 7 | 07 deployment-view | No | No new binary, service, runtime dependency, file type, or deployment unit; `givn/ise.yaml` is already part of the project footprint. | |
| 8 | 08 crosscutting-concepts | Yes | Section 8.2 owns the `givn/ise.yaml` configuration authority and states the file is never written or staged. | Added the optional `guidance:` mapping, its defaults, its strict refusals, and the append-only backfill exception. |
| 9 | 09 architecture-decisions | Yes | ADR-010 owns the configuration-authority split that `givn/ise.yaml` belongs to, and the change narrows its no-write rule. | Amended ADR-010 and recorded the amendment in the register and the chapter history. |
| 10 | 10 quality-requirements | No | No quality scenario names the Ise configuration schema or the guidance section; the existing configurability and upgradeability scenarios already cover the behavior class. | |
| 11 | 11 risks-and-technical-debt | Yes | The backfill is a textual append that cannot update a flow-style document, and it only recognizes a top-level `guidance:` key. | Added R-175 for the flow-style and refused-document backfill limit. |
| 12 | 12 glossary | Yes | `Ise guidance` is a new domain term used by the specs and the served instructions. | Added the term to `docs/glossary.md`; chapter 12 remains a link and holds no term table. |

## Notes

The guidance section is advisory instruction input. No gate reads `scope`,
`access`, `outcome`, or `fresh_subagent`, so a project cannot turn a
configuration value into a pass or a block.

## ADR qualification

```text
Architectural commitment: givn/ise.yaml stays one configuration authority for the declared Specification, and gains one optional key with a closed value set plus exactly one managed write into a previously read-only project-owned file.
Real alternatives: a top-level guidance: mapping in givn/ise.yaml, versus a nested addons.ise.guidance block in givn/config.yaml; and an idempotent append-only backfill, versus never touching an existing file.
Durable consequence: reversal would need a migration for every project that carries a backfilled guidance: block or a configured value, a change to the managed allowlist, and a restored no-write guarantee.
Existing-decision search: ADR-010 (configuration-authority split, amended by prepare-0-9-10 and add-ise-addon-and-specification), ADR-023 (managed upgrade), ADR-081 (worktree-first Ise rebuild), and the archived register were checked. ADR-010 already owns givn/ise.yaml as the strict configuration authority, so this is a refinement of that record, not a new one.
ADR action: AMEND_ADR
ADR target: docs/arc42/adr/ADR-010-manifest-overlay.md
```

The decision qualifies, and it refines an existing record. No new ADR file is
created.

---

## Status

STATUS: DONE
