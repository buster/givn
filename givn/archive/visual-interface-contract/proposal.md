# Proposal: visual-interface-contract

## Release note

Givn projects declare their user interfaces and carry a durable visual interface contract whose screen references are recorded by visual reference steps, compared in a generated visual diff report, promoted on archive, and re-recorded by ISE rebuilds.

## Use-Case Context

- Use-case ID: `declare-user-interfaces`, `describe-screens`, `create-change`, `verify-change`, `archive-change`, `configure-ise`, `rebuild-in-working-tree`, `initialize-project`
- Ideation topic: `visual-interface-contract`
- Seed path: `givn/ideation/visual-interface-contract/changes/visual-interface-contract.md`
- Confirmed Personas: `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner`, `external-contributor--open-source-consumer`

## Review Context

- Review kind: self-review
- Reason: This is a major change spanning configuration, design validation, review, archive, rebuild, and initialization surfaces. The planning session runs autonomously in one context and supplies no independent reviewer context; design review is performed in the same context and records its sign-off.

## Problem / Opportunity

A Givn project cannot state which user interfaces it presents, and the Specification does not carry the visible interface as a contract. Behaviour scenarios and style prose describe function, not the visible screen structure, layout per screen capture size, overlays, focus and keymap, motion, or appearance. Rebuilds of a terminal application lost its styled frame and a web application shifted its reading and writing surface.

The existing visual gates fail open. A design without a Visual Design Contract is exempt, `Interface: none` controls the gate from inside the design, the visual check reads only delta `@e2e` scenarios and accepts non-empty files, archived screenshots never become durable references, and a pure rebuild verifies no visual reference at all. Existing projects have no tokens file, no screen description, and no project-level declaration that separates `web`, `tui`, `cli`, and `none`; `run.product_type` cannot distinguish a CLI with a web interface from a TUI or a server-rendered web application.

## Proposed Solution

A project declares its user interfaces in `givn/config.yaml` with the top-level `user-interfaces` key as a scalar or list of `web`, `tui`, `cli`, and `none`; the bare key `interfaces` is never the declaration. The declaration selects the visual contract obligations: `web` and `tui` activate fail-closed visual gates, `cli` keeps the transcript contract, and `none` exempts libraries, APIs, and machine-only tools. The declaration is frozen in a change's configuration lock when the change starts, so an edit during a change affects later changes only. A project without a declaration stays on the legacy path with an advisory; an empty, unknown, or contradictory declaration is refused without rewriting the configuration.

A declared `web` or `tui` project carries exactly three durable contract artifacts under `docs/design/`: `tokens.json` for machine-lintable design values, `design-system.md` for global design rules, and `screens/<screen>.md` for each screen description. Canonical screen references live under `docs/design/screens/<screen>/<screen-capture-size>--<state>.<ext>`. There is no mapping manifest and no separate handbook. A screen description states the screen's hierarchy, layout per screen capture size, overlays, focus and keymap, and motion, and embeds every canonical screen reference of that screen. Lint validates the token set, the screen descriptions, and the reference files, and refuses a dead link, an unembedded reference, an orphan reference file, or an extra file under `docs/design/`.

An `@e2e` scenario records a visible screen state mid-flow through the explicit step `Then record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.<ext>"`. The project's step implementation renders the current state and writes the change-scoped evidence under the active change, never under `docs/design/`. One generic step implementation serves the project.

A declared `web` or `tui` change carries a fail-closed Visual Design Contract naming the affected screens and states. Omitting the contract, declaring `Interface: none`, or naming an undeclared interface is refused. A backend-only change may record `Visual change: none` with a reason once the durable visual structure exists; the first change on a declared `web` or `tui` project must establish `tokens.json`, `design-system.md`, at least one screen description, and at least one visual reference step before `Visual change: none` can pass. A project starting as a library may declare `user-interfaces: [none]` and later change the declaration when a CLI or web UI is added; from that point the first UI change triggers the structure requirement. An ISE rebuild never records `Visual change: none`.

