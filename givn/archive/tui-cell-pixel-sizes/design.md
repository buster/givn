# Design: tui-cell-pixel-sizes

## Overview

The change separates the terminal cell grid from the PNG pixel dimensions in
the durable visual contract. `CellSize` (columns x rows) and `PixelSize`
(width x height) replace the singular `ScreenCaptureSize`. A declared `tui`
project stores each capture size as `{ "cells": "80x24", "pixels": "800x480" }`
in `docs/design/tokens.json`; a declared `web` project keeps viewport pixel
strings. Canonical reference paths continue to use the cell grid for `tui`
(`80x24--state.png`) and viewport pixels for `web` (`1920x1080--state.png`).
Review, rebuild, archive targets, lint, and reference-step validation resolve
the expected PNG pixel dimensions through the token declaration. A real
800x480 terminal screenshot for `80x24` cells is accepted; an 80x24-pixel PNG
is refused with the expected pixels, cells, and actual pixels named.

## Visual Design Contract

- Visual change: none
- Visual change reason: token schema, validation, guidance, and specification only; no rendered screen changes.

## Use-Case Traceability

| Guarantee, rule, or event | Technical decision | E2E evidence |
|---|---|---|
| TUI screen capture sizes declare cells and pixel dimensions (describe-screens visual-tokens) | D1, D2, D3 | Existing `@e2e` scenario `Consumer validates the design system token set`; new regular scenarios cover valid TUI cell/pixel tokens, malformed TUI token entries, and served guidance. |
| Web viewport pixel declarations stay unchanged (describe-screens visual-tokens) | D1, D2 | Existing `@e2e` scenario and permanent web token scenarios remain the evidence. |
| Visual reference paths use the cell grid for TUI and viewport pixels for web (create-change visual-reference-step) | D3, D4 | Existing `@e2e` scenario `Consumer records a visual reference step and validates its canonical path` and permanent TUI reference-step scenario cover canonical target resolution. |
| Design guidance and ejected template describe cells and pixels (create-change visual-design-contract) | D6 | Existing `@e2e` scenario `Author requests the visual design contract guidance`, modified template scenario, and new guidance scenario assert the terms and example. |
| Review validates PNG dimensions against declared pixels and accepts real terminal screenshots (verify-change visual-review-gate) | D4, D5 | Existing `@e2e` scenario `A declared visual change with complete screen references passes review`; modified terminal mismatch scenario and new positive TUI screenshot scenario cover both outcomes. |
| Rebuild validates TUI evidence against declared pixels (rebuild-in-working-tree verify-rebuild-visuals) | D4, D5 | Existing `@e2e` scenario `Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared`; new regular TUI rebuild scenarios cover matching pixels and cell-count-pixel refusal. |
| Archive promotion keeps the canonical path key (archive-change screen-reference-promotion) | D3, D4 | Existing `@e2e` scenario `Consumer archives a visual change and the approved references are promoted` and TUI promotion scenario remain the interaction evidence. |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust | `rust-toolchain.toml` (`1.97.1`) | Existing pinned toolchain; no dependency change. |
| Gherkin runner | cucumber-rs `0.23` | Existing `tests/features_runner.rs` (`.fail_on_skipped()`) and `e2e/tests/e2e_runner.rs`. |
| JSON and YAML | `serde_json` / `serde_yaml_ng` (existing lockfile) | Token schema validation and fixtures use the existing JSON parser. |
| PNG header validation | Existing `src/visual/image.rs` parser | Signature plus IHDR width and height; no new parser. |

The project's `verify.command` and `verify.e2e_command` stay
`./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`.

## Decisions

No proposal question remains open. The technical decisions below are recorded
for design review.

