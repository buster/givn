# Change seed: visual-interface-contract

Status: implemented in visual-interface-contract

- Use-case IDs: `declare-user-interfaces`, `describe-screens`, `create-change`, `verify-change`, `archive-change`, `configure-ise`, `rebuild-in-working-tree`, `initialize-project`
- Topic: `visual-interface-contract`
- Personas: `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner`, `external-contributor--open-source-consumer`
- Suggested start: first; no prerequisites; `visual-approval` and `migrate-visual-contract` depend on it
- Handoff: ready for `/givn-propose`

## Accepted decisions

### Q1 — Visual reference level

- Context: UI breakages happened at composed screen and state level; a
  component Storybook adds a second showcase surface per project.
- Options:
  1. **Screen and screen-state level** — canonical references show whole
     screens in named states at each screen capture size.
     In practice: `reader/desktop--toc-open.png` and
     `vault/120x40--confirm-delete.svg`.
     Gain: covers layout, overlays, focus, responsive and terminal fit;
     doubles as user documentation; stack-agnostic.
     Cost: a broken primitive is seen only in screen context.
  2. **Component catalogue plus screens** — a separate showcase route renders
     isolated primitives in every state.
     Gain: isolated component control.
     Cost: a second showcase surface to build and rebuild.
- Chosen: **screen and screen-state level** because it targets the observed
  breakages. Rejected: component catalogue because its extra maintenance and
  rebuild surface is not justified.

### Q2 — Durable visual artifacts

- Context: permanent documents must stay conflict-free and redundant-free;
  one screen-centric home is needed.
- Options:
  1. **Three artifacts under `docs/design/`** — `design-system.md` (rules),
     `tokens.json` (machine-lintable values), `screens/<screen>.md` with
     embedded references and `<screen>/<screen-capture-size>--<state>.<ext>`
     images; no handbook or manifest.
     In practice: `docs/design/screens/reader.md` embeds
     `reader/desktop--default.png`; use cases link to it without repeating it.
     Gain: one owner per fact; Markdown plus lintable JSON.
     Cost: descriptions and references are separate linked files.
  2. **Screenshots inside `givn/specs/` linked from `usecase.md`** — each
     capability folder holds its screenshots.
     Gain: images near behavior.
     Cost: a screen used by many use cases has no single home.
  3. **A separate handbook or manifest** — an explicit mapping file adds a
     fourth copy of facts.
     Gain: explicit index.
     Cost: drift risk.
- Chosen: **three artifacts under `docs/design/`**. Rejected: screenshots in
  `givn/specs/` (many-to-many scatter); separate handbook/manifest
  (duplication).

### Q3 — Visual reference step declaration

- Context: captures happen mid-scenario, may visit several states, and must
  name a canonical path; tags with paths/parentheses break filters and mix
  technical paths into tags.
- Options:
  1. **Explicit step mid-scenario with the canonical path** —
     `Then record visual reference "docs/design/screens/reader/<screen-capture-size>--toc-open.png"`.
     Gain: precise timing, visible destination, one generic step per project.
     Cost: scenario names a file path.
  2. **Parameterized Gherkin tags (`@screenshot(...)`, `@screen.reader`)** —
     short scenarios.
     Gain: concise.
     Cost: no mid-scenario points; parentheses break `--tags`; paths leak
     into tags.
  3. **Automatic end-of-scenario screenshot by scenario slug** — no step.
     Gain: no step.
     Cost: misses mid-scenario states, duplicates ownership, depends on
     scenario titles.
- Chosen: **explicit visual reference step mid-scenario with canonical path**.
  Rejected: parameterized tags (cannot express timing); automatic end
  screenshot (cannot name the state).

### Q4 — Terminal and TUI rendering

- Context: `passuff` lost its Ratatui frame; text transcripts do not show
  frame layout, colours, box-drawing, or fit at 80x24 and 120x40.