Review checks visual reference completeness for every affected screen state and screen capture size, validates the rendered file and its dimensions, and generates `visual-diff.md` with the before canonical screen reference and the after evidence for every new, changed, and removed reference. The reviewer records `VISUAL-REVIEW: PASS` or `UNVERIFIED`; `UNVERIFIED` blocks. Removed or renamed references are listed explicitly by the change; the diff report and review (and any later approval) cover the deletion, archive removes the listed canonical files, and lint refuses any unembedded or orphan reference file; a rename is a removal plus a new reference.

Archive promotes approved evidence into the canonical paths under `docs/design/screens/`, keeps the archived copy of the evidence, removes listed canonical references, and refuses an orphan or dead link. While `ise` is effective, `docs/design/**` is retained in `keep:`. An ISE rebuild re-records every canonical screen reference from the retained `@e2e` suite even when `Behavior change: none`, checks completeness, generates a rebuild visual diff against the frozen canonical references, keeps canonical references frozen, and classifies a difference as a `Rebuild finding` before any fix.

A project without a declared user interface keeps its existing legacy evidence layout and gate behavior; upgrade never forces migration. Human approval policy and human approval receipts are not part of this change; the review verdict and archive promotion are implemented in this change with extension points for the later approval seed.

## Capability Routing

Route reported `EXTEND declare-the-product-start` (use case `operate-product`, score 39.00) from shared command tokens (`givn archive`, `givn check`, `givn init`). That capability does not own the visual contract surfaces, so the first row records the route recommendation once and every row records the decision and its rationale.

| Proposed capability | Route's recommendation | Decision | Rationale (if you deviated from route) |
|---|---|---|---|
| `user-interface-declaration` | `EXTEND declare-the-product-start` (score 39.00) | `NEW in declare-user-interfaces` | New use case owns project-level interface declaration and gate selection; the route match came only from shared command words. |
| `visual-tokens` | none | `NEW in describe-screens` | New use case owns the durable token contract. |
| `screen-descriptions` | none | `NEW in describe-screens` | New use case owns screen descriptions, embedded references, and removal/orphan rules. |
| `visual-design-contract` | none | `EXTEND visual-design-contract` | Existing capability gains the declared-interface fail-closed contract, `Visual change: none`, and fresh structure gate. |
| `visual-reference-step` | none | `NEW in create-change` | New capability owns the explicit `@e2e` visual reference step contract. |
| `ise-rebuild-decision` | none | `EXTEND ise-rebuild-decision` | Existing rebuild decision records the visual verification obligation and the no-`Visual change: none` rule. |
| `rebuild-finding` | none | `EXTEND rebuild-finding` | Existing finding classification covers rebuild visual differences. |
| `visual-review-gate` | none | `EXTEND visual-review-gate` | Existing review gate gains declared-path completeness, evidence validity, and dimensions. |
| `visual-diff-report` | none | `NEW in verify-change` | New capability owns generated `visual-diff.md` before/after pairs and removed references. |
| `archive-proof` | none | `EXTEND archive-proof` | Existing archive proof gains the declared visual gate. |
| `screen-reference-promotion` | none | `NEW in archive-change` | New capability owns promotion, removal, and orphan refusal on archive. |
| `ise-config` | none | `EXTEND ise-config` | Existing configuration capability gains `docs/design/**` retention while `ise` is effective. |
| `verify-rebuild-visuals` | none | `NEW in rebuild-in-working-tree` | New capability owns re-recording and comparing every canonical reference on a rebuild. |
| `check-frozen-specification` | none | `EXTEND check-frozen-specification` | Existing frozen check covers retained screen descriptions and canonical references. |
| `initialize-a-project` | none | `EXTEND initialize-a-project` | Existing initialization records the user interface declaration. |

## Out of Scope

- Human approval policy configuration and `Visual approval receipt`: no policy key, no `givn visual approve` command, and no receipt gate in this change. The `visual-approval` seed owns them.
- Migration of existing projects and forced upgrade behavior: the legacy path stays active; the `migrate-visual-contract` seed owns the migration change, baseline import, and the upgrade advisory.
- A built-in terminal renderer in Givn; the project harness renders images per screen capture size for both web and TUI.
- A component catalogue, Storybook surface, CSS or framework markup, and a pixel-level visual diff.
- Parameterized Gherkin tags for screenshots or automatic end-of-scenario screenshots.
- Changing `run.product_type`, the `ise` addon opt-in default, or the rebuild decision axes.
- Mandatory video or frame-sequence evidence; a human-reviewed motion video remains optional and non-required.
- Production implementation in this planning change; implementation follows the task list.