- **Decides D1: `CellSize` and `PixelSize` replace the shared `ScreenCaptureSize`.** `CellSize { cols, rows }` parses and displays `<cols>x<rows>`; `PixelSize { width, height }` parses and displays `<width>x<height>`; both live in `src/visual/paths.rs`. `CanonicalReference` stores the validated size token string as its path key because the path does not know the interface until tokens resolve it. The old shared `ScreenCaptureSize` type is removed. Realized in `src/visual/paths.rs`.
- **Decides D2: TUI tokens use cell/pixel objects; web tokens stay viewport pixel strings.** `VisualTokens` stores `web: Vec<PixelSize>` and `tui: Vec<TerminalCaptureSize>` where `TerminalCaptureSize { cells: CellSize, pixels: PixelSize }`. Validation refuses a non-object TUI entry, missing `cells` or `pixels`, non-string or malformed values, and unknown keys; web entries retain the string `<width>x<height>` shape. Required defaults compare web pixels `360x780`, `1920x1080` and TUI cells `80x24`, `120x40`. `declared_sizes(interfaces)` returns each declared capture key (pixel string for web, cell string for tui) with its resolved pixel size. Realized in `src/visual/tokens.rs`.
- **Decides D3: canonical paths keep the cell grid for TUI and viewport pixels for web.** `CanonicalReference` parses `<size>--<state>.png` with a positive `<width>x<height>` token and stores it as the canonical key. Reference-step target generation, screen validation, and archive promotion use `VisualTokens::declared_sizes(interfaces)` keys, so TUI paths remain `.../80x24--state.png` while the expected image pixels come from the matching token entry. Realized in `src/visual/paths.rs`, `src/visual/reference_steps.rs`, `src/visual/screens.rs`, and `src/visual/archive.rs`.
- **Decides D4: pixel resolution is explicit and shared.** `VisualTokens::pixel_size_for_tui_cells` and `VisualTokens::resolve_declared_capture` map a canonical key to `PixelSize`; review receives the contract interface and tokens, while rebuild loads the effective interfaces and tokens before comparing each canonical reference. A `tui` key with no matching token mapping or a missing token file produces a named finding instead of comparing cells against pixels. Realized in `src/visual/tokens.rs`, `src/visual/review.rs`, and `src/visual/rebuild.rs`.
- **Decides D5: dimension mismatch messages name both units.** Review and rebuild compare the PNG IHDR dimensions with the resolved `PixelSize`. A TUI mismatch reports `expected 800x480 px for cells 80x24, got 80x24 px` (and the analogous values for other cells/pixels); a web mismatch reports expected pixels and actual pixels, retaining the viewport size in the message. Realized in `src/visual/review.rs` and `src/visual/rebuild.rs`.
- **Decides D6: guidance, templates, and docs explain the two dimensions.** `assets/instructions/design.md`, `specs.md`, `steps.md`, and `review.md`, `assets/templates/design.md` and `review.md`, `docs/reference.md`, `docs/glossary.md`, and the affected arc42 chapters describe the TUI `{cells,pixels}` token shape, the `80x24` -> `800x480` example, and the canonical path key rule. Realized in `assets/` and `docs/`.
- **Decides D7: test fixtures use declared pixel dimensions.** The shared token fixture emits TUI entries `{cells:"80x24",pixels:"800x480"}` and `{cells:"120x40",pixels:"1200x800"}`; canonical/evidence writers map these cell keys to their declared pixel sizes, so fixture screenshots are real-sized PNGs. Explicit mismatch scenarios override with cell-count pixel PNGs to prove refusal. Realized in `tests/steps/`, `e2e/tests/steps/`, and the delta specs.
- **No Ise rebuild decision.** The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to `false`; the change records no `Rebuild decision`, no rebuild axes, and no `givn ise clean`/`givn ise check --since` evidence.

## Architecture Impact

```mermaid
flowchart LR
  TOKENS["tokens.json: web PixelSize[] / tui {cells, pixels}[]"] --> VT["VisualTokens: required checks and declared sizes"]
  VT --> RESOLVE["CellSize/PixelSize resolution"]
  PATHS["paths.rs: CanonicalReference key"] --> STEPS["reference_steps.rs: expected keys"]
  PATHS --> SCREENS["screens.rs: declared key validation"]
  PATHS --> ARCHIVE["archive.rs: promotion keys"]
  PATHS --> REVIEW["review.rs: PNG dimensions vs resolved pixels"]
  PATHS --> REBUILD["rebuild.rs: PNG dimensions vs resolved pixels"]
  RESOLVE --> REVIEW
  RESOLVE --> REBUILD
  VT --> STEPS
  VT --> SCREENS
  VT --> ARCHIVE
  ASSETS["assets instructions and templates"] --> GUIDANCE["givn instructions / eject"]
  ASSETS --> SKILLS["givn skills sync"]
  DOCS["docs/reference and arc42"] --> REVIEWERS["developers and agents"]
```