- Options:
  1. **Project harness produces a rendered image (PNG/SVG) per screen
     capture size; givn checks and compares.**
     In practice: the capture step writes `vault/120x40--default.svg`; givn
     checks dimensions and compares before/after.
     Gain: one contract for web and TUI; no VT100 renderer or font engine in
     givn; works with `cargo install givn`.
     Cost: each TUI project integrates a renderer in its harness once.
  2. **Built-in terminal renderer in givn** — project pipes a PTY buffer to
     `givn visual render-terminal`.
     Gain: one rendering style.
     Cost: VT parser and font pipeline in givn; project still needs PTY frame
     extraction.
  3. **Transcript-only for terminal** — no rendering work.
     Gain: no extra dependency.
     Cost: layout, frames, colours, and overflow regressions stay invisible.
- Chosen: **project harness produces a rendered image per screen capture
  size**. Rejected: built-in renderer (fragile dependency, still per-project
  frame extraction); transcript-only (cannot catch TUI regressions).

### Q5 — Core or addon

- Context: existing `Visual Design Contract`, `docs/design/`, and
  `visual-review-gate` are core; visual references help every UI project,
  not only rebuilds.
- Options:
  1. **Core visual contract; `ise` adds rebuild verification** — non-`ise`
     projects get diff reports, archive promotion, and screen references;
     `ise` adds rebuild completeness and approval policy.
     Gain: normal review improves; no duplicate addon material or config-lock
     migration.
     Cost: core instructions and gates grow.
  2. **New addon (e.g. `visual`)** — duplicates or moves existing core visual
     rules.
     Gain: disableable.
     Cost: existing config/locks break.
  3. **Only inside `ise`** — opt-in projects only.
     Gain: smaller non-`ise` surface.
     Cost: most UI changes get none of the benefits.
- Chosen: **core visual contract plus `ise` rebuild verification**. Rejected:
  new addon (duplicates existing rules); `ise`-only (opt-in misses normal
  changes).

### Q6 — Review report and archive promotion

- Context: archived evidence currently stays under `givn/archive/<id>/` and
  is never read again; the user wants a before/after report and durable
  promotion.
- Options:
  1. **Generated `visual-diff.md` in the change; archive promotes approved
     references to `docs/design/screens/`.**
     In practice: review opens `givn/changes/<id>/visual-diff.md`, compares
     old and new images, approves; archive copies the new files to canonical
     folders and keeps the archive copy.
     Gain: one canonical home; readable locally and on GitHub.
     Cost: archive needs a publish step and orphan handling.
  2. **Keep evidence under `givn/archive/` and reference the latest archive.**
     Gain: no promotion logic.
     Cost: paths scatter across history; manual side-by-side.
- Chosen: **generated `visual-diff.md` plus archive promotion**. Rejected:
  archive-only evidence (scattered references).

### Q7 — ISE rebuild visual verification

- Context: current visual gate checks only delta `@e2e`; on a pure rebuild
  (`Behavior change: none`) it passes vacuously; `docs/design/**` is seeded
  but not defined as Specification.
- Options:
  1. **Re-record every canonical reference and compare; canonical references
     stay frozen in `keep:`; a difference is a Rebuild finding.**
     In practice: after `givn ise clean`, the retained `@e2e` suite produces
     fresh references for every `docs/design/screens/` file; missing fails;
     `givn ise check` proves `docs/design/**` did not move; mismatch is
     classified as one of the four finding outcomes.
     Gain: closes the vacuous gate and protects Specification drift.
     Cost: full mapping and diff generation for many references.
  2. **Check only delta scenarios as today** — vacuous on pure rebuild.
     Gain: no new gate.
     Cost: pure rebuilds pass without visual evidence.
  3. **Promote re-recorded images over canonical references** — mutates
     `keep:` during rebuild and hides drift.
     Gain: newest image always canonical.
     Cost: violates frozen Specification.
- Chosen: **all canonical references re-recorded and compared, frozen
  canonical references, mismatch is a Rebuild finding**. Rejected:
  delta-only (vacuous); overwriting canonical references (hides drift).

## Open questions

### Q10 — How is the project's user interface declared?

- Blocks: activation of fail-closed gates, config lock, lint/check entry
  points, and initialization.
- Context: `run.product_type` is `cli` for both the CLI+web `duty2cal` and TUI
  `watn`, and `server` for the SSR web `flugplaner`; it cannot distinguish
  `web`, `tui`, `cli`, `none`, or hybrids. A project-level declaration is
  agreed, but field name, file, and value grammar are open.
