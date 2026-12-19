# Design: screen-reference-descriptions

## Overview

Every canonical `Screen reference` embedded in a Screen description's `References` section must carry a short visible description of the screen state on the same line as the image. The parser currently extracts only the image targets and ignores surrounding prose. The change records whether each extracted image target has visible text outside the Markdown image syntax, refuses a reference without it, and updates the served design guidance and durable documentation to prescribe the format.

The canonical path grammar, PNG checks, `visual-diff.md`, archive promotion, and visual approval behavior stay unchanged.

## Decisions

No proposal `D<n>` question exists: the proposal records none.

- **Decides D1: the description is visible Markdown text on the image line.** The supported shape is `- Setup screen: ![inbox setup 80x24](inbox/80x24--setup.png)`. The parser accepts the description before or after the image on the same line, but requires at least one Unicode alphanumeric character outside all `![alt](target)` image syntax after ignoring list and heading markers. Path names, alt text alone, or empty text do not satisfy the rule. Realized in `src/visual/screens.rs`.
- **Decides D2: validation names the screen and reference.** A reference without a description produces a visual finding with the canonical reference path and the message `screen description '<screen>' embeds screen reference '<target>' without a visible description`. The finding uses the existing `ScreenDescriptions::validate` path so `givn lint` and change-scoped checks refuse consistently. Realized in `src/visual/screens.rs`.
- **Decides D3: guidance and durable documentation use the same rule and example.** `assets/instructions/design.md` states that each reference carries a short visible description on the same line as the image, using a setup-screen example; `docs/reference.md`, `docs/glossary.md`, `docs/arc42/02-architecture-constraints.md`, and `docs/arc42/08-crosscutting-concepts.md` record the same contract. Givn's own `docs/design/screens/development-report.md` adds a description to every reference. Realized in those files.
- **Decides D4: test fixtures and scenarios cover the refusal and guidance.** The shared regular and e2e fixture builders emit described references; a dedicated regular Given creates an undescribed reference; a delta scenario asserts the lint refusal and another asserts the served design guidance. The existing `@e2e` scenario `Consumer validates the screen description and embedded references` remains the interaction evidence after its fixture gains descriptions. Realized in `tests/steps/` and `e2e/tests/steps/`.
- **Decides D5: no archive or approval behavior changes.** Archived evidence retention, promotion, removal, `visual-diff.md`, and approval digests remain as specified; the new description check applies to current durable Screen descriptions and existing archived descriptions remain readable unless their screen is linted. Realized by leaving those components unchanged.
- **No Ise rebuild decision.** `givn/ise.yaml` resolves `guidance.default_rebuild` to `false`; the change records no rebuild decision, no rebuild axes, and no rebuild evidence.

## Visual Design Contract

- Visual change: none
- Visual change reason: screen-description validation, guidance, and documentation only; no rendered screen changes.

### Persona disposition

No `PERSONAS:` review entry is recorded because the change alters no rendered screen. The owning use case's confirmed Personas are review lenses for the CLI and documentation text.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Writes and reads screen descriptions and sees which reference lacks a state description. | Lint refusal and design-guidance scenarios |
| `external-contributor--open-source-consumer` | Reads reference Markdown to understand which screen state an image shows. | Screen-description rule and updated example |
| `givn-maintainer--owner` | Maintains the screen-description parser, guidance, and durable constraint text. | D1-D3 and documentation updates |

## Use-Case Traceability

Owning use case: `givn/specs/describe-screens/usecase.md`.

| Use-case contract element | Technical decision | Capability evidence |
|---|---|---|
| Main flow 3: write the screen description and embed every canonical reference | D1: each reference carries a short visible description on its line | Existing e2e scenario with described fixture and updated `development-report.md` |
| Extension 3: missing required content is refused naming the screen and item | D2: an undescribed reference yields a named lint finding | Delta scenario `A screen reference without a visible description is refused` |
| Rule: a Screen description embeds every canonical reference | D1, D3: descriptions become part of the durable screen-description rule and guidance | Delta guidance scenario and documentation updates |
| Success guarantee: validated contract available to design, review, archive, and rebuild | D4, D5: all valid fixtures and canonical references remain accepted; no downstream behavior changes | Existing permanent corpus and e2e suite |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing pin; no toolchain change. |
| Gherkin runner | cucumber-rs `0.23` per `Cargo.lock` | Existing `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs`; no dependency change. |
| Test commands | Existing `givn/commands.yaml` | `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. |

No new crate, module, or external boundary is added.

## Architecture Impact

```mermaid
flowchart LR
  MD["docs/design/screens/<screen>.md References"] --> PARSE["ScreenDescriptions parser"]
  PARSE --> CHECK{"visible text outside image?"}
  CHECK -- no --> FIND["VisualFinding naming screen and reference"]
  CHECK -- yes --> OK["embedded canonical reference"]
  GUIDE["assets/instructions/design.md and docs"] --> MD
