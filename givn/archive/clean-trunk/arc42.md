# arc42 Documentation Update: clean-trunk

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | Purpose, capabilities, and quality goals are unchanged; the branch discipline refines the existing change lifecycle and evidence goals. | |
| 2 | 02 architecture-constraints | Yes | Adds the clean-trunk branch boundary and default-enabled addon constraint. | Added TC-52 for the start/archive branch boundary on Git and Fossil and the disabled no-change rule. |
| 3 | 03 context-and-scope | Yes | The project configuration and SCM backend interfaces gain observable behavior. | Documented `clean-trunk` in the project configuration interface and default/current/change branch operations in the SCM backend interface. |
| 4 | 04 solution-strategy | Yes | Adds the strategic choice for a clean default branch and its owner. | Added the clean-trunk strategy row and linked ADR-082. |
| 5 | 05 building-block-view | Yes | A new policy module and SCM branch operations are introduced. | Added `clean_trunk` to the module responsibilities and layer diagram; extended `scm::Backend` description with branch operations. |
| 6 | 06 runtime-view | Yes | `givn new` and `givn archive` gain guard steps and refusal guidance. | Updated 6.2 with the start guard and branch creation; updated 6.7 with the archive branch guard and fast-forward merge guidance; noted SCM branch operations in 6.16. |
| 7 | 07 deployment-view | Yes | The package and managed configuration target version changes to 1.2.0 and the addon setting joins the footprint. | Updated the configuration row to 1.2.0 and documented `clean-trunk` defaults and toggling. |
| 8 | 08 crosscutting-concepts | Yes | Addon registry, configuration lock, and SCM seam behavior change. | Added the `clean-trunk` addon row, noted the lock records it, and documented the four branch operations behind the SCM seam. |
| 9 | 09 architecture-decisions | Yes | A qualified decision records the default-enabled branch boundary and the rejected alternatives. | Added ADR-082 and updated the active register, relationship map, and evidence pointers. |
| 10 | 10 quality-requirements | Yes | Adds a quality scenario for the branch boundary and refusal contract. | Added QC-20 for start/archive refusal and Git/Fossil branch creation. |
| 11 | 11 risks-and-technical-debt | Yes | The command-boundary guard leaves an actionable bypass path; the default addon count changes. | Added R-184 for commits or early merges on the default branch and updated the default-on addon count to seven. |
| 12 | 12 glossary | Yes | New domain terms name the branch boundary and addon. | Added default branch, change branch, unarchived change, and clean-trunk addon terms to `docs/glossary.md`; added the technical addon term to `docs/internals-glossary.md`. |

## Notes

```text
Architectural commitment: The default branch/change-branch boundary for
  create-change and archive-change, fixed through the SCM seam and a
  default-enabled addon contract that reversal would change for every project.
Real alternatives: default-enabled addon vs opt-in addon vs VCS hooks vs
  automatic rebase and merge inside archive.
Durable consequence: Reversing the default-enabled addon or branch naming
  would change new-change and archive behavior for every project and require
  compatibility or migration handling; branch operations extend the SCM seam.
Existing-decision search: Checked active ADR-010 (manifest overlay and addon
  configuration), ADR-071 (SCM backend seam), and ADR-080 (addon materialization
  declaration); none owned branch discipline.
Cheaper home: design.md and the create-change/archive-change delta specs own
  the behavior, but the default-enabled addon contract, branch boundary, and
  agent-owned merge tradeoff outlive this change and govern every consumer
  project, so a lower-level artifact alone would not own the rationale.
ADR action: NEW_ADR
ADR target: docs/arc42/adr/ADR-082-clean-trunk-branch-boundary.md
```

## Status

STATUS: DONE
