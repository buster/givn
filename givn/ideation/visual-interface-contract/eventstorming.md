# Event Storming: visual-interface-contract

Status: draft 2026-12-17; term check pending.

Domain: how a Givn project declares its user interfaces, records a durable
visual interface contract, records canonical screen references during a
change, reviews and approves them, promotes them on archive, and verifies them
during an ISE rebuild. The durable visual contract is a record of the
Specification, not an aggregate; one aggregate is reused for project-level
decisions (`Project configuration`) and one for the work (`Change`).

## Cross-cutting kinds

- **Actor** — developer, authoring agent, reviewer, E2E harness, givn.
- **Aggregate** — `Project configuration` (user interface declaration,
  effective gates, Ise retention) and `Change` (design contract, delta specs,
  change evidence, review, approval receipt, archive promotion and rebuild
  outcome).
- **Policies** carry the fail-closed rules; guard events are marked `[guard]`.
- **Records** — the durable design record under `docs/design/` is a record,
  never an aggregate: it is written by a Change and frozen in the
  Specification. The question log is `questions.md`; `[Qn]` marks behavior
  that depends on an open question.

## Chain

### A. Interface declaration and compatibility

- **A1 — User interface declared** — Aggregate: Project configuration.
  Actor: developer. Command: answer the interface declaration at `givn init`
  or edit the project's configuration. Policy: one or more user interfaces
  from `web`, `tui`, `cli`, `none`; hybrids are a list (e.g. CLI + web); the
  declaration is frozen in an active change's config lock and no mid-change
  agent edit switches it; an unknown value is refused [Q3]. Read model:
  effective configuration.
- **A2 — Legacy project reported** — Aggregate: Project configuration. Actor:
  givn `[guard]`. Command: `givn status` / `givn lint` / `givn upgrade`.
  Policy: a project without the interface declaration stays on the legacy
  path; givn reports an advisory notice and never silently activates the
  strict gates or rewrites the project [Q4]. Read model: effective
  configuration.
- **A3 — Interface gates selected** — Aggregate: Project configuration. Actor:
  givn `[guard]`. Command: resolve effective configuration. Policy: `web` and
  `tui` activate the fail-closed visual contract gates; `cli` keeps the
  transcript contract; `none` (libraries, APIs, machine-only tools) exempts;
  an unrecognised value fails closed. Read model: effective configuration.

### B. Durable visual contract

- **B1 — Design tokens recorded** — Aggregate: Change. Actor: developer.
  Command: write or edit `docs/design/tokens.json`. Policy: machine-readable
  tokens for web (colour roles, typography, spacing, motion) and TUI (colour
  roles, frame style, terminal sizes), while `docs/design/design-system.md`
  carries global rules without repeating token values. Read model: design
  record.
- **B2 — Design tokens validated** — Aggregate: Change. Actor: givn `[guard]`.
  Command: `givn lint` / `givn check design`. Policy: schema, contrast,
  reduced-motion definition, and TUI sizes are checked; malformed or
  unrecognised values refuse. Read model: design record.
- **B3 — Screen description recorded** — Aggregate: Change. Actor: developer.
  Command: write or edit `docs/design/screens/<screen>.md` and embed its
  references. Policy: the contract states the screen's hierarchy, layout per
  screen capture size, overlays, focus flow/keymap, and motion; every
  canonical reference of the screen is embedded; no orphan reference and no
  dead link [Q6]. Read model: design record.
- **B4 — Visual contract sets validated** — Aggregate: Change. Actor: givn
  `[guard]`. Command: `givn lint` / `givn check design`. Policy: a web or TUI
  project holds tokens, a design system, and at least one screen description
  whose references resolve before a visual change proceeds. Read model:
  design record.
- **B5 — First visual contract required** — Aggregate: Change. Actor: givn
  `[guard]`. Command: `givn check design`. Policy: the first UI change of a
  fresh web/TUI project must establish tokens, the design system, at least one
  screen description, and at least one visual reference step with a reference; recording
  `Visual change: none` while the structure is empty refuses [Q5]. Read
  model: design record.

### C. Change design and visual reference declaration

