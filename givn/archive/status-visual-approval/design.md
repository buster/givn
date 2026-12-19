# Design: status-visual-approval

## Overview

The change adds the effective `visual-approval` policy to `givn status`. The status command already reports the effective `user-interfaces` declaration from the project configuration or the named change's `config-lock.yaml`. The same source rule now applies to the policy:

- For a project-wide status view (no active change, no active changes, or multiple active changes), the effective policy comes from the current project configuration (`givn/config.yaml`); an absent key or missing configuration resolves `optional`.
- For a named active or archived change, the effective policy comes from that change's `config-lock.yaml`, so a mid-change project edit does not change what status reports for the existing change. A lock without the field resolves `optional`.

Text output gains a `Visual approval: required|optional` line beside the existing `User interfaces:` line in every text view. JSON output gains a top-level `"visual_approval": "required"|"optional"` field in every JSON view. The change is confined to the status CLI adapter and its documentation; no configuration, lock, approval, review, archive, or verification behavior changes.

## Decisions

No proposal `D<n>` question exists: the proposal records none.

- **Decides D1: status resolves the policy through the existing strict reader and lock lookup.** Project-wide views call `VisualApprovalPolicy::load(&project_root)`; a named active or archived change calls `VisualApprovalPolicy::effective_for_change(&change_dir)` or `effective_for_change(&archived_dir)`. The reader remains the single authority for accepted values, missing-file default, and lock precedence. Invalid configuration is still refused by the existing `load_effective()` path before status output is produced. Realized in `src/cli/status.rs`.
- **Decides D2: text and JSON expose the same effective value in every status view.** A shared text reporter prints `User interfaces: ...` and `Visual approval: ...` together in every text mode; JSON payloads carry top-level `"visual_approval": "<required|optional>"` in the archived detail, active detail, no-change, list, and single-active auto-detail views. `VisualApprovalPolicy::as_str` supplies the scalar label. Realized in `src/cli/status.rs`.
- **Decides D3: status stays read-only and preserves existing output and exit behavior.** Reading the policy runs no verification, mutates no configuration, lock, artifact, or receipt, and adds no new stderr advisory. Existing status lines, ordering, and legacy-path reporting remain unchanged, with the new line printed directly after `User interfaces:`. Realized in `src/cli/status.rs`.
- **Decides D4: the delta extends `report-change-status` with regular scenarios only.** The new scenarios are output variants of the existing `givn status` action and reuse existing step bindings. They cover the no-change view, active change list, single-active auto-detail, named active change detail, and archived change view in text and JSON where the view exists. The permanent `@e2e` scenario `Detail mode — active change with all required done (text)` remains the interaction evidence; no new `@e2e` title or interaction inventory entry is added. Realized in `givn/changes/status-visual-approval/specs/inspect-change-state/report-change-status.feature`.
- **Decides D5: user documentation names the status projection.** `docs/reference.md` lists the effective `visual-approval` policy in the `givn status` command row, `README.md` Configuration names the status report, and `assets/config.yaml.tmpl` states that `givn status` reports the effective policy, including the frozen value for a named change. `docs/arc42/06-runtime-view.md` §6.5 notes that status reports the effective user interfaces and visual approval policy. Realized in `docs/reference.md`, `README.md`, `assets/config.yaml.tmpl`, and `docs/arc42/06-runtime-view.md`.
- **No Ise rebuild decision.** The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to `false`; the change records no `Rebuild decision`, no rebuild axes, and no rebuild evidence.

## Visual Design Contract

- Visual change: none
- Visual change reason: the change adds one status text line and one JSON field; no rendered screen changes.

### Persona disposition

No `PERSONAS:` review entry is recorded because the change alters no rendered screen. The owning use case's confirmed Persona is a review lens for the CLI text this change adds.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Reads status to confirm the effective policy for the project and for a named change before editing configuration or running visual approval. | Delta scenarios for text, JSON, missing configuration, and frozen change policy. |

## Use-Case Traceability

Owning use case: `givn/specs/inspect-change-state/usecase.md`.

