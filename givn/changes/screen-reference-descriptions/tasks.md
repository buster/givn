# Tasks: screen-reference-descriptions

Owning use case: `givn/specs/describe-screens/usecase.md`. The delta use-case
document lives at
`givn/changes/screen-reference-descriptions/specs/describe-screens/usecase.md`
and archives to `givn/specs/describe-screens/usecase.md`.

This change adds two non-`@e2e` delta scenarios in one behavior batch. The
existing `@e2e` scenario `Consumer validates the screen description and embedded
references` remains the interaction evidence after its fixtures gain described
reference lines; no `@e2e` tag or scenario title moves. The project's
`givn/ise.yaml` resolves `guidance.default_rebuild` to `false`, so this change
records no `Rebuild decision`, no rebuild axes, and no rebuild evidence.

## Setup

- [x] **Task: re-prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode is `.fail_on_skipped()` in
    `tests/features_runner.rs`. An undefined or pending step fails the run.
  - `verify.command` and `verify.e2e_command` remain `./run-tests.sh --non-e2e`
    and `./run-tests.sh --e2e`.
  - No empty or no-op step bodies; unimplemented work uses
    `unimplemented!("TODO")` only during RED.
  - Single-scenario command:
    `GIVN_FEATURES="$PWD/givn/changes/screen-reference-descriptions/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "describe-screens/screen-descriptions.feature::A screen reference without a visible description is refused"`.
  - Strict-mode proof (temporary probe outside the repository, removed
    afterwards):
    ```
    GIVN_FEATURES="$tmp/probe.feature" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "probe.feature::Undefined step probe"
    Feature: Strict probe
      Scenario: Undefined step probe
       ✘  Given a phrase no step definition binds
          Step failed:
          Step doesn't match any function
    [Summary] 1 feature, 1 scenario (1 failed), 1 step (1 failed)
    exit status: 101
    ```
    The probe was removed and the delta baseline re-run at exit 0 after
    implementation.

## Batch: screen-reference-descriptions

Owning use case: `givn/specs/describe-screens/usecase.md`.
Scenario file: `givn/changes/screen-reference-descriptions/specs/describe-screens/screen-descriptions.feature`.

**Design constraints shared by the batch**

- `src/visual/screens.rs` parses each Markdown image in the `References`
  section and records whether its line has visible description text outside the
  image syntax, ignoring list and heading markers.
- A canonical reference without visible description text produces a finding
  naming the screen and reference path:
  `screen description '<screen>' embeds screen reference '<target>' without a visible description`.
- Guidance, glossary, reference, arc42, and Givn's own
  `docs/design/screens/development-report.md` require a short visible
  description on the same line as each image, for example
  `- Setup screen: ![inbox setup 80x24](inbox/80x24--setup.png)`.
- Shared regular and e2e fixture builders emit described reference lines; a
  dedicated regular fixture emits one bare image line for the refusal scenario.
- No rendered screen, canonical path grammar, PNG check, approval, diff, or
  archive behavior changes.

- [x] **Scenario: A screen reference without a visible description is refused**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  **Design constraints**
  - The validator refuses a canonical reference whose References line contains
    only the image and optional list or heading markers.
  - `givn lint` exits non-zero and names `reader/360x780--default.png` and
    `description`.
  - Scenario file:
    `givn/changes/screen-reference-descriptions/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: 966a15c9519108d501689b86f67db87e70e291cb -- Batch: screen-reference-descriptions

- [x] **Scenario: Design guidance requires a short description for each screen reference**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  **Design constraints**
  - `assets/instructions/design.md` states that each canonical Screen
    reference carries a short visible description on the same line as the
    image, with the setup-screen example.
  - Served `givn instructions design --change visual-ui-review` exits 0 and
    contains `short visible description` and `same line`.
  - Scenario file:
    `givn/changes/screen-reference-descriptions/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: 966a15c9519108d501689b86f67db87e70e291cb -- Batch: screen-reference-descriptions

---

**Done when:** every box is checked with the batch commit, both
`./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` exit 0 on the full suite,
and the merged step definitions cover every delta phrase.
