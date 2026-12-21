# Design: embed-test-quality-rules

## Overview

The change adds test-suite quality rules to seven embedded instruction assets
and pins the new text with five `instruction-integrity` delta scenarios. The
instruction text is the product output; no Rust source, command, configuration
key, addon, gate, runner, or json shape changes.

The rules have one owner per artifact:

1. `specs` owns scenario language, step-phrase reuse, and data-only Scenario
   Outlines.
2. `design` owns the runner capability contract, the shared step module, and
   the classic unit-test boundary.
3. `design-review` rejects a plan that violates the test-suite shape.
4. `tasks`, `steps`, and `steps-python` carry the implementation-time rules.
5. `review` owns the coverage classification and sign-off checks.

## Decisions

No proposal `D<n>` question exists: the proposal records none.

- **Decides D1: keep the rules in the existing instruction owners, without a
  new addon, gate, or configuration key.** The seven assets already serve the
  authoring flow at the right step; the rules are guidance and no parser,
  checker, or runtime contract changes. Realized in the seven edited
  `assets/instructions/*.md` files.
- **Decides D2: keep the shared step module additive to the existing
  one-file-per-capability rule.** A capability keeps its own step file for
  capability-specific glue, and common setup and domain assertions live in one
  shared step module reachable from every capability. Realized in
  `assets/instructions/design.md`, `tasks.md`, `steps.md`, and
  `steps-python.md`.
- **Decides D3: test the shipped content directly from the canonical assets.**
  The scenarios read `assets/instructions/<id>.md`, matching existing
  instruction-integrity content assertions. The serving and synchronization
  paths are unchanged and already covered by existing `serve-extended-rules`
  and `instruction-integrity` scenarios. Realized in
  `tests/steps/instruction_integrity_steps.rs`.
- **Decides D4: record the new domain terms and the measured release-note
  evidence.** `docs/glossary.md` gains `Classic unit test` and `Shared step
  module`; `CHANGELOG.md` records the feature under `[Unreleased]` with the
  measured benchmark effect from the plan. Realized in `docs/glossary.md` and
  `CHANGELOG.md`.
- **No Ise rebuild decision.** The project's `givn/ise.yaml` resolves
  `guidance.default_rebuild` to `false`; the change records no rebuild
  decision, no rebuild axes, and no rebuild evidence.

## Visual Design Contract

- Interface: cli

The visible surface is served CLI text and the instruction assets it renders.
No browser screen is involved; the change adds no rendered UI, screenshot, or
visual reference. The delta scenarios read the shipped instruction assets.

### Persona disposition

No `PERSONAS:` review entry is recorded because the change alters no rendered
screen. The owning use case's confirmed Personas remain review lenses for the
served guidance.

| Persona | Relevance | Evidence |
|---|---|---|
| `agent--technical-role` | Follows the served specs, design, tasks, steps, and review rules while authoring and implementing. | Delta instruction-integrity scenarios for all seven assets |
| `developer--primary-user` | Reads review findings and the classic unit-test boundary; receives the rules as built-in guidance without configuring extensions. | Review, design, and specs delta assertions; proposal evidence |
| `givn-maintainer--owner` | Maintains the instruction corpus and its content assertions. | Delta instruction-integrity scenarios |

## Use-Case Traceability

Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`. The
`instruction-integrity` capability lives in the reusable `fragments` document
included by `obtain-effective-guidance` and `create-change`.

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| Goal: obtain the rules governing the work at hand | The built-in guidance now carries test-suite shape rules for specs, design, design review, tasks, steps, steps-python, and review. | Delta `instruction-integrity` scenarios assert each asset's rules. |
| Rule: improved built-in guidance is served at the next request after an upgrade | Assets remain embedded and served by the existing instruction path; no project action or synchronization is added. | Existing `instruction-integrity` machine-readable and session-start smoke scenarios remain the interface evidence. |
| Rule: built-in guidance stays technology-agnostic | The rules speak in Gherkin, runner, and real-interface terms; project-specific paths, commands, and schemas stay out. | Delta scenarios assert general obligations rather than project names. |
| Rule: text and machine-readable paths carry the same content | Both paths read the same embedded asset; no renderer change is made. | Existing `serve-extended-rules` and `instruction-integrity` parity scenarios remain unchanged. |
| Capability `instruction-integrity` keeps guidance complete and machine-readable | Five focused scenarios pin the new obligations in the seven assets. | `fragments/instruction-integrity.feature` delta scenarios. |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing pin; no toolchain, edition, or source change. |
| Gherkin runner | Existing cucumber-rs per `Cargo.lock` | `tests/features_runner.rs`; no new dependency. |
| Test commands | Existing `givn/commands.yaml` | `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. |
| Instruction assets | Embedded Markdown assets | Existing `assets/instructions/*.md` cascade; no new asset id or template. |