## Open Questions

### D1 (seed Q10) — How is the project's user interface declared?

- Context: The declaration selects fail-closed visual contract gates, must support hybrids such as CLI plus web, must not be controllable from a design document, and must not change gates mid-change when configuration is edited.
- Question: what is the project-level user interface declaration, where does it live, which values does it accept, and how is it frozen?
- Options:
  1. **`user-interfaces:` in `givn/config.yaml`, frozen in the change config lock.** It is a project policy value accepting `web`, `tui`, `cli`, `none` as a scalar or list; gain: explicit, hybrid-capable, visible with other project policy, and locked per change; cost: a new validated configuration key; in practice: `duty2cal` declares `[cli, web]`, `watn` `[tui]`, `flugplaner` `[web]`, a library `[none]`.
  2. **A block in `givn/commands.yaml` beside `run:`.** Gain: run-related declarations stay together; cost: the commands file owns executable settings, not product policy; in practice: `run.interfaces` in `commands.yaml`.
  3. **Derive from `run.product_type` and file heuristics.** Gain: no new key; cost: fails on hybrids and TUI versus CLI and lets the design control gates; in practice: `product_type: cli` cannot distinguish `duty2cal` from `watn`.
- Question status: answered — binding planning decision for `visual-interface-contract` (seed Q10).
- Resolution: **option 1**: a top-level `user-interfaces` policy key in `givn/config.yaml` accepts `web`, `tui`, `cli`, `none` as a scalar or a list for hybrids; the bare `interfaces` key is never the declaration and is refused by name; an empty, unknown, duplicate, or mixed `none` declaration is refused without rewriting the file; the declaration is frozen in the change `config-lock.yaml` with the change so a mid-change edit affects later changes only; an absent key means the legacy path with an advisory. Rejected: `run.interfaces` in `givn/commands.yaml` because that file is the executable schema and product policy belongs in `givn/config.yaml`; deriving from `run.product_type` because it cannot separate a hybrid or a TUI from a CLI and would let an agent-written design decide the gates; the bare `interfaces` key because the binding project configuration name is `user-interfaces`.

### D2 (seed Q12) — What must the first UI change of a fresh project establish?

- Context: A fresh `web` or `tui` project must not defer its durable visual structure indefinitely, while a library or API project must stay exempt.
- Question: when must tokens, a design system, at least one screen description, and at least one visual reference step exist?
- Options:
  1. **On the first change once `web` or `tui` is declared; `Visual change: none` is refused while the structure is empty.** Gain: infrastructure is never deferred, non-UI projects unaffected; cost: the first UI change carries structural setup; in practice: the first web change adds `tokens.json`, `design-system.md`, `screens/plan-form.md`, and a visual reference step.
  2. **Let `givn init` scaffold tokens and an empty screen stub.** Gain: structure exists early; cost: placeholder values could be filled or removed without a real screen; in practice: init writes empty tokens and a stub screen.
  3. **Only enforce on the first change that actually renders a screen.** Gain: no setup on backend changes; cost: an agent can declare `Visual change: none` forever; in practice: repeated visual-none changes skip the structure.
- Question status: answered — binding planning decision for `visual-interface-contract` (seed Q12).
- Resolution: **option 1**: the first change on a declared `web` or `tui` project must establish `docs/design/tokens.json`, `docs/design/design-system.md`, at least one `docs/design/screens/<screen>.md`, and at least one visual reference step; while that structure is absent `Visual change: none` is refused; a project starting as a library may declare `user-interfaces: [none]` and later change the declaration when a CLI or web UI is added, from which point the first UI change triggers the requirement; after the structure exists a backend-only change may record `Visual change: none` with a reason; an ISE rebuild never records `Visual change: none`. Rejected: init scaffolding because placeholder design values outlive no real screen; enforcing only on the first rendering change because `Visual change: none` could defer the structure indefinitely.

