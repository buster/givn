# Tasks: tui-cell-pixel-sizes

Owning use cases: `givn/specs/describe-screens/usecase.md`,
`givn/specs/create-change/usecase.md`,
`givn/specs/verify-change/usecase.md`,
`givn/specs/archive-change/usecase.md`, and
`givn/specs/rebuild-in-working-tree/usecase.md`.

All delta scenarios are non-`@e2e`; the change adds no new `@e2e` scenario
title and moves no tag. Existing `@e2e` scenarios keep their titles and real
CLI assertions; the shared e2e fixture support updates TUI token documents and
PNG writers in the `tui-token-cell-pixel-schema` batch.

The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to `false`,
so this change records no `Rebuild decision` and runs no `givn ise clean` or
`givn ise check --since`.

## Setup

- [x] **Task: re-prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode is `.fail_on_skipped()` in
    `tests/features_runner.rs`. An undefined or pending step fails the run.
  - `verify.command` and `verify.e2e_command` stay `./run-tests.sh --non-e2e`
    and `./run-tests.sh --e2e`.
  - No step body may be `{}`, a bare `pass`, or a bare `return`;
    unimplemented work uses `unimplemented!("TODO")` only during RED.
  - Single-scenario command:
    `GIVN_FEATURES="$PWD/givn/changes/tui-cell-pixel-sizes/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --name "<title>"`.
  - Proof of strictness (temporary probe, removed afterwards):
    ```
    GIVN_FEATURES="$tmp" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --tags "not @givn.removed"
    Feature: Strict probe
      Scenario: Undefined step probe
       ✘  Given no step definition binds this phrase
          Step failed:
          Step doesn't match any function
    [Summary] 1 feature, 1 scenario (1 failed), 1 step (1 failed)
    exit status: 1
    ```

## Batch: tui-token-cell-pixel-schema

Owning use cases: `givn/specs/describe-screens/usecase.md`,
`givn/specs/create-change/usecase.md`,
`givn/specs/verify-change/usecase.md`, and
`givn/specs/rebuild-in-working-tree/usecase.md`.

- [x] **Scenario Outline: A malformed TUI screen capture size is refused with a named finding**
  - [x] COMMIT: 44e7cb7f5eeec64b708182f4a461c252dfb00617 -- Batch: tui-token-cell-pixel-schema

  **Design constraints**
  - `src/visual/tokens.rs` validates TUI entries as objects with exactly
    string `cells` (CellSize) and `pixels` (PixelSize); rejects non-object,
    missing, invalid, zero, and unknown keys with named findings without
    rewriting `tokens.json`.
  - `tests/steps/visual_tokens_steps.rs` adds the TUI token-defect fixture
    helper; `tests/steps/visual_contract_support.rs` emits the TUI object
    schema and maps cell keys to declared pixel bytes.

- [x] **Scenario: A tui token set declares each cell grid with its PNG pixel size**
  - [x] COMMIT: 44e7cb7f5eeec64b708182f4a461c252dfb00617 -- Batch: tui-token-cell-pixel-schema

  **Design constraints**
  - Valid TUI tokens are `[{ "cells": "80x24", "pixels": "800x480" }, { "cells": "120x40", "pixels": "1200x800" }]`;
    required defaults compare TUI `cells` against `80x24` and `120x40`.
  - `VisualTokens::declared_sizes` preserves canonical keys (`80x24`, `120x40`)
    and resolves pixels; web token schema stays viewport pixel strings.

- [x] **Scenario: A terminal screen reference PNG must match the terminal size**
  - [x] COMMIT: 44e7cb7f5eeec64b708182f4a461c252dfb00617 -- Batch: tui-token-cell-pixel-schema

  **Design constraints**
  - `src/visual/review.rs` resolves TUI cell key `80x24` through tokens to
    expected pixels `800x480` and reports a mismatch naming
    `expected 800x480 px for cells 80x24, got 80x24 px`.
  - `tests/steps/visual_review_gate_steps.rs` writes the explicit wrong
    80x24-pixel PNG for the TUI dimension scenario.

- [x] **Scenario: A terminal screenshot with the declared pixel size passes review**
  - [x] COMMIT: 44e7cb7f5eeec64b708182f4a461c252dfb00617 -- Batch: tui-token-cell-pixel-schema

  **Design constraints**
  - TUI fixture evidence for `80x24` cells is an 800x480 PNG and for `120x40`
    cells is a 1200x800 PNG; review accepts when the IHDR matches declared
    `pixels`.
  - `tests/steps/visual_contract_support.rs` and the e2e fixture support map
    the cell keys to those pixel dimensions for canonical and evidence files.

- [x] **Scenario: A TUI rebuild accepts fresh evidence at the declared pixel size**
  - [x] COMMIT: 44e7cb7f5eeec64b708182f4a461c252dfb00617 -- Batch: tui-token-cell-pixel-schema

  **Design constraints**
  - `src/visual/rebuild.rs` resolves each canonical key through
    `VisualTokens::declared_sizes` for the effective interfaces and compares
    PNG IHDR dimensions with the declared pixel size.
  - New TUI rebuild fixture steps create an `Interface: tui` rebuild change and
    matching evidence via the shared cell-to-pixel writer.

- [x] **Scenario: A TUI rebuild refuses fresh evidence at the cell grid pixel count**
  - [x] COMMIT: 44e7cb7f5eeec64b708182f4a461c252dfb00617 -- Batch: tui-token-cell-pixel-schema

  **Design constraints**
  - Rebuild mismatch messages use the same TUI pixel/cell wording:
    `expected 800x480 px for cells 80x24, got 80x24 px`.
  - New rebuild step writes `reader/80x24--default.png` evidence with 80x24
    pixels, proving cell-count PNGs are refused.

## Batch: tui-cell-pixel-guidance

Owning use cases: `givn/specs/create-change/usecase.md` and
`givn/specs/describe-screens/usecase.md`.

- [x] **Scenario: Visual guidance distinguishes terminal cells from PNG pixels**
  - [x] COMMIT: cb05999cd341fad0ad33e7daf68c8dbb049e06d8 -- Batch: tui-cell-pixel-guidance

  **Design constraints**
  - `assets/instructions/design.md`, `specs.md`, `steps.md`, and `review.md`
    state the TUI `cells`/`pixels` token shape, the `80x24` -> `800x480`
    example, cell-keyed canonical paths, and pixel-based validation.
  - `EffectiveGuidance` serves the changed assets through `givn instructions`.

- [x] **Scenario: The ejected design template shows only the declared visual contract form**
  - [x] COMMIT: cb05999cd341fad0ad33e7daf68c8dbb049e06d8 -- Batch: tui-cell-pixel-guidance

  **Design constraints**
  - `assets/templates/design.md` includes the TUI `cells`/`pixels` example
    (`80x24`, `800x480`) and cell-keyed canonical path rule; `givn eject
    design:template` serves it.
  - `docs/reference.md`, `docs/glossary.md`, and the affected arc42 chapters
    describe `CellSize`, `PixelSize`, and the TUI token mapping.

**Done when:** every box checked with a batch commit, both
`./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` exit 0 on the full
suite, and the e2e setup proof remains recorded.
