# arc42 Documentation Update: surface-unfinished-transition

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | The existing success guarantee already covers reporting pending transition work; the change adds no goal or quality attribute. | |
| 2 | 02 architecture-constraints | No | No legal, technical, organizational, or compatibility constraint changes. | |
| 3 | 03 context-and-scope | No | `givn upgrade` and `givn instructions` keep their interfaces and scope; only existing output gains lines. | |
| 4 | 04 solution-strategy | No | No strategy or technology choice changes. | |
| 5 | 05 building-block-view | No | The detection helper lives in the existing configuration module; no new building block or component boundary. | |
| 6 | 06 runtime-view | No | No new command, sequence, or runtime flow; the existing upgrade and instruction flows print additional text. | |
| 7 | 07 deployment-view | No | No deployment, packaging, or infrastructure change. | |
| 8 | 08 crosscutting-concepts | Yes | Section 8.10 describes managed upgrade behavior and configuration versioning, which now includes the remaining built-in-core keys and the unverifiable runner contract. | 8.10 gains one paragraph: the upgrade report names remaining built-in-core keys and the runner contract, the instructions report repeats the keys until removal, and detection never uses the version marker. |
| 9 | 09 architecture-decisions | No | The warn-and-continue choice fails ADR qualification: no new boundary or durable contract, trivial reversal, and no unresolved tradeoff that an ADR must own. | |
| 10 | 10 quality-requirements | No | The behavior is covered by the capability's scenarios; no new quality scenario is introduced. | |
| 11 | 11 risks-and-technical-debt | No | The documented limitation (a project without built-in-core keys has no detectable runner signal) is accepted and not actionable; no new risk or debt entry. | |
| 12 | 12 glossary | No | No domain term is introduced; the report wording is CLI text. | |

## Notes

The change extends two existing report surfaces and adds one configuration-reading helper. It moves no component, authority, dependency, deployment boundary, or persisted data. No ADR candidate exists: the operator chose warn-and-continue over refusal, but reversal would touch only two report call sites and no migration or interface boundary, so the choice stays in `design.md`.

## Status

STATUS: DONE