```

| Location | Change |
|---|---|
| `src/visual/screens.rs` | Store whether each References image has visible description text; refuse an undescribed canonical reference. |
| `tests/steps/visual_contract_support.rs`, `e2e/tests/steps/visual_contract_support.rs` | Emit described reference lines in fixtures and support an undescribed reference fixture. |
| `tests/steps/screen_descriptions_steps.rs` | Bind the undescribed-reference Given step. |
| `assets/instructions/design.md` | Require a short visible description on the same line as each reference image. |
| `docs/reference.md`, `docs/glossary.md`, `docs/arc42/02-architecture-constraints.md`, `docs/arc42/08-crosscutting-concepts.md` | State the description rule and example. |
| `docs/design/screens/development-report.md` | Add a short description to every embedded reference. |

### Component interfaces and Components

Deleted. This change declares no new Component interface: it extends the existing screen-description parser and validation inside `src/visual/screens.rs`.

## Data Model Changes

`ScreenDescription.references` becomes a list of entries carrying the canonical target and whether that image line has visible description text. No configuration key, persisted format outside the existing Markdown `References` section, archive receipt, or approval digest changes.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `screen-descriptions` | `tests/steps/screen_descriptions_steps.rs` | same file |

The existing shared bindings in `tests/steps/mod.rs` and `tests/steps/user_interface_declaration_steps.rs` are reused for the guidance scenario. No delta step-definition copy is added.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario run command:

```sh
GIVN_FEATURES="$PWD/givn/changes/screen-reference-descriptions/specs" \
GIVN_TEST_RUNNER=cargo \
  cargo test --locked --test features_runner -- \
  --exact "describe-screens/screen-descriptions.feature::A screen reference without a visible description is refused"
```

## Test Strategy

- **Test runner.** `verify.command` is `./run-tests.sh --non-e2e` and `verify.e2e_command` is `./run-tests.sh --e2e`; both execute the shared feature corpus.
- **Strict mode.** `tests/features_runner.rs` calls `.fail_on_skipped()` and the e2e package keeps the same strict configuration.
- **RED/GREEN.** The missing-description scenario fails against the current validator because the bare reference is accepted; the guidance scenario fails because the served instruction does not contain the new wording. Updating fixtures makes the existing valid scenario and all other visual-contract fixtures use described references.
- **Coverage boundary.** The parser check covers a described line, an undescribed line, and the existing malformed/unterminated-link cases. The guidance check covers the served instruction text.

### External Boundary Cases

| Case | Evidence |
|---|---|
| Missing visible description on a canonical reference line | Delta refusal scenario |
| Reference line with a description before the image | Updated fixture and existing e2e validation scenario |
| Reference line with only an image and list marker | Refusal scenario |
| Malformed or unterminated link | Existing permanent screen-description scenarios |
| External non-image link in References | Existing fixture helper remains accepted |

## Interaction Coverage Matrix

| Inventory entry | `@e2e` scenario | Real interface | Driving mechanism | Change evidence |
|---|---|---|---|---|
| `describe-screens` / `screen-descriptions`: validate the screen description and embedded references | Consumer validates the screen description and embedded references | CLI process | `e2e/tests/e2e_runner.rs` invokes the built `givn` binary through `GIVN_BIN` with `givn lint`. | The permanent `@e2e` scenario is unchanged; its fixture now uses described reference lines. The new refusal and guidance scenarios are regular variants of the same validation action, so no new inventory entry or `@e2e` scenario is added. |

No browser, HTTP API, library SDK, or message bus boundary exists for this change.

## Strict Mode (mandatory)

`tests/features_runner.rs` calls `.fail_on_skipped()`. The e2e package keeps the
same strict configuration. New step bodies assert concrete fixture shape or
lint findings; no empty step body is added.

## Local Runnability & Digital Twins (mandatory)

Local run command for the product:

```sh
cargo run -- lint
```

Local verification command:

```sh
./run-tests.sh
```

No external service, database, container, or network dependency is involved.
The scenarios create temporary fixture projects and run the compiled binary.

## E2E Smoke Test Infrastructure

Interface type: CLI. The e2e package invokes the built `givn` binary and reads
its exit status, stdout, stderr, and fixture files.

E2E runner command: `./run-tests.sh --e2e`.

E2E step location: `e2e/tests/steps/`, one file per capability. The existing
`screen-descriptions` e2e scenario remains the real-interface evidence.

Local test infrastructure: temporary fixture projects and the compiled binary.

E2E framework choice and justification: existing cucumber-rs package in `e2e/`;
no new framework or dependency is needed.

## Coverage process boundaries

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| Component test runner | `./measure-coverage.sh` via `cargo llvm-cov` | Instrumented `features_runner` test binary | coverage/non-e2e profraw data | `./merge-coverages.sh` into `coverage/non-e2e-cobertura.xml` | `ScreenDescriptions::validate` reference-description branch in `src/visual/screens.rs` |
| Built `givn` CLI | `./run-tests.sh --e2e` via `GIVN_BIN` under coverage instrumentation | Instrumented `target/debug/givn` | coverage/e2e profraw data | `./merge-coverages.sh` into `coverage/e2e-cobertura.xml` | `givn lint` screen-description validation through the built CLI |

measured: production `src/**`
excluded: tests, e2e package, generated assets, docs, and build artifacts
changed after result: forbidden; move the file or fix the measurement instead

## Risks and Limits

- The rule checks that visible description text exists; it cannot judge whether the prose is accurate or useful.
- Existing consumer projects with undescribed references fail `givn lint` until their References lines are described; historical archives stay unchanged and readable.
- The alt text remains free-form and is not the required description.

## Open Technical Questions

None.
