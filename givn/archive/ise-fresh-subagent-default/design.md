# Design: ise-fresh-subagent-default

## Overview

The change makes `guidance.fresh_subagent` a default rebuild context with an explicit human override, and it makes that rule visible in the instruction that runs the rebuild. Three boundaries define the work:

1. **Default boundary.** `fresh_subagent: false` means the current context is the default and a fresh subagent runs only on explicit human request. `fresh_subagent: true` means a fresh subagent is the default. Either default is overridden by an explicit human request, and the override never edits `givn/ise.yaml`.
2. **Record boundary.** Every rebuilding change records `Rebuild execution` (`fresh context` or `same context`) inside its existing `Ise rebuild decision` entry. The value follows the configured default unless the human requests otherwise; design review reports a missing value or a configuration edit as a finding.
3. **Serving boundary.** `givn instructions design`, `givn instructions ise`, and `givn instructions steps` serve the resolved default, the override rule, and the handover rule for both boolean values. The static Ise working-tree sequence names the context choice instead of starting a fresh context unconditionally.

The `ise` instruction becomes the second guidance asset allowed to name a subagent, for the rebuild context only. Review remains the only asset that names a review subagent; no asset prescribes delegating a lifecycle step.

This change performs no rebuild, so it records no `Ise rebuild decision` and no rebuild axis.

## Decisions

- **Decides D1 (proposal D1):** every rebuilding change records one `Rebuild execution` value of `fresh context` or `same context`, with the reason when a requested fresh context cannot start. The value follows the configured default unless the human explicitly requests the other context; a request never edits `givn/ise.yaml`. It stays inside the existing `Decides D<n>` entry, is not an axis, and no gate reads it. Realized in `assets/instructions/design.md`, `assets/instructions/design-review.md`, `assets/instructions/tasks.md`, `docs/ise.md`, and the design and ise guidance scenarios.
- **Decides D2 (proposal D2):** the served Ise guidance names a fresh subagent as one rebuild context. `assets/instructions/ise.md` becomes the only rebuild-context asset allowed to use subagent vocabulary; `assets/instructions/review.md` remains the only review-context asset. No guidance asset prescribes a separate agent, session, architect, or reviewer to execute a lifecycle step. Realized in `assets/instructions/ise.md` and the guidance-vocabulary scenario.
- **Decides D3:** the configured-guidance renderer serves the default and override rule for both boolean values, and `steps` always receives the section; the `Fresh subagent default` bullet replaces the `true`-only `Fresh subagent rebuild guidance` bullet. Realized in `src/cli/instructions.rs` and the serve-extended-rules scenarios.
- **Decides D4:** the generated `givn/ise.yaml` comment states the default and the no-edit rule, so the scaffold and the served guidance agree. Realized in `src/config/ise.rs` (`GUIDANCE_SCAFFOLD`) and `assets/ise.yaml.tmpl`.

## Architecture Impact

```mermaid
flowchart LR
  Y["givn/ise.yaml guidance.fresh_subagent"] --> S["served default and override rule"]
  H["explicit human request"] --> S
  S --> D["design Rebuild execution"]
  S --> T["tasks fresh-context start task"]
  D --> R["design-review and review findings"]
  X["never edit givn/ise.yaml"] --> S
```

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `ConfiguredGuidanceRenderer` | obtain-effective-guidance | `givn instructions design`, `givn instructions ise`, `givn instructions steps` | `configured_guidance_section`, `with_configured_guidance`, and the fresh-subagent constants in `src/cli/instructions.rs` | A third guidance surface, a per-artifact override wording, or another configured guidance key |
| `RebuildGuidance` | create-change | Authors writing design, design-review, tasks, and review for a rebuilding change | `assets/instructions/ise.md` for the working-tree sequence; `assets/instructions/design.md`, `design-review.md`, and `tasks.md` for the record and task rule | A second rebuild procedure (clean-room) or a second record owner needs its own text |
| `GuidanceVocabularyPolicy` | verify-change | The guidance corpus and its scan | `assets/instructions/ise.md`, `assets/instructions/review.md`, and `tests/steps/workflow_enforcement_steps.rs` | A third subagent context is allowed in the corpus |

Each interface keeps one responsibility. The renderer resolves text; `RebuildGuidance` owns the record and task rules; the vocabulary policy owns which context may name a subagent.

## Data Model Changes

No Rust type, schema, persistent store, configuration key, or JSON shape changes. `fresh_subagent` stays a boolean; `Rebuild execution` stays design prose inside the existing decision entry, not a parsed field.

Exact instruction-text edits:

