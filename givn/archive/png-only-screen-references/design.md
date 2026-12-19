# Design: png-only-screen-references

## Overview

The change removes the image-format choice from the visual contract. A
canonical Screen reference is always a PNG file named
`docs/design/screens/<screen>/<screen-capture-size>--<state>.png`; the
`ReferenceExtension` type and the SVG image parser are removed. Every extension
derivation in reference-step validation, review, archive promotion, and rebuild
comparison emits `.png`. The served instructions and ejected templates replace
the `<ext>` placeholder with `.png` and state that PNG is the only accepted
image format. SVG screen reference paths are refused as malformed, while
unrelated SVG output (the development-report timeline and repository workflow
diagrams) is unchanged.

## Visual Design Contract

- Visual change: none
- Visual change reason: guidance, specification, and validation only; no rendered screen changes.

## Use-Case Traceability

| Guarantee, rule, or event | Technical decision | E2E evidence |
|---|---|---|
| Canonical Screen references are PNG images only (describe-screens) | D1, D2 | Existing `@e2e` scenario `Consumer validates the screen description and embedded references`; new regular scenarios cover a TUI PNG-only contract and SVG refusal. |
| Visual reference steps and served guidance prescribe the canonical PNG path (create-change visual-reference-step) | D1, D3 | Existing `@e2e` scenario `Consumer records a visual reference step and validates its canonical path`; the TUI PNG reference-step scenario and the guidance scenario assert `.png` and no `<ext>` or `.svg`. |
| Served design, steps, specs, and review guidance plus ejected templates prescribe PNG only (create-change visual-design-contract, prose-consolidation) | D3, D4 | Existing `@e2e` scenarios `Author requests the visual design contract guidance` and `Canonical E2E policy is emitted by specs instructions` assert the PNG path and reject `<ext>` and `.svg`; regular guidance and template scenarios cover steps, review, specs, and ejection. |
| Review validates PNG content and dimensions for every declared interface and refuses SVG references (verify-change visual-review-gate) | D1, D2, D5 | Existing `@e2e` scenario `A declared visual change with complete screen references passes review`; the terminal PNG dimension scenario and the SVG reference refusal scenario cover the changed rules. |
| Archive promotes TUI evidence to the canonical PNG reference (archive-change screen-reference-promotion) | D1, D6 | Existing `@e2e` scenario `Consumer archives a visual change and the approved references are promoted`; the modified TUI promotion scenario asserts the `.png` canonical file. |
| Visual migration evidence uses the PNG path (migrate-visual-contract visual-contract-migration) | D1 | Existing `@e2e` scenario `Consumer completes a prepared visual migration change and canonical references are promoted` remains the interaction evidence; the migration use-case flow names `.png`. |
| Rebuild comparison reads PNG headers (rebuild-in-working-tree verify-rebuild-visuals) | D2, D5 | Existing `@e2e` scenario `Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared` uses the shared PNG header reader. |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust | `rust-toolchain.toml` (`1.97.1`) | Existing pinned toolchain; no dependency change. `quick-xml` stays required by `src/cobertura.rs`. |
| Gherkin runner | cucumber-rs `0.23` | Existing `tests/features_runner.rs` (`.fail_on_skipped()`) and `e2e/tests/e2e_runner.rs`. |
| PNG header validation | Existing `src/visual/image.rs` parser | Signature plus IHDR width and height; SVG parsing removed. |

The project's `verify.command` and `verify.e2e_command` stay
`./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`.

## Decisions

No proposal question remains open. The technical decisions below are recorded
for design review.