No module is introduced or removed. `src/visual/paths.rs`,
`src/visual/tokens.rs`, `src/visual/screens.rs`,
`src/visual/reference_steps.rs`, `src/visual/review.rs`,
`src/visual/rebuild.rs`, and `src/visual/archive.rs` change internals;
guidance, templates, documentation, and test step files change content.

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `VisualTokens` | describe-screens (visual-tokens) | `givn lint`, `givn check design`, `givn check review`, `VisualReviewGate`, `RebuildVisuals`, `ScreenDescriptions` | `src/visual/tokens.rs` | A second token schema or capture-size family |
| `ScreenDescriptions` | describe-screens | `givn lint`, `givn check design`, `givn check review`, `givn archive` | `src/visual/screens.rs` | A second durable screen artifact or reference store |
| `VisualReferenceSteps` | create-change (visual-reference-step) | `givn lint --change`, `givn check design`, `givn check review`, `givn archive` | `src/visual/reference_steps.rs` | A second reference-step syntax or key-resolution rule |
| `VisualReviewGate` | verify-change (visual-review-gate) | `givn check review`, `givn archive` | `src/visual/review.rs` | Non-image evidence or a second review gate |
| `RebuildVisuals` | rebuild-in-working-tree (verify-rebuild-visuals) | `givn check review`, `givn archive` | `src/visual/rebuild.rs` | A second rebuild comparison source |
| `ScreenReferencePromotion` | archive-change (screen-reference-promotion) | `givn archive` | `src/visual/archive.rs` | Promotion to a second store or remote asset host |
| `EffectiveGuidance` | create-change (visual-design-contract) | `givn instructions`, `givn skills sync`, `givn eject` | `src/cli/instructions.rs` with shared cascade/render helpers | A second guidance source or non-asset instruction format |

## Data Model Changes

`ScreenCaptureSize` is removed. `CellSize { cols, rows }` and
`PixelSize { width, height }` are introduced. `CanonicalReference.size`
becomes a validated size-key string. `VisualTokens` stores `web` pixel sizes and
`tui` `TerminalCaptureSize { cells, pixels }` entries. On disk,
`docs/design/tokens.json` changes only for TUI declarations: each `tui` array
entry becomes an object with `cells` and `pixels`; `web` stays an array of
pixel strings. No archive receipt, approval digest, or canonical path grammar
version changes.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `visual-tokens` | `tests/steps/visual_tokens_steps.rs` | same file |
| `visual-design-contract` | `tests/steps/visual_design_contract_steps.rs` | same file |
| `visual-review-gate` | `tests/steps/visual_review_gate_steps.rs` | same file |
| `verify-rebuild-visuals` | `tests/steps/verify_rebuild_visuals_steps.rs` | same file |

The shared fixture builders live in `tests/steps/visual_contract_support.rs`;
the e2e mirror lives in `e2e/tests/steps/visual_contract_support.rs` and its
existing per-capability e2e files. Every delta phrase is bound in the permanent
test tree before archive; no delta step-definition copy is added.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario run command:

```sh
GIVN_FEATURES="$PWD/givn/changes/tui-cell-pixel-sizes/specs" \
GIVN_TEST_RUNNER=cargo \
  cargo test --locked --test features_runner -- \
  --name "A terminal screenshot with the declared pixel size passes review"
```

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `CellSize` | `struct` | Terminal columns x rows size with parse and Display. |
| `PixelSize` | `struct` | PNG/viewport width x height size with parse and Display. |
| `TerminalCaptureSize` | `struct` | One TUI token entry pairing `cells` with its declared `pixels`. |
| `DeclaredScreenSize` | `struct` | One declared canonical key (pixel string for web, cell string for tui) with its `PixelSize`. |
| `VisualTokens::declared_sizes` | `fn` | Projects the effective declaration into canonical keys and pixel sizes. |
| `VisualTokens::pixel_size_for_tui_cells` | `fn` | Resolves a TUI cell key to its declared PNG pixel size. |
| `CanonicalReference` | `struct` | Parsed canonical path with validated size-key string. |
| `VisualReviewGate::validate_step_evidence` | `fn` | Compares PNG IHDR dimensions with the resolved pixel size. |
| `RebuildVisuals::verify` | `fn` | Compares rebuild evidence dimensions with resolved token pixels. |

## Strict Mode (mandatory)

`tests/features_runner.rs` calls `.fail_on_skipped()`. The e2e package keeps
the same cucumber-rs strict configuration. New step bodies assert concrete
exit status, stdout, stderr, token bytes, or PNG dimension findings; no empty
or no-op step body is added.

## Local Runnability & Digital Twins (mandatory)

Local run command for the product:

```sh
cargo run -- instructions
```

Local verification command:

```sh
./run-tests.sh
```

No external service, database, container, or network dependency is involved.
The CLI scenarios run the built binary against temporary fixture projects; the
e2e package drives the same binary through `GIVN_BIN`. There is no digital twin
row because the system has no external dependency.

Anticipated interface obstacle: none. The fixture project root is the process
working directory, and the test fixtures write tokens and PNG bytes directly.

## E2E Smoke Test Infrastructure

Interface type: CLI. The e2e package invokes the built `givn` binary and reads
its exit status, stdout, stderr, and fixture files.

E2E runner command: `./run-tests.sh --e2e` (`verify.e2e_command`).