| File | Section | Edit |
|---|---|---|
| `assets/instructions/ise.md` | Advisory guidance paragraph | Replace "whether the rebuild should run without prior implementation context" with the default rebuild context wording: `guidance.fresh_subagent` sets the default and a human request overrides it. |
| `assets/instructions/ise.md` | Working-tree step 3 | Replace `3. **Start the fresh context.**` with `3. **Choose the rebuild context.**` and the text below. The numbered position stays before the rebuild step. |
| `assets/instructions/design.md` | `### Ise rebuild decision in the Decisions ledger` | Replace the conditional `Rebuild execution` paragraph with the paragraph below. |
| `assets/instructions/design-review.md` | `Ise rebuild decision` bullet | Replace "while the served guidance requires a fresh context…" with: a rebuilding change without a `Rebuild execution` value is a finding, and a change that edits the configured fresh-context default to record a one-off rebuild request is a finding. |
| `assets/instructions/tasks.md` | Rebuild batch rule | Unchanged: `Rebuild execution: fresh context` already starts the batch with the fresh context. |
| `src/cli/instructions.rs` | `FRESH_SUBAGENT_*` constants and `configured_guidance_section` | Replace the `true`-only bullet and paragraph with the default bullet, the two default sentences, and the shared handover rule below. |
| `src/config/ise.rs` | `GUIDANCE_SCAFFOLD` | Replace the `fresh_subagent` comment with the default and no-edit wording below. |
| `assets/ise.yaml.tmpl` | `guidance:` comment | Mirror `GUIDANCE_SCAFFOLD`; the unit test asserts the template ends with the scaffold. |

The exact static Ise step 3 text is:

```text
3. **Choose the rebuild context.** `guidance.fresh_subagent` sets the default: `false` rebuilds in the current context, while `true` starts a fresh subagent that holds no prior implementation detail. An explicit human request always overrides the default in either direction: start a fresh subagent only when the human explicitly requests one, even while the default is `false`, and rebuild in the current context when the human explicitly requests that, even while the default is `true`. Never edit `givn/ise.yaml` to carry a one-off request. Pass the fresh subagent only the change id, the Specification paths, the test commands, and the reference to `givn instructions ise`; pass neither the deleted code, nor design notes about the previous implementation, nor the producing conversation. A harness that cannot start a requested fresh context records `Rebuild execution: same context` with the reason and continues.
```

The exact design paragraph is:

```text
A rebuilding change records one `Rebuild execution` value of `fresh context` or `same context`, with the reason when a requested fresh context cannot start. The value follows the configured rebuild-context default unless the human explicitly requests the other context; an explicit request overrides the default and never changes `givn/ise.yaml`. It sits beside the three axis lines inside the same entry; it is not a rebuild axis and no gate reads it.
```

The exact design-review finding is:

```text
With `ise` effective, a rebuilding change without a `Rebuild execution` value is a finding. A change that edits the configured fresh-context default to record a one-off rebuild request is a finding.
```

The replacement constants are:

```rust
/// The fresh-subagent default sentence served when `fresh_subagent` is false.
const FRESH_SUBAGENT_FALSE_GUIDANCE: &str = "Rebuild in the current context by default. Start a \
     fresh subagent only when the human explicitly requests one; an explicit request overrides \
     the default and never changes `givn/ise.yaml`.";

/// The fresh-subagent default sentence served when `fresh_subagent` is true.
const FRESH_SUBAGENT_TRUE_GUIDANCE: &str = "Run every rebuild in a fresh subagent that holds no \
     prior implementation detail by default. A human request for a same-context rebuild overrides \
     the default; an explicit request never changes `givn/ise.yaml`.";

/// The handover rule served with either default.
const FRESH_CONTEXT_HANDOVER: &str = "When a fresh subagent runs, pass only the change id, the \
     Specification paths, the test commands, and the reference to `givn instructions ise`; pass \
     neither the deleted code, nor design notes about the previous implementation, nor the \
     producing conversation. A harness that cannot start a requested fresh context records \
     `Rebuild execution: same context` with the reason and continues.";
```

`configured_guidance_section` always emits `- Fresh subagent default: `<true|false>``. For `design` and `ise`, the `Default rebuild` line follows that bullet and the existing default-rebuild sentences stay unchanged; the matching fresh-subagent sentence and `FRESH_CONTEXT_HANDOVER` follow the default-rebuild sentence. `steps` emits the bullet, the matching fresh-subagent sentence, and the handover without the three axes and without the `Default rebuild` line.

The exact generated-comment replacement is:

```text
# fresh_subagent: the default rebuild context. `true` rebuilds in a fresh
# subagent with no prior implementation context; `false` rebuilds in the
# current context. A human request overrides the default in either direction;
# never edit this key to record a one-off request.
```

## Use-Case Traceability

