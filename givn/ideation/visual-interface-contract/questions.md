# Questions: visual-interface-contract

Every parked unknown. One entry per question; never debate an opinion in
place of a missing answer. Status is `open` or `closed <date> (<decider>)`.

## Q1 — At which level are visual references recorded?

- Status: closed 2026-12-17 (user)
- Blocks: the shape of every Screen description, the visual reference step, and the
  review report.
- Context: A UI breaks at screen and state level: a clean reader shifting
  layout, a Ratatui frame disappearing, a menu or popup misbehaving. A
  component Storybook would show isolated widgets but not the composed screen
  in real states, and the user rejected component-level catalogues because
  they add a second showcase surface to maintain per project.
- Question: should visual references record whole screens in named states at
  each viewport or terminal size, or isolated design-system components?
- Options:
  1. **Screen and screen-state level.**
     In practice: `reader/desktop--toc-open.png` and
     `vault/120x40--confirm-delete.svg` are canonical references.
     Gain: covers composed layout, overlays, focus, responsive and terminal
     fit; doubles as user documentation; stack-agnostic.
     Cost: a broken primitive is visible only in a screen context, not in an
     isolated sandbox.
  2. **Component catalogue plus screens.**
     In practice: a separate showcase route renders buttons, inputs, and
     modals in every state.
     Gain: isolated control over component states.
     Cost: every project builds and maintains a second showcase surface that
     must itself survive rebuilds.
- Resolution: **screen and screen-state level** because it directly targets
  the observed breakages and avoids a second showcase surface. Rejected:
  component catalogue because its extra maintenance and rebuild surface is
  not justified by the failures observed in `passuff` and `cobooks2`.

## Q2 — Which durable visual artifacts exist, and where?

- Status: closed 2026-12-17 (user)
- Blocks: the screens' contracts, the repository layout, and the lint rules.
- Context: The permanent documents `docs/` and `givn/specs/` must stay
  conflict-free and as redundant-free as possible. The user wants one
  screen-centric place for visual truth, not images scattered across use
  cases or a parallel manual. Existing `givn` guidance already names
  `docs/design/design-system.md`; it has no tokens file, no screen descriptions,
  and no canonical references.
- Question: which durable visual artifacts should a UI project carry, and
  where should they live?
- Options:
  1. **Three artifacts under `docs/design/`:**
     `design-system.md` (global rules), `tokens.json` (machine-lintable
     values), and `screens/<screen>.md` with embedded references and
     `<screen>/<viewport>--<state>.<ext>` images. No separate handbook and no
     mapping manifest.
     In practice: `docs/design/screens/reader.md` embeds
     `reader/desktop--default.png`; `docs/design/tokens.json` holds the
     values; use cases link to the screen description without repeating it.
     Gain: one owner per fact; human-readable Markdown and lintable JSON;
     works with Git and GitHub.
     Cost: screen descriptions and references are two kinds of file under the
     same folder and must be kept mutually linked by lint.
  2. **Screenshots inside `givn/specs/` linked from `usecase.md`.**
     In practice: each capability folder holds its own screenshots.
     Gain: behavior and images sit together.
     Cost: a screen used by many use cases has no single home; duplicates or
     scattered images.
  3. **A separate handbook or manifest.**
     In practice: a hand-written manual plus a YAML mapping from screens to
     screen references.
     Gain: explicit index.
     Cost: a fourth copy of facts and drift risk.
- Resolution: **three artifacts under `docs/design/`** because it keeps one
  home per fact and a screen-centric view; use cases only link to screen
  contracts. Rejected: screenshots in `givn/specs/` because one screen spans
  many use cases; a separate handbook/manifest because it duplicates
  information.

## Q3 — How is a visual reference step declared in a scenario?

- Status: closed 2026-12-17 (user)
- Blocks: the step contract, the lint check for affected screens, and the
  project harness.
- Context: A scenario runs several interactions and may visit several screens
  or states; a visual reference step must mark a precise point mid-scenario. An
  implicit end-of-scenario screenshot cannot say which state it represents, and
  Gherkin tags with paths or parentheses break tag filters and mix technical
  paths into domain language. The user rejected both alternatives as too
  complex or incorrect.
- Question: how does an `@e2e` scenario request a canonical visual reference
  and name its destination?
