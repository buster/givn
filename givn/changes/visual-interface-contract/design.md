# Design: visual-interface-contract

## Overview

The change gives a project one explicit user interface declaration and makes the visual interface a durable, linted contract. A project declares `user-interfaces` in `givn/config.yaml` as `web`, `tui`, `cli`, or `none` (scalar or list). Declared `web` and `tui` projects carry exactly three durable contract artifacts under `docs/design/` (`tokens.json`, `design-system.md`, and `screens/<screen>.md`, with canonical screen references under `docs/design/screens/<screen>/`). A change on a declared `web` or `tui` project carries a fail-closed `## Visual Design Contract` in `design.md`, an explicit `@e2e` `record visual reference "<canonical path>"` step for every affected screen state and screen capture size, generated `visual-diff.md` review evidence, archive promotion and removal of canonical references, and rebuild visual verification. Served guidance renders exactly one visual contract form for the project or selected change: the declared form for a declared project and the legacy form for an undeclared project. Declared projects refuse legacy fields by name, and undeclared projects receive a non-blocking migration advisory naming `givn 1.1.0`. An undeclared project stays on the legacy path with a status and lint advisory.

Four boundaries define the work:

1. **Declaration boundary.** `user-interfaces` is read and validated by one strict reader. The declaration is frozen in `config-lock.yaml` when a change starts. An absent key is the legacy path. A bare `interfaces` key and every invalid value are refused by name without rewriting `givn/config.yaml`.
2. **Durable contract boundary.** `docs/design/` has one shape: `tokens.json`, `design-system.md`, `screens/<screen>.md`, and canonical `<screen>/<screen-capture-size>--<state>.<ext>` references. There is no manifest and no handbook. Validation is shared by `givn lint`, `givn check design`, `givn check review`, `givn archive`, and Ise retention.
3. **Change evidence boundary.** A declared visual change records its affected `Screens:` states and explicit `Removed references:` in the Visual Design Contract; `@e2e` scenarios record canonical references through the explicit step; change evidence lives under `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.<ext>`; review validates image headers and dimensions, generates `visual-diff.md`, and enforces the verdict and Persona disposition; archive promotes approved references and removes listed canonical files.
4. **Rebuild boundary.** A declared `web` or `tui` rebuild re-records every canonical reference from the retained `@e2e` suite even when the proposal records `Behavior change: none`; canonical references stay frozen; missing, extra, or dimension-invalid evidence refuses; a content difference requires a recorded `Rebuild finding` outcome.

The legacy path is preserved byte-for-behavior for undeclared projects: the existing evidence layout, `Interface: terminal` transcript contract, and existing checks remain. Human approval policy and receipts remain in the `visual-approval` seed; migration and upgrade remain in the `migrate-visual-contract` seed. No new top-level command is added. This change does not rebuild and records no `Ise rebuild decision` and no rebuild axis.

## Decisions

