# Design: fix-review-context-regressions

## Overview

Restore the completed-review gate's pre-relaxation production logic in
`src/review_context.rs`, then omit exactly four reviewer-context comparisons:
the independent reviewer-versus-author check, the self-review
reviewer-versus-author check, and the independent and self-review
design-review-versus-final-review checks.

Everything else returns to the behavior of `23fe781e`:

- `Review kind` parsing is case-insensitive and accepts `self review`.
- Empty, whitespace-only, decorated-empty, and empty-duplicate markers are
  absent values, so the required-field checks refuse them.
- The proposal-versus-final kind rule runs in both directions.
- An independent final review requires an independent design review whenever a
  design-review record is present, including when the proposal records no kind.
- A self-review final review refuses an independent design review.
- A legacy record with no kind in the proposal and the final review keeps its
  previous result.
- Fenced examples are ignored; marker syntax, last-marker-wins duplicates, and
  read-error behavior follow the previous implementation.
- Refusal text and paths follow the previous implementation.

The public items restored are `ReviewKind`, `ReviewKind::label`,
`ReviewRecord` with its three public fields, and `parse(&Path)`.

## Decisions

No proposal `D<n>` question exists.

- **Decides D1: restore the previous production logic and remove only the four
  reviewer-context comparisons.** The base file at `23fe781e` is the source of
  truth. No legitimate production change exists after `97c43771` in this
  module; the later commits only add tests. Realized in
  `src/review_context.rs`.

- **Decides D2: no rebuild decision.** `givn/ise.yaml` resolves
  `guidance.default_rebuild` to `false`, and this change does not record a
  rebuild decision.

## Architecture Impact

One module changes: `src/review_context.rs`. Its consumers stay
`src/integrity_hook.rs` (`run_integrity_hook` calls `review_context::check`)
and `src/cli/archive.rs`. No persisted state, configuration key, record field,
or dependency changes. The change stays within one module with one external
dependency (the files of one change directory) and simple rules, so it adds no
Component interface, adapter, or composition root.

```mermaid
flowchart LR
  H["integrity_hook::run_integrity_hook"] --> C["review_context::check"]
  A["cli/archive"] --> C
  C --> P["proposal.md"]
  C --> D["design-review.md"]
  C --> R["review.md"]
```

## Step Definitions

| Capability | Step definition file | Notes |
|---|---|---|
| `givn-workflow-enforcement` | `tests/steps/workflow_enforcement_steps.rs` | The delta reuses the existing review-record and `givn check review` bindings; no new step definition is added. |

## Test Runner

- **Component and delta command:** `./run-tests.sh --non-e2e`
- **End-to-end command:** `./run-tests.sh --e2e`
- **Strict mode:** `tests/features_runner.rs` calls `.fail_on_skipped()`, so an
  undefined or pending step fails the run.
- **Single-scenario command:**
  `GIVN_FEATURES="$PWD/givn/changes/fix-review-context-regressions/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --name "A self-review proposal refuses an independent final review"`

## Testing Strategy

- The delta feature covers the CLI-visible proposal/final kind mismatch, the
  legacy independent-final design-review refusal, and the spaced mixed-case
  `Self Review` vocabulary.
- The unit tests in `src/review_context.rs` cover the edge cases that need
  constructed records: empty and decorated-empty markers, duplicate markers,
  both kind directions, both legacy independent-final design variants, read
  errors, refusal paths, and the retained absence of all four context
  comparisons.

## Risks

- **Most likely failure:** restoring the base file also restores a comparison
  by accident. The unit tests keep the four accepted context-value cases and
  the negative cases explicit.
- **Mitigation:** run the review-context unit tests and the delta scenarios in
  RED before the production edit, then rerun them GREEN.
