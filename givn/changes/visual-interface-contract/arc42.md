# arc42 Documentation Update: visual-interface-contract

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | Yes | The product gains a user-facing capability for declaring user interfaces and carrying a durable visual contract. | Added the Visual interface contract capability row. |
| 2 | 02 architecture-constraints | Yes | A new policy key, lock field, durable artifact set, fail-closed gates, and legacy preservation become architecture constraints. | Added TC-56 (declaration and lock) and TC-57 (durable contract, gates, rebuild, legacy, seed boundaries). |
| 3 | 03 context-and-scope | Yes | The project configuration and project files gain a new user-facing surface, and the scope gains the declared visual contract. | Updated the project configuration and project file rows, added the visual contract scope bullet, and named the two out-of-scope seeds. |
| 4 | 04 solution-strategy | Yes | The strategy adds declared user interfaces and the durable visual contract as a strategic choice. | Added the strategic-choice row and the paragraph explaining the declaration, durable contract, gates, legacy path, and seed boundaries. |
| 5 | 05 building-block-view | Yes | New modules `config::user_interfaces` and `visual::*` are building blocks. | Added the Visual contract layer subgraph, the `config::user_interfaces` and `visual` module rows, and the no-new-dependency note. |
| 6 | 06 runtime-view | Yes | New runtime flows span declaration, change design, review, archive promotion, and rebuild comparison. | Added 6.23 with the declared visual contract flow and command behavior table; noted the legacy path in 6.6. |
| 7 | 07 deployment-view | Yes | The project footprint gains `docs/design/` artifacts and the `user-interfaces` configuration value. | Added the `docs/design/` footprint row and the `user-interfaces` writer note. |
| 8 | 08 crosscutting-concepts | Yes | Section 8.17 owns visual review discipline; the configuration table and the change lock also change. | Rewrote 8.17 for the declared and legacy paths; updated 8.2 and 8.11a for `user-interfaces` and the lock; added the `docs/design/**` retention sentence to 8.29. |
| 9 | 09 architecture-decisions | Yes | ADR-010 owns the configuration authorities and ADR-028 owns the mandatory review members; both receive a refinement. | Updated the chapter 09 current-amendment rows and amended ADR-010 and ADR-028 with the `visual-interface-contract` amendment. |
| 10 | 10 quality-requirements | Yes | The declared visual contract is a new verifiable quality scenario. | Added QC-17. |
| 11 | 11 risks-and-technical-debt | Yes | A declaration bypass, stale `Visual change: none`, orphan reference, or legacy drift is an actionable risk. | Extended the visual evidence risk row and added R-146, R-147, and R-148 with their boundary. |
| 12 | 12 glossary | Yes | The design uses `Visual Design Contract` and `Visual evidence` as agreed terms. | Added both terms to `docs/glossary.md`; chapter 12 remains the link to the glossary. |

## ADR qualification

ADR action: AMEND
ADR target: `docs/arc42/adr/ADR-010-manifest-overlay.md`

- **Architectural commitment: yes, existing commitment.** ADR-010 owns the configuration authorities, including `givn/config.yaml` policy keys and the change lock. The change adds the top-level `user-interfaces` policy key and its frozen `user-interfaces` lock field, and the durable `docs/design/` contract boundary. ADR-028 owns the mandatory review members and gains the declared visual contract member.
- **Real alternatives: yes.** The proposal records `run.interfaces` in `givn/commands.yaml` and deriving from `run.product_type` as rejected alternatives, the bare `interfaces` key as rejected, and the visual contract alternatives of a component catalogue, screenshots under `givn/specs/`, or a separate manifest (recorded in the ideation accepted decisions). Each shapes the durable configuration and gate boundary.
- **Durable consequence: yes.** Every declared `web` or `tui` project must maintain `docs/design/` plus the change contract, evidence, promotion, and rebuild path; every undeclared project keeps the legacy path until the migration change. Reversal requires a project migration and a gate change.
- **Existing-decision search: ADR-010 and ADR-028.** ADR-010 already records the configuration authority split and per-change lock; no other ADR owns the `user-interfaces` key or the durable visual contract. ADR-028 records the binary-owned mandatory review checks and already takes amendments for visual gates. No new ADR is created and no ADR is superseded.

Route `AMEND`: extend ADR-010 with the `user-interfaces` policy key, lock field, declared visual contract boundary, and legacy preservation, and extend ADR-028's current mandatory-member list with the declared visual contract member. The visual contract's consumer-shaped Component interfaces and internal module split belong in `design.md` and the building-block view, not a new ADR.

## Notes

- The change does not rebuild: `guidance.default_rebuild` is false and no `Ise rebuild decision` or rebuild axis is recorded. `src/**` and `tests/**` already cover every new source and test path; no `source:` entry changes and no `keep:` or `e2e:` entry is removed or overlapped.
- The declared path adds one strict declaration reader, one durable artifact set, and shared Components behind the existing commands; no top-level command, addon, database, network service, or new crate is added.
- The legacy evidence layout and gates remain unchanged. Human approval policy and receipts stay with the `visual-approval` seed; migration and the upgrade advisory stay with the `migrate-visual-contract` seed.
- `docs/glossary.md` records `Visual Design Contract` and `Visual evidence`; `docs/domain-model.md` records the declaration and durable contract in the Project configuration aggregate and the Change -> Project configuration lock relationship.

## Status

STATUS: DONE