- Options:
  1. **Explicit visual reference step mid-scenario with the canonical path.**
     In practice:
     `Then record visual reference "docs/design/screens/reader/<viewport>--toc-open.png"`.
     Gain: precise timing, visible destination for a human reviewer, one
     generic step implementation per project, no Gherkin tag escaping.
     Cost: the scenario names a file path, a small technical detail in Gherkin.
  2. **Parameterized Gherkin tags (`@screenshot(...)`, `@screen.reader`).**
     Gain: short scenarios.
     Cost: tags cannot express mid-scenario points or multiple states;
     parentheses break `--tags` filters; paths leak into tags.
  3. **Automatic end-of-scenario screenshot by scenario slug.**
     Gain: no step.
     Cost: misses mid-scenario states, duplicates per-screen ownership, and
     depends on scenario titles.
- Resolution: **explicit visual reference step mid-scenario with the canonical path**
  because it is the only form that states timing and destination and stays
  technology-agnostic. Rejected: parameterized tags because they cannot
  express mid-scenario points; automatic end-of-scenario screenshot because it
  cannot name the visible state.

## Q4 — How are terminal and TUI references rendered?

- Status: closed 2026-12-17 (user)
- Blocks: the terminal contract, harness work, and the `cli` vs `tui` split.
- Context: `passuff` lost its Ratatui frame; a text `transcript.txt` does not
  show frame layout, colours, box-drawing, alignment, or fit at 80x24 and
  120x40. The user rejected a built-in renderer in `givn` because the custom
  project steps would still have to feed a PTY frame in the right format and
  depend on extra libraries. A screenshot per viewport or terminal size is
  the best contract between `givn` and project step definitions.
- Question: should `givn` render terminal frames itself, or require each
  project's E2E harness to provide a rendered screenshot per terminal size?
- Options:
  1. **Project harness produces a rendered image (PNG or SVG) per viewport or
     terminal size; `givn` checks and compares.**
     In practice: the project's single visual reference step runs its TUI at 80x24 and
     120x40 and writes `vault/120x40--default.svg`; `givn` checks dimensions
     and compares before/after.
     Gain: same contract for web and TUI; no VT100 renderer or font engine in
     `givn`; works with `cargo install givn`.
     Cost: each TUI project integrates a renderer into its harness once.
  2. **Built-in terminal renderer in `givn`.**
     In practice: the project pipes a PTY ANSI buffer to
     `givn visual render-terminal`.
     Gain: one rendering style across projects.
     Cost: `givn` owns a VT parser and font/SVG pipeline; the project still
     must produce the PTY frame in the right format and depend on a PTY
     library.
  3. **Keep transcript-only for terminal.**
     Gain: no rendering work.
     Cost: layout, frames, colours, and overflow regressions stay invisible.
- Resolution: **project harness produces a rendered image per terminal size**
  because it is the same interface contract as the browser and keeps `givn`
  renderer-free. Rejected: built-in renderer because it adds a fragile
  dependency and still requires per-project frame extraction; transcript-only
  because it cannot catch the observed TUI regressions.

## Q5 — Is the visual contract core or a new addon?

- Status: closed 2026-12-17 (user)
- Blocks: the ownership of instructions, config, and gates; the change seeds.
- Context: The existing `Visual Design Contract`, `docs/design/`, and
  `visual-review-gate` are already core rules, not addons. The user agreed
  with the core/`ise` split: visual references help every UI project, not
  only rebuilds.
- Question: should the screen-reference contract live in core with `ise`
  adding rebuild verification, or become a separate addon or `ise`-only?
- Options:
  1. **Core visual contract; `ise` adds rebuild verification.**
     In practice: a project without `ise` still gets `visual-diff.md`,
     archive promotion, and screen references; `ise` adds the completeness
     gate on rebuilds and `ise.yaml` approval policy.
     Gain: the normal change review improves; no duplicate addon material or
     migration of existing config locks.
     Cost: core instructions and gates grow beyond the currently existing
     visual rules.
  2. **New addon (e.g. `visual`).**
     Gain: projects without UI can disable it.
     Cost: duplicates the existing core visual rules or moves them out of
     core, breaking existing config/locks.
  3. **Only inside `ise`.**
     Gain: smallest surface for non-`ise` projects.
     Cost: non-`ise` UI projects get none of the review/archive benefits.
- Resolution: **core visual contract plus `ise` rebuild verification** because
  it follows the existing architecture and helps all UI projects. Rejected:
  new addon because it duplicates existing core rules; `ise`-only because
  `ise` is opt-in and most UI changes are not rebuilds.

