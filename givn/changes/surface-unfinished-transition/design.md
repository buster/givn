# Design: surface-unfinished-transition

## Technical Approach

The change adds one detection helper and two report surfaces. No new module, command, configuration key, or data format is introduced.

- `src/config/manifest.rs` gains a pure function that reads the raw `givn/config.yaml` text and returns the built-in-core addon keys declared under `addons:`. The existing `Addons::BUILT_IN` list is the single source of the key names.
- `src/cli/upgrade.rs` prints a `Manual 1.0 transition remains:` section after the managed refresh, whether the refresh published a revision or found the files already current.
- `src/cli/instructions.rs` adds a text-only advisory line, built the same way as the existing README advisory, and shows it with the no-active and single-change reports.

## Decisions

- Decides D1: a successful upgrade **warns and continues** when built-in-core keys remain. The managed revision is still published, the exit code stays 0, and the report names the remaining work. Realized in `src/cli/upgrade.rs` and the delta scenarios for the upgrade report.
- Decides D2: **presence of the key is the signal, not its value.** `challenge: false` is reported exactly like `challenge: true`, because the key itself is retired; the value is ignored by the loader. Realized in `declared_builtin_keys`, which tests key presence only.
- Decides D3: the instructions advisory is **text-only and never blocks**. It mirrors the existing README advisory but appears in every no-change-context text report, including the multiple-active-changes report; it changes no exit code, writes no state, and is absent from the JSON report shape. Realized in `src/cli/instructions.rs`.
- Decides D4: the runner contract is **named once with the upgrade section** and never detected from a script. Givn cannot read an arbitrary `verify.command`, so no static check or gate is added; the line points at `givn instructions testrunner` and `docs/migrations/README.md`. Realized in the upgrade report text.

The change does not rebuild: it records no Ise rebuild decision and no rebuild axis.

## Architecture impact

| Area | Change |
|---|---|
| `src/config/manifest.rs` | New `pub fn declared_builtin_keys(yaml: &str) -> Result<Vec<String>>`; unit tests for present, absent, empty, and false-valued keys. |
| `src/cli/upgrade.rs` | New `report_manual_transition(project_root)` called after the existing success or already-current output. Reads the refreshed `givn/config.yaml` through the helper and prints the section. |
| `src/cli/instructions.rs` | New text-only `transition_hint: Option<String>` parameter on the no-active, single-change, and multiple-change report functions; the README advisory keeps its current two paths. No JSON change. |
| `docs/reference.md` | `givn upgrade` and `givn instructions` rows name the remaining-transition report. |
| `docs/migrations/README.md` | Step 5 notes that the upgrade report names the built-in-core keys and the unverifiable runner contract. |

No new Component interface exists. The change extends the existing `upgrade-a-project` CLI behavior implemented by `cli::upgrade` and `cli::instructions`; the Component-interface table is therefore omitted.

Data model: none. Dependencies: none.

### Report contract

Upgrade, printed to stdout after the existing success or already-current line, keys in `Addons::BUILT_IN` order:

```text
Manual 1.0 transition remains:
  - addons.architecture_principles: built-in core; remove the key from givn/config.yaml.
  - Runner contract: verify.command runs only non-E2E scenarios, verify.e2e_command runs only @e2e, and no runner branches on GIVN_RESULT_SCOPE; see `givn instructions testrunner` and docs/migrations/README.md.
```

The runner line appears once per section, not once per key. When no built-in-core key is declared, the whole section is absent.

Instructions, one advisory line, text path only:

```text
1.0 transition: built-in-core keys remain in givn/config.yaml: addons.architecture_principles, addons.challenge. Remove them and verify the two-level runner contract with `givn instructions testrunner`.
```

## Step definitions and local runnability

| Capability | Step definition file | Binding level |
|---|---|---|
| `apply-a-managed-upgrade` | `tests/steps/run_upgrade_steps.rs` | component |
| `apply-a-managed-upgrade` | `e2e/tests/steps/run_upgrade_steps.rs` | E2E |

The bindings go directly into the permanent files; no delta step copy exists, so no merge target is needed. The `givn upgrade` and `givn instructions` invocations reuse the existing generic `the consumer runs ...` and `the user invokes ...` steps in `tests/steps/mod.rs` / `e2e/tests/steps/mod.rs`; the scenario-specific Given and Then bindings live in the capability files. The capability is CLI-only: every step starts the real `givn` binary in a temporary project root and asserts exit status, stdout, or stderr. No browser, server, database, queue, or third-party service is involved. The local run command is `./run-tests.sh`; it starts no external dependency, so there are no digital twins.

No interface obstacle is introduced. The real interface stays the `givn` subprocess.

## Runner and strict mode

- Component command: `./run-tests.sh --non-e2e` (`verify.command`), tags `not @e2e and not @givn.removed`.
- E2E command: `./run-tests.sh --e2e` (`verify.e2e_command`), tags `@e2e`.
- Both commands receive the same `GIVN_FEATURES` path; the change's delta is the path before archive.
- Strict mode: `tests/features_runner.rs` and the E2E runner call `.fail_on_skipped()`, so an unbound or pending step fails the run. A temporary Rust stub for an unwritten step is `todo!()` or `unimplemented!()`; no empty or no-op step body is accepted.
- Single-scenario evidence: `GIVN_FEATURES=givn/changes/surface-unfinished-transition/specs cargo test --test features_runner -- --name "<scenario title>"`.
- Active-delta suite: `GIVN_FEATURES=givn/changes/surface-unfinished-transition/specs ./run-tests.sh --non-e2e`.

## E2E smoke test infrastructure

