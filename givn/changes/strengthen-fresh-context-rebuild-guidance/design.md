# Design: strengthen-fresh-context-rebuild-guidance

## Overview

The change moves the configured fresh-context rebuild from one appended paragraph into the procedure and the change records it governs. It edits instruction assets and one runtime text constant. No runtime state, no gate, no migration, and no Rust type change.

Three boundaries define the work:

1. **Sequence boundary.** `assets/instructions/ise.md` gains one step in `## The working-tree rebuild` before the rebuild step, carrying the handover list and the `same context` fallback.
2. **Record boundary.** A rebuilding change records `Rebuild execution` inside its existing `Ise rebuild decision` entry. `assets/instructions/design.md` states the conditional requirement, `design-review.md` and `review.md` keep the obligations as findings, and `tasks.md` starts the rebuild batch with the fresh context.
3. **Serving boundary.** One runtime paragraph, `FRESH_SUBAGENT_GUIDANCE` in `src/cli/instructions.rs`, is appended to the configured guidance of `design`, `ise`, and `steps`. The assets say `fresh context`; the runtime text may name a subagent, and the ise sequence does not.

## Decisions

- **Decides D1 (proposal D1):** `Rebuild execution` records `fresh context` or `same context` with the reason inside the existing `Ise rebuild decision` entry. It is explicitly not a rebuild axis and no gate reads it. Realized in `assets/instructions/design.md` under `### Ise rebuild decision in the Decisions ledger`, in the design-review and review findings, and in the tasks first-task rule. The `ise` instruction names the execution requirement through its working-tree step and leaves the record rule to the design guidance; its two-records table stays unchanged.
- **Decides D2 (proposal D2):** the handover allows only the change id, the Specification paths, the test commands, and the reference to `givn instructions ise`. It excludes the deleted code, design notes about the previous implementation, and the producing conversation. Realized in `assets/instructions/ise.md` step 3 and in `FRESH_SUBAGENT_GUIDANCE`.
- **Decides D3 (proposal D3):** `ise` owns the rule. `steps` keeps only the requirement through the shared configured-guidance paragraph, and its asset gains no second wording; `assets/instructions/steps.md` stays unchanged. Realized in `assets/instructions/ise.md` and `src/cli/instructions.rs`.

This change performs no rebuild. It records no `Ise rebuild decision` and no rebuild axis. The D1 rule applies only to a rebuilding change whose served guidance requires a fresh context.

## Architecture Impact

```mermaid
flowchart LR
  A["givn/ise.yaml guidance"] --> B["served design and ise text"]
  B --> C["design Rebuild execution value"]
  C --> D["tasks fresh-context start task"]
  D --> E["review finding for a missing start task"]
```

The configured `fresh_subagent` value selects whether the runtime paragraph is appended. The served design guidance states the conditional record requirement, the design carries the value, the task list starts the rebuild batch with the fresh context, and review checks that the claim has a start task. No gate reads the value.

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `ConfiguredGuidanceRenderer` | obtain-effective-guidance | `givn instructions design`, `givn instructions ise`, and `givn instructions steps` | `configured_guidance_section`, `with_configured_guidance`, and `FRESH_SUBAGENT_GUIDANCE` in `src/cli/instructions.rs` | A second guidance surface, a per-artifact handover wording, or a third configured guidance key arrives |
| `RebuildGuidance` | create-change | Authors writing the design, design-review, review, and tasks artifacts for a rebuilding change | `assets/instructions/ise.md` for the working-tree sequence; `assets/instructions/design.md`, `design-review.md`, `review.md`, and `tasks.md` for the record, finding, and task rule | A second rebuild procedure (clean-room) or a second record owner needs its own text |

Both components keep one responsibility: rendering the configured section, and owning the rebuild execution rule. Neither gains a new call surface.

## Data Model Changes

No Rust type, schema, persistent store, configuration key, or JSON shape changes. `Rebuild execution` is design prose inside the existing decision entry, not a parsed field.

Exact instruction-text edits:

| File | Section | Edit |
|---|---|---|
| `assets/instructions/ise.md` | `## The working-tree rebuild` | Insert step 3 before the rebuild step: `3. **Start the fresh context.**` Start a context that holds no prior implementation detail. Pass only the change id, the Specification paths, the test commands, and the reference to `givn instructions ise`; pass neither the deleted code, nor design notes about the previous implementation, nor the producing conversation. A harness that cannot start a fresh context records `Rebuild execution: same context` and the reason, then continues. Renumber the old steps 3 to 6 as 4 to 7; their text stays unchanged. |
| `assets/instructions/design.md` | `### Ise rebuild decision in the Decisions ledger` | Add after the axis-record paragraph: A rebuilding change whose served guidance requires a fresh context also records one `Rebuild execution` value of `fresh context` or `same context`, with the reason when the harness cannot start a fresh context. The value sits beside the three axis lines inside the same entry; it is not a rebuild axis and no gate reads it. |
| `assets/instructions/design-review.md` | Required branches, `Ise rebuild decision` bullet | Add: With `ise` effective, while the served guidance requires a fresh context, a rebuilding change without a `Rebuild execution` value is a finding. |
| `assets/instructions/review.md` | `## Ise rebuild decision and Rebuild finding` | Add as a bullet: **A fresh-context claim needs a start task.** A `Rebuild execution` claim of `fresh context` without a fresh-context start task is a finding. |
| `assets/instructions/tasks.md` | New section after the setup task, wrapped in `{{#if addons.ise}}` | Add `## Rule: the rebuild batch starts with the fresh context` with: When the design records `Rebuild execution: fresh context`, the first task of the rebuild batch is starting the fresh context with the handover rule from `givn instructions ise`. |
| `src/cli/instructions.rs` | `FRESH_SUBAGENT_GUIDANCE` | Replace the constant with the text below. The doc comment becomes `/// The fresh-context rebuild instruction.` |

The full replacement constant:

```rust
/// The fresh-context rebuild instruction.
const FRESH_SUBAGENT_GUIDANCE: &str = "Run the rebuild in a fresh context that holds no prior \
     implementation detail. Pass only the change id, the Specification paths, the test commands, \
     and the reference to `givn instructions ise`; pass neither the deleted code, nor design \
     notes about the previous implementation, nor the producing conversation. A harness \
     that cannot start a fresh context records `Rebuild execution: same context` with the \
     reason and continues.";
```

The rendered string is:

```text
Run the rebuild in a fresh context that holds no prior implementation detail. Pass only the change id, the Specification paths, the test commands, and the reference to `givn instructions ise`; pass neither the deleted code, nor design notes about the previous implementation, nor the producing conversation. A harness that cannot start a fresh context records `Rebuild execution: same context` with the reason and continues.
```

No file under `assets/instructions/steps.md` changes. The `steps` instruction carries the paragraph through `FRESH_SUBAGENT_GUIDANCE`. The test-side mirror `FRESH_SUBAGENT_GUIDANCE` in `tests/steps/serve_extended_rules_steps.rs` is updated to the same rendered string, so the existing fresh-subagent assertions keep their titles and read the new paragraph.

The `instruction-integrity` fragment document (`givn/specs/fragments/fragment.md`) names the execution obligation beside the six existing obligations. The six obligation names and their wording stay unchanged, so the existing scenarios that assert them keep passing.

## Use-Case Traceability

Owning use cases: `create-change` and `obtain-effective-guidance`. The `instruction-integrity` capability lives in the reusable `fragments` document included by `create-change`.

| Use case | Contract element | Capability | Design decision | Scenario evidence | Personas |
|---|---|---|---|---|---|
| `create-change` | The decision adds no mandatory design field, with the fresh-context exception | `ise-rebuild-decision` | D1 | The design guidance records the rebuild execution mode when a fresh context is required | developer--primary-user, agent--technical-role |
| `create-change` | An unresolved or unrecorded rebuild decision is a design-review finding | `ise-rebuild-decision` | D1 | The design-review guidance keeps a missing rebuild execution value a finding | agent--technical-role, givn-maintainer--owner |
| `create-change` | Review states the rebuild limitation and classifies rebuild defects honestly | `ise-rebuild-decision` | D1 | The review guidance keeps a fresh-context claim without a start task a finding | givn-maintainer--owner, developer--primary-user |
| `create-change` | The served `ise` sequence is the canonical working-tree procedure | `prose-consolidation` | D2, D3 | The served ise sequence starts the rebuild in a fresh context; The served ise guidance names no subagent for the rebuild | developer--primary-user, agent--technical-role |
| `obtain-effective-guidance` | The `ise` instruction rule names the fresh-context step and its handover rule | `serve-extended-rules` | D2, D3 | The configured guidance names the fresh-context handover and the same-context fallback | agent--technical-role, developer--primary-user |
| `fragments` (included by `create-change`) | The `ise` instruction carries the obligations the addon promises | `instruction-integrity` | D2, D3 | The ise instruction carries the rebuild execution obligation | agent--technical-role, givn-maintainer--owner |