## Q6 — How are visual references reviewed and made durable?

- Status: closed 2026-12-17 (user)
- Blocks: the review artifact, archive behavior, and how existing projects'
  screenshots are used.
- Context: Today archived evidence stays under `givn/archive/<id>/` and is
  never read again; `givn archive` moves the change directory as a whole.
  The user wants a human-readable before/after report in review, opened
  locally or on GitHub, and promotion into the durable docs on archive.
- Question: should review compare canonical references against the new
  screen references in a generated Markdown report and promote approved
  screen references to
  `docs/design/screens/` at archive?
- Options:
  1. **Generated `visual-diff.md` before/after report in the change; archive
     promotes screen references to `docs/design/screens/`.**
     In practice: review opens `givn/changes/<id>/visual-diff.md`, sees old
     and new images side by side, approves; `givn archive` copies the new
     files into the canonical folders and keeps the archive copy.
     Gain: one canonical home, readable on GitHub, no separate viewer.
     Cost: archive has a new publish step and must handle removed/renamed
     references.
  2. **Keep evidence under `givn/archive/` and reference the latest archive.**
     Gain: no promotion logic.
     Cost: the rebuild/next change must chase archive paths; human review
     still side-by-sides manually.
- Resolution: **generated `visual-diff.md` plus promotion on archive** because
  it creates a durable home and a reviewable diff. Rejected: archive-only
  evidence because it leaves canonical references scattered across history.

## Q7 — How does an ISE rebuild verify visual references?

- Status: closed 2026-12-17 (user)
- Blocks: the rebuild use case, the completeness gate, and Rebuild findings.
- Context: The current visual evidence gate checks only delta `@e2e`
  scenarios; on a pure rebuild (`Behavior change: none`) the delta is empty
  and the gate passes vacuously. `docs/design/**` is seeded by the ISE
  scaffold but not defined as part of the Specification. The user wants
  `docs/design/**` in `keep:` and a rebuild that proves every reference again.
- Question: during an ISE rebuild, what must the visual gate check, and are
  canonical references overwritten by the new screen references?
- Options:
  1. **Every canonical reference is re-recorded and compared; canonical
     references stay frozen in `keep:`; any difference is a Rebuild finding.**
     In practice: after `givn ise clean`, the retained `@e2e` suite produces
     fresh screen references for every file under `docs/design/screens/`; the gate
     fails if one is missing; `givn ise check` still proves `docs/design/**`
     did not move; a mismatch is classified as spec gap, implementation bug,
     E2E test bug, or irrelevant deviation.
     Gain: closes the vacuous-gate hole and protects the Specification from
     drift during rebuild.
     Cost: the gate must map each canonical reference to a fresh screen reference and
     generate a full diff (potentially many images).
  2. **Check only delta scenarios as today.**
     Gain: no new gate.
     Cost: pure rebuilds pass without any visual evidence.
  3. **Promote re-recorded images over canonical references.**
     Gain: canonical references always show the newest build.
     Cost: mutates `keep:` during rebuild, violating the frozen Specification
     and hiding drift.
- Resolution: **all canonical references re-recorded and compared, canonical
  references frozen, mismatch is a Rebuild finding** because it proves the
  rebuild and keeps the frozen Specification honest. Rejected: delta-only
  because it is vacuous on a pure rebuild; overwriting references because it
  hides Specification drift.

## Q8 — When is human visual approval required, and where is it configured?

- Status: open
- Blocks: `ise.yaml` schema, the review/archive gate, and the rebuild flow's
  default behavior.
- Context: The user wants human approval configurable in `ise.yaml`: when
  required, the developer opens the before/after report, compares images, and
  approves or rejects after the agent's preliminary check. What remains open
  is the default (e.g. required for `adopt`, optional for autonomous
  dry-runs) and the exact key name.
- Question: what is the default human-approval setting for a visual review
  and an ISE rebuild, and how is it configured in `ise.yaml`?
- Options:
  1. **Required by default for `adopt`, optional for `discard`/dry-runs.**
     In practice: `adopt` of a visual change or rebuild blocks on human
     approval unless the project sets the policy off; a dry run with
     `discard` can finish unattended.
     Gain: safe default against silent visual degradation; autonomous dry-runs
     stay possible.
     Cost: every adopting UI change/rebuild pauses for one human action.
  2. **Always required unless explicitly disabled.**
     Gain: simplest rule.
     Cost: a discard-only experiment also pauses.
  3. **Never required by default (agent PASS suffices).**
     Gain: fully autonomous workflow.
     Cost: subtle visual regressions can pass silently.
