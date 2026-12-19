# Proposal: tui-cell-pixel-sizes

## Release note

Givn distinguishes terminal cell grids from PNG pixel dimensions for TUI screen references and validates screenshots against the declared pixel size.

## Use-Case Context

- Use-case ID: `describe-screens`, `create-change`, `verify-change`, `rebuild-in-working-tree`
- Ideation topic: none
- Seed path: none
- Confirmed Personas: `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner`; the change alters token authoring, TUI screenshot validation, rebuild comparison, and served guidance.

## Review Context

- Review kind: self-review
- Reason: This is a major change spanning the durable token schema, canonical reference resolution, review and rebuild validation, served guidance, templates, and documentation across four use cases. The planning session runs in one context and supplies no independent reviewer context, so design review is performed in the same context.

## Problem / Opportunity

Givn currently uses one `ScreenCaptureSize` value for two different dimensions. For a `tui` interface the token values `80x24` and `120x40` are terminal cell grids (columns x rows), but Givn also compares them directly with the PNG IHDR pixel dimensions and embeds them in the canonical reference filename as if they were image pixels. A real terminal screenshot of an 80x24 grid rendered with a 10x20 pixel cell is 800x480 pixels, so Givn refuses it as mismatched. The only way to pass review is to write an artificial 80x24-pixel PNG, which is not a terminal screenshot.

The same conflation appears in token validation, reference-step target generation, archive promotion, rebuild evidence checks, test fixtures, and documentation. The tests currently encode the incorrect assumption by generating PNG files whose pixel dimensions equal the cell count.

## Proposed Solution

A declared `tui` project declares both dimensions for each screen capture size in `docs/design/tokens.json`:

```json
"screen_capture_sizes": {
  "tui": [
    { "cells": "80x24", "pixels": "800x480" },
    { "cells": "120x40", "pixels": "1200x800" }
  ]
}
```

A declared `web` project keeps viewport pixel strings such as `"360x780"` and `"1920x1080"`. The required TUI defaults `80x24` and `120x40` are matched against the declared cell grid; the required web defaults are matched against viewport pixel dimensions. A TUI entry without both `cells` and `pixels`, with malformed values, with unknown fields, or using the old string form is refused with a named token finding.

Canonical TUI screen references keep the cell grid in the path, for example `docs/design/screens/inbox/80x24--observed.png`, and Givn resolves the expected PNG pixel size from the matching token entry. Web references continue to use the viewport pixel size in the path. A real 800x480 PNG for an 80x24 terminal grid is accepted; an 80x24-pixel PNG for that same grid is refused with a message naming the expected 800x480 pixels, the 80x24 cells, and the actual 80x24 pixels. Review and rebuild both validate PNG dimensions against the resolved pixel declaration.

Served design, steps, specs, and review guidance plus the ejected templates and reference documentation explain the cell-grid versus PNG-pixel distinction and the TUI token shape. Existing web PNG references, unrelated SVG content, and the canonical path grammar stay unchanged.

## Capability Routing

`givn spec route --change tui-cell-pixel-sizes` reported no signal (top candidates tied at 17.00). The decision and rationale are recorded directly without a recommendation column.

| Proposed capability | Decision | Rationale |
|---|---|---|
| `visual-tokens` | `EXTEND visual-tokens` | The token schema gains the TUI `{cells, pixels}` entries, required cell validation, and the cell-to-pixel resolution used by downstream gates. |
| `visual-review-gate` | `EXTEND visual-review-gate` | Review validates PNG dimensions against declared pixel sizes and rejects artificial cell-count-pixel screenshots while accepting real terminal screenshots. |
| `verify-rebuild-visuals` | `EXTEND verify-rebuild-visuals` | Rebuild visual comparison resolves TUI canonical references through the declared cell-to-pixel mapping instead of comparing cells with pixels. |
| `visual-design-contract` | `EXTEND visual-design-contract` | Served design guidance and the ejected design template describe the TUI cell and pixel declarations. |

## Out of Scope

- Changing the terminal renderer or adding a built-in screenshot driver to Givn; the project harness or consumer captures real pixels.
- Updating passuff's Xvfb/Wayland capture; that is a consumer-side change after Givn is rebuilt.
- Removing or renaming the canonical `80x24--state.png` path grammar; the cell grid remains the canonical TUI path key and resolves pixels through tokens.
- Changing web viewport pixel declarations, visual approval policy, SVG handling, or historical archives.
- Production implementation in this planning change; implementation follows the task list.

## Open Questions

None. The expected behavior fixes the canonical TUI path to the cell grid (`80x24--observed.png`) and resolves pixel dimensions from the declared token mapping.