### D3 (seed Q13) — How is a removed or renamed screen, state, or reference handled?

- Context: Canonical references must have no orphan file and no dead link, while removal or rename is itself a visual change that review must see.
- Question: how does the system handle removal or rename of a screen, state, or reference at review and archive?
- Options:
  1. **The change explicitly lists removed canonical references; review covers the deletion; archive removes them; lint refuses unembedded or orphan files; rename is removal plus a new reference.** Gain: no orphans and one canonical set per screen; cost: deletion is explicit and review covers it; in practice: removing `toc-open` lists both capture-size files and archive deletes them.
  2. **Leave removed files and make lint ignore unembedded images.** Gain: simpler; cost: stale references accumulate and confuse rebuilds; in practice: old state files linger.
  3. **Manual cleanup outside the change.** Cost: untracked drift invisible to review; in practice: a developer deletes an image after archive.
- Question status: answered — binding planning decision for `visual-interface-contract` (seed Q13).
- Resolution: **option 1**: the change's Visual Design Contract explicitly lists removed canonical references with a dedicated syntax (specified in `design.md`); `givn lint --change` validates the listed paths; `visual-diff.md` and review cover the deletion; `givn archive` removes the listed canonical files; `givn lint` refuses any unembedded or orphan reference file and any dead link; a rename is a removal plus a new reference. Rejected: ignoring unembedded files because stale references confuse rebuild comparison and archive; manual cleanup because deletion must be reviewed inside the change.

### D4 (seed Q14) — How are interaction and animation requirements covered?

- Context: Static references show layout, overlays, and frames but not focus flow, keymaps, animation transitions, or reduced motion.
- Question: is a screen description plus `@e2e` behaviour assertions and reduced-motion checks sufficient, or is recorded animation evidence required?
- Options:
  1. **Screen description rules plus `@e2e` assertions on keymap, focus, overlays, and reduced motion; no video evidence.** Gain: testable, text-diffable, no video storage; cost: purely aesthetic motion quality stays a human review judgment; in practice: `vault.md` lists keymap and focus order, `@e2e` checks Tab/Enter/Esc focus restoration, `tokens.json` carries motion values.
  2. **Recorded video or frame sequences per interaction.** Gain: shows transitions directly; cost: heavier storage, review, and comparison, and less stack-agnostic; in practice: a video file per interaction.
  3. **Ignore interaction and animation in the contract.** Gain: smallest surface; cost: interaction regressions pass silently; in practice: no focus or motion contract.
- Question status: answered — binding planning decision for `visual-interface-contract` (seed Q14).
- Resolution: **option 1**: screen descriptions carry required hierarchy, layout, overlays, focus/keymap, and motion sections; `tokens.json` carries motion values with reduced-motion definitions; `@e2e` scenarios assert keymap, focus, overlay open/close, and reduced-motion behaviour; no video evidence is required; an optional human-reviewed motion video may be attached but is never required. Rejected: required video or frame sequences because storage and review cost is not justified and the contract must stay stack-agnostic; ignoring interaction because focus, keymap, and overlay regressions must be asserted.

### D5 (seed Q8, Q9) — Human visual approval policy and un-forgeable receipt

- Context: A configurable approval policy and a terminal-issued receipt bound to the visual evidence digest are a separate seed (`visual-approval`). This seed must complete the visual contract without requiring a human approval receipt and leave clean extension points.
- Question: when is human approval required, where is it configured, and how is approval bound to the reviewed evidence?
- Options:
  1. **Seed 2 owns the approval policy key, `givn visual approve --change <id>`, and the `Visual approval receipt` bound to the visual evidence digest.** Gain: this change delivers completeness, diff generation, reviewer verdict, and archive promotion without a policy migration; cost: review trusts the reviewer verdict until Seed 2 adds the receipt gate; in practice: Seed 1 archives a passing visual change on `VISUAL-REVIEW: PASS` and Seed 2 later adds the receipt requirement.
  2. **Implement approval policy and receipts in this change.** Gain: one delivery; cost: expands scope into the Seed 2 contract and requires policy config and receipt binding now; in practice: this change would add a new `ise.yaml` policy key and approval command.
  3. **Keep only a Markdown verdict line.** Gain: no new command; cost: an agent can forge it, so no human approval proof exists when Seed 2 arrives; in practice: Seed 2 would have to replace the mechanism.
