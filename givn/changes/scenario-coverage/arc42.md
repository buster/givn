# arc42 Documentation Update: scenario-coverage

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | Yes | The capability table gains the user-visible scenario coverage command. | Added the Scenario coverage capability row. |
| 2 | 02 architecture-constraints | Yes | The selection rules, temporary corpus and level-specific report contract become architecture constraints. | Added TC-62. |
| 3 | 03 context-and-scope | Yes | `givn coverage` adds a CLI surface and the coverage command environment gains `GIVN_COVERAGE_LEVELS` and temporary report paths. | Extended the CLI interface row, added the coverage command contract row, and extended the in-scope list. |
| 4 | 04 solution-strategy | Yes | Runner-independent scenario coverage through a temporary filtered feature corpus is a new strategic choice. | Added the strategic-choice row and a short paragraph. |
| 5 | 05 building-block-view | Yes | New modules `cli::coverage` and `coverage` exist and `cobertura` gains touched-file detail. | Updated the layer diagram, module table, and added the `coverage` and `cobertura` rows. |
| 6 | 06 runtime-view | Yes | A new runtime flow for `givn coverage` exists. | Added §6.27 `givn coverage` with the flowchart and the level/output table. |
| 7 | 07 deployment-view | No | No persisted file, configuration key, or deployment artifact is added; the temporary corpus and reports live under an OS temporary directory removed at exit. | |
| 8 | 08 crosscutting-concepts | Yes | The coverage gate section owns the extended environment contract and the scenario coverage pipeline. | Extended §8.9 Coverage Gate with the environment table and scenario coverage rules. |
| 9 | 09 architecture-decisions | No | No new or amended ADR: the route is `CANONICAL_ARTIFACT` to `docs/reference.md` and chapter 8.9, with rationale in `design.md`. | |
| 10 | 10 quality-requirements | Yes | A new verifiable quality scenario covers scenario coverage selection, measurement, reporting, and preservation. | Added QC-22. |
| 11 | 11 risks-and-technical-debt | Yes | A project coverage script can ignore `GIVN_COVERAGE_LEVELS` or the temporary path variables, so the contract has an actionable boundary. | Added R-186. |
| 12 | 12 glossary | Yes | The linked glossaries gain the scenario coverage terms. | Added `Scenario coverage` to `docs/glossary.md` and `Coverage level`, `Filtered feature corpus`, and `Touched file` to `docs/internals-glossary.md`; chapter 12 links them. |

## ADR qualification

```text
Architectural commitment: the givn coverage CLI command and the GIVN_COVERAGE_LEVELS environment contract extend the coverage command contract and the CLI surface with a runner-independent filtered-corpus measurement path.
Real alternatives: runner-specific filter flags; post-filtering a full-corpus report; per-level coverage command keys in givn/commands.yaml; a new ADR boundary.
Durable consequence: project coverage scripts must honor GIVN_COVERAGE_LEVELS and the temporary GIVN_FEATURES and report paths; the text and JSON report shapes become user-facing interfaces; reversal removes the command and the environment variable.
Existing-decision search: the chapter-09 register and docs/arc42/adr/ have no coverage-measurement protocol record; ADR-010 owns configuration authority (coverage settings stay in commands.yaml), ADR-028 owns mandatory archive checks (the coverage gate is unchanged), and ADR-070 owns archive proof.
ADR action: CANONICAL_ARTIFACT
ADR target: docs/reference.md coverage command and environment contract, with rationale in design.md and chapter 8.9
```

## Notes

- The change does not rebuild: `guidance.default_rebuild` is false and no
  `Ise rebuild decision`, rebuild axis, or `Rebuild execution` is recorded. New
  source files live under `src/**` and tests under `tests/**` and `e2e/`; no
  `keep:`, `e2e:`, or `source:` entry in `givn/ise.yaml` changes.
  `measure-coverage.sh` is a root project script outside all three boundaries.
- `measure-coverage.sh` honors `GIVN_COVERAGE_LEVELS` (`non-e2e`, `e2e`, `both`,
  default `both`). The archive coverage gate stays unchanged and does not pass
  the variable; the script defaults to `both`.
- The vocabulary authority under `knowledge/terms/` remains the demo domain
  fixture; Givn's project vocabulary stays in `docs/glossary.md` and
  `docs/internals-glossary.md`, which chapter 12 links.
- The spec fixture values were corrected during design review: the covered
  ranges `45-62` and `118-130` span 31 covered lines, so the fixture uses
  `31 of 37 valid lines` with 6 uncovered valid lines outside the ranges.

---

## Status

STATUS: DONE
