# Design: status-changed-scenario-verification

## Overview

`givn status` currently projects receipt freshness as a single `Verification:` string in text and a `"verification"` string in JSON. This change replaces that projection with a typed changed-scenario verification state rendered as a labeled block and a structured JSON object.

`src/state.rs` owns the projection: it reads the change receipt, separates applicability, phase, missing, unreadable, unavailable, current, documentation-only reuse, and stale states, and retains the scenario count and tested/current revisions. `src/cli/status.rs` renders the block in detail text output and the `changed_scenario_verification` object in detail and summary JSON output. No receipt creation, freshness predicate, review gate, or archive gate changes.

## Decisions

No proposal `D<n>` question exists: the proposal records none.

- **Decides D1: status names the projection `changed-scenario verification` and keeps receipt evaluation in the existing freshness predicate.** `src/state.rs` replaces the string field with a `ChangedScenarioVerification` enum and reads the receipt once through `ChangeReceipt::read` and `ChangeReceipt::freshness`. The existing `ProofStatus` rules remain authoritative; status only projects them with `executed_total()` and revision details. Realized in `src/state.rs`.
- **Decides D2: phase comes from the `tasks` artifact status.** A missing receipt is `pending (first required in tasks)` while the `tasks` artifact is `Pending` or `Partial`; after `tasks` is complete or skipped, a missing required receipt is `missing`. An explicit no-behavior-change declaration is `not applicable` with no gates. Realized in `src/state.rs` (`ChangeState::from_manifest` passes the artifact list to `inspect_verification`).
- **Decides D3: errors are distinct from absence.** A missing receipt file is `missing` or `pending`; a receipt that fails to parse is `unreadable`; a receipt that cannot be evaluated because the project root or SCM backend is unavailable is `unavailable`. Realized in `src/state.rs`.
- **Decides D4: text output is a labeled block, JSON is a structured object.** Detail text output prints `Changed-scenario verification:` with `State:`, `Gates:`, optional `Detail:`, `Reasons:`, and `Run:` lines. JSON replaces `"verification"` with `"changed_scenario_verification"` carrying `state`, `gates`, `detail`, optional `scenarios`, `tested_revision`, `current_revision`, and `stale_reasons`. Realized in `src/cli/status.rs`.
- **Decides D5: the delta modifies the existing status scenarios and adds output-variant scenarios without a new `@e2e` action.** The permanent `@e2e` scenario `Detail mode — active change with all required done (text)` is modified to assert the new block. New regular scenarios cover pending, current detail, documentation-only reuse, stale reasons, unreadable receipt, not applicable, and JSON details. Realized in `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature`.
- **Decides D6: documentation names the block, states, and gate phases.** `docs/reference.md`, `docs/workflow.md`, `docs/arc42/06-runtime-view.md`, and `docs/glossary.md` document the output and the `tasks` to `review`/`archive` lifecycle. Realized in those files.
- **No Ise rebuild decision.** The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to `false`; the change records no rebuild decision, no rebuild axes, and no rebuild evidence.

## Visual Design Contract

- Visual change: none
- Visual change reason: the change alters CLI text and JSON output; no rendered screen changes.

### Persona disposition

No `PERSONAS:` review entry is recorded because the change alters no rendered screen. The owning use case's confirmed Persona is a review lens for the status text.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Reads status to understand whether changed-scenario verification is pending, missing, current, reusable, stale, or not applicable and which gates consume it. | Delta scenarios for pending, current, documentation-only reuse, stale reasons, unreadable, not applicable, and JSON details |

## Use-Case Traceability

Owning use case: `givn/specs/inspect-change-state/usecase.md`.

| Use-case contract element | Technical decision | Capability evidence |
|---|---|---|
| Goal: understand current change and artifact state without reading workflow files | Status reports changed-scenario verification as a named block with scope, phase, and gates instead of an ambiguous `Verification:` line. | Delta scenarios for pending, current detail, and gates |
| Main flow: receipt freshness reported separately from artifact completion | D2-D4: status reads artifact statuses for phase and the receipt for freshness, without changing completion logic. | Modified freshness outline and pending scenario |
| Rule: current, stale, missing, unreadable, unavailable, documentation-only reuse, and not applicable are distinct | D1-D4: typed enum projects each receipt condition with details and reasons. | Modified outline, documentation-only, stale, unreadable, and not applicable scenarios |
| Rule: status runs no verification and mutates nothing | Status still only reads files and the receipt; no execution path is added. | Existing `Inspecting status never executes verification` scenario remains unchanged |
| Success guarantee: identify current state without mistaking completion for readiness | The block names gates and retains the existing completion/readiness distinction. | Modified `Detail mode — active change with all required done (text)` and `Status does not claim archive readiness` assertions |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing pin; no toolchain or edition change. |
| Gherkin runner | cucumber-rs `0.23` per `Cargo.lock` | Existing `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs`; no new dependency. |
| JSON | Existing `serde_json` per `Cargo.lock` | Reuse existing locked crate; no new dependency. |
| Test runner commands | Existing `givn/commands.yaml` values | `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. |

No new crate, module, or external boundary is added.

## Architecture Impact

```mermaid
flowchart LR
  STATE["src/state.rs inspect_verification"] --> RECEIPT["verification/tasks-verification.json"]
  STATE --> ARTIFACTS["artifact states (tasks phase)"]
  STATE --> ENUM["ChangedScenarioVerification"]
  ENUM --> TEXT["src/cli/status.rs text block"]
  ENUM --> JSON["src/cli/status.rs JSON object"]