- **C1 — Visual change designed** — Aggregate: Change. Actor: developer
  (authoring agent assists). Command: `givn new` then write `design.md`.
  Policy: a web/TUI project change carries a parseable `## Visual Design
  Contract` naming the affected screens and states; omitting it, declaring
  `Interface: none`, or naming a mismatched interface refuses; a backend-only
  change may record `Visual change: none` with a reason; an ISE rebuild never
  records `Visual change: none`. Read model: design.
- **C2 — Visual reference step authored** — Aggregate: Change. Actor: developer or
  authoring agent. Command: edit the delta `.feature` with
  `Then record visual reference "docs/design/screens/<screen>/<viewport>--<state>.<ext>"`
  at the exact point in the scenario where that screen state is visible [Q1].
  Policy: one generic step implementation per project in `e2e:`; the path
  names the screen, screen capture size, and state; no Gherkin tags or
  paths carry the visual reference. Read model: delta specification.
- **C3 — Visual reference steps checked** — Aggregate: Change. Actor: givn `[guard]`.
  Command: `givn lint` / `givn check specs`. Policy: every affected screen and
  state named in the design has at least one visual reference step in an `@e2e`
  scenario; a missing or malformed step refuses; a fresh project's first
  change needs at least one. Read model: delta specification.
- **C4 — Design review passed** — Aggregate: Change. Actor: reviewer (human or
  agent). Command: `givn check design-review` and the design-review sign-off.
  Policy: the fail-closed contract parse, tokens, screen descriptions, and visual reference steps are present before sign-off; otherwise no sign-off. Read model:
  design-review record.

### D. Visual reference, review, and approval in a change