### Persona disposition

| Persona | Relevance | Evidence |
|---|---|---|
| developer--primary-user | Reads the rebuild sequence and records the design value | `prose-consolidation` and `ise-rebuild-decision` scenarios |
| agent--technical-role | Follows the served guidance and keeps the record and task list | `serve-extended-rules` and `instruction-integrity` scenarios |
| givn-maintainer--owner | Maintains the instruction assets and the runtime constant | design-review and review finding scenarios |

## Visual Design Contract

- Interface: terminal
- Viewports: not applicable
- Design system: not applicable
- Persona: developer--primary-user, agent--technical-role, givn-maintainer--owner

The visible surface is served CLI text and the instruction assets it renders. No screen is rendered in a browser, so the Web UI classification does not hold. The new scenarios drive the real `givn` binary and read stdout. No delta `@e2e` scenario is added, so no new transcript is committed; the existing smoke scenarios for the touched capabilities retain their archived evidence.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `ise-rebuild-decision` | `tests/steps/change_strategy_steps.rs` | same file |
| `prose-consolidation` | `tests/steps/prose_consolidation_steps.rs` | same file |
| `serve-extended-rules` | `tests/steps/serve_extended_rules_steps.rs` | same file |
| `instruction-integrity` | `tests/steps/instruction_integrity_steps.rs` | same file |

Every delta phrase is bound in the permanent per-capability file before archive; no delta step copy is introduced.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

`./run-tests.sh --non-e2e` executes the `.feature` files under `givn/specs/**` and the change's `specs/**`. `./run-tests.sh --e2e` executes the `@e2e` scope through the declared `e2e/` package.

Single-scenario command:

```text
GIVN_FEATURES=givn/changes/strengthen-fresh-context-rebuild-guidance/specs \
  cargo nextest run --locked --test features_runner -- \
  'create-change/ise-rebuild-decision.feature::The design guidance records the rebuild execution mode when a fresh context is required'
```

The runner treats the unit as `<feature path>::<scenario title>` and runs it with an exact name predicate. Verified at design time against the workspace: Rust 1.97.1 (`rustc --version`), cucumber 0.23.0 and gherkin 0.16.0 (`Cargo.lock`).

## Strict Mode

`tests/features_runner.rs` calls `.fail_on_skipped()` on the Cucumber builder in both the filtered suite path and the nextest single-scenario path, so an undefined or pending step fails the run rather than passing or skipping. The delta scenarios carry `@wip` until their bindings exist. New step bodies start as `unimplemented!("TODO")` during RED and are replaced before GREEN; no step body is left empty.

## E2E Smoke Test Infrastructure

No new `@e2e` scenario is added. The change adds no user action: it changes text behind existing instruction requests, so the normalized one-E2E-per-action scope keeps the existing smoke evidence:

| Capability | Existing smoke scenarios |
|---|---|
| `ise-rebuild-decision` | The design guidance requires one Ise rebuild decision for a rebuilding change |
| `prose-consolidation` | Canonical E2E policy is emitted by specs instructions; Generated guidance points to the canonical E2E policy |
| `serve-extended-rules` | An agent receives the extended instruction through the Givn CLI |
| `instruction-integrity` | An agent requests machine-readable artifact guidance; Author starts a session with the universal dialog obligation |