- Resolution: open.

## Q9 — How is human visual approval made un-forgeable?

- Status: open
- Blocks: the approval command, the receipt schema, and the archive gate.
- Context: Today `VISUAL-REVIEW: PASS` is a line in `review.md` the agent
  writes; replacing `UNVERIFIED` with `PASS` is a one-line edit. A
  configurable human-approval policy is meaningless if the agent can write
  the same marker. The project already has a TTY-bound operator-pattern for
  addon changes in `src/cli/addons.rs`.
- Question: how does `givn` prove that a human actually approved the visual
  diff, and what binds the approval to the files that were reviewed?
- Options:
  1. **TTY command `givn visual approve --change <id>` writes a digest
     receipt over the visual evidence; any later change invalidates it.**
     In practice: the human runs the command after opening
     `visual-diff.md`; the receipt stores the evidence digest; archive
     recomputes it and refuses on mismatch.
     Gain: agent cannot produce a TTY approval; stale approvals fail closed.
     Cost: one extra human command and a receipt format to specify/test.
  2. **Keep a Markdown verdict line only.**
     Gain: no new command.
     Cost: agent can forge it; the policy is advisory only.
  3. **Operator override flag with reason, no TTY binding.**
     Gain: scriptable in CI.
     Cost: an agent can invoke it; does not prove human involvement.
- Resolution: open.

## Q10 — How is the project's user interface declared?

- Status: open
- Blocks: activation of fail-closed gates, config lock, and the lint/check
  entry points.
- Context: `run.product_type` is `cli` for both the CLI+web `duty2cal` and
  the TUI `watn`, and `server` for the SSR web `flugplaner`. It cannot
  distinguish `web`, `tui`, `cli`, `none`, or hybrids. The direction is a
  project-level declaration, but its field name, file, and value grammar are
  still to be fixed.
- Question: what is the project-level interface declaration, where does it
  live, and which values does it accept?
- Options:
  1. **`interfaces: [web] | [tui] | [cli] | [none]` in `givn/config.yaml`,
     frozen in `config-lock.yaml`.**
     In practice: `duty2cal` declares `interfaces: [cli, web]`; `watn`
     `interfaces: [tui]`; `flugplaner` `interfaces: [web]`; a library
     `interfaces: [none]`.
     Gain: explicit, hybrid-capable, visible in effective configuration and
     locked with the change.
     Cost: a new configuration key to specify, validate, and migrate.
  2. **A block in `givn/commands.yaml` beside `run:` (e.g. `run.interfaces`).**
     In practice: `commands.yaml` (`run:` lives there in the three examined
     projects) carries the same list.
     Gain: keeps run-related declarations together.
     Cost: `commands.yaml` is the command/runner file; user interfaces are
     product configuration, not commands.
  3. **Derive from `product_type` and file heuristics.**
     Gain: no new key.
     Cost: fails on hybrids and on TUI vs plain CLI; agent-controlled design
     text decides gates.
- Resolution: open.

## Q11 — How do existing projects migrate to the new contract?

- Status: open
- Blocks: upgrade behavior, gate activation, and the migration change seed.
- Context: None of `duty2cal`, `watn`, or `flugplaner` has
  `docs/design/tokens.json` or `docs/design/screens/<screen>.md`; all use
  `evidence/visual/<scenario-slug>/...`; `watn` uses `transcript.txt` and
  `ise` is off for `duty2cal` and `watn`, on for `flugplaner`. A hard
  cutover would break their next change.
- Question: how does an existing project migrate to the declared interface
  surfaces and the new visual contract without breaking its current
  workflow?
- Options:
  1. **Legacy path until a deliberate migration change declares interfaces
     and introduces tokens, screen descriptions, visual reference steps, and baseline
     references; upgrade only reports an advisory.**
     In practice: `givn upgrade` leaves the project working; one migration
     change adds `interfaces: [web]`, `tokens.json`, `screens/plan-form.md`,
     imports `docs/screenshots/*.png` as baselines, and then strict gates
     apply.
     Gain: no forced rewrite; migration is reviewable and bound to a change.
     Cost: a migration change per existing project; two layouts coexist in
     givn code until migration completes.
  2. **Upgrade automatically scaffolds tokens and screen stubs.**
     Gain: less manual migration.
     Cost: givn would invent design content from old evidence; may produce
     wrong baselines and hides drift; agent could still disable by removing
     files.
  3. **Hard cutover with the new givn version.**
     Gain: one layout.
     Cost: existing projects fail their next check until migrated.