- **D1 — Screen reference recorded** — Aggregate: Change. Actor: E2E harness (via
  the project's visual reference step implementation). Command: run the `@e2e` suite.
  Policy: writes a rendered image per configured screen capture size
  into `evidence/visual/screens/<screen>/<viewport>--<state>.<ext>`; a
  duplicate target in the same run refuses; the file is a valid image with
  matching dimensions; nothing is written under `docs/design/` during the
  change [Q7]. Read model: change evidence.
- **D2 — Visual reference completeness checked** — Aggregate: Change. Actor: givn
  `[guard]`. Command: `givn check review`. Policy: every visual reference step in the
  delta has a non-empty, valid image whose dimensions match the viewport; the
  gate is fail-closed. Read model: change evidence.
- **D3 — Visual diff report generated** — Aggregate: Change. Actor: givn.
  Command: `givn check review` / review preparation. Policy: writes
  `visual-diff.md` listing before (`docs/design/screens/...`) and after
  (`evidence/visual/screens/...`) references for every affected screen state
  and viewport, including new, changed, and removed references; links are
  relative and valid [Q8]. Read model: visual diff report.
- **D4 — Visual review verdict recorded** — Aggregate: Change. Actor:
  reviewer. Command: edit `review.md`. Policy: `VISUAL-REVIEW: PASS` or
  `UNVERIFIED`; `UNVERIFIED` blocks; when human approval is required, an
  agent-written `PASS` is not sufficient without the approval receipt [Q2].
  Read model: review.
- **D5 — Human visual approval recorded** — Aggregate: Change. Actor:
  developer. Command: `givn visual approve --change <id>` at a terminal.
  Policy: when `ise.yaml` or the project configuration requires human
  approval, the approval is issued at a TTY and bound to a digest over all
  visual evidence of the change; editing a screen reference or the code afterwards
  invalidates it; when approval is not required, the automated checks suffice
  [Q2]. Read model: visual approval receipt.
- **D6 — Visual approval receipt verified** — Aggregate: Change. Actor: givn
  `[guard]`. Command: `givn check review` / `givn archive`. Policy: when
  approval is required, the receipt exists and matches the current evidence
  digest; missing or stale refuses. Read model: visual approval receipt.

### E. Archive promotion

- **E1 — Archive requested** — Aggregate: Change. Actor: developer. Command:
  `givn archive`. Policy: active visual gates and, when required, the approval
  receipt are valid; otherwise archive refuses.
- **E2 — Screen reference promoted** — Aggregate: Change. Actor: givn.
  Command: publish archive. Policy: approved screen references from
  `evidence/visual/screens/**` replace the matching canonical files under
  `docs/design/screens/**`; the archive keeps its own copy; a removed or
  renamed screen leaves no orphan references; canonical references are now
  frozen in the Specification. Read model: design record.
- **E3 — Visual contract retained in Specification** — Aggregate: Project
  configuration. Actor: developer or givn. Command: configure Ise / archive.
  Policy: while `ise` is effective, `docs/design/**` is named in `keep:` (seed
  or migration) and is readable as the Specification by a clean-room rebuild.
  Read model: effective configuration.

### F. ISE rebuild verification

- **F1 — Rebuild decision enforced** — Aggregate: Change. Actor: givn
  `[guard]`. Command: `givn check design`. Policy: under effective `ise` with
  the enforcement setting, a web/TUI rebuild records a visual verification
  obligation; a rebuild never skips with `Visual change: none`. Read model:
  design.
- **F2 — Rebuild context read Specification** — Aggregate: Change. Actor:
  rebuild agent. Command: rebuild Source code. Policy: reads tokens, design
  system, screen descriptions, and canonical references from `docs/design/`;
  never reads the previous implementation in a clean-room rebuild. Read model:
  Specification.
- **F3 — Screen references re-recorded** — Aggregate: Change. Actor: E2E
  harness. Command: run the retained `@e2e` suite. Policy: every canonical
  reference under `docs/design/screens/**` has a fresh screen reference in the rebuild
  evidence, even when `Behavior change: none`; the retained visual reference steps stay
  unchanged. Read model: change evidence.
- **F4 — Rebuild visual completeness checked** — Aggregate: Change. Actor:
  givn `[guard]`. Command: `givn check review` / `givn archive`. Policy:
  every canonical reference has a fresh screen reference with valid dimensions; missing
  or extra refuses; the gate is not vacuous on a pure rebuild. Read model:
  change evidence.
- **F5 — Rebuild visual diff generated** — Aggregate: Change. Actor: givn.
  Command: `givn check review`. Policy: a visual diff report compares every
  canonical reference against its fresh rebuild screen reference, for adopt and discard
  outcomes [Q9]. Read model: visual diff report.
- **F6 — Rebuild visual approval recorded** — Aggregate: Change. Actor:
  developer or givn. Command: `givn visual approve` / effective approval
  setting. Policy: when human approval is configured for a rebuild, `adopt`
  is blocked until the receipt exists; `discard` may proceed with the report
  [Q2]. Read model: visual approval receipt.
- **F7 — Rebuild outcome recorded** — Aggregate: Change. Actor: developer.
  Command: archive with adopt or discard. Policy: canonical references in
  `keep:` stay frozen during the rebuild; adopt does not overwrite canonical
  references with re-recorded images; a visual difference is handled as a
  finding, not silent drift. Read model: change record.
- **F8 — Visual rebuild finding classified** — Aggregate: Change. Actor:
  reviewer. Command: classify the finding. Policy: a visual difference between
  the canonical reference and the rebuild screen reference is recorded as `spec gap`,
  `implementation bug`, `e2e test bug`, or `irrelevant deviation` before any
  fix. Read model: rebuild finding record.

### G. Migration and non-UI projects

- **G1 — Interface migration started** — Aggregate: Change. Actor: developer.
  Command: start a migration change. Policy: the migration change declares the
  user interfaces, adds tokens, design system entries, screen descriptions,
  and visual reference steps, and freezes the declaration in its config lock; after
  archive the strict gates apply. Read model: effective configuration.
- **G2 — Baseline screen references imported** — Aggregate: Change. Actor:
  developer or givn. Command: migrate visual contract. Policy: existing
  archived screenshots or `docs/screenshots/` may seed the first canonical
  references once; the import is reviewed and approved like any visual change;
  the legacy evidence layout is no longer required for later changes. Read
  model: design record.
- **G3 — Existing project kept compatible** — Aggregate: Project
  configuration. Actor: givn `[guard]`. Command: `givn status` /
  `givn upgrade`. Policy: a project without an interface declaration keeps the
  existing evidence layout and transcript/visual gate behavior; upgrade never
  forces the migration [Q4]. Read model: effective configuration.
- **G4 — Non-UI project kept exempt** — Aggregate: Project configuration.
  Actor: givn `[guard]`. Command: resolve effective configuration. Policy:
  `none` (library, API, machine-only) produces no visual artifacts and no
  visual gate; `cli` keeps the transcript evidence contract. Read model:
  effective configuration.

## Reverse narrative

- To promote a screen reference (E2), archive must be requested (E1), the
  approval receipt must verify (D6), human approval must be recorded when
  required (D5), the visual review verdict must exist (D4), a visual diff
  report must be generated (D3), visual reference completeness must be checked (D2),
  the screen references must have been recorded (D1) from authored visual reference steps
  (C2) checked by C3, inside a designed visual change (C1) after visual
  contract sets were validated (B4) and tokens/screen descriptions were recorded
  (B1/B3) for a declared user interface (A1).
- To adopt an ISE rebuild (F7), the rebuild decision must be enforced (F1),
  the rebuild context must have read the Specification (F2), every canonical
  reference must have been re-recorded (F3), completeness must be checked (F4),
  the rebuild diff generated (F5), and configured approval recorded (F6); a
  difference is classified (F8) before any fix.
- To migrate an existing project (G1), the developer starts one migration
  change and imports baseline references (G2); until then the legacy project
  stays compatible (G3) without forced rewrite.

## Invariants and boundaries

- The durable design record under `docs/design/` is a record of the
  Specification, not an aggregate and not a second authority next to the
  design system and screen descriptions.
- Every canonical screen reference belongs to exactly one screen state and
  screen capture size and is embedded in its screen description; no orphan
  reference and no dead link.
- A change never writes canonical references under `docs/design/screens/`
  during the change; promotion happens only at archive after review and approval.
- An ISE rebuild reads only the Specification (`keep:` + `e2e:` +
  `givn/ise.yaml`), never the previous implementation in a clean-room rebuild;
  `docs/design/**` is in `keep:` while `ise` is effective.
- A pure ISE rebuild compares against frozen canonical references; canonical
  references are not overwritten by re-recorded images. Any difference is a
  finding.
- Non-UI projects (`none`, libraries, APIs, machine-only) stay exempt; plain
  CLIs keep the transcript contract.
- Legacy projects without an interface declaration keep the legacy path until
  a deliberate migration change freezes the declaration; upgrade never
  silently activates strict gates.

## Canvases

### Legend

| Kind | Shape | Example |
|---|---|---|
| Actor | Stadium | `Developer([Developer])` |
| Command | Subroutine | `C_A1[["Declare user interface"]]` |
| Aggregate | Cylinder | `Change[(Change)]` |
| Event | Hexagon | `E_A1{{"User interface declared"}}` |
| Policy | Parallelogram | `P_A1[/"Values web, tui, cli, none"/]` |
| Read model | Rectangle | `R_A1[Effective configuration]` |
| Record | Rectangle with record label | `RecDesign[Design record (record)]` |

### A/B — Declaration and durable visual contract

```mermaid
flowchart TD
  Dev([Developer])
  Givn([Givn])
  Config[(Project configuration)]
  Change[(Change)]

  C_A1[["Declare user interface"]]
  E_A1{{"User interface declared"}}
  P_A1[/"Values web, tui, cli, none; hybrids as list; frozen in config lock"/]
  R_A1[Effective configuration]

  C_A2[["Report project state"]]
  E_A2{{"Legacy project reported"}}
  P_A2[/"No interface key stays legacy; advisory only"/]

  C_A3[["Resolve effective configuration"]]
  E_A3{{"Interface gates selected"}}
  P_A3[/"web and tui fail-closed; cli transcript; none exempt; unknown refuses"/]

  C_B1[["Edit design tokens"]]
  E_B1{{"Design tokens recorded"}}
  C_B2[["givn lint"]]
  E_B2{{"Design tokens validated"}}
  P_B2[/"Schema, contrast, reduced motion, TUI sizes"/]

  C_B3[["Edit screen description"]]
  E_B3{{"Screen description recorded"}}
  C_B4[["givn lint"]]
  E_B4{{"Visual contract sets validated"}}
  P_B4[/"Tokens, design system, every screen description and embedded reference present"/]

  C_B5[["givn check design"]]
  E_B5{{"First visual contract required"}}
  P_B5[/"Fresh web or tui project needs tokens, screen description and visual reference step before visual-none"/]
  RecDesign[Design record (record)]

  Dev --> C_A1 --> Config --> E_A1 --> P_A1 -.-> R_A1
  Givn --> C_A2 --> Config --> E_A2 --> P_A2
  Givn --> C_A3 --> Config --> E_A3
  Dev --> C_B1 --> Change --> E_B1 --> RecDesign
  E_B1 --> P_B2 -.-> C_B2 --> Change --> E_B2
  Dev --> C_B3 --> Change --> E_B3 --> RecDesign
  E_B3 --> P_B4 -.-> C_B4 --> Change --> E_B4
  E_B4 --> P_B5 -.-> C_B5 --> Change --> E_B5 --> RecDesign
```

### C/D/E — Change design, visual reference, review, approval, archive

```mermaid
flowchart TD
  Dev([Developer])
  Agent([Authoring agent])
  Reviewer([Reviewer])
  Harness([E2E harness])
  Givn([Givn])
  Change[(Change)]

  C_C1[["givn new and design"]]
  E_C1{{"Visual change designed"}}
  P_C1[/"Contract required for web or tui; names screens and states; none refused for rebuild"/]

  C_C2[["Edit delta feature"]]
  E_C2{{"Visual reference step authored"}}
  R_C2[Delta specification]

  C_C3[["givn check specs"]]
  E_C3{{"Visual reference steps checked"}}
  P_C3[/"Every affected screen state has a visual reference step in @e2e"/]

  C_C4[["givn check design-review"]]
  E_C4{{"Design review passed"}}

  C_D1[["Run @e2e suite"]]
  E_D1{{"Screen reference recorded"}}
  P_D1[/"Writes evidence/visual/screens per viewport; duplicate fails; never writes docs/design"/]
  R_D1[Change evidence]

  C_D2[["givn check review"]]
  E_D2{{"Visual reference completeness checked"}}
  P_D2[/"Every visual reference step has a valid image with matching dimensions"/]

  C_D3[["givn check review"]]
  E_D3{{"Visual diff report generated"}}
  R_D3[Visual diff report]

  C_D4[["Edit review"]]
  E_D4{{"Visual review verdict recorded"}}
  P_D4[/"PASS or UNVERIFIED; agent PASS insufficient when human approval required"/]

  C_D5[["givn visual approve"]]
  E_D5{{"Human visual approval recorded"}}
  P_D5[/"TTY approval bound to evidence digest; later screen reference invalidates"/]
  R_D5[Visual approval receipt]

  C_D6[["givn check review"]]
  E_D6{{"Visual approval receipt verified"}}
  P_D6[/"Receipt exists and matches current evidence digest"/]

  C_E1[["givn archive"]]
  E_E1{{"Archive requested"}}
  P_E1[/"Visual gates and approval receipt valid before merge"/]

  C_E2[["Publish archive"]]
  E_E2{{"Screen reference promoted"}}
  P_E2[/"Approved screen references replace docs/design/screens targets; no orphan references"/]
  RecDesign[Design record (record)]

  Dev --> C_C1 --> Change --> E_C1 --> P_C1
  Agent --> C_C2 --> Change --> E_C2 --> R_C2
  E_C2 --> P_C3 -.-> C_C3 --> Change --> E_C3
  E_C3 --> C_C4 --> Change --> E_C4
  E_C4 --> C_D1
  Harness --> C_D1 --> Change --> E_D1 --> R_D1
  E_D1 --> P_D2 -.-> C_D2 --> Change --> E_D2
  E_D2 --> C_D3 --> Change --> E_D3 --> R_D3
  R_D3 --> C_D4
  Reviewer --> C_D4 --> Change --> E_D4 --> P_D4
  Dev --> C_D5 --> Change --> E_D5 --> R_D5
  E_D5 --> P_D6 -.-> C_D6 --> Change --> E_D6
  E_D6 --> C_E1
  Dev --> C_E1 --> Change --> E_E1 --> P_E1
  E_E1 --> C_E2 --> Change --> E_E2 --> P_E2 -.-> RecDesign
```

### E3/F — Visual contract in ISE rebuild

```mermaid
flowchart TD
  Dev([Developer])
  Agent([Rebuild agent])
  Harness([E2E harness])
  Givn([Givn])
  Change[(Change)]
  Config[(Project configuration)]

  C_E3[["Configure Ise"]]
  E_E3{{"Visual contract retained in Specification"}}
  P_E3[/"ise effective: docs/design/** in keep:; clean-room may read"/]
  R_E3[Effective configuration]

  C_F1[["givn check design"]]
  E_F1{{"Rebuild decision enforced"}}
  P_F1[/"Web or tui rebuild requires visual verification; visual-none refused"/]

  C_F2[["Rebuild Source code"]]
  E_F2{{"Rebuild context read Specification"}}
  P_F2[/"Reads tokens, design system, screen descriptions, canonical references"/]

  C_F3[["Run retained @e2e suite"]]
  E_F3{{"Screen references re-recorded"}}
  P_F3[/"Every canonical reference has fresh screen reference even when Behavior change none"/]

  C_F4[["givn check review"]]
  E_F4{{"Rebuild visual completeness checked"}}
  P_F4[/"All canonical references re-recorded with valid images and dimensions"/]

  C_F5[["givn check review"]]
  E_F5{{"Rebuild visual diff generated"}}
  R_F5[Visual diff report]

  C_F6[["givn visual approve"]]
  E_F6{{"Rebuild visual approval recorded"}}
  P_F6[/"Configured human approval; adopt blocked without receipt"/]

  C_F7[["Archive or discard rebuild"]]
  E_F7{{"Rebuild outcome recorded"}}
  P_F7[/"Canonical references stay frozen; adopt keeps them; mismatch is a Rebuild finding"/]

  C_F8[["Classify Rebuild finding"]]
  E_F8{{"Visual rebuild finding classified"}}
  P_F8[/"spec gap, implementation bug, e2e test bug, irrelevant deviation"/]

  Dev --> C_E3 --> Config --> E_E3 --> P_E3 -.-> R_E3
  E_E3 --> C_F1
  Givn --> C_F1 --> Change --> E_F1 --> P_F1
  E_F1 --> C_F2
  Agent --> C_F2 --> Change --> E_F2 --> P_F2
  E_F2 --> C_F3
  Harness --> C_F3 --> Change --> E_F3 --> P_F3
  E_F3 --> P_F4 -.-> C_F4 --> Change --> E_F4
  E_F4 --> C_F5 --> Change --> E_F5 --> R_F5
  R_F5 --> C_F6
  Dev --> C_F6 --> Change --> E_F6 --> P_F6
  E_F6 --> C_F7 --> Change --> E_F7 --> P_F7
  P_F7 -.-> C_F8 --> Change --> E_F8 --> P_F8
```

### G — Migration and non-UI projects

```mermaid
flowchart TD
  Dev([Developer])
  Givn([Givn])
  Change[(Change)]
  Config[(Project configuration)]

  C_G1[["Start migration change"]]
  E_G1{{"Interface migration started"}}
  P_G1[/"Declares interfaces, adds tokens, screen descriptions, visual reference steps in one change"/]

  C_G2[["Migrate visual contract"]]
  E_G2{{"Baseline screen references imported"}}
  P_G2[/"Existing archived screenshots or docs screenshots seed references once"/]

  C_G3[["givn status and upgrade"]]
  E_G3{{"Existing project kept compatible"}}
  P_G3[/"Legacy path accepted until migration; advisory notice; no forced rewrite"/]

  C_G4[["Resolve effective configuration"]]
  E_G4{{"Non-UI project kept exempt"}}
  P_G4[/"none or library exempt; cli keeps transcript; no visual artifacts"/]

  Dev --> C_G1 --> Change --> E_G1 --> P_G1
  E_G1 --> C_G2 --> Change --> E_G2
  Givn --> C_G3 --> Config --> E_G3 --> P_G3
  Givn --> C_G4 --> Config --> E_G4 --> P_G4
```