## Architecture Impact

```mermaid
flowchart LR
  SPECS["assets/instructions/specs.md"] --> CORPUS["embedded instruction corpus"]
  DESIGN["assets/instructions/design.md"] --> CORPUS
  REVIEW["assets/instructions/design-review.md, tasks.md, steps.md, steps-python.md, review.md"] --> CORPUS
  CORPUS --> SERVE["existing givn instructions serving"]
  DELTA["instruction-integrity delta scenarios"] -->|pin| SPECS
  DELTA -->|pin| DESIGN
  DELTA -->|pin| REVIEW
```

| Location | Change |
|---|---|
| `assets/instructions/specs.md` | Extend the observable-behaviour bullet, add step-phrase reuse, tighten the Scenario Outline data-only rule. |
| `assets/instructions/design.md` | Add `## Test suite shape and the classic unit-test boundary` after `## Executable-spec invariant`. |
| `assets/instructions/design-review.md` | Add the `Test-suite shape` required branch. |
| `assets/instructions/tasks.md` | Add the shared-step setup task and `## Rule: test-suite shape`. |
| `assets/instructions/steps.md` | Extend `## Step reuse` with literal bindings, shared module, and thin bodies. |
| `assets/instructions/steps-python.md` | Add literal decorator phrases and shared-module loading bullets. |
| `assets/instructions/review.md` | Extend the coverage paragraph and the sign-off checklist. |
| `tests/steps/instruction_integrity_steps.rs` | Add asset-loading helpers and assertions for the new guidance text. |
| `tests/steps/template_conditional_rendering_steps.rs` | Match the addon-specific `## Advisory outline evidence` heading instead of the bare word `outline` in the existing review-omission assertion, because review guidance now names Gherkin Scenario Outlines independently of the outline addon. |
| `givn/changes/embed-test-quality-rules/specs/fragments/instruction-integrity.feature` | Five added delta scenarios pinning the new guidance content. |
| `givn/specs/fragments/instruction-integrity.feature` | Archive merge target for the five scenarios. |
| `docs/glossary.md` | Add `Classic unit test` and `Shared step module` definitions. |
| `CHANGELOG.md` | Add the measured feature bullet under `[Unreleased]`. |

### Component interfaces and Components

Deleted. This change declares no Component interface: it edits embedded
instruction assets and adds scenario content assertions; no Rust module,
command, dependency, or external boundary changes.

## Data Model Changes

No Rust type, schema, persistent store, configuration key, or JSON shape
changes. The changed artifacts are instruction text and test assertions.

Exact instruction edits:

| File | Section | Edit |
|---|---|---|
| `assets/instructions/specs.md` | Observable-behaviour bullet | Add response-field paths, JSON schema keys or literals, raw CLI flag lists, stdout or exit-code mechanics, and private helper names to the forbidden list. |
| `assets/instructions/specs.md` | After the observable-behaviour bullet | Add the `Reuse before adding a step phrase` rule. |
| `assets/instructions/specs.md` | Data-only paragraph | Add the no-second-scenario sentence for ID, date, status, tenant, enum value, and other data-only differences. |
| `assets/instructions/design.md` | After `## Executable-spec invariant` | Add `## Test suite shape and the classic unit-test boundary` with runner support, shared module, classic unit-test boundary, and no-duplication bullets. |
| `assets/instructions/design-review.md` | Required branches after `Testability` | Add the `Test-suite shape` branch. |
| `assets/instructions/tasks.md` | Setup task and after the strict-mode proof rule | Add the shared step module setup bullet and `## Rule: test-suite shape`. |
| `assets/instructions/steps.md` | `## Step reuse` | Add literal binding, shared step module, and thin step body bullets. |
| `assets/instructions/steps-python.md` | Bullet list | Add literal decorator phrase and shared-module loading bullets. |
| `assets/instructions/review.md` | `## Coverage` and `## Sign-off checklist` | Add the distinct-production-path rule and the runner-capability/no-duplicate sign-off bullet. |

The exact new instruction text is:

```text
# assets/instructions/specs.md, observable-behaviour bullet
- Scenarios assert **observable behaviour** in domain language (Given/When/Then
  about inputs, outputs, state visible to a user/client). Never reference internal
  calls, class names, function names, specific code structures, HTTP routes,
  step-definition mechanics, framework details, response-field paths, JSON
  schema keys or literals, raw CLI flag lists, stdout or exit-code mechanics, or
  private helper names.
- **Reuse before adding a step phrase.** Check existing step definitions before
  writing a scenario that needs a new phrase; reuse or parameterize an existing
  step. Add a new definition only when no existing step can express the behavior
  without a material semantic change.
```

