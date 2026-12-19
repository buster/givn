# Screen: development-report

The development report (`givn timeline`) renders one change, ideation topic, or
the project as a top-to-bottom workflow with overall statistics, the phase
stack, an expandable phase's vertical lane timeline and lane log, and detailed
statistics.

## Hierarchy

The page has one `h1` heading and a header current-state line, then the
workflow phase stack, the linked ideation group when a topic is linked, the
selected lane log, and the statistics tiles. Primary content is the phase stack;
secondary content is the statistics and lane log.

## Layout

Below 720 px the report is one column with a two-column KPI strip, full-width
phase cards, lanes that scroll horizontally inside the expanded card, and
statistics stacked in their cards. At 720-1199 px statistics use two columns;
at 1200 px and above they use three columns. The lane log sits below the phase
axis at every size.

## Overlays

No overlay covers the report. The lane log opens inside the expanded phase card
below the axis; empty states render in the content area with a heading, one
sentence, and a link back to the report root.

## Focus and keymap

Every interactive element is reachable by `Tab` in document order with a
visible `2 px` accent focus ring. A phase expands and collapses on `Enter` or
`Space`; a lane selects on `Enter` or `Space`; an expanded phase collapses on
`Escape`. Phase expanders and ticks expose their accessible names and every
lane header is a button.

## Motion

Phase expansion, lane selection, and per-phase zoom use `120 ms ease-out`.
Under `prefers-reduced-motion: reduce` all three transitions are removed and the
state changes apply instantly. Screenshots capture the reduced-motion state
with animations disabled.

## References

- Generated change report with workflow phase stack and statistics: ![development-report/360x780--generated.png](development-report/360x780--generated.png)
- Generated change report with workflow phase stack and statistics: ![development-report/1920x1080--generated.png](development-report/1920x1080--generated.png)
- Report opened with workflow phases top to bottom: ![development-report/360x780--opened.png](development-report/360x780--opened.png)
- Report opened with workflow phases top to bottom: ![development-report/1920x1080--opened.png](development-report/1920x1080--opened.png)
- Report showing the linked ideation group before the change workflow: ![development-report/360x780--linked-group.png](development-report/360x780--linked-group.png)
- Report showing the linked ideation group before the change workflow: ![development-report/1920x1080--linked-group.png](development-report/1920x1080--linked-group.png)
- Expanded workflow phase with parallel session lanes: ![development-report/360x780--expanded.png](development-report/360x780--expanded.png)
- Expanded workflow phase with parallel session lanes: ![development-report/1920x1080--expanded.png](development-report/1920x1080--expanded.png)
- Selected lane with its log and details below the phase: ![development-report/360x780--selected.png](development-report/360x780--selected.png)
- Selected lane with its log and details below the phase: ![development-report/1920x1080--selected.png](development-report/1920x1080--selected.png)
- Zoomed timeline showing a shorter time range: ![development-report/360x780--zoomed.png](development-report/360x780--zoomed.png)
- Zoomed timeline showing a shorter time range: ![development-report/1920x1080--zoomed.png](development-report/1920x1080--zoomed.png)
- Empty state for a scope with no recorded activity: ![development-report/360x780--empty.png](development-report/360x780--empty.png)
- Empty state for a scope with no recorded activity: ![development-report/1920x1080--empty.png](development-report/1920x1080--empty.png)
- Change report with recorded lifecycle actions: ![development-report/360x780--lifecycle-actions.png](development-report/360x780--lifecycle-actions.png)
- Change report with recorded lifecycle actions: ![development-report/1920x1080--lifecycle-actions.png](development-report/1920x1080--lifecycle-actions.png)
- Machine-readable development record output: ![development-report/360x780--machine-readable.png](development-report/360x780--machine-readable.png)
- Machine-readable development record output: ![development-report/1920x1080--machine-readable.png](development-report/1920x1080--machine-readable.png)
- Change report with reported agent activity: ![development-report/360x780--reported-activity.png](development-report/360x780--reported-activity.png)
- Change report with reported agent activity: ![development-report/1920x1080--reported-activity.png](development-report/1920x1080--reported-activity.png)
