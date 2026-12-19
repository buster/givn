# arc42 Documentation Update: png-only-screen-references

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes. | |
| 2 | 02 architecture-constraints | Yes | TC-57 stated canonical references with a generic extension and no PNG-only rule. | TC-57 now requires PNG Screen references at `<state>.png`, refuses SVG references, and requires `.png`-only guidance. |
| 3 | 03 context-and-scope | No | No external system, context, or user-facing surface is added or removed. | |
| 4 | 04 solution-strategy | No | The existing visual-contract strategy and configuration authority are unchanged. | |
| 5 | 05 building-block-view | Yes | The visual module summary named SVG dimension parsing. | The dependency note now says only PNG headers are parsed; SVG screen reference paths are refused. |
| 6 | 06 runtime-view | Yes | The review table named PNG/SVG header validation and the visual flow did not state the PNG-only guidance rule. | Review validates PNG headers; served guidance and templates prescribe `.png` and refuse SVG references. |
| 7 | 07 deployment-view | No | No deployment, packaging, or binary change. | |
| 8 | 08 crosscutting-concepts | Yes | The visual review discipline named `.ext`, PNG/SVG headers, and did not state the SVG refusal. | Canonical paths, reference steps, evidence, and review now use `.png`; SVG references are refused and guidance prescribes PNG only. |
| 9 | 09 architecture-decisions | Yes | ADR-010 owns the durable visual contract and its current amendment. | ADR-010's amendment and its register summary now record PNG-only Screen references and the SVG refusal. |
| 10 | 10 quality-requirements | No | No new quality scenario or threshold is introduced. | |
| 11 | 11 risks-and-technical-debt | Yes | Existing visual-contract risk R-146/R-147/R-148 gains the SVG-reference migration consequence. | The risk row now records that projects holding SVG references are refused until they re-record PNG through the normal visual change flow. |
| 12 | 12 glossary | Yes | The `Screen reference` vocabulary entry did not name the sole image format. | `Screen reference` now names the canonical rendered PNG image; chapter 12 keeps linking to `docs/glossary.md`. |

## Notes

`docs/reference.md` and `docs/arc42/` are updated in place. The unrelated
development-report timeline SVG and repository workflow diagrams stay
unchanged. Historical ideation records stay historical.

```text
Architectural commitment: PNG-only canonical Screen reference format and removal of SVG acceptance
Real alternatives: keep PNG for web and SVG for TUI, or accept PNG and SVG optionally; choose PNG only
Durable consequence: consumer projects holding SVG screen references are refused and must re-record PNG through the normal visual change flow
Existing-decision search: ADR-010 current amendment owns the durable visual contract and screen reference rules
ADR action: AMEND_ADR
ADR target: docs/arc42/adr/ADR-010-manifest-overlay.md
```

## Status

STATUS: DONE
