# Givn Design System

The durable style source for Givn's own browser screens. A change that introduces or visibly changes a screen records a `## Visual Design Contract` in its `design.md` that references this document; a conforming improvement updates this document in the same change.

The first screen is the development report (`givn timeline`), which renders one change or ideation as a top-to-bottom workflow: overall statistics, the phase stack, an expandable phase's vertical lane timeline with its lane log, and the detailed statistics. This document defines the tokens, primitives, and reference views that screen uses, and that any later Givn browser surface inherits.

## Design tokens

Color roles. Every role is a semantic name first, a value second.

| Token | Value | Role |
|---|---|---|
| `--color-surface` | `#ffffff` | Page background. |
| `--color-surface-raised` | `#f5f6f8` | Panels, summary tiles, band gutter. |
| `--color-border` | `#d5d9e0` | Dividers, span outlines, tile edges. |
| `--color-text` | `#14171c` | Body and heading text. |
| `--color-text-muted` | `#5a6270` | Secondary text, axis labels, meta rows. |
| `--color-accent` | `#2f6fd0` | Focus ring, selected span outline, links. |
| `--color-ok` | `#1f7a4d` | Passed steps and scopes. |
| `--color-warn` | `#9a6100` | Recorded gaps and rejected reports. |
| `--color-error` | `#b3261e` | Failed steps and the error state. |
| `--color-lane-main` | `#2f6fd0` | The main agent lane. |
| `--color-lane-a` | `#2f9e8f` | First recorded session lane. |
| `--color-lane-b` | `#b06ad0` | Second recorded session lane. |
| `--color-lane-c` | `#d08a2f` | Third recorded session lane. |

The lane hues stay distinguishable in greyscale (they differ in lightness, not only in hue), so a printed or monochrome report still separates lanes; lanes beyond the four defined hues cycle them, and the lane name, never the hue, carries identity. Phase status uses `ok` (done), `warn` (active), `text-muted` (queued), and `surface-raised` with a dashed border (skipped).

Spacing scale: `4 / 8 / 12 / 16 / 24 / 32` px. Every margin and padding is one of these values.

Typography scale: `12 / 14 / 16 / 20 / 28` px, one family (the system UI stack: `system-ui, -apple-system, "Segoe UI", Roboto, sans-serif`), `1.45` line height. Every duration and token count uses tabular numerals (`font-variant-numeric: tabular-nums`) so columns and axis labels align.

Radii: `4` px for lane ticks and controls, `8` px for the lane log and summary tiles, `12` px for phase cards.

Elevation: exactly one level. The lane log and the active phase card raise with `0 1px 2px rgba(20, 23, 28, .08), 0 8px 24px rgba(20, 23, 28, .12)`; nothing else floats.

## Component primitives

| Primitive | States | Rules |
|---|---|---|
| Phase card | collapsed, expanded, active, done, queued, skipped | One card per workflow phase, top to bottom; the header is an expander button with `aria-expanded` and accessible name `<phase>, <status>, <duration>`; the card shows wall/active/waiting time, tools, subagents, and a decorative activity sparkline. |
| Ideation group | present, no recorded activity | A labeled second phase stack above the change workflow when the proposal or seed links an existing ideation topic; it reuses the phase-card, lane, and log primitives with the ideation phase names and its own totals. A linked topic with no entries states that instead of rendering phases. |
| Phase lane | default, hover, focus, selected, no-attributable-calls | One lane per recorded session inside an expanded phase; named by a subagent span only when the span's `data.subagent` equals the lane's session id, else by the session title, else by the session's short id; the lane header (not the lane column) is the button, with accessible name `<lane>, <duration>`; a lane with no attributable entries states that in its log. |
| Lane tick | default, failed, repeated, aggregate, focus | One tick per entry when the zoom's time-per-pixel permits; a failing entry uses `error`, a repeated-step member uses `warn`; an aggregate tick names the count and total duration at every zoom, so a dense 15 m window renders a bounded number of ticks; the accessible name carries kind, label, and duration. |
| Phase sparkline | decorative | Activity density across the phase; `aria-hidden`, never the only carrier of a fact. |
| Zoom control | default, hover, focus, disabled at the zoom limit | Per expanded phase; visible text labels `Fit` / `1 h` / `15 m`, never an icon alone. |
| Lane log | open, empty | A labelled region below the phase axis; lists the selected lane's entries with time, kind, label, duration, outcome, and bounded captured content; an empty lane names why. |
| Summary tile | default, zero value | One number per tile with a written label; a zero value reads `0` and renders the tile, never a blank. |
| Empty state | empty, error | A heading, one sentence explaining the state, and a way back to the report root; no workflow phase is drawn. |
| Record-gap notice | default, dismissed | Shown when the reporter dropped events or the record could not be written; names the count and the reason. |