Owning use cases: `create-change`, `obtain-effective-guidance`, `configure-ise`, and `verify-change`. The `instruction-integrity` capability lives in the reusable `fragments` document included by `create-change`.

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| `fresh_subagent` is the default rebuild context, overridden by a human request | D3, D4 | `serve-extended-rules` true/false and override scenarios |
| Every rebuilding change records `Rebuild execution` | D1 | `ise-rebuild-decision` design and design-review scenarios |
| The Ise working-tree sequence chooses the context before the rebuild | D1, D2 | `prose-consolidation` context and handover scenarios |
| The Ise instruction carries the rebuild execution obligation | D1, D2 | `instruction-integrity` scenario |
| Guidance assets keep subagent vocabulary to review and rebuild contexts | D2 | `givn-workflow-enforcement` scenario |
| The generated Ise configuration states the default and no-edit rule | D4 | `ise-config` unit assertion on `GUIDANCE_SCAFFOLD`; no scenario change |

### Persona disposition

| Persona | Relevance | Evidence |
|---|---|---|
| developer--primary-user | Sets `fresh_subagent` and may explicitly request the other rebuild context | `serve-extended-rules`, `prose-consolidation` |
| agent--technical-role | Follows the served default, honors the request, and never edits the configuration | `instruction-integrity`, `ise-rebuild-decision`, `givn-workflow-enforcement` |
| givn-maintainer--owner | Maintains the guidance assets, the renderer, and the vocabulary scan | `givn-workflow-enforcement` |

## Visual Design Contract

- Interface: terminal
- Viewports: not applicable
- Design system: not applicable
- Persona: developer--primary-user, agent--technical-role, givn-maintainer--owner

The visible surface is served CLI text and the instruction assets it renders. No browser screen is involved. The scenarios drive the real `givn` binary and read stdout.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `ise-rebuild-decision` | `tests/steps/change_strategy_steps.rs` | same file |
| `prose-consolidation` | `tests/steps/prose_consolidation_steps.rs` | same file |
| `serve-extended-rules` | `tests/steps/serve_extended_rules_steps.rs` | same file |
| `instruction-integrity` | `tests/steps/instruction_integrity_steps.rs` | same file |
| `givn-workflow-enforcement` | `tests/steps/workflow_enforcement_steps.rs` | same file |

Every delta phrase is bound in the permanent per-capability file before archive; no delta step copy is introduced.

Four semantic replacements use `@givn.removed` for the superseded title plus `@givn.added` for the new title: the two `prose-consolidation` scenarios, the `serve-extended-rules` false-omission scenario, and the `ise-rebuild-decision` fresh-context-only scenario. The permanent feature keeps the old title with the new body until archive, so the full suite can run the new assertions; archive removes the old title and appends the new one. The remaining modified scenarios keep their title and body in both the permanent feature and the delta.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

`./run-tests.sh --non-e2e` executes the `.feature` files under `givn/specs/**` and the change's `specs/**`. `./run-tests.sh --e2e` executes the `@e2e` scope through the declared `e2e/` package.

Single-scenario command:

```text
GIVN_FEATURES=givn/changes/ise-fresh-subagent-default/specs \
  cargo test --locked --test features_runner -- --exact \
  'obtain-effective-guidance/serve-extended-rules.feature::The ise instruction states the same-context default and the explicit request override when fresh_subagent is false'
```

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `FRESH_SUBAGENT_FALSE_GUIDANCE` | `const &str` | Default sentence served for `fresh_subagent: false` |
| `FRESH_SUBAGENT_TRUE_GUIDANCE` | `const &str` | Default sentence served for `fresh_subagent: true` |
| `FRESH_CONTEXT_HANDOVER` | `const &str` | Handover and fallback rule served with either default |
| `configured_guidance_section` | `fn` | Emits the bullet, default sentence, and handover for `design`, `ise`, and `steps` |

## Strict Mode

`tests/features_runner.rs` calls `.fail_on_skipped()` on the Cucumber builder in both the filtered suite path and the nextest single-scenario path, so an undefined or pending step fails the run. Delta scenarios carry `@wip` until their bindings exist. New step bodies start as `unimplemented!("TODO")` during RED and are replaced before GREEN; no step body is left empty.

## E2E Smoke Test Infrastructure

No new `@e2e` scenario is added. The change adds no user action: it changes text behind existing instruction requests, so the normalized one-E2E-per-action scope keeps the existing smoke evidence:

| Capability | Existing smoke scenarios |
|---|---|
| `ise-rebuild-decision` | The design guidance requires one Ise rebuild decision for a rebuilding change |
| `prose-consolidation` | Canonical E2E policy is emitted by specs instructions; Generated guidance points to the canonical E2E policy |
| `serve-extended-rules` | An agent receives the extended instruction through the Givn CLI |
| `instruction-integrity` | An agent requests machine-readable artifact guidance; Author starts a session with the universal dialog obligation |
| `givn-workflow-enforcement` | The declared feature suite drives the configured runner |