- Question: what is the project-level user interface declaration, where does
  it live, and which values does it accept?
- Options:
  1. **`interfaces: [web] | [tui] | [cli] | [none]` in
     `givn/config.yaml`, frozen in `config-lock.yaml`.**
     In practice: `duty2cal` declares `[cli, web]`, `watn` `[tui]`,
     `flugplaner` `[web]`, a library `[none]`.
     Gain: explicit, hybrid-capable, visible and locked.
     Cost: a new key to specify, validate, and migrate.
  2. **A block in `givn/commands.yaml` beside `run:`**.
     Gain: run-related declarations together.
     Cost: commands file is for command/runner, not product surfaces.
  3. **Derive from `product_type` and file heuristics**.
     Gain: no new key.
     Cost: fails on hybrids and TUI vs CLI; agent-written design decides
     gates.
- Resolution: open.

### Q12 — What must the first UI change of a fresh project establish?

- Blocks: `givn check design` gate and the init/first-change flow.
- Context: a fresh project must have tokens and at least one reference after
  the first change; a fresh project may start with a non-visual change before
  any UI exists.
- Question: when must tokens, a design system, at least one screen
  description, and at least one visual reference step exist?
- Options:
  1. **On the first change once `web` or `tui` is declared; visual-none is
     refused while the structure is empty.**
     In practice: the first web change adds `tokens.json`,
     `design-system.md`, one `screens/<screen>.md`, and one visual reference
     step; a library with `none` is unaffected.
     Gain: infrastructure never deferred; non-UI projects unaffected.
     Cost: the first UI change carries structural setup.
  2. **Let `givn init` scaffold tokens and an empty screen stub.**
     Gain: structure exists before the first change.
     Cost: placeholder values may be filled or deleted without a real screen.
  3. **Only enforce on the first change that actually renders a screen.**
     Gain: no setup on backend-only changes.
     Cost: an agent can declare visual-none and skip infrastructure
     indefinitely.
- Resolution: open.

### Q13 — What happens when a screen or state is renamed or removed?

- Blocks: archive promotion, lint orphan check, and deletion rules.
- Context: screen descriptions embed references and must have no orphan or
  dead link; a removed screen, state, or viewport file may linger.
- Question: how does the system handle removal or rename of a screen, state,
  or reference at review and archive?
- Options:
  1. **The change lists removed references; review and approval cover the
     deletion; archive removes them and lint refuses any unembedded file.**
     In practice: removing `toc-open` deletes both references on archive; a
     stray file fails lint.
     Gain: no orphans; one canonical set per screen.
     Cost: archive deletion is explicit and itself needs approval.
  2. **Leave removed files; lint ignores unembedded images.**
     Gain: simpler.
     Cost: stale references accumulate and confuse rebuilds.
  3. **Manual cleanup outside the change.**
     Cost: untracked drift invisible to review.
- Resolution: open.

### Q14 — How are interaction and animation requirements covered beyond static references?

- Blocks: screen description schema, E2E assertions, and what a visual review
  can claim.
- Context: static references show layout, popups, menus, and frames, but not
  focus flow, keymaps, animation transitions, or scroll behavior.
- Question: is a screen description plus `@e2e` behavior assertions and
  reduced-motion checks sufficient, or is recorded animation/video evidence
  required?
- Options:
  1. **Screen description rules plus `@e2e` assertions on keymap, focus,
     overlay open/close, and reduced motion; no video evidence.**
     In practice: `vault.md` lists keymap and focus order; `@e2e` checks
     Tab/Enter/Esc focus restoration; `tokens.json` carries motion values.
     Gain: testable, text-diffable, no video storage.
     Cost: purely aesthetic motion quality is judged only in human state
     review.
  2. **Recorded video or frame sequences per interaction.**
     Gain: shows transitions directly.
     Cost: heavier storage, review, and comparison; less stack-agnostic.
  3. **Ignore interaction and animation in the contract.**
     Gain: smallest surface.
     Cost: interaction regressions can pass silently.
- Resolution: open.
