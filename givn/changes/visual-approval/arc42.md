# arc42 Documentation Update: visual-approval

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | Yes | The visual interface contract gains configurable human approval and adopted-rebuild promotion. | Extended the Visual interface contract capability row. |
| 2 | 02 architecture-constraints | Yes | The approval policy, lock freeze, digest scope, gates, and rebuild promotion correction become architecture constraints. | Updated TC-57 and added TC-58. |
| 3 | 03 context-and-scope | Yes | Visual approval is now in scope and the legacy/ISE boundaries are explicit. | Updated the visual contract scope bullet and removed approval from the out-of-scope seed list. |
| 4 | 04 solution-strategy | Yes | The strategy adds the configured visual approval boundary and changes adopted rebuild promotion. | Updated the strategic-choice row and the visual contract paragraph. |
| 5 | 05 building-block-view | Yes | New modules `config::visual_approval`, `cli::visual`, and `visual::approval` are building blocks. | Updated the visual contract layer and module table. |
| 6 | 06 runtime-view | Yes | New runtime flows cover request, decision, review/archive gates, archive resume, and rebuild promotion. | Updated 6.23 flow, command table, and visual rebuild paragraph. |
| 7 | 07 deployment-view | Yes | The project footprint gains the `visual-approval` configuration value and approval files. | Updated the config writer row and added the approval files row. |
| 8 | 08 crosscutting-concepts | Yes | Configuration, change lock, and visual review discipline change. | Updated 8.2, 8.11a, and 8.17. |
| 9 | 09 architecture-decisions | Yes | ADR-010 owns configuration authorities and lock records; ADR-028 owns mandatory review members. | Updated both current-amendment rows and amended ADR-010 and ADR-028. |
| 10 | 10 quality-requirements | Yes | The approval gate and digest create a new verifiable quality scenario. | Added QC-18. |
| 11 | 11 risks-and-technical-debt | Yes | Agent-mediated approval, the version 1 digest limitation, and interrupted rebuild promotion are actionable risks. | Added R-179, R-180, and R-181. |
| 12 | 12 glossary | Yes | The glossary gains the approval policy, request, and updated receipt/diff definitions. | Added `Visual approval policy` and `Visual approval request`, updated `Visual approval receipt`, `Visual diff report`, and `Config lock`, and updated the internals glossary; chapter 12 remains the link. |

## ADR qualification

ADR action: AMEND
ADR targets: `docs/arc42/adr/ADR-010-manifest-overlay.md` and `docs/arc42/adr/ADR-028-hooks-and-mandatory-checks.md`

- **Architectural commitment: yes, existing commitments.** ADR-010 owns the configuration authorities and per-change lock; the change adds the top-level `visual-approval` policy key and its frozen lock field plus the digest and promotion boundary. ADR-028 owns the non-deactivatable mandatory review members; the change adds the required visual approval receipt gate to review and archive.
- **Real alternatives: yes.** The proposal records `ise.yaml`-only configuration, a required-by-default policy, TTY-only approval, Markdown-only approval, an unbound operator flag, broader digest scope including binaries or source, frozen-forever rebuild references, and promotion during comparison as rejected alternatives.
- **Durable consequence: yes.** Every project with a required policy must carry request and receipt files, every gate and archive resume checks them, the digest format is versioned, and adopted rebuild archive now replaces canonical references. Reversal requires a policy migration, a digest version change, and a rebuild promotion change.
- **Existing-decision search: ADR-010 and ADR-028.** ADR-010 already owns the policy and lock authority and the visual contract amendment; ADR-028 already owns the mandatory review members. No new ADR is created and no ADR is superseded.

Route `AMEND`: extend ADR-010 with the `visual-approval` policy key, lock field, digest scope, and adopted-rebuild promotion correction; extend ADR-028 with the required visual approval receipt member. The new Components and request/receipt schemas belong in `design.md`, chapter 5, and chapter 8, not a new ADR.

## Notes

- The change does not rebuild: `guidance.default_rebuild` is false and no `Ise rebuild decision`, rebuild axis, or `Rebuild execution` is recorded. New source files live under the existing `src/**` `source:` root, tests under `tests/**`, and E2E steps under `e2e/`; no `keep:`, `e2e:`, or `source:` entry changes.
- The policy and generic approval mechanism are core visual contract; ISE-specific rebuild approval rules, gates, and guidance are conditional on effective `ise`.
- Legacy projects, `none`, and `cli` remain unchanged; `Visual change: none` needs no approval receipt.
- The version 1 digest accepts the documented limitation that in-place screenshot pixel changes with unchanged visual Markdown do not invalidate the receipt.

## Status

STATUS: DONE
