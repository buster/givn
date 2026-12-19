# Frame: visual-interface-contract

Status: confirmed 2026-12-17 (user) for goal, scope, stakeholders, and topic id.

## Problem

Givn's `ise` addon rebuilds the replaceable Source code from the
Specification. For projects with a graphical or terminal user interface, the
Specification does not carry the interface as a contract: it carries
behaviour scenarios and style-level prose, but not the visible screen
structure, layout proportions, overlays, responsive behaviour, keyboard and
focus interaction, or visual appearance.

Concrete consequences already observed:

- A rebuild of `passuff` (Ratatui TUI) lost its styled frame and clean
  interaction and produced rough ASCII text with poor interaction.
- A rebuild of `cobooks2` (web UI) shifted the calm, text-focused reading and
  writing interface.

The current visual gates do not close this gap:

- `src/integrity_hook.rs:144-154,223-234` fails open when the design omits
  `## Visual Design Contract`, writes `Interface: none`, or writes an
  unrecognised value; the agent controls all three.
- The visual evidence gate (`src/integrity_hook.rs:394-441`) checks only
  delta `@e2e` scenarios and only that files exist and are non-empty. On a
  pure ISE rebuild (`Behavior change: none`) the delta is empty and the gate
  passes with no screenshot at all.
- Screenshots from archived changes remain under
  `givn/archive/<id>/evidence/visual/` and are never promoted to a durable
  reference. They are not part of the Specification the rebuild may read.
- `assets/instructions/ise.md` neither names `docs/design/` nor defines a
  terminal screenshot contract; `terminal` only requires a `transcript.txt`.
- No project-level declaration exists for the product's interfaces
  (`run.product_type` is `cli` for both the CLI+web `duty2cal` and the TUI
  `watn`, and `server` for the SSR web app `flugplaner`).
- Existing projects have neither `docs/design/tokens.json` nor
  `docs/design/screens/<screen>.md`; all use
  `evidence/visual/<scenario-slug>/...`; `watn` uses `transcript.txt` only.

## Vision

The user interface is a first-class interface contract of the Specification, at
the screen-and-state level, for web, TUI, and CLI surfaces alike.

- Permanent, redundancy-free visual contracts live under `docs/design/`
  (`design-system.md`, `tokens.json`, `screens/<screen>.md` with embedded
  canonical reference images per viewport/state).
- An `@e2e` scenario records a canonical state mid-flow through an explicit
  visual reference step naming the destination reference path; the
  once-per-project harness writes the new screen reference into the active
  change evidence.
- Review compares the previous canonical screen reference against the new
  screen reference in a generated before/after Markdown report; human approval
  is configurable and, when required, cannot be forged by an agent editing a
  text marker.
- Archiving promotes approved screen references to `docs/design/screens/`.
- `docs/design/**` is part of the ISE Specification; an ISE rebuild regenerates
  every screen reference and gates on completeness and visual review, even when
  `Behavior change: none`.
- The core visual contract serves all UI projects with or without the `ise`
  addon; the `ise` addon only adds the rebuild-side completeness and approval
  rules.
- Non-UI projects (libraries, APIs, plain CLIs) stay unaffected.

## Scope boundary

In scope (candidate; confirm):

- The durable permanent design artifacts under `docs/design/` and their
  ownership boundaries: global rules, machine-lintable values, per-screen
  contracts with embedded references; no duplicate manual or manifest.
- The screen-and-state-level visual reference model and the explicit
  `record visual reference "<path>"` E2E step contract and evidence layout.
- Review artifacts (`visual-diff.md`) and archive promotion of approved
  screen references into `docs/design/screens/`.
- Project-level interface declaration, fail-closed visual gates through
  design/lint/review/archive, and TUI-vs-CLI distinction.
- Human approval policy and anti-bypass enforcement (including the `ise`
  rebuild completeness gate and `ise.yaml` configuration).
- ISE Specification integration: `docs/design/**` in `keep:`, clean-room
  readability, and rebuild-time verification.
- Upgrade/migration path for existing projects, with and without `ise`, and
  behaviour for projects whose `ise` addon is disabled.

Out of scope (candidate; confirm):