```

| Location | Change |
|---|---|
| `src/state.rs` | Add typed changed-scenario verification projection, phase detection from the `tasks` artifact, distinct error states, and details from the receipt. |
| `src/cli/status.rs` | Replace the `Verification:` line with the block and replace the JSON `verification` string with `changed_scenario_verification`. |
| `tests/steps/run_command_steps.rs` | Parse the new text block and JSON object, and add fixture steps for documentation-only, malformed receipt, and no-behavior-change states. |
| `e2e/tests/steps/run_command_steps.rs` | Mirror the state assertion for the modified `@e2e` status scenario. |
| `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature` | Modified and added delta scenarios for the new block and JSON contract. |
| `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/usecase.md` | Delta use-case rules for the states, phase, and gates. |
| `docs/reference.md` | Status command row and verification reference describe the block, states, and gates. |
| `docs/workflow.md` | Verification and recovery names the status block and phases. |
| `docs/arc42/06-runtime-view.md` | §6.5 and §6.7.1 document the status block and map status labels to receipt states. |
| `docs/glossary.md` | Change verification receipt entry names the status display term `changed-scenario verification`. |

### Component interfaces and Components

Deleted. This change declares no Component interface: it extends the existing status adapter and state projection with one read-only output shape and reuses the existing receipt reader and freshness predicate.

## Data Model Changes

None to persisted data. The change receipt file `verification/tasks-verification.json` and its schema stay unchanged. `ChangeState.verification` changes in memory from `String` to `ChangedScenarioVerification`; status JSON replaces `"verification"` with `"changed_scenario_verification"` as an output contract change.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `report-change-status` | `tests/steps/run_command_steps.rs` | same file |

The e2e runner mirrors the state assertion in `e2e/tests/steps/run_command_steps.rs`. No new step definition file is created. Existing step bindings in `tests/steps/mod.rs` and `tests/steps/workflow_enforcement_steps.rs` are reused for project setup, complete artifacts, running commands, exit status, stdout content, and no-receipt fixtures.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario run command:

```sh
GIVN_FEATURES="$PWD/givn/changes/status-changed-scenario-verification/specs" \
GIVN_TEST_RUNNER=cargo \
  cargo test --locked --test features_runner -- \
  --exact "inspect-change-state/report-change-status.feature::Status reports changed-scenario verification block details for a current receipt"
```

## Test Strategy

- **Test runner.** `verify.command` is `./run-tests.sh --non-e2e`; it executes the permanent corpus and the delta feature through `tests/features_runner.rs`. `verify.e2e_command` is `./run-tests.sh --e2e`. The delta modifies one existing `@e2e` scenario and adds regular scenarios; `givn check tasks` runs both applicable levels for the delta.
- **Strict mode.** `tests/features_runner.rs` calls `.fail_on_skipped()` and the e2e package keeps the same strict configuration. Undefined or pending steps fail.
- **Single-scenario command.** Use the command above with a scenario title from the delta feature; the delta feature is also runnable as a whole with `GIVN_FEATURES=givn/changes/status-changed-scenario-verification/specs`.
- **RED/GREEN.** The delta scenarios fail against the current binary because the text block and `changed_scenario_verification` JSON object do not exist. They pass once `src/state.rs` and `src/cli/status.rs` are updated. The unreadable scenario protects the distinction from `missing`; the pending scenario protects phase detection; the documentation-only scenario protects revision details; the stale scenario protects reason and rerun rendering.
- **Documentation assertions.** No new step definition checks prose; the existing full-suite documentation and lint checks cover the updated files.

### External Boundary Cases

The boundary is the project change files and SCM revision read by `givn status`:

| Case | Evidence |
|---|---|
| Change before `tasks` with no receipt | Delta `Status reports changed-scenario verification as pending before tasks` scenario |
| Completed change with no receipt | Modified `Status reports receipt freshness separately from artifact completion` outline and modified `@e2e` detail scenario |
| Current receipt | Delta current detail scenario and JSON scenario |
| Documentation-only reuse | Delta `Status reports documentation-only reuse with both revisions` scenario |
| Stale receipt | Delta stale-reasons scenario and modified outline |
| Malformed receipt | Delta unreadable-receipt scenario |
| No behavior change | Delta not-applicable scenario |
| Multiple active changes list JSON | `summary_json` uses the same structured object; existing list scenarios keep exit and output behavior |

## Interaction Coverage Matrix

| Inventory entry | `@e2e` scenario | Real interface | Driving mechanism | Change evidence |
|---|---|---|---|---|
| `inspect-change-state` / `report-change-status`: inspect detailed change state (text/JSON and receipt freshness are variants) | Detail mode — active change with all required done (text) | CLI process | `e2e/tests/e2e_runner.rs` invokes the built `givn` binary through `GIVN_BIN` with `status --change done`. | The permanent `@e2e` scenario is modified in the delta to assert the new block; new regular scenarios are output variants of the same status action, so no new inventory entry or `@e2e` title is added. |

No browser, HTTP API, library SDK, or message bus boundary exists in Givn.

## Strict Mode (mandatory)

`tests/features_runner.rs` calls `.fail_on_skipped()`. The e2e package keeps the same cucumber-rs strict configuration. All new step bodies assert concrete text, JSON, or filesystem state; none are empty or no-op.

## Local Runnability & Digital Twins (mandatory)

Local run command for the product:

```sh
cargo run -- status
```

The change needs no container, network, or external service. The repository's self-dogfood command builds and runs the binary directly.