- **E2E runner command:** `./run-tests.sh --e2e`, selecting only `@e2e` from the same `GIVN_FEATURES` path.
- **E2E step location:** the existing `e2e/` package; no new E2E step file. The touched capabilities bind in `e2e/tests/steps/change_strategy_e2e_steps.rs`, `e2e/tests/steps/prose_consolidation_e2e_steps.rs`, `e2e/tests/steps/serve_extended_rules_steps.rs`, and `e2e/tests/steps/instruction_integrity_e2e_steps.rs`.
- **Local test infrastructure:** the compiled `givn` binary through `GIVN_BIN`; no server, browser, database, or digital twin.
- **E2E framework choice:** cucumber-rs through the declared `e2e/` package; it drives the real CLI.
- **E2E strict-mode proof:** the package fails unbound or skipped steps, inherited from the existing suite.

## External Boundary Cases

| Boundary | Adversarial case | Handling |
|---|---|---|
| `fresh_subagent` disabled | The project leaves `guidance.fresh_subagent` at `false` | No execution requirement is served, so no `Rebuild execution` value is required and review raises no finding for a missing value. |
| Harness without fresh contexts | The author's harness cannot start a fresh context | The design records `Rebuild execution: same context` with the reason. The rebuild continues; no gate reads the value. |
| Archived change | An archived change records no `Rebuild execution` value | Unaffected. No migration and no retroactive finding; the requirement applies only while the served guidance requires a fresh context. |
| Vocabulary split | Guidance assets versus runtime text | The rebuild guidance assets say `fresh context` and the ise sequence names no subagent. `subagent` is allowed only in runtime text for the rebuild rule; the ise guidance names the fresh context as the place the rebuild runs. |
| Missing start task | The design claims `fresh context` and the task list starts with the rebuild | Review raises a finding; the task list starts the batch with the fresh context. |

## Local Runnability

Local run command:

```text
cargo run -- instructions ise
```

The design guidance is read with `cargo run -- instructions design --change <id>`. The product is a local CLI; no database, container, service, or digital twin is involved. Test fixtures create temporary project roots.

## Coverage Process Boundaries

Coverage is enabled (`addons.coverage: true`, `measure-coverage.sh` + `merge-coverages.sh`). The change edits `src/cli/instructions.rs`, so both instrumented replays exercise the instruction renderer.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented `target/llvm-cov-target` build of the test harness and `givn` binary | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` to `coverage/non-e2e-cobertura.xml` | `configured_guidance_section` appends the fresh-context paragraph for `design`, `ise`, and `steps` |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` through `./run-tests.sh --e2e`) | instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only`, pattern exported through `LLVM_PROFILE_FILE` | `cargo llvm-cov report --cobertura` to `coverage/e2e-cobertura.xml` | the existing smoke scenarios drive `givn instructions` through `run_instruction` in `src/cli/instructions.rs` |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

Measured population: production source under `src/`. Excluded: tests, the E2E package, generated code, benchmark-owned probes. Changed after result: forbidden.

## Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `ise-rebuild-decision` read the design guidance for a rebuilding change (design-review guidance and the three axes are variants) | The design guidance requires one Ise rebuild decision for a rebuilding change | CLI | spawn the `givn` binary with `instructions design --change <id>` and read stdout |
| `prose-consolidation` request canonical E2E guidance | Canonical E2E policy is emitted by specs instructions | CLI | spawn the `givn` binary with `instructions specs --change <id>` and read stdout |
| `prose-consolidation` synchronize and inspect generated E2E guidance | Generated guidance points to the canonical E2E policy | CLI | spawn the `givn` binary with `skills sync` and read the generated skill files |
| `serve-extended-rules` request effective instructions by id | An agent receives the extended instruction through the Givn CLI | CLI | spawn the `givn` binary with `instructions proposal --change <id>` and read stdout |
| `instruction-integrity` resolve an instruction and expose the machine contract | An agent requests machine-readable artifact guidance | CLI | spawn the `givn` binary with `instructions specs --json` and parse the response |
| `instruction-integrity` request normal session-start instructions | Author starts a session with the universal dialog obligation | CLI | spawn the `givn` binary with no artifact and read the startup guidance |

The new scenarios are regular variants of these existing actions. No new interaction entry is introduced, and no `@e2e` tag is added or removed.