- A built-in terminal renderer in Givn; the project harness produces the
  rendered image per viewport/terminal size.
- A component-level Storybook or isolated component catalog separate from
  screen/state references.
- Writing CSS, framework markup, or a pixel-level visual regression DSL.
- Changing the `ise` addon's opt-in default or its core rebuild principle.
- Changing `run.product_type` semantics or other unrelated configuration.
- Automatically starting a Givn change or promoting personas/terms without
  user confirmation.

## Stakeholders

- **Developer / maintainer** (`developer--primary-user`) — owns a Givn project
  whose product has a web or terminal interface; runs changes and upgrades,
  judges visual and UX quality, approves visual references, and uses the
  built application; wants ISE rebuilds to preserve the interface's look,
  layout, and interaction.
- **Authoring agent** (`agent--technical-role`) — runs the lifecycle, writes
  specs/design/implementation, and performs rebuilds; cannot judge visual
  quality and can bypass optional gates; consumes the visual contract and
  visual reference instructions.
- **Givn maintainer** (`givn-maintainer--owner`) — owns the core rules,
  permanent specifications, gates, and vocabulary; decides how the contract is
  modelled and enforced.
- **Open-source contributor / external consumer**
  (`external-contributor--open-source-consumer`) — may clone and inspect a
  project; canonical references under `docs/design/` are readable without
  Givn.

The application user's interest (a calm, complete, usable interface after
changes or rebuilds) is represented through the developer role; the user
confirmed four reused personas with no new segments.

## Research protocol

Inventory completed before framing:

- `givn status` and `givn spec tree`: 20 use cases, no active changes; the
  relevant permanent contracts are `create-change/visual-design-contract`,
  `create-change/ise-rebuild-decision`, `create-change/rebuild-finding`,
  `configure-ise/ise-config`, `rebuild-in-working-tree/*`,
  `verify-change/visual-review-gate`, `archive-change/*`,
  `initialize-project/enable-optional-addons`, `upgrade-a-project/*`.
- Durable docs: `docs/glossary.md`, `docs/domain-model.md`,
  `docs/internals-glossary.md` (Visual Design Contract, Design system),
  `assets/instructions/{design,design-review,specs,review,steps,ise}.md`,
  `docs/design/design-system.md`.
- Code: `src/integrity_hook.rs`, `src/ise/*`, `src/config/*`,
  `src/cli/{check,archive,instructions,addons}.rs`, `src/overview/*`,
  `e2e/tests/harness/browser.rs`, `e2e/tests/harness/terminal_evidence.rs`.
- Real projects: `github.com/duty2cal/duty2cal` (`product_type: cli`, CLI +
  library + web UI; `docs/design/design-system.md` + HTML reference; 22/33
  archived changes with visual evidence; `ise` off),
  `github.com/buster/watn` (`product_type: cli`, Rust CLI with Ratatui TUI;
  `docs/design/design-system.md` with ANSI tokens; 3/56 archives with
  `transcript.txt`; `ise` off),
  `github.com/buster/flugplaner` (`product_type: server`, SSR web app;
  `docs/design/design-system.md` + HTML reference + 21 manual PNGs in
  `docs/screenshots/`; 21/21 archives with screenshots; `ise` on).
- Existing ideation topics: four unrelated topics; no existing UI/visual
  topic.

Gaps recorded:

- G1: `docs/design/**` is seeded by the `ise` scaffold but not named in the
  Specification definition in `assets/instructions/ise.md`.
- G2: visual gates are fail-open and agent-controlled.
- G3: evidence gate is delta-only, existence-only, vacuous on pure rebuild.
- G4: no `tokens.json`, no per-screen description/references, archive evidence
  never promoted.
- G5: terminal contract only has `transcript.txt`, no rendered frame/terminal
  size; `cli` vs `tui` not separated.
- G6: no project-level interface declaration; `run.product_type` is
  insufficient for hybrid surfaces.
- G7: no visual reference step contract; existing harness hardcodes change/scenario
  slugs and assumes a browser or plain transcript.
- G8: human visual approval is a forgeable Markdown line; no proof bound to
  the recorded screen references.
- G9: existing projects lack the new durable structure; an upgrade path must
  avoid breaking changes while preventing agents from disabling gates.