| Use-case contract element | Technical decision | Capability evidence |
|---|---|---|
| Goal: understand current change and artifact state without reading workflow files | Status reads the effective policy through the existing reader instead of requiring the developer to inspect `config.yaml` and `config-lock.yaml`. | Delta scenarios for project text/JSON, missing configuration, frozen active change, active change list, single active change, and archived change |
| Rule: text, JSON, list, and detail modes use cheap information only and mutate nothing | D1, D2, D3: one read-only policy load per view, no verification or writes. | All delta scenarios and the existing `Inspecting status never executes verification` scenario |
| Rule: status reports the effective `visual-approval` policy from the project or change lock | D1, D2: project-wide reads the current project policy; named active or archived change reads the frozen lock. | Delta text/JSON scenarios and the missing-configuration default scenario |
| Success guarantee: identify the current state without mistaking completion for readiness | The policy line states the gate that will apply without changing review or archive behavior. | Existing receipt freshness and archive-readiness scenarios remain unchanged |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing pin; no toolchain or edition change. |
| Gherkin runner | cucumber-rs `0.23` per `Cargo.lock` | Existing `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs`; no new dependency. |
| JSON and YAML | Existing `serde_json` and `serde_yaml_ng` per `Cargo.lock` | Reuse existing locked crates; no new dependency. |
| Test runner commands | Existing `givn/commands.yaml` values | `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. |

No new crate, module, or external boundary is added.

## Architecture Impact

```mermaid
flowchart LR
  CFG["givn/config.yaml visual-approval"] --> POL["VisualApprovalPolicy::load"]
  LOCK["config-lock.yaml visual-approval"] --> EFF["VisualApprovalPolicy::effective_for_change"]
  POL --> STATUS["src/cli/status.rs"]
  EFF --> STATUS
  STATUS --> TEXT["text: Visual approval: required|optional"]
  STATUS --> JSON["JSON: visual_approval field"]
```

| Location | Change |
|---|---|
| `src/cli/status.rs` | Load the effective policy per view, report it beside `User interfaces:` in text output, and add `"visual_approval"` to every JSON payload. |
| `givn/changes/status-visual-approval/specs/inspect-change-state/report-change-status.feature` | Added delta scenarios for project policy, missing configuration default, frozen change policy, text and JSON output. |
| `givn/changes/status-visual-approval/specs/inspect-change-state/usecase.md` | Delta use-case rule and example for the status policy report. |
| `docs/reference.md` | Status command row names the effective `visual-approval` policy. |
| `README.md` | Configuration row names the status report for the effective policy. |
| `assets/config.yaml.tmpl` | Visual-approval policy comment states that `givn status` reports the effective policy. |
| `docs/arc42/06-runtime-view.md` | §6.5 notes the effective policy reported by status. |

### Component interfaces and Components

Deleted. This change declares no new Component interface: it extends one CLI adapter with one read-only projection and reuses the existing `VisualApprovalPolicy` reader.

## Data Model Changes

None. `givn/config.yaml` and `config-lock.yaml` keep their existing `visual-approval` schema. Status text gains one line and JSON gains one top-level string field; no persisted schema, glossary term, or domain-model relationship changes.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `report-change-status` | `tests/steps/mod.rs` | same file; no new step definition is added |

No new step definition or file is added. The delta scenarios reuse existing
phrases exactly in `tests/steps/mod.rs`, `tests/steps/run_command_steps.rs`,
`tests/steps/user_interface_declaration_steps.rs`, and
`tests/steps/visual_approval_steps.rs`: project setup and `user-interfaces`
declaration, policy setting, starting a change, changing the policy, running a
command, exit status, and stdout containment. No delta step-definition copy is
added.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario run command:

```sh
GIVN_FEATURES="$PWD/givn/changes/status-visual-approval/specs" \
GIVN_TEST_RUNNER=cargo \
  cargo test --locked --test features_runner -- \
  --exact "inspect-change-state/report-change-status.feature::Status reports the effective visual approval policy"