Every primitive has a visible label requirement: no control is icon-only, and no internal identifier or state name appears in visible text.

## Breakpoints

| Viewport | Layout |
|---|---|
| below 720 px (mobile, 360x780 contract viewport) | One column: header, current-state line, two-column KPI strip, full-width phase cards; an expanded phase scrolls its lanes horizontally inside the card with the lane log below the axis; statistics and tables stack and scroll inside their cards. |
| 720-1199 px | One column with a two-column statistics grid; phase cards full width; the lane log below the axis. |
| 1200 px and above (desktop, 1920x1080 contract viewport) | One column with a three-column statistics grid; phase cards full width; the lane log below the axis with a wider lane gutter. |

## Accessibility

- Contrast: body text against its surface is at least `4.5:1` (`--color-text` on `--color-surface` is 15.0:1, `--color-text-muted` is 4.8:1); non-text UI (span outlines, control borders, focus ring) is at least `3:1`.
- Keyboard: every interactive element is reachable by `Tab` in document order and has a visible focus ring (`2 px` `--color-accent` with a `1 px` offset); a phase expands/collapses on `Enter`/`Space`; a lane selects on `Enter`/`Space`; the expanded phase collapses with `Escape`.
- Semantics: one `h1`, `header`/`main` landmarks, the phase expanders carry `aria-expanded`, each expanded phase and the lane log are labelled regions, the lane header (not the lane column) is a button, ticks are separate focusable elements, and every lane and tick is exposed with its accessible name rather than as undifferentiated graphics.
- Language: the document declares the configured language; all visible copy is English in this project.
- Verification: the change that owns a screen asserts these in its browser test level: control labels, heading, landmark presence, focus order, the reduced-motion behaviour, and the mobile one-column layout without page-level horizontal overflow. Review prose is not the check.

## Motion

Motion is limited to the phase-expansion transition, the lane selection, and the per-phase zoom transition (all `120 ms ease-out`). Under `prefers-reduced-motion: reduce` all three are removed entirely: expansion, lane selection, and zoom apply instantly. Screenshots are captured with animations disabled, so the captured state never depends on timing.

## Screens covered

| Screen | Owning change | States |
|---|---|---|
| Development report (`givn timeline`), for a change, an ideation topic, or the project | `development-timeline` | empty (declared and captured as `<viewport>--empty.png`); a populated report is the implicit final state of every other `@e2e` scenario |

## Reference view

The operator approved the hybrid workflow view on 2026-10-17. It is a rendered reference, not a pixel specification; the authoritative phase list is the nine workflow phases in `design.md`, and the wireframe shows a subset at a small canvas size.

```text
+-------------------------------------------------------------+
| Development report: demo change                             |
| now: review active - 38 m - next: sign-off                  |
| [ elapsed ] [ active ] [ waiting ] [ tools ] [ spans ] [ $ ]|
+-------------------------------------------------------------+
| Propose         done     42 m                               |
| Specify         done     26 m                               |
| Design          done   1 h 38 m                             |
| Design review   done   2 h 12 m                             |
| Tasks           done   1 h 05 m                             |
| Implement       done   4 h 46 m                             |
|   time v   lanes: scout   core   report   tests    log      |
|            +------+ +------+ +------+ +------+ +----------+ |
|            |  ||  | |  ||| | |  ||  | |   |  | | core     | |
|            |  ||  | |  ||| | |  ||  | |   |  | | 07:16 .. | |
|            +------+ +------+ +------+ +------+ +----------+ |
| Review          active   38 m                               |
| Archive         queued                                      |
| longest: Architect.Core 2 h 51 m - waits 1 h 18 m - loops 4 |
+-------------------------------------------------------------+
```

An expanded phase shows the vertical time axis, one lane column per recorded session, and the selected lane's log; active and queued phases stay collapsed rows.