- Question status: out of scope — owned by the `visual-approval` seed change; its proposal and design decide the policy key and receipt contract.
- Resolution: **option 1** for this change: no approval policy configuration, no `givn visual approve`, and no receipt requirement; review verifies completeness, the generated `visual-diff.md`, the reviewer verdict, and the Persona disposition; `design.md` records the extension point where Seed 2 adds approval policy evaluation and receipt verification before archive. Rejected: implementing the receipt now because the binding boundary assigns it to `visual-approval`; relying on a Markdown line alone as the durable approval mechanism because Seed 2 must replace it with a digest-bound terminal receipt.

### D6 (seed Q11) — Legacy project migration

- Context: Existing projects have no declaration and use the legacy evidence layout; a hard cutover would break their next change. Migration changes and baseline import belong to the `migrate-visual-contract` seed; this seed needs safe legacy behavior and an advisory.
- Question: how do existing projects migrate, and which advisory surfaces belong to this change?
- Options:
  1. **Keep the legacy path in this change, report a legacy advisory from `givn status` and `givn lint`, and leave upgrade advisories plus migration to Seed 3.** Gain: no forced rewrite and no duplicate advisory in Seed 3; cost: two layouts coexist until migration; in practice: `duty2cal` on an undeclared checkout keeps its current gates and sees a status advisory.
  2. **Add the upgrade advisory and migration scaffold now.** Gain: upgrade reports the gap immediately; cost: duplicates Seed 3's migration contract and its upgrade behavior; in practice: this change touches `givn upgrade` twice.
  3. **Hard cutover when the new version is installed.** Gain: one layout; cost: existing projects fail their next check until a migration change is written; in practice: `duty2cal` breaks on its next review.
- Question status: carried — owner: the `migrate-visual-contract` change, decided in its proposal and design.
- Resolution: **option 1** for this change: an undeclared project keeps the legacy evidence layout and gate behavior; `givn status` and `givn lint` emit a legacy advisory that changes no exit code; migration, baseline import, and the `givn upgrade` advisory are left to the `migrate-visual-contract` change so Seed 3 does not duplicate them. Rejected: adding the upgrade advisory now because it belongs to the migration seed; a hard cutover because it breaks undeclared projects.

### D7 — Which Givn commands own the visual checks?

- Context: The visual contract adds design validation, durable contract linting, evidence completeness, diff generation, verdict checks, archive promotion, and rebuild verification. Existing canonical commands already own these lifecycle surfaces and must not duplicate contradictory gates.
- Question: which existing command owns each check?
- Options:
  1. **Map each check onto one existing command surface.** Gain: one owner per check, no new top-level command in this seed; cost: several command paths call shared components; in practice: `givn lint` validates the durable contract and reference-step syntax, `givn check design` validates the change contract and affected states, `givn check review` checks evidence, generates `visual-diff.md`, and verifies the verdict and rebuild completeness, and `givn archive` promotes and removes references.
  2. **Add one new `givn visual check` command for all visual checks.** Gain: one entry point; cost: duplicates existing design, review, lint, and archive gates and splits authority; in practice: a developer runs both `givn visual check` and `givn check review`.
  3. **Let every command parse and enforce the contract independently.** Gain: local code per command; cost: contradictory errors and drift; in practice: `lint` and `check design` disagree on the same design.
- Question status: answered — binding planning decision for `visual-interface-contract`.
- Resolution: **option 1**: the design records the command ownership table; shared Components implement the parsing and validation, and each existing command keeps one gate surface (`lint`, `check design`, `check review`, `archive`, `ise`, `status`, `new`, `init`); no new top-level command is added in this seed. Rejected: a new `givn visual check` command because it duplicates canonical gates; independent parsing per command because contradictory gates are forbidden.