```

## Test Strategy

- **Test runner.** `verify.command` is `./run-tests.sh --non-e2e`; it executes the permanent corpus and the delta feature through `tests/features_runner.rs`. `verify.e2e_command` is `./run-tests.sh --e2e`. The delta adds no `@e2e` scenario, so the e2e level is not applicable to the delta; archive runs both levels on the merged corpus.
- **Strict mode.** `tests/features_runner.rs` calls `.fail_on_skipped()` and the e2e package keeps the same strict configuration. Undefined or pending steps fail. No new step body is added.
- **Single-scenario command.** Use the command above with the exact outline title to run all examples of the new project-policy outline.
- **RED/GREEN.** The new scenarios fail against the current binary because neither the `Visual approval:` line nor the `visual_approval` JSON field exists. They pass once `src/cli/status.rs` reports the effective policy. The missing-configuration scenario protects the default boundary, the frozen-policy scenario protects lock precedence, the list, single-active, and archived scenarios protect those status branches, and existing status scenarios protect unchanged output and behavior.
- **Documentation assertions.** The existing guideline/lint checks cover the updated reference and config-template text through the full non-e2e suite; no new step definition is needed.

### External Boundary Cases

The boundary is the project and change files read by `givn status`:

| Case | Evidence |
|---|---|
| Explicit `visual-approval: required` project policy | Delta text and JSON outline rows |
| Explicit `visual-approval: optional` project policy | Delta text and JSON outline rows |
| Missing `givn/config.yaml` default | Delta `Status reports optional approval when the configuration file is absent` scenario |
| Frozen change policy after a project edit | Delta frozen-policy text and JSON outline rows |
| Invalid policy value | Existing `An invalid visual approval policy is refused without rewriting configuration` and `A refused visual approval policy leaves no change directory` scenarios; status inherits the existing config validation before output |
| Multiple active changes list view | Delta `Status reports the effective visual approval policy in the active change list` text and JSON outline rows |
| Single active change auto-detail view | Delta `Status reports the effective visual approval policy for a single active change` text and JSON outline rows |
| Archived change view | Delta `Status reports the effective visual approval policy for an archived change` scenario, with the existing lock-lookup default |

## Interaction Coverage Matrix

| Inventory entry | `@e2e` scenario | Real interface | Driving mechanism | Change evidence |
|---|---|---|---|---|
| `inspect-change-state` / `report-change-status`: inspect detailed change state (text/JSON and receipt freshness are variants) | Detail mode — active change with all required done (text) | CLI process | `e2e/tests/e2e_runner.rs` invokes the built `givn` binary through `GIVN_BIN` with `status --change done`. | The permanent `@e2e` scenario is unchanged. The delta's regular scenarios are output variants of the same status action (required/optional policy, text/JSON, frozen lock), so no new inventory entry or `@e2e` scenario is added. |

No browser, HTTP API, library SDK, or message bus boundary exists in Givn.

## Strict Mode (mandatory)

`tests/features_runner.rs` calls `.fail_on_skipped()`. The e2e package keeps the
same cucumber-rs strict configuration. The delta adds no new step bodies; all
reused steps assert concrete exit status or stdout content.

## Local Runnability & Digital Twins (mandatory)

Local run command for the product:

```sh
cargo run -- status
```

Local verification command:

```sh
./run-tests.sh
```

No external service, database, container, or network dependency is involved.
The CLI scenarios run the built binary against temporary fixture projects; the
e2e package drives the same binary through `GIVN_BIN`. There is no digital twin
row because the system has no external dependency.

Anticipated interface obstacle: none. Fixture projects and the status command
share the process working directory.

## E2E Smoke Test Infrastructure

Interface type: CLI. The e2e package invokes the built `givn` binary and reads
its exit status, stdout, stderr, and fixture files.

E2E runner command: `./run-tests.sh --e2e` (`verify.e2e_command`).

E2E step location: `e2e/tests/steps/`, one file per capability. The delta adds
no new `@e2e` scenario title and no new interaction inventory entry.

Local test infrastructure: temporary fixture projects, the compiled binary,
and no browser, server, database, or container.

E2E framework choice and justification: existing cucumber-rs package in
`e2e/`, driving the real CLI process; no new framework or dependency is needed.

## Coverage process boundaries

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| Component test runner | `./measure-coverage.sh` via `cargo llvm-cov` | Instrumented `features_runner` test binary | coverage/non-e2e profraw data | `./merge-coverages.sh` into `coverage/non-e2e-cobertura.xml` | `src/cli/status.rs` policy lookup and output branches |
| Built `givn` CLI | `./run-tests.sh --e2e` via `GIVN_BIN` under coverage instrumentation | Instrumented `target/debug/givn` built by `measure-coverage.sh` | coverage/e2e profraw data | `./merge-coverages.sh` into `coverage/e2e-cobertura.xml` | `givn status` output path through the built CLI |

measured: production `src/**`
excluded: tests, e2e package, generated assets, docs, and build artifacts
changed after result: forbidden; move the file or fix the measurement instead

## Risks and Limits

- Status reports the policy value only; it does not report whether a visual
  approval receipt exists or is current. Review and archive remain the gates for
  receipt state.
- A change whose lock lacks `visual-approval` reports `optional`, matching the
  existing lock-resolution rule; historical archives are not rewritten.
- The new JSON field is additive; existing consumers that ignore unknown fields
  keep working. Consumers that compare the full JSON object must accept the new
  field.

## Open Technical Questions

None.