- Resolution: open.

## Q12 — What must the first UI change of a fresh project establish?

- Status: open
- Blocks: `givn check design` gate and the init/first-change flow.
- Context: The user wants a fresh project to have design tokens and at least
  one screenshot after the first change so the basic structure and
  infrastructure are present; otherwise agents drop what looks optional.
  A fresh project may also start with a non-visual change (e.g. library
  core) before any UI exists.
- Question: when must tokens, a design system, at least one screen description,
  and at least one visual reference step exist in a fresh project?
- Options:
  1. **On the first change once a user interface `web` or `tui` is
     declared; a `Visual change: none` is refused while the structure is
     empty.**
     In practice: the first web change must add `tokens.json`,
     `design-system.md`, one `screens/<screen>.md`, and one visual reference step;
     a pure library project with `none` is unaffected.
     Gain: infrastructure is never deferred; non-UI projects unaffected.
     Cost: the very first UI change carries structural setup.
  2. **Let `givn init` scaffold tokens and an empty screen stub.**
     Gain: structure exists before the first change.
     Cost: values would be placeholders; agents could fill or remove them
     without a real screen.
  3. **Only enforce on the first change that actually renders a screen.**
     Gain: no setup on backend-only changes.
     Cost: an agent can declare `Visual change: none` and skip visual
     infrastructure indefinitely.
- Resolution: open.

## Q13 — What happens to canonical references when a screen or state is renamed or removed?

- Status: open
- Blocks: archive promotion, lint orphan check, and screen-reference deletion
  rules.
- Context: `docs/design/screens/<screen>.md` embeds references and must have
  no orphan reference or dead link. If a screen or state disappears, the old
  `<screen>/<viewport>--<state>.<ext>` file may remain under
  `docs/design/screens/` and become an orphan; if renamed, the old path
  lingers unless removed.
- Question: how does the system handle removal or rename of a screen, state,
  or viewport reference at review and archive?
- Options:
  1. **The change lists removed references; review and approval cover the
     deletion; archive removes them and lint refuses any unembedded file.**
     In practice: removing `toc-open` deletes its `desktop--toc-open.png` and
     `mobile--toc-open.png` on archive; a stray file fails lint.
     Gain: no orphans; one canonical set per screen.
     Cost: archive deletion must be explicit and tested; deleting a reference
     is itself a visual change requiring approval.
  2. **Leave removed files; lint ignores unembedded images.**
     Gain: simpler.
     Cost: stale references accumulate and confuse the next rebuild.
  3. **Manual cleanup by the developer outside the change.**
     Cost: untracked drift; review does not see deletion.
- Resolution: open.

## Q14 — How are interaction and animation requirements covered beyond static references?

- Status: open
- Blocks: the Screen description schema, E2E assertions, and what a visual
  review can claim.
- Context: Static screen references record layout, popups, menus, and
  frames, but not focus flow, keymaps, animation transitions, or scroll
  behavior. The Screen description can state layout per viewport, overlays,
  focus/keymap, and motion; `@e2e` scenarios can assert keyboard navigation
  and reduced-motion behavior. Whether additional artifacts (e.g. recorded
  frames) are needed is open.
- Question: is a Screen description plus `@e2e` behavior assertions and
  reduced-motion checks sufficient for interaction and animation, or does a
  change require recorded animation/video evidence?
- Options:
  1. **Screen description rules plus `@e2e` assertions on keymap, focus,
     overlay open/close, and reduced motion; no video evidence.**
     In practice: `vault.md` lists the keymap and focus order; `@e2e` checks
     Tab/Enter/Esc focus restoration; `tokens.json` carries motion values
     with reduced-motion definitions.
     Gain: testable, text-diffable, no video storage or review overhead.
     Cost: a purely aesthetic motion quality is judged only by human review
     of states, not by a recording.
  2. **Recorded video or frame sequences per interaction.**
     Gain: shows transitions directly.
     Cost: heavier storage, review, and comparison; less stack-agnostic.
  3. **Ignore interaction/animation in the contract.**
     Gain: smallest surface.
     Cost: "schöne Interaktion" and popup/menu behavior can regress silently.
- Resolution: open.
