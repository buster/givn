# Tasks: png-only-screen-references

Owning use cases: `givn/specs/describe-screens/usecase.md`,
`givn/specs/create-change/usecase.md`,
`givn/specs/verify-change/usecase.md`,
`givn/specs/archive-change/usecase.md`, and
`givn/specs/migrate-visual-contract/usecase.md`.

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
    `GIVN_FEATURES="$PWD/givn/changes/png-only-screen-references/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --name "<title>"`.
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

## Batch: png-reference-contract

Owning use cases: `givn/specs/describe-screens/usecase.md`,
`givn/specs/create-change/usecase.md`,
`givn/specs/verify-change/usecase.md`, and
`givn/specs/archive-change/usecase.md`.

- [x] **Scenario: A screen description may not embed another screen's reference**
  - [x] COMMIT: ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4 -- Batch: png-reference-contract

  **Design constraints**
  - `CanonicalReference` in `src/visual/paths.rs` accepts only lowercase `.png`;
    `CANONICAL_PATTERN_HINT` names `.png` and `ReferenceExtension` is removed.
  - `ScreenDescriptions` in `src/visual/screens.rs` refuses a non-`.png`
    reference path with the `.png` hint.

- [x] **Scenario: A TUI screen reference uses a PNG image**
  - [x] COMMIT: ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4 -- Batch: png-reference-contract

  **Design constraints**
  - TUI canonical references use `reader/80x24--default.png` and
    `reader/120x40--default.png`; `tests/steps/visual_contract_support.rs`
    writes PNG bytes for every canonical and evidence file.
  - `ScreenDescriptions` validates the TUI contract with `givn lint`.

- [x] **Scenario: A screen reference using the SVG extension is refused**
  - [x] COMMIT: ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4 -- Batch: png-reference-contract

  **Design constraints**
  - `src/visual/paths.rs` rejects `.svg` as malformed; `src/visual/screens.rs`
    reports the malformed file and the expected `<state>.png` pattern.
  - `tests/steps/visual_contract_support.rs::write_canonical_for_size` writes
    bytes without deriving a format from the filename.

- [x] **Scenario Outline: A visual reference step with a malformed path is refused**
  - [x] COMMIT: ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4 -- Batch: png-reference-contract

  **Design constraints**
  - `VisualReferenceSteps::scan` in `src/visual/reference_steps.rs` parses
    `CanonicalReference`, so `.svg` in the Examples is refused with the `.png`
    pattern hint.
  - The malformed-path examples include `docs/design/screens/reader/1920x1080--default.svg`.

- [x] **Scenario: A TUI visual reference step names the canonical PNG path**
  - [x] COMMIT: ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4 -- Batch: png-reference-contract

  **Design constraints**
  - `VisualReferenceSteps::validate_targets` in
    `src/visual/reference_steps.rs` builds `docs/design/screens/<screen>/<size>--<state>.png`
    for both `web` and `tui`; the terminal fixture table uses `.png`.
  - `src/cli/check.rs` design check accepts the TUI PNG reference steps.

- [x] **Scenario: A TUI visual reference step naming an SVG path is refused**
  - [x] COMMIT: ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4 -- Batch: png-reference-contract

  **Design constraints**
  - Change-scoped lint scans `VisualReferenceSteps` through the `.png`-only
    `CanonicalReference` parser and reports the malformed `.svg` target path.

- [x] **Scenario: A terminal screen reference PNG must match the terminal size**
  - [x] COMMIT: ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4 -- Batch: png-reference-contract

  **Design constraints**
  - `VisualReviewGate` in `src/visual/review.rs` calls `ImageHeader::parse_png`
    directly, validates the PNG dimensions against the declared capture size,
    and reports the declared size; `expected_extension` and the SVG branch are
    removed.
  - `src/visual/image.rs` keeps only the PNG signature and IHDR reader.
  - `tests/steps/visual_review_gate_steps.rs` provides the terminal PNG
    dimension fixture phrase and `tests/` plus `e2e/tests/steps/` fixture
    tables use `.png`.

- [x] **Scenario: A web reference using the SVG extension is refused**
  - [x] COMMIT: ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4 -- Batch: png-reference-contract

  **Design constraints**
  - `VisualReviewGate` reports the malformed SVG reference-step findings from
    the `.png`-only parser; the old "wrong image extension" branch is removed.
  - `tests/steps/visual_review_gate_steps.rs` and
    `tests/steps/visual_contract_support.rs` support the SVG-path refusal
    fixture without requiring SVG evidence bytes.

- [x] **Scenario: Archive promotes a TUI screen reference**
  - [x] COMMIT: ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4 -- Batch: png-reference-contract

  **Design constraints**
  - `ScreenReferencePromotion` in `src/visual/archive.rs` promotes to the
    canonical `.png` path; `RebuildVisuals` in `src/visual/rebuild.rs` calls
    `ImageHeader::parse_png`.
  - `tests/steps/screen_reference_promotion_steps.rs` TUI size entries use
    `.png`.

## Batch: png-guidance

Owning use cases: `givn/specs/create-change/usecase.md` and
`givn/specs/verify-change/usecase.md`.