- **Decides D1 (seed Q10):** `user-interfaces` is the only project declaration key, at the top level of `givn/config.yaml`. It accepts a scalar or list of `web`, `tui`, `cli`, and `none`; canonical output sorts values lexicographically; duplicates, an empty value, an unknown value, and `none` mixed with another value are refused by name without rewriting the file; the bare `interfaces` key is refused as a misnamed key. The declaration is recorded in `config-lock.yaml` as `user-interfaces: [...]` when a change starts. A change lock with the key uses the frozen list; a lock without the key (a change created before the declaration existed or without a declaration) resolves the current project declaration. Realized in `src/config/user_interfaces.rs`, `src/config/overlay.rs`, `src/config/lock.rs`, `src/cli/new.rs`, `src/cli/status.rs`, `src/cli/lint/mod.rs`, and `src/cli/init.rs`. Rejected: `run.interfaces` in `givn/commands.yaml` because product policy belongs in `givn/config.yaml`; deriving from `run.product_type` because it cannot represent hybrids or `tui` versus `cli`; the bare `interfaces` key because the binding declaration name is `user-interfaces`.
- **Decides D2 (seed Q12):** on a declared `web` or `tui` project, the first change must establish `docs/design/tokens.json`, `docs/design/design-system.md`, at least one `docs/design/screens/<screen>.md`, and at least one visual reference step. The durable structure predicate is: the two files exist, at least one screen description exists, and at least one `record visual reference` step exists in the current delta or the permanent corpus. While the predicate is false, `Visual change: none` is refused and the refusal names all four missing requirements. A library may start with `user-interfaces: [none]` and later change the declaration to `web`, `tui`, or `cli`; from that point the first UI change runs the same trigger. An ISE rebuild never records `Visual change: none`. Realized in `src/visual/contract.rs`, `src/visual/screens.rs`, `src/visual/reference_steps.rs`, and `src/cli/check.rs`. Rejected: init scaffolding because placeholder design values outlive no real screen; enforcing only on the first rendering change because `Visual change: none` could defer the structure indefinitely.
- **Decides D3 (seed Q13):** the Visual Design Contract carries one `- Removed references:` line holding comma-separated project-relative canonical paths. `givn lint --change` validates that every listed path is a canonical path, exists, and is not embedded by a current screen description; an existing canonical reference dropped from its screen description without a listing is an orphan refusal. `visual-diff.md` lists removed entries; review covers the deletion; archive deletes the listed canonical files; a rename is a removal plus a new reference. Realized in `src/visual/contract.rs`, `src/visual/screens.rs`, `src/visual/diff.rs`, and `src/visual/archive.rs`. Rejected: ignoring unembedded files because stale references confuse rebuild comparison; manual cleanup because deletion must be reviewed inside the change.
- **Decides D4 (seed Q14):** a screen description carries six required sections (`Hierarchy`, `Layout`, `Overlays`, `Focus and keymap`, `Motion`, `References`); interaction rules live there and in `@e2e` assertions on keymap, focus, overlay open or close, and reduced motion; `tokens.json` carries motion values with `reduced_motion`; no video evidence is required, and an optional human-reviewed motion video is never required. Realized in `src/visual/screens.rs`, `src/visual/tokens.rs`, and `assets/instructions/review.md`. Rejected: required video or frame sequences because storage and review cost is not justified and the contract must stay stack-agnostic; ignoring interaction because focus, keymap, and overlay regressions must be asserted.
- **Decides D5 (seed Q8, Q9):** the `visual-approval` seed owns human approval policy, the `givn visual approve --change <id>` command, and the `Visual approval receipt`. This change adds no approval policy key, no approval command, and no receipt gate; review verifies completeness, the generated `visual-diff.md`, the `VISUAL-REVIEW: PASS` verdict, and the Persona disposition, and archive accepts a passing visual change with no receipt. The extension point is one predicate in `src/visual/review.rs` (`VisualReviewGate::for_archive`) plus the archive gate call in `src/cli/archive.rs`; Seed 2 evaluates its policy and receipt before promotion. Realized in `src/visual/review.rs` and `src/cli/archive.rs`. Rejected: implementing receipts now because the binding boundary assigns them to `visual-approval`; relying on a Markdown line alone as the durable approval proof because Seed 2 replaces it with a digest-bound terminal receipt.
- **Decides D6 (seed Q11):** an undeclared project keeps the legacy evidence layout and legacy gate behavior; `givn status` prints `User interfaces: legacy` and the stderr advisory `no user interface declaration`, and `givn lint` emits the advisory `legacy visual path` with an unchanged exit code. Migration, baseline import, and the upgrade advisory remain with the `migrate-visual-contract` seed; this change touches no `givn upgrade` behavior. Realized in `src/config/user_interfaces.rs`, `src/cli/status.rs`, and `src/cli/lint/mod.rs`. Rejected: adding the upgrade advisory now because it belongs to the migration seed; a hard cutover because it breaks undeclared projects.
- **Decides D7:** every check maps onto one existing command surface; shared Components own parsing and validation. `givn lint` (project scope) validates the declaration, the durable contract set, and the Ise keep advisory; `givn lint --change` validates reference steps and removed references; `givn check design` validates the change contract, affected states, the fresh-structure trigger, and keep retention; `givn check review` validates evidence completeness, image dimensions, verdict and Persona, rebuild completeness, and writes `visual-diff.md`; `givn archive` runs the passing visual gate, promotes or removes canonical references, and keeps rebuild references frozen; `givn ise` keeps its command behavior and seeds `docs/design/**`; `givn status` reports the effective declaration; `givn new` freezes it; `givn init` records it; `givn instructions` serves updated guidance. No new top-level command is added. Realized across the modules in Architecture Impact. Rejected: a new `givn visual check` command because it duplicates canonical gates; independent parsing per command because contradictory gates are forbidden.
- **Decides D8:** served visual contract guidance selects exactly one form from the effective declaration: a declared project (the change lock's declaration when `--change` selects a change, otherwise the project declaration) receives only the declared form with `Interface: web | tui | cli | none`, `Screens:`, `Removed references:`, `Visual change: none`, and `Visual change reason:`; an undeclared project receives only the legacy form with `Interface: web | terminal | none`, `Viewports:`, `States:`, and `Design system:`. The renderer adds the `{{#if user_interfaces.declared}}...{{else}}...{{/if}}` instruction/template condition; `givn instructions` resolves the effective declaration for `--change`, and `givn eject` renders artifact templates against the project declaration. Declared projects refuse legacy fields (`Viewports:`, `States:`, `Design system:`) and `Interface: terminal` with named errors pointing at the declared field or value (`Screens:`, `docs/design/design-system.md`, `Interface: tui`); `givn lint --change`, `givn check design`, and declared contract validation enforce the refusal. Undeclared projects keep legacy behavior and emit a non-blocking migration advisory naming `givn 1.1.0` when a change contract carries declared-only markers (`Screens:`, `Removed references:`, `Visual change:`, `Visual change reason:`, `Interface: tui`/`cli`). All legacy visual contract code lives in `src/visual/legacy.rs`; legacy guidance lives only in the `{{else}}` branches of the visual sections of `design.md`, `steps.md`, `specs.md`, `review.md`, and the design and review templates. Realized in `src/skills/render.rs`, `src/cli/instructions.rs`, `src/cli/eject.rs`, `src/visual/legacy.rs`, `src/visual/contract.rs`, `src/cli/lint/mod.rs`, and `src/cli/check.rs`. Rejected: rendering both forms with labels because authors still copy the wrong fields; separate instruction ids because that fragments canonical guidance; scattered per-command legacy branches because the legacy path must be removable in one module and one set of conditional branches.

## Visual Design Contract

- Interface: none
- Viewports: not applicable
- Design system: not applicable
- Persona: developer--primary-user, agent--technical-role, givn-maintainer--owner

The change alters CLI output, served instruction text, configuration parsing, lint, check, archive, and durable project files. It introduces no browser-rendered or terminal-rendered screen; the subject of the change is the visual contract for other projects. A browser driver does not apply because this repository has no changed Web UI surface. The repository keeps its legacy path because its own `givn/config.yaml` does not declare `user-interfaces`; the migration change owns that declaration.

## Use-Case Traceability

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| `declare-user-interfaces`: declare interfaces, validate values, freeze in the lock, report effective interfaces, keep legacy advisory | D1; `src/config/user_interfaces.rs`, `src/config/lock.rs`, `src/cli/status.rs`, `src/cli/lint/mod.rs` | `user-interface-declaration`: "Consumer declares user interfaces and the visual contract gates become active" (`@e2e`) plus the scalar, hybrid, lock, edit, refusal, legacy, `none`, and `cli` scenarios |
| `describe-screens`: tokens schema, contrast, reduced motion, sizes; screen sections, embedded references, orphans, extra files; exactly three durable artifacts | D2, D3, D4; `src/visual/tokens.rs`, `src/visual/screens.rs` | `visual-tokens` and `screen-descriptions`: both `@e2e` validation scenarios plus the refusal outlines and guidance scenarios |
| `create-change`: fail-closed Visual Design Contract, `Visual change: none`, fresh structure, declared-interface match | D2; `src/visual/contract.rs`, `src/cli/check.rs` | `visual-design-contract`: the design guidance, omission, `Interface: none`, mismatch, missing `Screens`, backend-only, reason, fresh-structure, `none`-to-`web`, ISE rebuild, and legacy scenarios |
| `create-change`: explicit visual reference step, canonical path, duplicate refusal, `@e2e` requirement, affected-state completeness | D3; `src/visual/reference_steps.rs` | `visual-reference-step`: "Consumer records a visual reference step and validates its canonical path" (`@e2e`) plus malformed, duplicate, non-`@e2e`, missing, undeclared-state, fresh-change, and guidance scenarios |
| `create-change`: rebuild visual verification obligation and `Rebuild finding` classification | D2, D3; `src/visual/rebuild.rs`, `assets/instructions/design.md`, `assets/instructions/review.md` | `ise-rebuild-decision` and `rebuild-finding`: the declared rebuild contract and the two ISE-gated guidance scenarios on the ISE-enabled fixture |
| `verify-change`: declared evidence layout, completeness, image header, dimensions, verdict, Persona, removed references, `visual-diff.md` | D3, D5; `src/visual/review.rs`, `src/visual/diff.rs`, `src/integrity_hook.rs` | `visual-review-gate` and `visual-diff-report`: every refusal and pass scenario plus "Consumer reads the generated visual diff report for an affected screen state" (`@e2e`) |
| `archive-change`: visual gate, promotion, replacement, removal, rename, orphan refusal, frozen rebuild references, `none` and legacy exemptions | D3, D5; `src/visual/archive.rs`, `src/cli/archive.rs` | `archive-proof` and `screen-reference-promotion`: the two archive-proof scenarios and the promotion/refusal scenarios plus "Consumer archives a visual change and the approved references are promoted" (`@e2e`) |
| `configure-ise`: `docs/design` keep coverage advisory and check-design refusal; scaffold seed and frozen check | D1; `src/visual/retention.rs`, `src/cli/lint/ise_config.rs`, `src/ise/scaffold.rs` | `ise-config`: advisory, refusal, accepted, and scaffold-seed scenarios |
| `rebuild-in-working-tree`: every canonical reference re-recorded and compared; difference requires `Rebuild finding` | D2, D3; `src/visual/rebuild.rs` | `verify-rebuild-visuals` and `check-frozen-specification`: all rebuild comparison, extra, dimension, finding, and frozen-description scenarios plus "Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared" (`@e2e`) |
| `initialize-project`: `--user-interfaces`, prompt, legacy default, `none`, refusal before write, no scaffold | D1; `src/cli/init.rs`, `src/main.rs`, `assets/config.yaml.tmpl` | `initialize-a-project`: all seven new init scenarios |
| `obtain-effective-guidance`: design, steps, and review instructions serve the declared rules | D3, D4; `assets/instructions/design.md`, `steps.md`, `review.md`, `specs.md` | The guidance scenarios in `visual-design-contract`, `visual-tokens`, `visual-reference-step`, `screen-descriptions`, `ise-rebuild-decision`, `rebuild-finding`, and `visual-review-gate` |

### Persona disposition

`Interface: none` exempts this change from the `PERSONAS:` review gate; no artificial `PERSONAS:` entry is recorded. The confirmed Personas are review lenses for the CLI text and durable documents this change modifies.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Declares user interfaces, seeds tokens and screen descriptions, reads status, lint, design, review, and archive output. | D1, D2, D3; declaration, token, screen, design, review, and archive scenarios |
| `agent--technical-role` | Follows the served design, steps, and review guidance and records the change contract and reference steps. | D2, D3, D4; guidance scenarios and reference-step scenarios |
| `givn-maintainer--owner` | Maintains one declaration reader, the durable contract shape, the gate mapping, and legacy preservation. | D1-D7; component table, constraint updates, and unit tests |
| `external-contributor--open-source-consumer` | Maintains consumer projects with `docs/design/` and expects the legacy path to stay safe until migration. | D6; legacy advisory and legacy archive scenarios |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing project pin; no new toolchain or edition change. |
| Test runner and Gherkin harness | Existing `cargo nextest` / `cargo test` and `cucumber` 0.23 per `Cargo.lock` | Existing locked dependencies; no new dependency. |
| JSON and YAML parsing | Existing `serde_json`, `serde_yaml_ng`, `quick-xml` per `Cargo.lock` | Reuse existing locked crates; no new dependency. |

No new crate is added. PNG and SVG headers are read with a small internal parser using the existing byte and XML facilities; this keeps the single feature-free binary boundary. The test runner commands remain `./run-tests.sh --non-e2e` (non-`@e2e` scenarios across `givn/specs/**` and the change specs selected by `GIVN_FEATURES`) and `./run-tests.sh --e2e` (the standalone `e2e` package). Single-scenario invocation is `GIVN_FEATURES=givn/changes/visual-interface-contract/specs cargo test --locked --test features_runner -- --exact '<usecase>/<capability>.feature::<scenario title>'`.

## Architecture Impact

```mermaid
flowchart LR
  CFG["givn/config.yaml user-interfaces"] --> UID["UserInterfaceDeclaration"]
  LOCK["config-lock.yaml user-interfaces"] --> UID
  TOK["docs/design/tokens.json"] --> VT["VisualTokens"]
  DES["docs/design/screens/*.md"] --> SD["ScreenDescriptions"]
  VT --> SD
  DESIGN["design.md Visual Design Contract"] --> VC["VisualDesignContract"]
  DELTA[".feature record visual reference"] --> RS["VisualReferenceSteps"]
  UID --> VC
  SD --> VC
  SD --> RS
  VC --> GD["givn check design"]
  RS --> GD
  SD --> LINT["givn lint"]
  VT --> LINT
  RET["VisualRetention"] --> LINT
  RET --> GD
  GD --> REVIEW["VisualReviewGate"]
  RS --> REVIEW
  VC --> REVIEW
  REVIEW --> DIFF["VisualDiffReport"]
  REVIEW --> REBUILD["RebuildVisuals"]
  DIFF --> CR["givn check review"]
  REBUILD --> CR
  REVIEW --> ARCH["givn archive"]
  RBUILD["ScreenReferencePromotion"] --> ARCH
  UID --> STATUS["givn status / givn new / givn init"]
```

Affected modules and assets:

| Location | Change |
|---|---|
| `src/config/user_interfaces.rs` | New strict `user-interfaces` declaration reader and validator. |
| `src/config/overlay.rs` | Recognizes `user-interfaces`, validates it, and refuses the bare `interfaces` key by name. |
| `src/config/lock.rs` | Adds optional `user-interfaces` to the write/read lock, freeze lookup, legacy fallback, and no drift comparison for the declaration. |
| `src/visual/` | New module tree for token, screen, contract, reference-step, review, diff, rebuild, archive, and retention Components plus internal path and image helpers. |
| `src/visual/legacy.rs` | Legacy boundary: legacy `VisualContract` parser, `LegacyVisualContract` declared-form refusal and `givn 1.1.0` migration advisory, legacy evidence/verdict/Persona review gate. Removal is the module plus its re-exports and the `{{else}}` guidance/template branches. |
| `src/integrity_hook.rs` | Dispatches declared projects to the new visual review gate, delegates the legacy review gate to `src/visual/legacy.rs`, and keeps the legacy path unchanged. |
| `src/cli/lint/mod.rs` | Project and change visual findings, legacy advisory, `givn 1.1.0` migration advisory, declared-format refusal, exit codes, and JSON/prose rendering. |
| `src/cli/check.rs` | `check design` visual contract gate, declared-format refusal, legacy migration advisory, and `check review` integration. |
| `src/cli/instructions.rs`, `src/skills/render.rs`, `src/cli/eject.rs` | `user_interfaces.declared` render condition, effective declaration resolution for `--change`, and template conditional rendering on eject. |
| `src/cli/archive.rs` | Visual promotion/removal plan, resume allowances, candidate publication of `docs/design`, and rebuild freeze. |
| `src/cli/status.rs` | Reports effective interfaces and the legacy advisory. |
| `src/cli/init.rs`, `src/main.rs` | `--user-interfaces` flag, interface prompt, pre-write validation, config write, and declared-project guidance. |
| `src/cli/new.rs` | Freezes the declaration in the new change lock. |
| `src/cli/lint/ise_config.rs` | Advisory for durable visual files outside `keep:`. |
| `src/visual/retention.rs` | Check-design refusal when an `ise`-effective declared visual change lacks `keep:` coverage. |
| `assets/config.yaml.tmpl`, `docs/reference.md` | Document and explain the `user-interfaces` key and init flag. |
| `assets/instructions/design.md`, `steps.md`, `review.md`, `specs.md` | Serve the declared contract fields, three artifacts, canonical path, evidence location, and interaction assertions unconditionally; serve the rebuild visual obligation and `Rebuild finding` classification inside `{{#if addons.ise}}...{{/if}}`. |
| `assets/templates/design.md`, `review.md` | Example fields for the declared contract and visual diff review. |
| `docs/glossary.md`, `docs/domain-model.md` | Record the new glossary terms and the structural impact on the Project configuration and Change aggregates. |
| `docs/arc42/` | Affected chapters and ADR amendments recorded in `arc42.md`. |

### Component interfaces and Components

The architecture-principles rule applies: the change has multiple external boundaries (CLI, project filesystem, SCM publication) and complex business rules, so the new responsibilities are separated Components. Each Component interface is consumer-shaped and named by its consumer use case. `src/visual/mod.rs` declares the modules; `src/visual/paths.rs` and `src/visual/image.rs` are internal helpers with no Component interface. `src/integrity_hook.rs` remains the legacy adapter.

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `UserInterfaceDeclaration` | declare-user-interfaces | `givn init`, `givn status`, `givn lint`, `givn new` lock, `givn check design`, `givn check review`, `givn archive` | `src/config/user_interfaces.rs` | A second declaration source (for example commands.yaml) or a per-change override beyond the config lock |
| `VisualTokens` | describe-screens (visual-tokens) | `givn lint`, `givn check design`, `givn check review`, `ScreenDescriptions` | `src/visual/tokens.rs` | A second token format or token family with different validation |
| `ScreenDescriptions` | describe-screens (screen-descriptions) | `givn lint`, `givn check design`, `givn check review`, `givn archive`, `VisualDesignContract` | `src/visual/screens.rs` | A second durable screen artifact format, a component catalogue, or a manifest |
| `VisualDesignContract` | create-change (visual-design-contract) | `givn check design`, `givn check review`, `givn archive` | `src/visual/contract.rs` | A second change-contract format or an approval receipt competing for the contract |
| `VisualReferenceSteps` | create-change (visual-reference-step) | `givn lint --change`, `givn check design`, `givn check review`, `givn archive` | `src/visual/reference_steps.rs` | A second reference-step syntax, tag-based image recording, or automatic end-of-scenario image recording |
| `VisualReviewGate` | verify-change (visual-review-gate) | `givn check review`, `givn archive` | `src/visual/review.rs` | An approval-policy or receipt gate, or non-image evidence |
| `VisualDiffReport` | verify-change (visual-diff-report) | `givn check review`, `givn archive` | `src/visual/diff.rs` | A second report format or an external viewer |
| `RebuildVisuals` | rebuild-in-working-tree (verify-rebuild-visuals) | `givn check review`, `givn archive` | `src/visual/rebuild.rs` | A second rebuild visual evidence source or a non-canonical comparison target |
| `ScreenReferencePromotion` | archive-change (screen-reference-promotion) | `givn archive` | `src/visual/archive.rs` | Promotion to a second store or a remote asset host |
| `VisualRetention` | configure-ise (ise-config) | `givn lint`, `givn check design` | `src/visual/retention.rs` | Retention rules beyond `keep:` coverage or a second retained visual store |

The existing `check-specification-health`, `archive-proof`, `ise-rebuild-decision`, `rebuild-finding`, `initialize-a-project`, and `check-frozen-specification` capabilities keep their existing surfaces and consume these interfaces through their owning commands. The authoring-only use cases `create-change` and `rebuild-in-working-tree` add no external adapter. The SCM adapter remains `src/scm.rs`; archive publication includes the visual paths through its existing witness-bounded `publish` method.

### Legacy visual contract boundary

Legacy handling is isolated so it can be deleted in one pass:

- Code: `src/visual/legacy.rs` owns `VisualContract`, `VisualInterface`, `parse_visual_contract`, `LegacyVisualContract::refuse_in_declared_project`, `LegacyVisualContract::migration_advisory`, and the legacy visual review gate. `src/integrity_hook.rs` keeps only a thin re-export of the public legacy helpers plus the declared/legacy dispatch; `scenario_slug` lives in the shared `src/visual/paths.rs` and is re-exported for existing callers.
- Guidance: legacy prose appears only in the `{{else}}` branches of the visual sections in `assets/instructions/{design,steps,specs,review}.md` and `assets/templates/{design,review}.md`. Declared prose appears only in the `{{#if user_interfaces.declared}}` branch. Shared style, classification, verdict, and Persona rules sit outside the branch.
- Conditions: `{{#if user_interfaces.declared}}` is an instruction/template-only condition resolved from `UserInterfaceDeclaration::effective_for_change` when a change context exists and `UserInterfaceDeclaration::load` otherwise; skill templates reject it fail-closed.
- Removal trigger: once `migrate-visual-contract` removes the legacy path, delete `src/visual/legacy.rs`, its re-exports, the legacy `{{else}}` branches, and the legacy advisories in `src/cli/lint/mod.rs` and `src/cli/check.rs`. Declared code does not import legacy-specific parsing or fields.

## Data Model Changes

### Project declaration and change lock

`givn/config.yaml` gains one top-level key:

```yaml
user-interfaces: [cli, web]
# or scalar: user-interfaces: tui
```

`UserInterfaceDeclaration` parses the raw top-level value before the manifest is used. Validation rules:

- values are exactly `web`, `tui`, `cli`, `none`;
- a scalar is accepted; a sequence is accepted; an empty scalar, empty sequence, or non-scalar entry is refused;
- duplicates, unknown values, and a sequence mixing `none` with another value are refused;
- canonical serialization sorts accepted values and writes a flow list when more than one value exists;
- the bare top-level `interfaces` key is refused by name with a message naming `user-interfaces`;
- `load` never writes the file, so a refusal leaves bytes identical.

`config-lock.yaml` gains one optional top-level key:

```yaml
user-interfaces: [cli, web]
```

`AddonLock` gains `user_interfaces: Option<Vec<String>>` serialized as `user-interfaces` and omitted when absent. A new lock writes the canonical list when the project declares interfaces and omits the key for the legacy path. `effective_for_change` returns the lock list when the key is present, and the current project declaration when the lock is absent or omits the key (a pre-declaration change keeps working, and the declaration introduced during the change activates the gate). `config::lock::check` does not compare this key as add-on drift: editing the declaration mid-change is allowed and affects later changes; the active change keeps the frozen list when its lock recorded one.

### Durable visual contract

`docs/design/tokens.json` is a JSON object with this shape:

```json
{
  "color": { "surface": "#ffffff", "text": "#14171c" },
  "spacing": [4, 8, 12, 16],
  "typography": [12, 14, 16, 20],
  "motion": { "duration_ms": 120, "easing": "ease-out", "reduced_motion": "none" },
  "contrast": [
    { "foreground": "text", "background": "surface", "minimum": 4.5 }
  ],
  "screen_capture_sizes": {
    "web": ["360x780", "1920x1080"],
    "tui": ["80x24", "120x40"]
  }
}
```

Validation names the token key in every refusal:

| Key | Rule |
|---|---|
| file | Valid JSON object; invalid JSON names `docs/design/tokens.json`. |
| `color` | Object of role names to CSS hex colors (`#rgb` or `#rrggbb`); invalid names `color`. |
| `spacing` | Non-negative numbers; a negative value names `spacing`. |
| `typography` | Positive numbers; invalid names `typography`. |
| `motion` | Object with a `reduced_motion` member; missing names `reduced_motion`. |
| `contrast` | Each pair references existing color roles, has a positive `minimum`, and the WCAG relative-luminance ratio is at least the minimum; failure names `contrast`. |
| `screen_capture_sizes` | Object keyed by `web` and/or `tui`; entries match `<width>x<height>` with positive integers; a malformed value names `screen_capture_sizes`. A declared `web` project requires `360x780` and `1920x1080`; a declared `tui` project requires `80x24` and `120x40`. Missing a required size names that size. |

`docs/design/design-system.md` is required and non-empty for a declared visual project. `docs/design/screens/<screen>.md` is a screen description with these exact headings: `## Hierarchy`, `## Layout`, `## Overlays`, `## Focus and keymap`, `## Motion`, `## References`. Each section must be non-empty. The `References` section must contain at least one Markdown image or link whose target is `<screen>/<screen-capture-size>--<state>.<ext>`, and every Markdown target matching `<other>/<size>--<state>.<ext>` must name the owning screen. A canonical reference file is `docs/design/screens/<screen>/<screen-capture-size>--<state>.<ext>` with PNG or SVG; `<screen>` and `<state>` are lowercase kebab-case, `<screen-capture-size>` is `<width>x<height>` declared in the project's tokens for the applicable declared interface, and the file must be referenced by exactly one screen description. Any other file under `docs/design/` is refused, naming its project-relative path. Validation reads existing bytes only.

For an active change, validation accepts two allowances so the change can create or delete pending references before archive:

- a canonical reference target embedded by a current screen description but not yet present is accepted when the change's delta specs contain a visual reference step targeting that exact canonical path;
- an existing canonical reference file not embedded by a current screen description is accepted when it is listed under `- Removed references:` in the current design and the change is active; otherwise it is an orphan.

`docs/design` file names are validated project-wide by `givn lint`; change-scoped `givn lint --change` applies the same rules with the pending and removed allowances. A dead link, a cross-screen reference, a malformed file name, an orphan not listed as removed, or an extra file is refused with a message containing the offending project-relative path (or its relative screen path) and the relevant screen or item name.

### Visual Design Contract syntax

For a declared `web` or `tui` project, `design.md` carries:

```markdown
## Visual Design Contract

- Interface: web
- Screens: reader (default, toc-open), vault (default)
- Removed references: docs/design/screens/reader/1920x1080--toc-open.png
```

or, for a backend-only change:

```markdown
## Visual Design Contract

- Visual change: none
- Visual change reason: no rendered screen changes
```

Parsing rules:

- fenced code blocks and HTML comments are ignored through `state::actual_markdown`; a quoted example never satisfies or triggers the gate;
- the section is required for a declared `web` or `tui` change; a missing section refuses with a message containing `Visual Design Contract`;
- `Interface:` accepts `web`, `tui`, `cli`, and `none` in a declared project; the legacy `Interface: terminal` form is refused with a message naming `Interface: terminal` and `tui`; a declared `web` or `tui` change refuses `Interface: none` with a message containing `Interface: none`; an interface outside the change's effective declared set refuses with a message containing `Interface` and the declared interface value;
- a declared project's contract refuses the legacy `Viewports:`, `States:`, and `Design system:` fields with named errors pointing at `Screens:`, `docs/design/design-system.md`, or the declared field; an undeclared project's contract keeps the legacy parser and emits a non-blocking migration advisory naming `givn 1.1.0` when it carries declared-only markers;
- `Screens:` is required unless `Visual change: none` is recorded; each entry is `<screen> (<state>[, <state>...])`; a missing line refuses with `Screens`;
- `Visual change: none` is refused for an ISE rebuild (any rebuild decision in the design or a rebuild decision record) with `Visual change`; it requires a non-empty `Visual change reason:` line or refuses with `Visual change reason`; it is refused while the durable structure predicate is false with messages naming `docs/design/tokens.json`, `docs/design/design-system.md`, `docs/design/screens/`, and `visual reference step`;
- `Removed references:` is optional; its comma-separated entries must be canonical paths.

### Visual reference step and evidence paths

The reference step is the Gherkin step value:

```text
record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.<ext>"
```

Only a scenario tagged `@e2e` (or a scenario in an `@e2e` feature) may contain it. Every matching step in a change's delta specs must have a valid canonical path; duplicate targets across the change refuse; a step outside an `@e2e` scenario refuses with a message containing `@e2e`. The canonical target maps to change evidence by replacing the `docs/design/screens/` prefix with `evidence/visual/screens/`, relative to the active change directory:

```text
docs/design/screens/reader/1920x1080--toc-open.png
-> givn/changes/<id>/evidence/visual/screens/reader/1920x1080--toc-open.png
```

For a visual change, the `Screens:` entries and the change's tokens define the required target set: every screen state for every screen capture size declared for the project's visual interface(s). `givn check design` refuses a missing target naming the screen and state, and refuses a reference step naming a screen state absent from `Screens:` naming that screen and state. On a fresh declared `web` or `tui` change, a missing reference step includes `visual reference step` in the refusal.

### Evidence image validation

PNG validation reads the 8-byte signature `89 50 4E 47 0D 0A 1A 0A` and the IHDR width and height at offsets 16 and 20 (big-endian `u32`). SVG validation reads the root element's `width` and `height`, or the `viewBox` width and height when the attributes are absent. A zero-byte file is refused as empty; an invalid header or unparseable SVG is refused naming the canonical path; a file whose parsed width and height differ from the `<width>x<height>` in the declared screen capture size is refused naming that size (for example `100x100` versus `1920x1080`, or `80x24` versus `120x40`). For a `web` reference `.png` is expected; for a `tui` reference `.svg` is expected; the extension is read from the canonical path and both supported formats are checked by content, not by file name alone.

### Visual diff report

`givn check review --change <id>` writes `givn/changes/<id>/visual-diff.md` fresh on every run for a declared visual change or rebuild. The report is deterministic Markdown:

```markdown
# Visual diff report: <change>

| Status | Canonical screen reference | Visual evidence |
|---|---|---|
| new | docs/design/screens/reader/1920x1080--default.png | evidence/visual/screens/reader/1920x1080--default.png |
| changed | docs/design/screens/reader/1920x1080--toc-open.png | evidence/visual/screens/reader/1920x1080--toc-open.png |
| removed | docs/design/screens/reader/1920x1080--toc-open.png | |
```

A target whose canonical file does not exist before the change is `new`; one whose canonical file exists is `changed`; every listed removed reference is `removed`; a rebuild lists every canonical reference. Existing stale content is overwritten before any finding is returned.

### Rebuild visual verification

A change is a rebuild for visual verification when its design records a rebuild decision (`Rebuild scope:`, `Rebuild access:`, `Rebuild outcome:`, or an enforced `Rebuild decision: rebuild`). On a declared `web` or `tui` project the canonical reference set is every valid canonical file under `docs/design/screens/`. Review refuses missing fresh evidence, an extra fresh reference with no canonical target, and invalid dimensions; it compares fresh evidence bytes with canonical bytes. A byte difference requires `review.md` to contain a `Rebuild finding:` line with one of `spec gap`, `implementation bug`, `e2e test bug`, or `irrelevant deviation`; otherwise review refuses naming `Rebuild finding`. Canonical references are never overwritten during a rebuild, and archive leaves them unchanged. A pure rebuild (`Behavior change: none`) is not exempt: it re-records every canonical reference from the retained `@e2e` suite.

### Internal types

```rust
pub(crate) enum UserInterface { Web, Tui, Cli, None }

pub(crate) enum UserInterfaces {
    Legacy,
    Declared(Vec<UserInterface>),
}

pub(crate) struct CanonicalReference {
    pub(crate) screen: String,
    pub(crate) size: ScreenCaptureSize,
    pub(crate) state: String,
    pub(crate) extension: ReferenceExtension,
}

pub(crate) struct VisualContractSection {
    pub(crate) interface: Option<String>,
    pub(crate) screens: Vec<ScreenStates>,
    pub(crate) removed_references: Vec<String>,
    pub(crate) visual_change_none: bool,
    pub(crate) visual_change_reason: Option<String>,
}

pub(crate) struct VisualFinding {
    pub(crate) path: String,
    pub(crate) message: String,
}
```

`CanonicalReference` and `ScreenCaptureSize` live in `src/visual/paths.rs`; `ImageHeader` and the PNG/SVG readers live in `src/visual/image.rs`. The existing `src/integrity_hook.rs` public `parse_visual_contract` and `scenario_slug` functions stay available for the legacy path and existing step helpers; `src/visual/legacy.rs` owns the legacy contract parser, legacy field checks, migration advisory, and legacy review gate behind one removal boundary.

## Command Ownership and Surface Behavior

| Command | Owned check |
|---|---|
| `givn lint` (project scope) | Validates the `user-interfaces` declaration and refuses invalid values by name without rewriting `givn/config.yaml`; reports the legacy advisory (`legacy visual path`) with exit code unchanged; emits the non-blocking migration advisory naming `givn 1.1.0` for an undeclared active change whose contract carries declared-only markers; validates the durable `docs/design/` contract for declared `web`/`tui` projects; refuses missing `tokens.json` or `design-system.md`, invalid tokens, missing screen sections, dead links, cross-screen references, malformed reference names, orphans, and extra files; reports the `ise` keep advisory for uncovered `docs/design` files. |
| `givn lint --change <id>` | Refuses legacy contract fields in a declared project with a named error; emits the non-blocking `givn 1.1.0` migration advisory for declared-only markers in an undeclared project; validates reference-step syntax, duplicates, `@e2e` membership, removed-reference canonical paths/existence/non-embedding, and orphan allowances for the active change. |
| `givn check design --change <id>` | Runs the existing ISE design gate, then for a declared `web`/`tui` change validates the declared Visual Design Contract form (refusing legacy fields and `Interface: terminal` by name with the correct declared field or value), interface match, `Screens:`, `Visual change: none` reason/structure/rebuild rules, durable contract validity, affected state/size reference-step completeness, and Ise keep retention; for a declared `cli`/`none` change with a contract it refuses legacy fields; for an undeclared change it emits the `givn 1.1.0` migration advisory when declared-only markers appear, without changing the exit code. |
| `givn check review --change <id>` | Runs the existing review gates; for a declared visual change validates evidence completeness, image headers and dimensions, verdict and confirmed Persona, removed references, rebuild completeness and `Rebuild finding`, writes `visual-diff.md`, and leaves the legacy path unchanged. |
| `givn archive --change <id>` | Runs the static review gate and visual review gate, refuses an orphan or invalid removal before mutation, promotes evidence for a non-rebuild declared visual change, removes listed canonical references, keeps canonical references frozen for a rebuild, validates the resulting contract, and publishes `docs/design` in the candidate revision. |
| `givn ise clean` / `givn ise check --since` | Unchanged command behavior; `docs/design/**` is seeded by the existing scaffold and compared through the existing `keep:` matcher. |
| `givn status` | Prints `User interfaces: <values|legacy>` using the change lock when `--change` selects a change and the project declaration otherwise; prints the legacy advisory to stderr when undeclared. |
| `givn new <id>` | Writes the current declared `user-interfaces` list to the new change's `config-lock.yaml`; omits the key for the legacy path. |
| `givn init` | Accepts `--user-interfaces` and an interactive answer, validates before the first write, writes the canonical `user-interfaces` block only when declared, keeps no declaration when unset, never scaffolds `docs/design`, and prints the three durable artifact paths for declared `web`/`tui`. |
| `givn instructions` | Serves exactly one visual contract form per project or selected change: the declared form when the effective declaration is declared and the legacy form when it is absent; resolves the effective declaration for `--change`; no new instruction id or command. |

### Effective declaration resolution

`UserInterfaceDeclaration::effective_for_change(project_root, change_dir)` reads the change's lock when present. If the lock records `user-interfaces`, that list is the change's effective declaration; a mid-change edit to `givn/config.yaml` changes later changes only. If the lock is absent or omits the key, the current project declaration is used. A project with no key resolves `Legacy`. A refused project declaration returns a named error before any gate reads the manifest, and every caller preserves the file bytes.

### Gate dispatch by declaration

| Effective declaration | Durable contract required | Change contract | Review and archive |
|---|---|---|---|
| Legacy (no key) | No | Existing behavior: absent contract is exempt, `Interface: none` is exempt, `Interface: web`/`terminal` use the legacy `evidence/visual/<scenario-slug>/` layout | Existing behavior unchanged; legacy advisory on status and lint |
| `none` | No | No visual contract required | No visual evidence or promotion |
| `cli` | No | `Interface: cli` uses the transcript contract; a design without a contract stays exempt | Transcript evidence at the legacy evidence path, `VISUAL-REVIEW: PASS`, and a confirmed Persona when the contract is present; no screen references or tokens |
| `web` / `tui` (including hybrids with `cli`) | Yes, for the first UI change and every lint run | Fail-closed Visual Design Contract, reference steps per affected state/size, removed references | Evidence under `evidence/visual/screens/`, image headers/dimensions, `visual-diff.md`, verdict, Persona, rebuild completeness, archive promotion/removal |

When a hybrid declaration is `[cli, web]`, the web contract gates apply to a web change and the cli transcript contract applies to a cli change; the change's `Interface:` must be one of the declared values. A declaration of `[web, tui]` accepts an `Interface: web` or `Interface: tui` change and uses the union of both declared capture-size sets for affected reference steps.

## Archive Promotion and Resume

`givn archive --change <id>` computes a `VisualArchivePlan` before mutation for a declared `web` or `tui` non-rebuild change:

- promotions: each canonical target from the change's reference steps and affected `Screens:` maps to its evidence file; the plan refuses a missing evidence file;
- removals: each `Removed references:` path must be a canonical path, exist, and not be embedded by a current screen description;
- validation: applying the plan hypothetically must leave a valid durable contract (no dead link, no orphan, no extra file).

On the fresh path the plan is computed before the move and receipt write. After the change is moved and the delta merge is applied, `ScreenReferencePromotion::apply` copies evidence bytes to each canonical path (creating parent directories), removes each listed canonical file (treating an already-removed listed file as idempotent on resume), removes empty screen directories when their last canonical reference is removed, and revalidates the contract. For a rebuild the plan is empty: canonical references stay frozen. The archive candidate publication includes `docs/design` when it has dirty paths; `publish_candidate` adds `"docs/design"` to its pathspec only when the backend reports a dirty path under that prefix. On resume, the deterministic plan's promotion and removal paths are added to the `ensure_clean_allowed` allowed list so an interrupted promotion can be republished; any other dirty path still blocks. The finalization guard remains unchanged because the candidate commit contains `docs/design`.

## Ise Retention and Frozen Specification

`VisualRetention` reads the durable contract files under `docs/design/` and the strict Ise configuration only while `ise` is effective for the project/change:

- `givn lint` adds the advisory finding `ise_config_docs_design_unretained` (severity Advisory) when any `docs/design/` file matches no `keep:` entry. The finding names `docs/design/` and `ADVISORY` renders through the existing prose path; exit stays 0.
- `givn check design` refuses a declared `web` or `tui` change whose durable `docs/design/` files are not all retained by `keep:`, naming `docs/design/`; the refusal is when `ise` is effective for the change.
- `src/ise/scaffold.rs` already declares `docs/design/**` as a directory seed; `SEED_ENTRIES` stays unchanged and the existing test proves the seed when a file exists.
- `givn ise check --since` needs no new code: `docs/design/**` in `keep:` makes screen descriptions and canonical references part of the frozen Specification and the existing comparison reports changed, missing, or added paths.

## Instruction, Template, and Documentation Edits

| Artifact | Change |
|---|---|
| `assets/instructions/design.md` | Serve exactly one visual contract form through `{{#if user_interfaces.declared}}...{{else}}...{{/if}}`: the declared branch carries `Interface: web | tui | cli | none`, `Screens:`, `Removed references:`, `Visual change: none`, `Visual change reason:`, the three durable artifacts (`docs/design/tokens.json`, `docs/design/design-system.md`, `docs/design/screens/`) with `no manifest`/`no handbook`, `record visual reference` with the canonical path and `evidence/visual/screens/`, and the `visual verification obligation` for `every canonical` reference on rebuilds even with `Behavior change: none` inside standalone `{{#if addons.ise}}...{{/if}}` lines; the legacy `{{else}}` branch carries `Interface: web | terminal | none`, `Viewports:`, `States:`, `Design system:`, `evidence/visual/<scenario-slug>/<viewport>.png`/`transcript.txt`, `final-state`, `screenshots per viewport`, frozen animations, and `reports/`. Keep shared style, classification, and improvement rules outside the branch. |
| `assets/instructions/steps.md` | Serve the declared `record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.<ext>"` step and `evidence/visual/screens/` layout in the declared branch; keep the legacy `evidence/visual/<scenario-slug>/`, `<viewport>--<state>.png`, `transcript.txt`, `final-state`, frozen animations, and `reports/` text in the legacy `{{else}}` branch. |
| `assets/instructions/review.md` | Serve the declared evidence layout, `visual-diff.md`, `no Visual approval receipt`, interaction review (keymap, focus, overlay, reduced motion, optional, not required), and the ISE-gated rebuild visual difference and four `Rebuild finding` outcomes (inside standalone `{{#if addons.ise}}...{{/if}}` lines) in the declared branch; keep the legacy contract-viewport/transcript evidence wording in the legacy `{{else}}` branch; keep the vision, verdict, Persona, deferral, and improvement rules shared. |
| `assets/instructions/specs.md` | Serve the declared reference-step and `evidence/visual/screens/` evidence layout in the declared branch; keep the legacy viewport, `<viewport>--<state>.png`, `transcript`, and `evidence/visual/<scenario-slug>/` layout in the legacy `{{else}}` branch; keep the canonical `@e2e` policy wording and baseline shared. |
| `assets/instructions/design-review.md` | Require `Interface:` plus `Screens:`/`Visual change: none` for a declared project and `Interface:` plus viewports for an undeclared project; keep the Persona rules neutral. No new instruction id or command. |
| `assets/templates/design.md` | Render exactly one contract form: the declared `Interface: web | tui | cli | none`, `Screens:`, `Removed references:`, `Visual change: none`, `Visual change reason:`, and three durable artifact paths in the declared branch; the legacy `Interface: web | terminal | none`, `Viewports:`, `States:`, and `Design system:` fields in the legacy `{{else}}` branch. |
| `assets/templates/review.md` | Render the declared evidence path and `visual-diff.md` in the declared branch and the legacy `<scenario-slug>` evidence layout in the legacy `{{else}}` branch; keep `VISUAL-REVIEW: PASS`, `PERSONAS:`, and the deferral markers shared. |
| `src/skills/render.rs`, `src/cli/instructions.rs`, `src/cli/eject.rs` | Add the `user_interfaces.declared` condition, resolve the effective declaration for served instructions with `--change`, and render artifact template conditionals on eject. |
| `src/visual/legacy.rs` | Localized legacy boundary: legacy contract parser, declared-format refusal, migration advisory, and legacy review gate. Delete this module and the `{{else}}` branches to remove legacy support. |
| `assets/config.yaml.tmpl` | Document the `user-interfaces` key, values, scalar/list grammar, and legacy absence. |
| `docs/reference.md` | Document `givn init --user-interfaces`, the `user-interfaces` key and lock field, lint/check/review/archive behavior, `docs/design/` artifacts, and `visual-diff.md`. |
| `docs/glossary.md` | Add `Visual Design Contract` and `Visual evidence` definitions beside the existing visual terms. |
| `docs/domain-model.md` | Record the declaration and durable visual contract in the Project configuration aggregate and the change contract and visual evidence in the Change aggregate; add the Change -> Project configuration relationship for the frozen declaration. |

The rebuild visual verification obligation in `design.md` and the rebuild visual difference bullet in `review.md` stay inside standalone `{{#if addons.ise}}...{{/if}}` directive lines nested in the declared branch, so a project without effective ISE receives no ISE-only rebuild guidance and an undeclared project receives no declared rebuild guidance. The `ise-rebuild-decision` and `rebuild-finding` guidance scenarios run on a declared ISE-enabled fixture (`a declared web project with a complete valid visual contract and \`ise\` effective`), and the permanent `Printed guidance omits the opt-in ise rules` scenario continues to check the non-ISE output. `user_interfaces.declared` is an instruction/template-only condition: skill templates reject it fail-closed and no generated skill carries a visual contract form.

## Step Definitions

One permanent step file per capability and test level; no delta step copy is created. Shared fixture builders live in `tests/steps/visual_contract_support.rs` and `e2e/tests/steps/visual_contract_support.rs` and are not capability bindings. Existing files keep their current bindings and gain only the new phrases for their capability.

| Capability | Regular step file | E2E step file | Permanent merge target |
|---|---|---|---|
| `user-interface-declaration` | `tests/steps/user_interface_declaration_steps.rs` | `e2e/tests/steps/user_interface_declaration_e2e_steps.rs` | same files |
| `visual-tokens` | `tests/steps/visual_tokens_steps.rs` | `e2e/tests/steps/visual_tokens_e2e_steps.rs` | same files |
| `screen-descriptions` | `tests/steps/screen_descriptions_steps.rs` | `e2e/tests/steps/screen_descriptions_e2e_steps.rs` | same files |
| `visual-design-contract` | `tests/steps/visual_design_contract_steps.rs` | `e2e/tests/steps/mod.rs` (generic instruction steps) | same files |
| `visual-reference-step` | `tests/steps/visual_reference_step_steps.rs` | `e2e/tests/steps/visual_reference_step_e2e_steps.rs` | same files |
| `ise-rebuild-decision` | `tests/steps/change_strategy_steps.rs` | `e2e/tests/steps/change_strategy_e2e_steps.rs` | same files |
| `rebuild-finding` | `tests/steps/rebuild_finding_steps.rs` | `e2e/tests/steps/rebuild_finding_e2e_steps.rs` | same files |
| `visual-review-gate` | `tests/steps/visual_review_gate_steps.rs` | `e2e/tests/steps/visual_review_gate_steps.rs` | same files |
| `visual-diff-report` | `tests/steps/visual_diff_report_steps.rs` | `e2e/tests/steps/visual_diff_report_e2e_steps.rs` | same files |
| `archive-proof` | `tests/steps/archive_proof_steps.rs` | `e2e/tests/steps/archive_proof_e2e_steps.rs` | same files |
| `screen-reference-promotion` | `tests/steps/screen_reference_promotion_steps.rs` | `e2e/tests/steps/screen_reference_promotion_e2e_steps.rs` | same files |
| `ise-config` | `tests/steps/ise_config_steps.rs` | `e2e/tests/steps/ise_config_e2e_steps.rs` | same files |
| `verify-rebuild-visuals` | `tests/steps/verify_rebuild_visuals_steps.rs` | `e2e/tests/steps/verify_rebuild_visuals_e2e_steps.rs` | same files |
| `check-frozen-specification` | `tests/steps/check_frozen_specification_steps.rs` | `e2e/tests/steps/check_frozen_specification_e2e_steps.rs` | same files |
| `initialize-a-project` | `tests/steps/initialize_a_project_steps.rs` | `e2e/tests/steps/initialize_a_project_e2e_steps.rs` | same files |

Test runner commands:

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario command:

```text
GIVN_FEATURES=givn/changes/visual-interface-contract/specs \
  cargo test --locked --test features_runner -- --exact \
  'create-change/visual-design-contract.feature::A declared web change omitting the Visual Design Contract is refused'
```

The `@e2e` package drives the compiled `givn` binary through `GIVN_BIN` and is a separate workspace; no `@e2e` step file imports product code. The new fixture builders write complete declared projects, tokens, screen descriptions, canonical references, design contracts, delta features with reference steps, and valid PNG/SVG evidence.

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `UserInterfaces` | `enum` | `Legacy` or the canonical declared values |
| `ScreenCaptureSize` | `struct` | Parsed width and height from `<width>x<height>` |
| `CanonicalReference` | `struct` | Screen, size, state, and extension parsed from a canonical path |
| `VisualTokens` | `struct` | Parsed and validated tokens, including declared sizes per interface |
| `VisualContractSection` | `struct` | Parsed `## Visual Design Contract` fields |
| `VisualFinding` | `struct` | Project-relative path and message for lint/design/check refusals |
| `VisualEvidenceRef` | `struct` | Canonical target and its change evidence path |
| `VisualReviewOutcome` | `struct` | Validated entries for the diff report plus refusal list |
| `VisualArchivePlan` | `struct` | Promotion targets, removal targets, and refused paths |
| `UserInterfaceDeclaration::load` / `effective_for_change` | `fn` | Strict project read and lock-aware resolution |
| `VisualTokens::load` / `validate` | `fn` | Parse tokens JSON and report token findings |
| `ScreenDescriptions::load` / `validate` | `fn` | Parse screen descriptions, embed links, orphans, and extras |
| `VisualDesignContract::parse` / `validate` | `fn` | Parse and gate the change contract |
| `VisualReferenceSteps::scan` | `fn` | Collect and validate reference steps in delta specs |
| `VisualReviewGate::check` / `for_archive` | `fn` | Validate visual evidence, verdict, Persona, and rebuild rules; archive extension point |
| `VisualDiffReport::render` / `write` | `fn` | Deterministic Markdown report |
| `RebuildVisuals::verify` | `fn` | Canonical set completeness, dimensions, byte comparison, finding requirement |
| `ScreenReferencePromotion::plan` / `apply` | `fn` | Idempotent archive promotion and removal |
| `VisualRetention::check` / `advisory` | `fn` | Ise keep coverage findings and refusals |

## Strict Mode

The runner uses `tests/features_runner.rs` with cucumber-rs `.fail_on_skipped()` in both the normal and nextest paths. Undefined or pending steps fail the run. The not-implemented stub during RED is `unimplemented!("TODO")` in a step body; the step body is never `{}`, `pass`, or `return`. The E2E runner is `e2e/tests/e2e_runner.rs` with the same strict cucumber configuration and no product crate link. The setup task proves strictness once with an undefined probe and removes the probe before the baseline returns to zero.

## Local Runnability & Digital Twins

The product is a CLI with no server, database, queue, or external service. Local run command:

```sh
cargo run -- status
```

The verification commands are `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. No isolated network or container is required; there is no external third-party dependency and therefore no digital twin. Anticipated interface obstacles: none. The `@e2e` package resolves the built `givn` binary through `GIVN_BIN`; the non-`@e2e` runner invokes the compiled binary in temporary project roots.

## E2E Smoke Test Infrastructure

- **Interface type:** CLI across every capability; `@e2e` scenarios spawn the compiled `givn` binary in a temporary project root.
- **E2E runner command:** `./run-tests.sh --e2e` (runs the `e2e` package, selects `@e2e` scenarios). `verify.e2e_command` is already configured; `verify.command` is `./run-tests.sh --non-e2e` and excludes `@e2e`.
- **E2E step location:** one file per capability in `e2e/tests/steps/`, listed in the Step Definitions table; shared fixture builders in `e2e/tests/steps/visual_contract_support.rs`.
- **Local test infrastructure:** temporary project directories, fixture `givn/config.yaml` and `givn/commands.yaml`, fixture screen descriptions, canonical reference images, and evidence images generated by the scenario setup; no browser, server, or port is needed.
- **E2E framework choice and justification:** cucumber-rs in the standalone `e2e` package, because the real interface is the CLI binary and the package verifies that no product crate is linked. Existing `e2e/tests/harness/mod.rs` spawns the binary with `GIVN_BIN` and a temp working directory.
- **E2E strict-mode proof:** `.fail_on_skipped()` in `e2e/tests/e2e_runner.rs`; an undefined step fails the run. The e2e setup task re-proves it with an undefined probe.

### Interaction Coverage Matrix

All inventory entries in the owning use-case documents are listed. The new delta scenarios are regular variants of these entries unless the row says added or changed; the 7 added `@e2e` scenarios are rows with a new or extended action.

| Use case / capability inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `declare-user-interfaces` / user-interface-declaration: declare user interfaces in `givn/config.yaml` and observe the active gate | Consumer declares user interfaces and the visual contract gates become active (added) | CLI | Spawn the compiled `givn` binary; write `user-interfaces: [web]` to `givn/config.yaml`, run `givn check design --change web-change`, assert non-zero and stderr. |
| `describe-screens` / visual-tokens: validate the design system token set | Consumer validates the design system token set (added) | CLI | Run `givn lint` in a declared web fixture with complete `docs/design/` and assert exit 0 and clean stderr. |
| `describe-screens` / screen-descriptions: validate the screen description and embedded references | Consumer validates the screen description and embedded references (added) | CLI | Run `givn lint` in a declared web fixture with a valid screen description and embedded references and assert exit 0. |
| `create-change` / visual-design-contract: request the design guidance for a visual interface | Author requests the visual design contract guidance (unchanged; new instruction phrases are regular variants) | CLI | Run `givn instructions design --change visual-ui-review` and read stdout. |
| `create-change` / visual-design-contract: read the synchronized design and step guidance | Synchronized guidance defines the contract approval and capture mechanics (unchanged; new instruction phrases are regular variants) | CLI | Run `givn skills sync` and `givn instructions` and read the generated guidance. |
| `create-change` / visual-reference-step: add a visual reference step mid-scenario | Consumer records a visual reference step and validates its canonical path (added) | CLI | Build a declared visual change fixture with a delta `@e2e` scenario containing `record visual reference` steps, run `givn check design --change ref-change`, assert exit 0. |
| `create-change` / ise-rebuild-decision: read the design guidance for a rebuilding change | The design guidance requires one Ise rebuild decision for a rebuilding change (unchanged; declared rebuild and ISE-gated visual rebuild guidance scenarios are regular) | CLI | Run `givn instructions design --change <id>` and read stdout; run `givn instructions design --change visual-ui-review` in an ISE-enabled project fixture (`a Givn project with the ise addon enabled and the skills synchronized`) for the ISE-conditional rebuild visual verification obligation; rebuild fixture checked with `givn check design`. |
| `create-change` / rebuild-finding: read the review guidance after a rebuild | The review guidance requires one rebuild finding outcome before any fix (unchanged; ISE-conditional visual difference guidance is regular) | CLI | Run `givn instructions review --change visual-ui-review` in an ISE-enabled project fixture (`a Givn project with the ise addon enabled and the skills synchronized`) and read stdout. |
| `create-change` / prose-consolidation: request canonical E2E guidance | Canonical E2E policy is emitted by specs instructions (unchanged) | CLI | Run `givn instructions specs` and read stdout. |
| `create-change` / prose-consolidation: synchronize and inspect generated E2E guidance | Generated guidance points to the canonical E2E policy (unchanged) | CLI | Run `givn skills sync` and read generated guidance. |
| `create-change` / change-release-note: create a change | A new change's proposal carries the release-note field (unchanged) | CLI | Run `givn new <id>` and read the proposal. |
| `create-change` / change-release-note: read the proposal guidance | The proposal guidance requires a release note (unchanged) | CLI | Run `givn instructions proposal --change <id>` and read stdout. |
| `create-change` / change-release-note: read the generated implementation guidance | The generated implementation guidance shares the release note (unchanged) | CLI | Run `givn instructions tasks` and read stdout. |
| `verify-change` / visual-review-gate: run the review check on a visual change | A visual change with complete evidence passes review (unchanged core; every declared visual refusal is a regular variant) | CLI | Run `givn check review --change <id>` against a fixture with valid evidence and assert exit status and stderr. |
| `verify-change` / visual-review-gate: read the visual review guidance | Review guidance requires the visual verdict and persona lenses (unchanged; new guidance scenarios are regular) | CLI | Run `givn instructions review --change visual-ui-review` and read stdout. |
| `verify-change` / visual-diff-report: read the generated visual diff report for an affected screen state | Consumer reads the generated visual diff report for an affected screen state (added) | CLI | Run `givn check review --change diff-change` and read the generated `givn/changes/diff-change/visual-diff.md`. |
| `verify-change` / validate-artifact-ids: check an unknown artifact | Consumer invokes givn check with an unknown artifact and gets a helpful error (unchanged) | CLI | Run `givn check <unknown>` and read stderr. |
| `verify-change` / spec-overlap-gates: detect a duplicate title | A duplicate title across two permanent spec files is a hard error (unchanged) | CLI | Run `givn lint` in a fixture with duplicate titles and assert exit 3. |
| `verify-change` / spec-overlap-gates: inspect duplicate JSON | The json output reports duplicate-title findings machine-readably (unchanged) | CLI | Run `givn lint --json` and parse stdout. |
| `verify-change` / resolve-change-directories: run integrity in a change | Consumer runs the integrity check on a change inside givn/changes and the correct directory is detected (unchanged) | CLI | Run `givn check review --change <id>` inside `givn/changes/`. |
| `verify-change` / resolve-change-directories: reject placeholder commit evidence | Integrity check detects a placeholder COMMIT hash in tasks.md and fails (unchanged) | CLI | Run `givn check review --change <id>` with a placeholder and assert failure. |
| `verify-change` / check-specification-health: lint the specification corpus | All clean .feature files report a clean summary on stdout (unchanged core; visual lint findings are regular variants) | CLI | Run `givn lint` and read stdout and stderr; declared visual findings are variants. |
| `verify-change` / givn-workflow-enforcement: run the change-scoped checks | Consumer runs check tasks and receives a change verification receipt (unchanged; declared visual projects exercise the same check) | CLI | Run `givn check tasks --change <id>` and read the receipt. |
| `verify-change` / givn-workflow-enforcement: run the design check on an enforced change | Consumer runs check design on an enforced change and is blocked without a decision (unchanged core; declared visual design checks are regular variants) | CLI | Run `givn check design --change <id>` and read exit status and stderr. |
| `verify-change` / givn-workflow-enforcement: run the review check on an enforced rebuild | Consumer runs check review on an enforced rebuild and receives the evidence failure (unchanged core; rebuild visual checks are regular variants) | CLI | Run `givn check review --change <id>` and read exit status and stderr. |
| `verify-change` / givn-workflow-enforcement: request bare-check guidance without execution | Consumer invokes bare check and receives explicit non-executing guidance (unchanged) | CLI | Run `givn check` and read stdout. |
| `verify-change` / givn-workflow-enforcement: write a runner result | The result helper writes four counts without a scope (unchanged) | CLI | Run `givn test-result` and read the result file. |
| `verify-change` / givn-workflow-enforcement: run the review check on a change with use-case schema errors | Consumer runs review and receives every use-case schema problem in one pass (unchanged) | CLI | Run `givn check review --change <id>` and read stderr. |
| `archive-change` / screen-reference-promotion: archive a visual change and promote the approved references | Consumer archives a visual change and the approved references are promoted (added) | CLI | Run `givn archive --change visual-ready`; assert exit 0, canonical file bytes equal change evidence, archived evidence retained. |
| `archive-change` / archive-proof: archive a completed change | Consumer archives a completed change and receives a proven archive (unchanged core; declared visual archive refusals are regular variants) | CLI | Run `givn archive --change <id>` and read stdout/stderr. |
| `archive-change` / archive-proof: repair a blocked archive | Consumer repairs a blocked archive and the rerun proves it (unchanged) | CLI | Repair the fixture and rerun `givn archive`. |
| `archive-change` / archive-proof: inspect an unproven archive candidate | Consumer inspects an unproven archive candidate (unchanged) | CLI | Run `givn status --change <id>` and read archive state. |
| `archive-change` / archive-proof: archive a change after documentation-only review edits | Consumer archives a change after documentation-only review edits and the proof is reused (unchanged) | CLI | Run `givn archive` after a doc-only edit and read the receipt. |
| `archive-change` / grouped-merge-for-new-capabilities: archive a new capability | Consumer archives a new capability and the merged spec lands in its declared use case (unchanged) | CLI | Run `givn archive` and read the permanent spec. |
| `archive-change` / preserve-scenario-docstrings: archive a modified scenario | Consumer archives a modified scenario and the permanent spec keeps the docstring (unchanged) | CLI | Run `givn archive` and read the permanent feature. |
| `archive-change` / extract-coverage-gate: archive with coverage | Consumer archives a change with coverage enabled and the coverage summary appears in README (unchanged) | CLI | Run `givn archive` and read README. |
| `archive-change` / enforce-post-merge-e2e-gate: archive an E2E delta | Consumer archives a delta that adds e2e scenarios and is blocked without a configured runner (unchanged) | CLI | Run `givn archive` without a configured e2e runner and read stderr. |
| `archive-change` / require-merged-step-definitions: archive a change whose delta step definitions are already in the permanent test tree | Consumer archives a change whose delta step definitions are already in the permanent test tree (unchanged) | CLI | Run `givn archive` and read exit status. |
| `archive-change` / require-durable-retained-paths: archive a change whose declared retained paths survive the move | Consumer archives a change whose declared retained paths survive the move (unchanged) | CLI | Run `givn archive` and read exit status. |
| `configure-ise` / ise-config: declare `keep:`, `e2e:`, and the replaceable `source:` entries | The declared entries are read by the project-health pass (unchanged core; docs/design retention findings are regular variants) | CLI | Run `givn lint` in an `ise`-effective fixture and read the advisory or refusal; the retention cases are regular variants. |
| `rebuild-in-working-tree` / verify-rebuild-visuals: rebuild a declared screen and re-record every canonical reference | Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared (added) | CLI | Build a declared `ise`-effective rebuild fixture, run `givn check review --change visual-rebuild`, assert exit 0 and `visual-diff.md` lists every canonical reference. |
| `rebuild-in-working-tree` / clean-replaceable-source: remove the replaceable source | Developer cleans the whole replaceable source from the working tree (unchanged) | CLI | Run `givn ise clean` and read the working tree and report. |
| `rebuild-in-working-tree` / check-frozen-specification: confirm that the Specification and the End-to-end tests stayed unchanged | Verifier confirms the Specification stayed frozen during the rebuild (unchanged core; `docs/design` paths are retained in `keep:`) | CLI | Run `givn ise check --since HEAD~1` and read the report; screen description and canonical reference changes are regular variants. |
| `rebuild-in-working-tree` / check-frozen-specification: report a sibling source change as outside a component's rebuild scope | A component check reports a sibling source change as outside scope (unchanged) | CLI | Run `givn ise check --since <base> src/component` and read the report. |
| `initialize-project` / initialize-a-project: select agent targets in the interactive terminal | Consumer selects agent targets during interactive init (unchanged; interface prompt is a regular variant) | CLI | Spawn `givn init` in a PTY, answer the target and interface prompts, read the transcript and config. |
| `initialize-project` / initialize-a-project: initialize with an explicit noninteractive target selection | Consumer runs init non-interactively and gets opencode skills (unchanged; `--user-interfaces` is a regular variant) | CLI | Spawn `givn init --agents opencode` with and without `--user-interfaces`, read config and stdout. |
| `initialize-project` / initialize-a-project: resynchronize selected targets | Consumer re-syncs skills after init and the selection is honoured (unchanged) | CLI | Run `givn skills sync` and read the generated skills. |
| `initialize-project` / enable-optional-addons: enable an optional addon | Consumer enables the outline addon and it is listed as enabled (unchanged) | CLI | Run `givn addons enable outline` and read the listing. |
| `initialize-project` / enable-optional-addons: disable an optional addon | A consumer disables another addon while ise stays enabled (unchanged) | CLI | Run `givn addons disable <name>` and read the listing. |
| `initialize-project` / enable-optional-addons: list the registered addons | A consumer lists addons and each declared default is reported (unchanged) | CLI | Run `givn addons list` and read stdout. |
| `initialize-project` / enable-optional-addons: list addons with their materialized files | Consumer lists addons and sees each addon's materialized files reported (unchanged) | CLI | Run `givn addons list` and read the file report. |

## External Boundary Cases

| Boundary | Wrong identity | Malformed shape | Timeout / partial | Replay |
|---|---|---|---|---|
| `givn/config.yaml` declaration | bare `interfaces` key; unknown value; duplicate | empty scalar/list; `none` mixed with another value; non-scalar entry | read failure names the file and leaves bytes | repeated reads and refusals leave bytes unchanged and are idempotent |
| `config-lock.yaml` declaration | lock from an older change | malformed YAML, wrong type, invalid version | interrupted `givn new` leaves no partial lock | a repeated archive or new uses the frozen list; a missing key falls back to the project declaration |
| `docs/design/tokens.json` | unknown color role in a contrast pair | invalid JSON, malformed color, negative spacing, missing `reduced_motion`, low contrast, malformed size, missing default size | unreadable file names the path and keeps bytes | validation is read-only and deterministic |
| `docs/design/screens/<screen>.md` | reference of another screen; screen name mismatch | missing section, no embedded reference, dead link, malformed canonical filename, extra file under `docs/design/` | unreadable file names the path and keeps bytes | repeated lint gives the same findings; a pending reference is accepted only while a reference step targets it |
| `design.md` Visual Design Contract | `Interface: none` on a declared visual change; interface not declared; legacy `Interface: terminal` in a declared project | missing section, missing `Screens`, missing reason, malformed removed path; legacy `Viewports:`/`States:`/`Design system:` in a declared project | unreadable design reports the path | repeated checks are deterministic; fenced examples and HTML comments are ignored; undeclared projects emit the non-blocking `givn 1.1.0` migration advisory for declared-only markers |
| Delta visual reference step | step in a regular scenario; step naming an undeclared state | malformed canonical path; duplicate target | unreadable feature reports parse refusal | a re-run gives the same duplicate or path finding |
| Evidence image or transcript | canonical target without a matching evidence file; wrong Persona id | empty file, invalid PNG header, invalid SVG, dimension mismatch, unverified verdict, missing removed reference | missing or unreadable file names the expected path | repeated review regenerates `visual-diff.md` and gives the same result |
| Archive promotion | removed path that is not canonical; removed path absent | orphan canonical file; invalid removed path; missing promotion source | interrupted promotion is repairable on rerun because the plan is deterministic and idempotent | a resumed candidate re-applies the plan, permits exactly the planned dirty paths, and republishes without duplicate changes |
| Ise retention | `keep:` entry that misses `docs/design` | unreadable strict Ise configuration names the file | no partial entry set is exposed | repeated lint reports the same advisory; `ise check --since` reports the same frozen drift |
| `givn init` | invalid `--user-interfaces` value or unknown target | empty flag, malformed scalar, empty target answer | refused before the first write, so no partial config exists | repeated init preserves explicit choices and a repeated enable is idempotent |

No network boundary exists. Sensitivity checks cover identity (bare key, wrong screen, wrong Persona), alternative coverage (`web`, `tui`, `cli`, `none`, hybrids, legacy), boundaries (sizes, contrast thresholds, empty files, zero-byte evidence), and precedence (change lock over project declaration, declared path over legacy, legacy preserved).

## Risks and Limits

- The declared path relies on the project harness writing valid images at the declared dimensions; Givn reads headers and dimensions but does not render browser or terminal frames. Mitigation: the two default sizes and the header checks are stated in the guide and asserted by the gate.
- A project can keep `Visual change: none` while the durable structure is present and a screen is changed in reality; review and the affected `Screens:` check catch a missing contract, and the first-change structure gate prevents indefinite deferral.
- `docs/design` binaries still grow with every canonical reference; archive keeps the archived evidence copy by design, and intermediate screenshots stay under `reports/`.
- The legacy path remains a second layout until the migration change; the declaration reader keeps the two paths disjoint, guidance renders only the applicable form, and the advisory names the legacy state or the `givn 1.1.0` migration deadline. All legacy code sits in `src/visual/legacy.rs` and the legacy `{{else}}` guidance/template branches, so removal is one module plus one set of branches.
- `docs/design` promotion changes the project tree during archive; the deterministic plan, resume allowlist, and candidate publication make interruption repairable, not rollbackable.
- The `visual-approval` policy and receipt are absent in this change; the review trusts `VISUAL-REVIEW: PASS` and the Persona disposition, and the archive extension point is named for Seed 2.
- No browser driver is added to Givn; the real interface of this change is the CLI and filesystem, and the verification matrix drives the compiled binary.

## Open Technical Questions

None. The binding planning decisions settled the declaration key, the first-change structure trigger, removal policy, and interaction coverage; the remaining choices follow from the existing config, lint, check, archive, and instruction architecture.
