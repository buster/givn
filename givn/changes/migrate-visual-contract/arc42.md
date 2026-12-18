# arc42 Documentation Update: migrate-visual-contract

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | Yes | Givn 1.1.0 prepares a visual migration change and rejects the legacy path. | Updated the Visual interface contract capability row. |
| 2 | 02 architecture-constraints | Yes | Version-triggered preparation, legacy refusal, release precedence, and declared-project upgrade advisories are architecture constraints. | Updated TC-56, TC-57, and TC-58. |
| 3 | 03 context-and-scope | Yes | Project configuration and the product scope gain the 1.1.0 migration cutover. | Updated the project configuration row and scope bullet. |
| 4 | 04 solution-strategy | Yes | The strategy replaces legacy preservation with normal visual migration and legacy refusal. | Updated the strategic-choice row and visual contract paragraph. |
| 5 | 05 building-block-view | Yes | New `cli::visual_migration` and `visual::migration` modules exist. | Updated the upgrade and visual module rows and added the visual migration module. |
| 6 | 06 runtime-view | Yes | Upgrade preparation and the declared-only review gate change runtime behavior. | Updated 6.6 and 6.23 and added 6.24. |
| 7 | 07 deployment-view | Yes | Upgrade writes `1.1.0` and prepared `visual-migration.yaml` changes. | Updated the configuration row, added the prepared change row, and updated 7.5. |
| 8 | 08 crosscutting-concepts | Yes | Configuration lock, declaration discipline, visual review, and archive rules change. | Updated 8.11a, 8.17, and the declaration/evidence/legacy paragraphs. |
| 9 | 09 architecture-decisions | Yes | ADR-010, ADR-023, and ADR-028 own configuration/upgrade/mandatory-check amendments. | Amended ADR-010, ADR-023, and ADR-028 and updated the register. |
| 10 | 10 quality-requirements | Yes | The migration cutover and prepared change add a new verifiable quality scenario. | Updated QC-17/QC-18 and added QC-19. |
| 11 | 11 risks-and-technical-debt | Yes | Ignored prepared changes, version-trigger ambiguity, release precedence, and browser evidence targeting are actionable risks. | Updated R-146-R-148 and added R-182-R-183. |
| 12 | 12 glossary | Yes | The glossary gains `Visual migration change` and the domain model records the cutover. | Added `Visual migration change` to `docs/glossary.md`, updated `docs/domain-model.md`, and added the `visual-migration.yaml` internal term; chapter 12 remains the link to the glossary. |

## ADR qualification

ADR action: AMEND
ADR targets: `docs/arc42/adr/ADR-010-manifest-overlay.md`,
`docs/arc42/adr/ADR-023-versioned-config-upgrade.md`, and
`docs/arc42/adr/ADR-028-hooks-and-mandatory-checks.md`

- **Architectural commitment: yes, existing commitments.** ADR-010 owns the
  configuration authorities, the declaration policy, and the change lock;
  ADR-023 owns the versioned managed upgrade and migration-plan boundary; and
  ADR-028 owns the binary-owned mandatory review gates. The change adds the
  version-triggered prepared visual migration change, the shared legacy-path
  refusal, the release precedence boundary, declared-project upgrade
  advisories, and the self-migration.
- **Real alternatives: yes.** The proposal records advisory-only upgrade,
  upgrade scaffolding design content, keeping the legacy path accepted,
  baseline import, version heuristics, a release catalog bundle, rewriting
  `ise.yaml`, and deferring Givn's own migration as rejected alternatives.
- **Durable consequence: yes.** Every project below 1.1.0 receives a prepared
  change with a distinct metadata file; every undeclared project is refused by
  visual gates; upgrade's outcome and idempotence depend on the version and
  metadata boundary; reversal requires a migration and a gate change.
- **Existing-decision search: ADR-010, ADR-023, ADR-028.** ADR-010 already
  owns configuration and lock authority, ADR-023 owns upgrade and migration
  plans, and ADR-028 owns the mandatory review members. No new ADR is created
  and no ADR is superseded.

Route `AMEND`: extend ADR-010 with the rejected legacy path, prepared visual
migration metadata, and declared-project advisory boundary; extend ADR-023 with
the version-triggered visual migration preparation and precedence; extend
ADR-028 with the shared legacy-path refusal member. The new Components and
`.mermaid` runtime flows belong in `design.md`, chapter 5, and chapter 6.

## Notes

- The change does not rebuild: `guidance.default_rebuild` is false and no
  `Ise rebuild decision`, rebuild axis, or `Rebuild execution` is recorded.
  New source lives under `src/**` and `tests/**`, browser steps under `e2e/`;
  `docs/design/**` is added to `keep:` in `givn/ise.yaml` for the self-migration.
- The release migration catalog remains empty; pending release `migration.yaml`
  detection and catalog routes keep precedence and idempotence.
- The visual migration change uses `visual-migration.yaml` and
  `migrate-visual-contract-1-1-0`, never `migration.yaml`.
- The self-migration writes `docs/design/tokens.json`,
  `docs/design/screens/development-report.md`, and browser reference steps for
  ten development-report states at `360x780` and `1920x1080`; canonical
  references are promoted only by normal archive.

## Status

STATUS: DONE