- [x] **Scenario: Design and step guidance names the canonical path and evidence location**
  - [x] COMMIT: 32a38a461a07f88f17f840996b2fd4a07c7d316f -- Batch: png-guidance

  **Design constraints**
  - `assets/instructions/design.md` and `assets/instructions/steps.md` replace
    `<ext>` with `.png` in the canonical and evidence paths and state PNG only.
  - `EffectiveGuidance` serves the changed files through `givn instructions`;
    the unrelated `_steps.<ext>` wording in `steps.md` stays.

- [x] **Scenario: Declared project design guidance shows only the declared visual contract form**
  - [x] COMMIT: 32a38a461a07f88f17f840996b2fd4a07c7d316f -- Batch: png-guidance

  **Design constraints**
  - `assets/instructions/design.md` prescribes `.png` paths and states that
    Screen references are PNG images with SVG refused; no `<ext>` or `.svg`
    remains in the visual guidance.

- [x] **Scenario: Declared project step and review guidance shows only the declared layout**
  - [x] COMMIT: 32a38a461a07f88f17f840996b2fd4a07c7d316f -- Batch: png-guidance

  **Design constraints**
  - `assets/instructions/steps.md` and `assets/instructions/review.md` name
    the `.png` canonical and evidence paths; `steps.md` no longer presents `<screen-capture-size>--<state>.<ext>` and `review.md` validates PNG headers.

- [x] **Scenario: Declared project specs guidance shows only the declared evidence layout**
  - [x] COMMIT: 32a38a461a07f88f17f840996b2fd4a07c7d316f -- Batch: png-guidance

  **Design constraints**
  - `assets/instructions/specs.md` names `.png` canonical and evidence paths
    and the PNG-only rule; no `<ext>` or `.svg` appears in the visual section.

- [x] **Scenario: The ejected design template shows only the declared visual contract form**
  - [x] COMMIT: 32a38a461a07f88f17f840996b2fd4a07c7d316f -- Batch: png-guidance

  **Design constraints**
  - `assets/templates/design.md` uses `docs/design/screens/<screen>/<screen-capture-size>--<state>.png`
    and the PNG-only rule; `givn eject design:template` serves it.

- [x] **Scenario: The ejected review template shows only the declared evidence layout**
  - [x] COMMIT: 32a38a461a07f88f17f840996b2fd4a07c7d316f -- Batch: png-guidance

  **Design constraints**
  - `assets/templates/review.md` uses `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png`
    and PNG-only wording; `givn eject review:template` serves it.

- [x] **Scenario: Canonical policy requires evidence for every declared UI state**
  - [x] COMMIT: 32a38a461a07f88f17f840996b2fd4a07c7d316f -- Batch: png-guidance

  **Design constraints**
  - `assets/instructions/specs.md` replaces `<screen-capture-size>--<state>.<ext>`
    with `<screen-capture-size>--<state>.png` and states PNG only; no `<ext>`
    or `.svg` remains in the emitted policy.

## E2E Smoke Tests

The E2E package uses the existing cucumber-rs runner and `GIVN_BIN`; the
changed `@e2e` scenarios are existing interaction titles with updated PNG
assertions. The shared PNG fixture support in `e2e/tests/steps/` is updated in
the same `png-guidance` batch commit.

- [x] **Task: configure the E2E runner and prove strict mode**

  **Design constraints**
  - E2E runner `./run-tests.sh --e2e`; `verify.e2e_command` stays unchanged and
    selects only `@e2e` scenarios through the cucumber tag filter.
  - Strict mode is the existing cucumber-rs `.fail_on_skipped()` configuration.
  - Local run command is `cargo run -- instructions`; the CLI needs no service,
    database, container, or digital twin.
  - Strict-mode proof: the undefined-step probe exited 1 with
    `Step doesn't match any function`; the delta E2E run
    `GIVN_FEATURES="$PWD/givn/changes/png-only-screen-references/specs" ./run-tests.sh --e2e`
    passed 2 scenarios and 25 steps through `GIVN_BIN`.

- [x] **@e2e Scenario: Author requests the visual design contract guidance**
  - [x] COMMIT: 32a38a461a07f88f17f840996b2fd4a07c7d316f -- Batch: png-guidance

  **Design constraints**
  - `assets/instructions/design.md` carries the `.png` canonical/evidence path
    and PNG-only statements; the E2E scenario invokes
    `givn instructions design --change visual-ui-review` through `GIVN_BIN`.
  - Assertions require `.png` and reject `<ext>` and `.svg`.

- [x] **@e2e Scenario: Canonical E2E policy is emitted by specs instructions**
  - [x] COMMIT: 32a38a461a07f88f17f840996b2fd4a07c7d316f -- Batch: png-guidance

  **Design constraints**
  - `assets/instructions/specs.md` carries the `.png` path grammar and PNG-only
    policy; the E2E scenario invokes `givn instructions specs` through
    `GIVN_BIN`.
  - Assertions require `.png` and reject `<ext>` and `.svg`.
  - `e2e/tests/steps/visual_contract_support.rs` and
    `e2e/tests/steps/visual_review_gate_steps.rs` use PNG-only TUI fixtures.

**Done when:** every box checked with a batch commit, both
`./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` exit 0 on the full
suite, and the e2e setup proof is pasted.