- **Decides the reference-format contract: PNG is the only Screen reference format.** `CanonicalReference` no longer carries an extension field; parsing accepts exactly the lowercase `.png` suffix, and `CANONICAL_PATTERN_HINT` names `.png`. Any `.svg` path, uppercase extension, or other suffix is refused as malformed. `ReferenceExtension` is removed from `src/visual/paths.rs`. Realized in `src/visual/paths.rs` and consumed by `src/visual/contract.rs`, `src/visual/screens.rs`, `src/visual/reference_steps.rs`, `src/cli/lint/mod.rs`, and `src/visual/archive.rs`.
- **Decides image validation: only PNG headers are parsed.** `ImageHeader::parse_png` stays and `ImageHeader::from_bytes` plus the SVG parser (`parse_svg`, `svg_dimensions`, `parse_dimension`) are removed. Review and rebuild call `parse_png` directly and report `not a valid PNG image`; the conflict branch `visual reference uses the wrong image extension` is removed because no interface can select another extension. Realized in `src/visual/image.rs`, `src/visual/review.rs`, and `src/visual/rebuild.rs`.
- **Decides served guidance: replace the format placeholder with `.png` and state PNG-only.** `assets/instructions/design.md`, `specs.md`, `steps.md`, and `review.md`, plus `assets/templates/design.md` and `review.md`, name `docs/design/screens/<screen>/<screen-capture-size>--<state>.png` and `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png`; design guidance states that Screen references are PNG images and SVG is not accepted. The unrelated generic `_steps.<ext>` wording in `steps.md` stays. Realized in `assets/instructions/` and `assets/templates/`.
- **Decides documentation and vocabulary: describe the PNG-only contract.** `docs/reference.md`, `docs/arc42/02-architecture-constraints.md` (TC-57), `docs/arc42/05-building-block-view.md`, `docs/arc42/06-runtime-view.md`, `docs/arc42/08-crosscutting-concepts.md`, and the `Screen reference` glossary entry describe PNG references and PNG header validation. Historical ideation records stay historical. Realized in `docs/`.
- **Decides use-case contracts: replace placeholder and optional-SVG wording with PNG.** `describe-screens`, `create-change`, `verify-change`, `archive-change`, and `migrate-visual-contract` use-case copies under the change's `specs/` state the `.png` pattern, the PNG-only rule, the refusal of SVG, and the guidance prescription. Realized in the change's use-case delta copies and merged on archive.
- **Decides test fixtures: TUI fixtures use PNG.** Shared fixture helpers in `tests/steps/visual_contract_support.rs` and `e2e/tests/steps/visual_contract_support.rs` emit `png_bytes` for every canonical and evidence file; the TUI size tables in `tests/steps/visual_review_gate_steps.rs`, `tests/steps/screen_reference_promotion_steps.rs`, `tests/steps/visual_tokens_steps.rs`, `tests/steps/visual_contract_migration_steps.rs`, and `e2e/tests/steps/visual_contract_support.rs` use `.png`. SVG-only test helpers, defects, and scenarios are removed. Existing web PNG fixtures stay unchanged. Realized in `tests/steps/`, `e2e/tests/steps/`, and the change's delta specs.
- **No Ise rebuild decision.** The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to `false` and the change does not adopt a rebuild; it records no `Rebuild decision`, no rebuild axis, and no `givn ise clean`/`givn ise check --since` evidence. Realized by the absence of rebuild records.

## Architecture Impact

```mermaid
flowchart LR
  PATHS["paths.rs: CanonicalReference (.png only)"] --> SCREENS["screens.rs: lint references"]
  PATHS --> STEPS["reference_steps.rs: targets and steps"]
  PATHS --> REVIEW["review.rs: evidence and gates"]
  PATHS --> ARCHIVE["archive.rs: promotion paths"]
  PATHS --> REBUILD["rebuild.rs: fresh evidence paths"]
  IMAGE["image.rs: PNG header only"] --> REVIEW
  IMAGE --> REBUILD
  ASSETS["assets/instructions and templates: .png guidance"] --> INSTR["givn instructions / eject"]
  ASSETS --> SKILLS["givn skills sync"]
  DELTA["change specs and usecases"] --> SCREENS
  DELTA --> STEPS
  DELTA --> REVIEW
  DELTA --> ARCHIVE
  SCREENS --> LINT["givn lint"]
  STEPS --> DESIGN["givn check design"]
  REVIEW --> CHECK["givn check review"]
  ARCHIVE --> ARCHIVE_CMD["givn archive"]
```

No module is introduced or removed. `src/visual/paths.rs`, `src/visual/image.rs`,
`src/visual/screens.rs`, `src/visual/reference_steps.rs`,
`src/visual/review.rs`, `src/visual/archive.rs`, and `src/visual/rebuild.rs`
change internals; `documents`, instruction assets, templates, and test step
files change content.

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `ScreenDescriptions` | describe-screens | `givn lint`, `givn check design`, `givn check review`, `givn archive` | `src/visual/screens.rs` | A second durable screen artifact format or reference store |
| `VisualReferenceSteps` | create-change (visual-reference-step) | `givn lint --change`, `givn check design`, `givn check review`, `givn archive` | `src/visual/reference_steps.rs` | A second reference-step syntax or automatic image recording |
| `VisualReviewGate` | verify-change (visual-review-gate) | `givn check review`, `givn archive` | `src/visual/review.rs` | Non-image evidence or a second review gate |
| `ScreenReferencePromotion` | archive-change (screen-reference-promotion) | `givn archive` | `src/visual/archive.rs` | Promotion to a second store or remote asset host |
| `RebuildVisuals` | rebuild-in-working-tree (verify-rebuild-visuals) | `givn check review`, `givn archive` | `src/visual/rebuild.rs` | A second rebuild comparison source |
| `EffectiveGuidance` | create-change (visual-design-contract, prose-consolidation) | `givn instructions`, `givn skills sync`, `givn eject` | `src/cli/instructions.rs` with the shared cascade/render helpers | A second guidance source or a non-asset instruction format |
| `VisualMigrationChange` | migrate-visual-contract | `givn upgrade`, `givn status`, normal change flow | `src/visual/migration.rs` | A second prepared migration kind; unchanged in this change |