```text
# assets/instructions/specs.md, data-only paragraph
Data-only variations belong in one `Scenario Outline` with `Examples`. Do not
add a second scenario when only an ID, date, status, tenant, enum value, or
other data differs and the Given/When path and expected outcome are identical.
```

```text
# assets/instructions/design.md, new section after ## Executable-spec invariant
## Test suite shape and the classic unit-test boundary

- The Gherkin runner MUST support `Scenario Outline` with `Examples`,
  `Background`, data tables, shared step definitions reachable across
  capability features, and strict failure for undefined, ambiguous, or pending
  steps. Prove those capabilities during runner setup before relying on them.
- Keep common setup and domain assertions in one shared step module reachable
  from every capability; capability-specific step files hold only that
  capability's glue. Step bodies are thin glue and assert observable results.
- Keep classic unit tests minimal. Plan a classic test only for a production
  path that non-e2e Cucumber cannot reasonably exercise through the real
  interface, such as an OS or filesystem fault, transaction rollback,
  persisted-state migration, or non-string defensive guard. Name the path and
  the reason in the design.
- Do not duplicate behavior observable through the real interface in classic
  unit tests. Protect it with a `.feature` scenario, not with a parallel unit
  test.
```

```text
# assets/instructions/design-review.md, new required branch
- **Test-suite shape:** reject a design whose runner lacks Scenario Outlines
  with Examples, Background, data tables, shared step definitions across
  capabilities, or strict undefined/ambiguous/pending failure. Reject a test
  plan whose classic unit tests duplicate behavior observable through Cucumber
  or lack a named production path that Cucumber cannot reasonably reach. Reject
  copied common step bindings per capability or a scenario-per-data-variant
  plan.
```

```text
# assets/instructions/tasks.md, setup bullet and new rule
- Create the shared step module and load it for every capability. Do not copy
  common bindings into each capability step file.

## Rule: test-suite shape

- Before writing a step definition, search the shared step module for an
  existing or parameterizable step; add a definition only when reuse is
  impossible. Keep one literal binding per step phrase.
- When scenarios differ only in data, write one Scenario Outline with Examples;
  do not duplicate scenarios.
- Add a classic unit test only for a design-approved production path Cucumber
  cannot reach; never add one for behavior observable through the real
  interface.
```

```text
# assets/instructions/steps.md, appended to ## Step reuse
- Keep one literal binding per step phrase; avoid near-duplicate phrases for
  different IDs, dates, statuses, tenants, or enum values.
- Keep common setup and domain assertions in one shared step module reachable
  from every capability, in addition to one capability-specific step file per
  capability.
- Step bodies are thin glue: call shared support and assert the observable
  result; keep branching business rules out of step bodies.
```

```text
# assets/instructions/steps-python.md, appended bullets
- Use literal step phrases in decorator bindings so reuse, duplicate-binding
  detection, and archive matching remain deterministic.
- Load the shared step module for every capability; do not copy common bindings
  into each capability step file.
```

```text
# assets/instructions/review.md, coverage paragraph and sign-off bullet
Each remaining classic unit test MUST protect a distinct production path that
Cucumber cannot reasonably reach; a classic test that duplicates a scenario or
only exercises test infrastructure is a finding, not a coverage contribution.

- Runner capabilities proven: Scenario Outlines with Examples, Background, data
  tables, shared step bindings across capabilities, and strict
  undefined/ambiguous/pending failure. No near-duplicate scenario that belongs
  in a Scenario Outline; no duplicate or dead step bindings.
```

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `instruction-integrity` | `tests/steps/instruction_integrity_steps.rs` | same file |

Every delta phrase is bound in the permanent per-capability file before
archive; no delta step copy is introduced. The existing
`match-guidance-to-enabled-addons` helper
`served_review_instruction_omits_outline` in
`tests/steps/template_conditional_rendering_steps.rs` is narrowed to the
addon-specific heading because `review` now legitimately names Gherkin
`Scenario Outline` when the outline addon is disabled; that capability's
scenarios and interaction inventory do not change.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario run command:

```sh
GIVN_FEATURES="$PWD/givn/changes/embed-test-quality-rules/specs" \
GIVN_TEST_RUNNER=cargo \
  cargo test --locked --test features_runner -- \
  --exact "fragments/instruction-integrity.feature::Specs guidance keeps scenarios domain-level and reuses step phrases"
```

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `shipped_guidance_requested` | test step fn | Loads one shipped instruction asset by id, normalizes whitespace, and appends it to the world output. |
| `test_suite_guidance` | test helper fn | Returns the loaded instruction text for assertions. |
| `assert_test_suite_guidance_contains` | test helper fn | Fails with the loaded text when a required guidance marker is missing. |