E2E step location: `e2e/tests/steps/`, one file per capability. The delta adds
no new `@e2e` scenario title and no new interaction inventory entry; existing
`@e2e` scenarios keep their titles and real CLI assertions. The shared e2e
fixture support updates its TUI token documents and PNG writers to the new
cell/pixel mapping.

Local test infrastructure: temporary fixture projects, the compiled binary,
and no browser, server, database, or container.

E2E framework choice and justification: existing cucumber-rs package in
`e2e/`, driving the real CLI process; no new framework or dependency is needed.

### Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `describe-screens` / visual-tokens: validate the design system token set | Consumer validates the design system token set | CLI process | `e2e/tests/steps/visual_tokens_e2e_steps.rs` runs `givn lint` through `GIVN_BIN`. |
| `describe-screens` / screen-descriptions: validate the screen description and embedded references | Consumer validates the screen description and embedded references | CLI process | `e2e/tests/steps/screen_descriptions_e2e_steps.rs` writes fixture contract and runs `givn lint` through `GIVN_BIN`. |
| `create-change` / visual-reference-step: add a visual reference step mid-scenario | Consumer records a visual reference step and validates its canonical path | CLI process | `e2e/tests/steps/visual_reference_step_e2e_steps.rs` builds a delta fixture and runs `givn check design` through `GIVN_BIN`. |
| `create-change` / visual-design-contract: request the design guidance for a visual interface | Author requests the visual design contract guidance | CLI process | Run `givn instructions design --change visual-ui-review` through `GIVN_BIN`. |
| `verify-change` / visual-review-gate: run the review check on a visual change | A declared visual change with complete screen references passes review | CLI process | Fixture builder plus `givn check review` through `GIVN_BIN`. |
| `archive-change` / screen-reference-promotion: archive a visual change | Consumer archives a visual change and the approved references are promoted | CLI process | Fixture builder plus `givn archive` through `GIVN_BIN`. |
| `rebuild-in-working-tree` / verify-rebuild-visuals: rebuild a declared screen and re-record canonical references | Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared | CLI process | Fixture builder plus `givn check review` through `GIVN_BIN`. |

No browser, HTTP API, library SDK, or message bus boundary exists in Givn.

## External Boundary Cases

| Boundary | Adversarial cases covered |
|---|---|
| TUI token entry | Old string form, missing `cells`, missing `pixels`, invalid cells string, zero pixel dimension, unknown field, malformed JSON, token bytes remain unchanged on refusal |
| Web token entry | Existing malformed string, zero/wide/non-numeric cases retain refusal; valid viewport pixel strings pass |
| Canonical path key | TUI cell key resolves declared pixels; web viewport key uses pixel size; undeclared key refused; malformed path refused |
| PNG dimensions | Real TUI pixel size (800x480 for 80x24, 1200x800 for 120x40) accepted; cell-count pixel PNG (80x24) refused with expected pixels, cells, and actual pixels; web mismatch refuses; invalid PNG content refuses |
| Guidance | Served design/steps/specs/review instructions and ejected design template name cells, pixels, and the 800x480 example |
| Rebuild | TUI fresh evidence at declared pixels passes; fresh evidence at cell-count pixels refuses naming expected pixels and cells |

## Coverage process boundaries

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| Component test runner | `./measure-coverage.sh` via `cargo llvm-cov` | Instrumented `features_runner` test binary | coverage/non-e2e profraw data | `./merge-coverages.sh` into `coverage/non-e2e-cobertura.xml` | TUI token validation and review dimension checks in `src/visual/tokens.rs`, `src/visual/review.rs` |
| Built `givn` CLI | `./run-tests.sh --e2e` via `GIVN_BIN` under coverage instrumentation | Instrumented `target/debug/givn` built by `measure-coverage.sh` | coverage/e2e profraw data | `./merge-coverages.sh` into `coverage/e2e-cobertura.xml` | `givn instructions design` guidance and `givn check review` visual gate |

measured: production `src/**`
excluded: tests, e2e package, generated assets, docs, and build artifacts
changed after result: forbidden; move the file or fix the measurement instead

## Risks and Limits

- Existing consumer projects with TUI tokens using the old string array must
  update their `docs/design/tokens.json` to `{cells, pixels}` entries; a project
  holding old TUI tokens is refused with a named finding until updated.
- Existing artificial 80x24-pixel TUI PNG fixtures are refused once the token
  mapping declares real pixels; fixtures and consumer harnesses must capture
  real pixel dimensions.
- The cell-grid filename grammar remains unchanged, so consumer paths do not
  move; only token declarations and PNG pixel dimensions change.
- Web viewport tokens and references are unchanged. Historical archives are not
  rewritten. Unrelated SVG content remains unchanged.

## Open Technical Questions

None.