The migration use case's normal flow consumes the existing `VisualReferenceSteps`,
`VisualReviewGate`, and `ScreenReferencePromotion` Components; it gains no new
adapter. Effective guidance is served by the existing instruction and eject
surfaces.

## Data Model Changes

`CanonicalReference` loses the `extension` field; `ReferenceExtension` is
deleted. `ImageHeader::from_bytes` is deleted and `ImageHeader::parse_png` is
the single image reader. No persisted schema version, token schema, approval
digest format, or archive receipt field changes. Existing PNG canonical
references are byte-identical; a `.svg` path no longer parses as a canonical
reference.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `screen-descriptions` | `tests/steps/screen_descriptions_steps.rs` | same file |
| `visual-reference-step` | `tests/steps/visual_reference_step_steps.rs` | same file |
| `visual-design-contract` | `tests/steps/visual_design_contract_steps.rs` | same file |
| `prose-consolidation` | `tests/steps/prose_consolidation_steps.rs` | same file |
| `visual-review-gate` | `tests/steps/visual_review_gate_steps.rs` | same file |
| `screen-reference-promotion` | `tests/steps/screen_reference_promotion_steps.rs` | same file |

The shared visual fixture builders live in
`tests/steps/visual_contract_support.rs`; the existing `@e2e` mirror lives in
`e2e/tests/steps/visual_contract_support.rs` and its per-capability e2e step
files. Every delta phrase is bound in the permanent test tree before archive;
no delta step-definition copy is added. Existing generic command-output steps
(`the command exits`, `stdout contains`, `stderr contains`,
`the ejected ... template contains`) stay in `tests/steps/mod.rs` and
`tests/steps/visual_design_contract_steps.rs`; the terminal PNG dimension
phrase is added to `tests/steps/visual_review_gate_steps.rs`.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario run command:

```sh
GIVN_FEATURES="$PWD/givn/changes/png-only-screen-references/specs" \
GIVN_TEST_RUNNER=cargo \
  cargo test --locked --test features_runner -- \
  --name "A TUI visual reference step names the canonical PNG path"
```

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `CanonicalReference` | `struct` | Parsed `<screen>/<screen-capture-size>--<state>.png` reference; parses only lowercase `.png`. |
| `ImageHeader` | `struct` | PNG signature and IHDR width/height reader. |
| `VisualReferenceSteps` | `struct` | Scans `record visual reference` steps and validates affected targets against `.png` paths. |
| `VisualReviewGate` | `struct` | Validates evidence completeness, PNG headers, dimensions, verdict, and Persona. |
| `ScreenReferencePromotion` | `struct` | Computes archive promotions and removals using canonical `.png` paths. |
| `RebuildVisuals` | `struct` | Re-records and compares canonical references using PNG headers. |
| `CANONICAL_PATTERN_HINT` | `const` | Shared malformed-reference hint naming `.png`. |

## Strict Mode (mandatory)

`tests/features_runner.rs` calls `.fail_on_skipped()`; the e2e runner uses the
same cucumber-rs strict configuration. An undefined or pending step fails the
suite. New and modified step bodies assert concrete exit status, stdout,
stderr, file content, or PNG header values; no empty or no-op step body is
added.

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
The CLI scenarios execute the built binary against temporary fixture projects;
the e2e package drives the same binary through `GIVN_BIN`. There is no digital
twin row because the system has no external dependency.

Anticipated interface obstacle: none. The test fixture's project root is the
process working directory, and the binary is rebuilt by the runner before the
e2e package executes.

## E2E Smoke Test Infrastructure

Interface type: CLI. The e2e package invokes the built `givn` binary and reads
its exit status, stdout, stderr, and fixture files.

E2E runner command: `./run-tests.sh --e2e` (`verify.e2e_command`, selecting
`@e2e` scenarios in the shared `givn/specs/**` and delta corpus).

E2E step location: `e2e/tests/steps/`, one file per capability. The change
modifies existing `@e2e` scenario bodies and their shared PNG fixture support;
it adds no new `@e2e` scenario title or interaction entry. The e2e package's
`visual_contract_support.rs` and `visual_review_gate_steps.rs` mirror the
regular test helpers.

Local test infrastructure: temporary fixture projects, the compiled binary,
and no browser, server, database, or container.

E2E framework choice and justification: existing cucumber-rs package in
`e2e/`, driving the real CLI process; no new framework or dependency is needed.

E2E strict-mode proof: `.fail_on_skipped()` in the existing cucumber runner;
the setup verification task re-proves it against the unchanged runner
configuration.

### Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `describe-screens` / screen-descriptions: validate the screen description and embedded references | Consumer validates the screen description and embedded references | CLI process | `e2e/tests/steps/screen_descriptions_e2e_steps.rs` writes fixture contract and runs `givn lint` through `GIVN_BIN`. |
| `create-change` / visual-reference-step: add a visual reference step mid-scenario | Consumer records a visual reference step and validates its canonical path | CLI process | `e2e/tests/steps/visual_reference_step_e2e_steps.rs` builds a delta fixture and runs `givn check design` through `GIVN_BIN`. |
| `create-change` / visual-design-contract: request the design guidance for a visual interface | Author requests the visual design contract guidance | CLI process | Run `givn instructions design --change visual-ui-review` through `GIVN_BIN` and read stdout. |
| `create-change` / visual-design-contract: read the synchronized design and step guidance | Synchronized guidance defines the contract approval and capture mechanics | CLI process | Run `givn skills sync` and `givn instructions` through `GIVN_BIN` and read generated guidance. |
| `create-change` / prose-consolidation: request canonical E2E guidance | Canonical E2E policy is emitted by specs instructions | CLI process | Run `givn instructions specs --change visual-ui-review` through `GIVN_BIN` and read stdout. |
| `create-change` / prose-consolidation: synchronize and inspect generated E2E guidance | Generated guidance points to the canonical E2E policy | CLI process | Run `givn skills sync` through `GIVN_BIN` and inspect generated skill files. |
| `verify-change` / visual-review-gate: run the review check on a visual change | A declared visual change with complete screen references passes review | CLI process | `e2e/tests/steps/visual_contract_support.rs` writes fixtures and the e2e step file runs `givn check review` through `GIVN_BIN`. |
| `verify-change` / visual-review-gate: read the visual review guidance | Review guidance requires the visual verdict and persona lenses | CLI process | Run `givn instructions review --change visual-ui-review` through `GIVN_BIN` and read stdout. |
| `archive-change` / screen-reference-promotion: archive a visual change | Consumer archives a visual change and the approved references are promoted | CLI process | `e2e/tests/steps/screen_reference_promotion_e2e_steps.rs` and support fixtures run `givn archive` through `GIVN_BIN` and read canonical files. |
| `migrate-visual-contract` / visual-contract-migration: complete a prepared visual migration change | Consumer completes a prepared visual migration change and canonical references are promoted | CLI process | `e2e/tests/steps/visual_contract_migration_e2e_steps.rs` prepares the migration fixture and runs the normal archive flow through `GIVN_BIN`. |
| `rebuild-in-working-tree` / verify-rebuild-visuals: rebuild a declared screen and re-record canonical references | Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared | CLI process | `e2e/tests/steps/verify_rebuild_visuals_e2e_steps.rs` writes matching evidence and runs `givn check review` through `GIVN_BIN`. |

No browser, HTTP API, library SDK, or message bus boundary exists in Givn. All
rows are CLI process rows with a concrete `GIVN_BIN` invocation.

## External Boundary Cases

| Boundary | Adversarial cases covered |
|---|---|
| Screen reference path | Missing extension, `.gif`, uppercase `.PNG`, `.svg`, missing `--`, undeclared size, invalid screen/state case, nested path, wrong screen embed, unembedded reference, orphan after change, removed reference listed but still embedded or missing |
| Screen reference image | Empty file, invalid signature, truncated PNG header, missing IHDR chunk, zero width or height, mismatched dimensions against declared capture size, missing evidence, extra evidence file |
| Served guidance | `givn instructions design`, `steps`, `specs`, `review` output contains `.png` and never `<ext>` or `.svg`; ejected design and review templates carry the same PNG-only text; guidance works for declared and undeclared projects |
| Archive promotion | TUI evidence promotes to `.png`; canonical file equals evidence; removed canonical references delete; missing evidence and unembedded references refuse; historical archives stay untouched |
| Rebuild comparison | Missing, empty, invalid, extra, or dimension-mismatched fresh PNG evidence refuses; differing bytes require a `Rebuild finding` |

## Risks and Limits

- Removing SVG acceptance is a contract change: a consumer project holding
  existing SVG screen references must re-record them as PNG through its normal
  visual change flow. Passuff's existing SVG references are outside this
  repository and require a separate consumer-side update after the new Givn
  binary is installed.
- Historical archived changes are not parsed by current visual gates and stay
  untouched. Old SVG files under a historical archive remain readable as
  history; they are not accepted as new canonical references.
- `quick-xml` remains a dependency because the coverage reader (`src/cobertura.rs`)
  uses it. The unrelated development-report timeline SVG and repository
  documentation diagrams are unchanged.
- The visual approval digest version 1 excludes binary screenshots; switching
  to PNG changes the screenshot bytes and paths but does not change the digest
  schema. A project migrating from SVG paths naturally invalidates its visual
  diff Markdown only if screen descriptions change, as before.

## Open Technical Questions

None.