No production internal primitives are added.

## Test Strategy

- **RED/GREEN.** The five delta scenarios were written with real assertions
  first; the first run failed on the missing guidance markers (assertion RED,
  not a binding or setup failure). They pass after the seven asset edits.
  `@wip` stays on the delta scenarios until the batch commit removes it.
- **Discrimination.** Each Then phrase asserts a specific new rule phrase, not
  just the asset id, so removing or weakening one new rule fails its scenario.
- **Outline addon regression.** Narrowing the existing review-omission helper
  to the addon-specific heading keeps the addon-off assertion meaningful while
  allowing the built-in review guidance to name Gherkin Scenario Outlines.
- **Documentation assertions.** The glossary entries and the `[Unreleased]`
  changelog bullet are reviewed with the change; no test reads them.

## Strict Mode (mandatory)

`tests/features_runner.rs` calls `.fail_on_skipped()` on the Cucumber builder in
both the filtered suite path and the nextest path, so an undefined or pending
step fails the run. The not-implemented stub for this stack is
`unimplemented!("TODO")` (or `panic!("not implemented: <phrase>")`).

## E2E Smoke Test Infrastructure

No new `@e2e` scenario is added. The change adds no user action: it adds
content assertions in the `instruction-integrity` capability, a regular variant
of the existing instruction requests. The existing smoke evidence remains:

| Capability | Existing smoke scenarios |
|---|---|
| `instruction-integrity` | An agent requests machine-readable artifact guidance; Author starts a session with the universal dialog obligation |

- **Interface type:** CLI.
- **E2E runner command:** `./run-tests.sh --e2e`, selecting only `@e2e` from the same `GIVN_FEATURES` path.
- **E2E step location:** existing `e2e/` package; no new E2E step file.
- **Local test infrastructure:** compiled `givn` binary through `GIVN_BIN`; no server, browser, database, or digital twin.
- **E2E framework choice:** cucumber-rs through the declared `e2e/` package; drives the real CLI.
- **E2E strict-mode proof:** existing package strictness; no new E2E step is added.

## External Boundary Cases

| Boundary | Adversarial case | Handling |
|---|---|---|
| One rule removed | A shipped asset loses one new rule sentence | The matching delta scenario fails because its Then asserts that rule phrase. |
| Data-only scenario rule | A guidance asset keeps the old generic outline sentence but drops the data-only clause | The "places data-only variants" scenario fails on the no-second-scenario assertion. |
| Shared module rule | The design guidance names a shared module but drops the additive capability-file wording | The design guidance scenario fails on the capability-specific glue marker. |
| Classic unit-test limit | The design or review guidance drops the named production-path requirement | The design and review scenarios fail on their named-path markers. |
| Existing guidance preserved | New text replaces an existing rule | Existing instruction-integrity and prose-consolidation scenarios still run and must pass. |
| No project changes | A project does not edit configuration or synchronize | The rules are embedded in the assets served by the existing instruction path; no new project action exists. |

## Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `instruction-integrity` resolve an instruction and expose the machine contract | An agent requests machine-readable artifact guidance | CLI | existing `e2e/` package spawns the built `givn` binary with `instructions specs --json` |
| `instruction-integrity` request normal session-start instructions | Author starts a session with the universal dialog obligation | CLI | existing `e2e/` package spawns the built `givn` binary with startup instructions |

The new scenarios are asset-content assertions for existing instruction
requests; they add no interaction entry, no new `@e2e` scenario, and no removed
or changed `@e2e` tag.

## Local Runnability & Digital Twins (mandatory)

Local run command for the product:

```sh
cargo run -- instructions specs --change embed-test-quality-rules
```

The change needs no container, network, database, or external service. Test
fixtures create temporary project roots; the product is a local CLI.

## Coverage Process Boundaries

Coverage is enabled (`addons.coverage: true`, `measure-coverage.sh` and
`merge-coverages.sh`). This change edits embedded instruction assets and a
test step file only; it adds no production source lines. The existing
instrumented regular and e2e replays cover the changed paths, and archive
measures the committed candidate.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented test harness and `givn` binary | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` to `coverage/non-e2e-cobertura.xml` | existing instruction-serving scenarios exercise the embedded asset path |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` through `./run-tests.sh --e2e`) | instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only` | `cargo llvm-cov report --cobertura` to `coverage/e2e-cobertura.xml` | existing smoke scenarios drive `givn instructions` |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

Measured population: production source under `src/`. Excluded: tests, the E2E
package, generated code, benchmark-owned probes. Changed after result:
forbidden.

## Open Technical Questions

None. The plan fixes the seven asset owners, the rule wording, and the test
approach; the remaining work is text placement and test bindings.
