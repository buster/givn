# Visual Interface Contract

Topic: `visual-interface-contract`
Topic state: `givn/ideation/visual-interface-contract/`

## Problem

Givn's `ise` addon rebuilds replaceable Source code from the Specification.
For projects with a graphical or terminal interface, the Specification did not
carry the interface as a contract: behaviour scenarios and style-level prose
described function, not screen structure, layout proportions, overlays,
responsive behaviour, keyboard/focus interaction, or visual appearance.

Concrete failures observed:

- A `passuff` rebuild lost its styled Ratatui frame and produced rough ASCII
  text with weak interaction.
- A `cobooks2` rebuild shifted the calm, text-focused reading and writing
  interface.

The existing visual gates did not close the gap: they failed open when a
design omitted the contract or wrote `Interface: none`, checked only delta
`@e2e` scenarios (empty on a pure rebuild), accepted non-empty files as
evidence, never promoted archived screenshots to a durable reference, and had
no terminal rendered-frame or project-level interface declaration.

## Vision

The user interface is a first-class interface contract of the Specification at
screen-and-state level for `web`, `tui`, and `cli` surfaces, while libraries,
APIs, and machine-only tools stay exempt.

- Durable, redundancy-free artifacts under `docs/design/`:
  `design-system.md` (global rules), `tokens.json` (machine-lintable values),
  `screens/<screen>.md` with embedded references and
  `<screen>/<screen-capture-size>--<state>.<ext>` images. No separate handbook
  and no mapping manifest.
- An `@e2e` scenario records a canonical state mid-flow through an explicit
  `Visual reference step`:
  `Then record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.<ext>"`.
  One generic step implementation per project writes into the active change's
  `evidence/visual/screens/...`; reference images are rendered by the project
  harness for both web and terminal sizes.
- Review compares the previous canonical `Screen reference` against the new
  reference in a generated `visual-diff.md`; human approval is configurable
  and, when required, is issued at a terminal and bound to the evidence digest
  instead of a forgeable Markdown line.
- `givn archive` promotes approved captures into `docs/design/screens/`.
- `docs/design/**` is part of the ISE Specification (`keep:`); an ISE rebuild
  re-records every canonical reference, checks completeness even when
  `Behavior change: none`, compares against frozen canonical references, and
  classifies a difference as a `Rebuild finding`.
- The core visual contract serves all UI projects; the `ise` addon adds the
  rebuild completeness and configured approval rules. Non-UI projects and
  legacy projects without a declaration stay unaffected until a deliberate
  migration change.

## Stakeholders and personas

Confirmed personas (four reuses, no new segments):

- `developer--primary-user`
- `agent--technical-role`
- `givn-maintainer--owner`
- `external-contributor--open-source-consumer`

## Confirmed terms

`User interface`, `Screen`, `Screen capture size`, `Screen state`,
`Screen description`, `Screen reference`, `Visual reference step`,
`Visual diff report`, `Visual approval receipt`.

Rejected names: `Interface surface` (replaced by `User interface`),
`Capture size` (replaced by `Screen capture size`), `Screen contract`
(replaced by `Screen description`), `Capture step` (replaced by
`Visual reference step`), standalone `capture` (banned; only usable inside
`Screen capture size`).

## Key decisions

| Question | Decision |
|---|---|
| Q1 | Record visual references at screen and screen-state level, not as a component catalogue. |
| Q2 | Three durable artifacts under `docs/design/`; no separate handbook or manifest, no screenshots in `givn/specs/`. |
| Q3 | Explicit `Visual reference step` mid-scenario naming the canonical path; no parameterized Gherkin tags, no automatic end-of-scenario capture. |
| Q4 | Project harness renders images (PNG/SVG) for web viewports and terminal sizes; Givn has no built-in terminal renderer. |
| Q5 | Core visual contract serves all UI projects; `ise` adds rebuild verification. |
| Q6 | Generated `visual-diff.md` before/after report; archive promotes approved references into `docs/design/screens/`. |
| Q7 | ISE rebuild re-records and compares every canonical reference, keeps canonical references frozen in `keep:`, and classifies differences as Rebuild findings. |

Open questions carried into the change seeds: Q8 (default/key for human
approval policy), Q9 (un-forgeable approval mechanism), Q10 (interface
declaration shape), Q11 (legacy migration), Q12 (first fresh-project UI
change), Q13 (removed/renamed references and orphans), Q14 (interaction and
animation evidence).

## Use cases

New leaf use cases (each gets its own permanent directory under `givn/specs/`):

- `declare-user-interfaces` — declare the project's user interfaces so
  visual contract gates apply.
- `describe-screens` — describe the visual interface through durable screen
  descriptions and tokens.
- `migrate-visual-contract` — migrate an existing project to declared user
  interfaces and a durable visual contract.

Modified existing leaf use cases (IDs and permanent directories stay):

- `create-change` — fail-closed Visual Design Contract, visual reference
  steps, rebuild visual obligation, visual Rebuild finding.
- `verify-change` — visual reference completeness, visual diff report,
  configurable approval receipt.
- `archive-change` — promotion of approved screen references, orphan check.
- `configure-ise` — `docs/design/**` retained in `keep:` while `ise` is
  effective.
- `rebuild-in-working-tree` — read visual contract, re-record every canonical
  reference, rebuild diff, approval gate, frozen canonical references.
- `upgrade-a-project` — legacy projects keep the legacy path with an
  advisory; no forced migration.
- `initialize-project` — records the user interface declaration at setup.

`author-change` and `maintain-project` remain unchanged summaries.

## Change seeds

| Seed | Depends on | Guarantee |
|---|---|---|
| `visual-interface-contract` | none (start first) | End-to-end visual contract: declare user interfaces, tokens and screen descriptions, visual reference steps, completeness, visual diff, archive promotion, ISE rebuild re-record and compare. |
| `visual-approval` | `visual-interface-contract` | Configurable human approval using `visual-diff.md` with an un-forgeable receipt bound to the visual evidence digest; blocks `adopt` when required. |
| `migrate-visual-contract` | `visual-interface-contract` | Existing projects stay on the legacy path; `upgrade` reports an advisory; a deliberate migration change declares interfaces, imports baseline references once, and promotes them. |

Seeds: `givn/ideation/visual-interface-contract/changes/`.

## Topic artifacts

- `givn/ideation/visual-interface-contract/frame.md`
- `givn/ideation/visual-interface-contract/eventstorming.md`
- `givn/ideation/visual-interface-contract/use-case-definitions.md`
- `givn/ideation/visual-interface-contract/use-cases/`
- `givn/ideation/visual-interface-contract/questions.md`
- `givn/ideation/visual-interface-contract/domain-terms.md`
- `givn/ideation/visual-interface-contract/personas/`