- E2E runner command: `./run-tests.sh --e2e`, selecting `@e2e` only.
- E2E step location: `e2e/tests/steps/run_upgrade_steps.rs`.
- Local infrastructure: none beyond the compiled binary and a temporary Git project root built by the existing harness.
- Framework: the repository's existing Rust `cucumber-rs` E2E package, which links no product crate and drives `GIVN_BIN`.
- Strict-mode proof: `.fail_on_skipped()` in the E2E runner; the new `@e2e` scenario fails before its bindings exist.

## Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| run a managed upgrade (absent, edited, and `ise`-disabled Ise configurations are precondition variants) | A clean project without migration requirements receives one managed upgrade commit | CLI | Start the compiled `givn upgrade` in a temporary Git project with a committed checkpoint; assert exit status and the reported revision. |
| invoke a retired engine command | A consumer invoking a retired engine command is told it does not exist | CLI | Start the compiled `givn spec index`; assert the non-zero exit and the refusal naming the retired command. |
| invoke the retired history rewrite command | A consumer invoking the retired history rewrite command is told it does not exist | CLI | Start the compiled `givn rewrite-history`; assert the non-zero exit and the refusal naming the retired command. |
| archive a maintenance migration | A completed maintenance migration can be archived without a product specification | CLI | Start the compiled `givn archive --change <id>` in the prepared fixture; assert the archive report and the absent migration feature. |
| request project-state instructions with an unfinished 1.0 transition | Instructions surface an unfinished 1.0 transition | CLI | Start the compiled `givn instructions` in a temporary project root whose `givn/config.yaml` declares built-in-core keys; assert the advisory line on stdout and capture the transcript. |

## Visual Design Contract

- Interface: terminal
- Interface rationale: the user-visible surface is CLI text output; nothing renders HTML, CSS, or JavaScript in a browser.
- Viewports: not applicable to CLI text.
- Design system: not applicable; existing plain CLI output.
- Screens covered: none; two existing commands gain report lines.
- Evidence kind: one captured transcript for the delta `@e2e` scenario at `givn/changes/surface-unfinished-transition/evidence/visual/instructions-surface-an-unfinished-1-0-transition/transcript.txt`.
- Motion: not applicable.

## Use-case traceability

| Use-case element | Technical realization | Evidence |
|---|---|---|
| Main flow 6: report pending work and manual transitions | `report_manual_transition` prints the remaining built-in-core keys and the runner contract | "An upgrade names the remaining built-in-core keys and the runner contract" |
| Rule: detection uses declared keys, never the marker | `declared_builtin_keys` reads only the `addons:` mapping | "An upgrade without built-in-core keys adds no transition report" (0.9.20 and 0.7.0 marker examples) |
| Rule: repeated upgrade reports remaining work | The section prints on both the published and already-current paths | "A repeated upgrade still reports the remaining transition work" |
| Rule: instructions advisory until removal | Text-only advisory in every no-change-context report, including multiple active changes | "Instructions surface an unfinished 1.0 transition" (0 and 2 active-change examples) |
| Success guarantee: manual transition work is named | Both surfaces share the key list and the runner line | "An upgrade without built-in-core keys adds no transition report" |

Personas: `developer--primary-user` reads both reports; `givn-maintainer--owner` owns the migration contract. Both are review lenses, not Gherkin actors.

Structural model: no bounded context, aggregate, external system, or relationship changes; `docs/domain-model.md` needs no edit. The terms `built-in-core key` and `runner contract` are descriptive CLI wording, not new domain terms; `docs/glossary.md` stays unchanged.

## Risks

- The most likely failure is the advisory silently missing a report path (the multiple-changes branch) or the upgrade reading the pre-refresh configuration. Mitigation: one shared key-list helper for both surfaces, the section printed after the managed refresh on both the changed and already-current paths, and a delta scenario for each path.
- A second failure is divergence between the helper and the loader's built-in list. Mitigation: the helper filters `Addons::BUILT_IN` instead of carrying a second list, with a unit test for a false-valued key.

## External boundary cases

| Boundary | Adversarial case | Expected handling |
|---|---|---|
| `givn/config.yaml` | file absent | the existing not-initialised/refusal path runs before any advisory; no new report |
| `givn/config.yaml` | malformed YAML | `givn upgrade` refuses before writes; `givn instructions` already fails at manifest load; the advisory never masks the real error |
| `addons:` mapping | absent or `null` | no keys, no report |
| `addons:` mapping | built-in key with `false` | still reported; presence is the signal |
| Output stream | machine-readable instructions | no advisory field; JSON shape unchanged |

## Coverage process boundaries

Coverage is enabled (`addons.coverage: true`, `measure-coverage.sh` + `merge-coverages.sh`). The change touches two CLI report paths, so both instrumented replays must exercise them.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented `target/llvm-cov-target` build of the test harness and `givn` binary | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` → `coverage/non-e2e-cobertura.xml` | the new fixture that runs `givn upgrade` with built-in-core keys exercises `report_manual_transition` in `src/cli/upgrade.rs` |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` via `./run-tests.sh --e2e`) | the instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only`, pattern exported through `LLVM_PROFILE_FILE` | `cargo llvm-cov report --cobertura` → `coverage/e2e-cobertura.xml` | the new `@e2e` scenario runs the instrumented `givn instructions` and exercises the advisory in `src/cli/instructions.rs` |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

measured: `src/`, including the two changed CLI modules
excluded: tests, the E2E package, generated code, benchmark-owned probes
changed after result: forbidden

## Verification

1. `./run-tests.sh --non-e2e` for the component suite, including the delta.
2. `./run-tests.sh --e2e` for the `@e2e` scenario and its transcript.
3. `givn lint --change surface-unfinished-transition` with no blocking findings.
4. The single-scenario command for each delta scenario as tasks complete.
5. A manual check against the `passuff` main configuration shape: the upgrade report names all three built-in-core keys.
