# arc42 Documentation Update: tui-cell-pixel-sizes

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes. | |
| 2 | 02 architecture-constraints | Yes | TC-57 described one screen capture size without distinguishing terminal cells from PNG pixels. | TC-57 now records the TUI `cells`/`pixels` token pair, cell-keyed canonical paths, and pixel-based validation. |
| 3 | 03 context-and-scope | No | No external system, context, or user-facing surface is added or removed. | |
| 4 | 04 solution-strategy | No | The existing visual-contract strategy and configuration authority are unchanged. | |
| 5 | 05 building-block-view | Yes | The visual module summary and dependency note did not mention cell-to-pixel resolution. | The visual module description now records `CellSize`/`PixelSize` capture resolution and PNG dimension checks. |
| 6 | 06 runtime-view | Yes | The review and rebuild flow named capture sizes without separating TUI cells from pixels. | Section 6.23 now records the TUI token shape, cell-keyed paths, and pixel-based review and rebuild validation. |
| 7 | 07 deployment-view | No | No deployment, packaging, or binary change. | |
| 8 | 08 crosscutting-concepts | Yes | The visual contract discipline named screen capture sizes without the cell/pixel rule. | Tokens, canonical path keys, and review dimension checks now distinguish TUI cells from declared PNG pixels. |
| 9 | 09 architecture-decisions | Yes | ADR-010 owns the durable visual contract and its current amendment. | ADR-010 and its register summary record the TUI cell/pixel schema and validation refinement. |
| 10 | 10 quality-requirements | No | No new quality scenario or threshold beyond the existing visual contract requirements. | |
| 11 | 11 risks-and-technical-debt | Yes | Existing visual-contract risk R-146/R-147/R-148 gains the stale TUI token and artificial-PNG migration consequence. | The risk row now records the token update and real-pixel screenshot requirement. |
| 12 | 12 glossary | Yes | The `Screen capture size` definition did not distinguish cell grids from pixel sizes. | Added `Cell size` and `Pixel size`, and updated `Screen capture size`; chapter 12 links `docs/glossary.md`. |

## Notes

`docs/reference.md`, the served instruction assets, templates, and `docs/arc42/` are updated in place. Existing web token and canonical reference behavior stays unchanged. Historical archives stay historical and untouched.

```text
Architectural commitment: durable TUI token schema pairing cell grids with PNG pixels and cell-keyed canonical paths validated against declared pixels
Real alternatives: keep one shared size for cells and pixels, or use pixel-only canonical paths; choose cells plus declared pixels and keep the cell-grid path key
Durable consequence: TUI consumer projects must update token entries to cells/pixels and capture real PNG pixel dimensions; web tokens and paths are unchanged
Existing-decision search: ADR-010 current amendment owns the durable visual contract and screen reference rules
ADR action: AMEND_ADR
ADR target: docs/arc42/adr/ADR-010-manifest-overlay.md
```

## Status

STATUS: DONE
