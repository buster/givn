# Tasks: fix-review-context-regressions

Owning use case: `givn/specs/verify-change/usecase.md`.

The operator authorized implementation, verification, commits, push, archive,
and CI fixes. Each batch records its real revision below. The earlier text that
withheld commits is superseded by that authorization.

## Setup

- [x] **Task: re-prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode is `.fail_on_skipped()` in
    `tests/features_runner.rs`. An undefined or pending step fails the run.
  - `verify.command` and `verify.e2e_command` stay `./run-tests.sh --non-e2e`
    and `./run-tests.sh --e2e`.
  - No step body may be `{}`, a bare `pass`, or a bare `return`.
  - Single-scenario command:
    `GIVN_FEATURES="$PWD/givn/changes/fix-review-context-regressions/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --name "<title>"`.
  - Strict-mode proof: the temporary undefined-step probe exited 1 with
    `Step doesn't match any function`; the probe directory was removed.

## Batch: restore-review-context-gate

Owning use case: `givn/specs/verify-change/usecase.md`.

- [x] **Scenario: A self-review proposal refuses an independent final review**

  - [x] COMMIT: 460be53f38d8bdbb9079b31ea23da45cf0a3c8f2 -- Batch: restore-review-context-gate

  **Design constraints**
  - Both proposal-versus-final kind directions return the previous refusals.
  - Refusal text names the requested kind in the proposal.

- [x] **Scenario: A legacy proposal refuses an independent final review with a self-review design review**

  - [x] COMMIT: 460be53f38d8bdbb9079b31ea23da45cf0a3c8f2 -- Batch: restore-review-context-gate

  **Design constraints**
  - An independent final review requires an independent design review even
    when the proposal records no kind.
  - A design review without a kind is refused in the independent-final branch.

- [x] **Scenario: A spaced and mixed-case self-review spelling is accepted**

  - [x] COMMIT: 460be53f38d8bdbb9079b31ea23da45cf0a3c8f2 -- Batch: restore-review-context-gate

  **Design constraints**
  - `Review kind` parsing is case-insensitive and accepts `self review`.

- [x] **Task: add unit regressions for parser and refusal edge cases**

  **Design constraints**
  - Empty, whitespace-only, decorated-empty, and empty-duplicate markers are
    refused.
  - Read errors follow the previous absent-record behavior.
  - Missing-field and invalid-kind refusals name the file path and the previous
    wording.
  - The four reviewer-context comparisons stay absent.

## Verification evidence

- Strict-mode probe: an undefined step in a temporary feature made the runner
  exit 1 with `Step doesn't match any function`; the probe was removed.
  `tests/features_runner.rs` keeps `.fail_on_skipped()`.
- Delta suite:
  `GIVN_FEATURES="$PWD/givn/changes/fix-review-context-regressions/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --tags "not @e2e and not @givn.removed"`
  — 3 scenarios, 23 steps passed.
- Library unit tests: `cargo test --locked --lib` — 696 passed, including the
  review-context regressions.
