# arc42 Documentation Update: enforce-config-version-gate

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | Product purpose, capabilities, and quality goals are unchanged; the gate adds a command-entry compatibility invariant inside the existing versioned-upgrade capability. | |
| 2 | 02 architecture-constraints | Yes | Adds the command-entry configuration-version constraint. | Added TC-59 for matching, older, newer, missing, and unreadable configuration versions, scope exemptions, and read-only refusal. |
| 3 | 03 context-and-scope | Yes | The project configuration interface gains the version-gate behavior. | Noted that a readable `givn_config_version` must match the installed release before a project command runs, with upgrade-only access for older or unreadable markers and refusal for newer configurations. |
| 4 | 04 solution-strategy | No | The versioned-upgrade strategy and ADR-023 already own the configuration compatibility boundary; this change enforces that boundary at dispatch without changing the strategy choices. | |
| 5 | 05 building-block-view | Yes | Adds the configuration version module and dispatch gate. | Added `config::version` to the configuration layer and module responsibilities; noted the version gate in the main dispatch responsibility. |
| 6 | 06 runtime-view | Yes | Adds a pre-dispatch version gate before every existing runtime flow. | Added section 6.25 with the command scope table and refusal flow; noted the upgrade exception in 6.13. |
| 7 | 07 deployment-view | No | No deployment topology, artifact, path, target, or distribution channel changes; the tracked configuration marker was already documented. | |
| 8 | 08 crosscutting-concepts | Yes | Configuration versioning gains dispatch gate semantics. | Extended 8.10 with the matching, older, newer, and unreadable marker outcomes, scope exemptions, and no-write refusal. |
| 9 | 09 architecture-decisions | Yes | The existing versioned-config decision is refined to enforce the marker as a dispatch precondition. | Amended ADR-023 and its current-amendment register row; no new ADR is created. |
| 10 | 10 quality-requirements | Yes | Adds a quality scenario for the version-gate refusal and upgrade recovery. | Added QC-21 for older, newer, unreadable, matching, upgrade, and global-command behavior. |
| 11 | 11 risks-and-technical-debt | Yes | The gate blocks read-only project commands on a stale marker and older binaries or manual edits can bypass the check. | Added R-185 for the compatibility gate's operational boundary and mitigation. |
| 12 | 12 glossary | Yes | New configuration-version and version-gate terms are introduced. | Added Configuration version to `docs/glossary.md`, configuration version marker and version gate to `docs/internals-glossary.md`, and noted the compatibility responsibility in `docs/domain-model.md`. |

## Notes

```text
Architectural commitment: The `givn_config_version` marker becomes a
  command-entry compatibility boundary for every project command, not only an
  upgrade input.
Real alternatives: hard dispatch refusal vs warning only vs automatic upgrade
  vs leaving the check to `givn upgrade`.
Durable consequence: Reversing the gate changes the entry behavior of every
  project command and the upgrade-only error contract; future commands inherit
  the same classification.
Existing-decision search: Checked ADR-023 (versioned config upgrade), ADR-010
  (configuration authority), and ADR-028 (mandatory checks); ADR-023 already
  owns `givn_config_version` and the managed upgrade boundary, so this is a
  refinement, not an independent decision.
Cheaper home: design.md and the upgrade-a-project specifications own the
  behavior, but the compatibility boundary and its upgrade-only exception
  govern every project command and belong with the existing versioned-config
  rationale.
ADR action: AMEND_ADR
ADR target: docs/arc42/adr/ADR-023-versioned-config-upgrade.md
```

## Status

STATUS: DONE
