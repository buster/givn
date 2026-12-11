# arc42 Documentation Update: fix-ise-disabled-isolation

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes. | |
| 2 | 02 architecture-constraints | Yes | TC-55 described the old lock-authoritative behavior as unchanged. | A project-wide off now dominates the lock for every Ise function. |
| 3 | 03 context-and-scope | Yes | The user-facing CLI surface changes when the project disables `ise`. | An off project treats `ise` as an unknown command and instruction; `givn addons list` stays the discovery point. |
| 4 | 04 solution-strategy | No | The existing settings-first strategy is unchanged. | |
| 5 | 05 building-block-view | No | No building block, module, or component is added or split. | |
| 6 | 06 runtime-view | Yes | The gate's off branch and the design-check success line change an existing runtime flow. | The off branch returns before any Ise read and prints no success line. |
| 7 | 07 deployment-view | No | No deployment or packaging change. | |
| 8 | 08 crosscutting-concepts | Yes | Add-on configuration and the change lock change their off-project behavior. | Project-wide off dominates the lock, the off lock omits `ise`, and Ise drift is suppressed only while the project is off. |
| 9 | 09 architecture-decisions | Yes | ADR-010's current amendment claimed the old lock-authoritative behavior was unchanged. | ADR-010's amendment and its register summary now state project-wide off dominance. |
| 10 | 10 quality-requirements | No | No new quality scenario or threshold. | |
| 11 | 11 risks-and-technical-debt | No | The existing lock-override risk R-132/R-133 is unchanged; this change narrows, not widens, bypasses. | |
| 12 | 12 glossary | No | The vocabulary already holds `Ise` and `Opt-in addon`; no new domain term is introduced. | |

## Notes

`docs/arc42/03-context-and-scope.md` and
`docs/arc42/08-crosscutting-concepts.md` are corrected in place: the first names
the off-project command surface, the second records the lock omission and the
drift suppression. No new ADR.

```text
Architectural commitment: none
Real alternatives: none
Durable consequence: none
Existing-decision search: ADR-010 current amendment owns the ISE lock behavior
ADR action: AMEND_ADR
ADR target: docs/arc42/adr/ADR-010-manifest-overlay.md
```

## Status

STATUS: DONE