- **E2E runner command:** `./run-tests.sh --e2e`, selecting only `@e2e` from the same `GIVN_FEATURES` path.
- **E2E step location:** the existing `e2e/` package; no new E2E step file.
- **Local test infrastructure:** the compiled `givn` binary through `GIVN_BIN`; no server, browser, database, or digital twin.
- **E2E framework choice:** cucumber-rs through the declared `e2e/` package; it drives the real CLI.
- **E2E strict-mode proof:** the package fails unbound or skipped steps, inherited from the existing suite.

## External Boundary Cases

| Boundary | Adversarial case | Handling |
|---|---|---|
| `fresh_subagent: false` | A human explicitly requests a fresh-subagent rebuild | The guidance states the explicit request overrides the default; the design records `Rebuild execution: fresh context`; the configuration stays unchanged. |
| `fresh_subagent: true` | A human explicitly requests a same-context rebuild | The guidance states the explicit request overrides the default; the design records `Rebuild execution: same context`; the configuration stays unchanged. |
| Missing guidance | The project has no `guidance:` section | The loader resolves `fresh_subagent: false`; the served default sentence and the explicit-request rule still appear. |
| Malformed guidance | The file is refused by the strict loader | Serving warns and falls back to the defaults; the request still exits 0; the new default sentence is served. |
| Harness without fresh contexts | A requested fresh context cannot start | The design records `Rebuild execution: same context` with the reason; the rebuild continues; no gate reads the value. |
| Archived change | An archived change has no `Rebuild execution` value | Unaffected; no migration and no retroactive finding. |
| Vocabulary scan | Another guidance asset mentions subagent | Only `assets/instructions/review.md` (review context) and `assets/instructions/ise.md` (rebuild context) match; the scan fails any third file. |
| Configuration edit | A change edits `givn/ise.yaml` to record a one-off request | Design review reports the edit as a finding; the served guidance forbids it. |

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
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented `target/llvm-cov-target` build of the test harness and `givn` binary | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` to `coverage/non-e2e-cobertura.xml` | `configured_guidance_section` emits the default bullet for both boolean values and the `steps` path |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` through `./run-tests.sh --e2e`) | instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only`, pattern exported through `LLVM_PROFILE_FILE` | `cargo llvm-cov report --cobertura` to `coverage/e2e-cobertura.xml` | the existing smoke scenarios drive `givn instructions` through `run_instruction` in `src/cli/instructions.rs` |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

Measured population: production source under `src/`. Excluded: tests, the E2E package, generated code, benchmark-owned probes. Changed after result: forbidden.

## Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `ise-rebuild-decision` read the design guidance for a rebuilding change (design-review guidance and the three axes are variants) | The design guidance requires one Ise rebuild decision for a rebuilding change | CLI | spawn the `givn` binary with `instructions design --change <id>` and read stdout |
| `prose-consolidation` request canonical E2E guidance | Canonical E2E policy is emitted by specs instructions | CLI | spawn the `givn` binary with `instructions specs --change <id>` and read stdout |
| `prose-consolidation` synchronize and inspect generated E2E guidance | Generated guidance points to the canonical E2E policy | CLI | run `givn skills sync` and read the generated skill files |
| `serve-extended-rules` request effective instructions by id (artifact, policy, step, stack, addon-bound, challenge subject, JSON, and change context are variants) | An agent receives the extended instruction through the Givn CLI | CLI | spawn the `givn` binary with `instructions proposal --change <id>` and read stdout |
| `instruction-integrity` resolve an instruction and expose the machine contract | An agent requests machine-readable artifact guidance | CLI | spawn the `givn` binary with `instructions specs --json` and parse the response |
| `instruction-integrity` request normal session-start instructions | Author starts a session with the universal dialog obligation | CLI | spawn the `givn` binary with no artifact and read the startup guidance |
| `givn-workflow-enforcement` run the change-scoped checks | Consumer runs check tasks and receives a change verification receipt | CLI | spawn the `givn` binary with `check tasks --change <id>` and read the receipt |
| `givn-workflow-enforcement` request bare-check guidance without execution | Consumer invokes bare check and receives explicit non-executing guidance | CLI | spawn the `givn` binary with `check` and read the guidance |
| `givn-workflow-enforcement` write a runner result | The result helper writes four counts without a scope | CLI | spawn the `givn` binary with `test-result` and read the written result |
| `givn-workflow-enforcement` run the review check on a change with use-case schema errors | Consumer runs review and receives every use-case schema problem in one pass | CLI | spawn the `givn` binary with `check review --change <id>` and read the findings |

The new scenarios are regular variants of these existing actions. The guidance-vocabulary scan is a repository maintenance check with no user action, so it adds no inventory entry. No new interaction entry is introduced, and no `@e2e` tag is added or removed.

## Open Technical Questions

None. The operator fixed both defaults, the override rule, and the no-edit rule; the remaining choices are text placement and test bindings.
