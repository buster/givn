# Design: refine-knowledge-model

## Overview

The change refines the shared Kokomo/Givn knowledge vault contract in four places:

1. The embedded schema, conventions, templates, and Kokomo skill assets define one stored direction per relation and move Term and Persona to shared ownership.
2. `givn knowledge check` validates the refined record contract: schema and relation fields, ownership, Story body hygiene, Story planning gates, the Givn-to-Kokomo boundary, and change-scoped `@AC-*` coverage.
3. The `knowledge` addon no longer scaffolds a `usecases` collection or `USECASE.md` template, and the `givn knowledge sync` subcommand is removed.
4. Givn's persona consumers resolve shared `knowledge/personas/PER-*.md` records in knowledge mode instead of `givn/personas/`.

The implementation stays inside the existing modules: `src/cli/knowledge.rs` owns the vault validation contract, `src/main.rs` owns the command surface, `src/visual/review.rs` and `src/cli/lint/hygiene.rs` own persona resolution, and `assets/` plus `kokomo/` own the embedded schema, conventions, templates, instructions, and Kokomo discovery guidance. No new crate, service, configuration key, or addon is introduced.

## Decisions

The proposal has no open `D<n>` questions: all nine model decisions were settled with the user on 2026-12-27 and are recorded in the proposal.

- **Store each link once in the canonical direction.** Command, Policy, and Event carry `process`; Process no longer lists commands or policies; only Process carries `context`. Policy loses `rules`; Rule.constrains accepts Policy. Realized in the embedded schema, `src/cli/knowledge.rs`, the conventions, and the Kokomo process-modelling and ubiquitous-language assets.
- **Keep AcceptanceCriterion records separate and make Story bodies story-only.** Story bodies contain no wikilinks and no copied text from other records; `@AC-*` tags stay in Givn feature files and `AC.verifies`/`AC.uses` stay the sole source of acceptance-criterion model relations. Realized in `src/cli/knowledge.rs`, the feature-story templates, and the conventions.
- **Gate Story planning checks by Story status and use process inclusion.** The check compares `Story.rules` with the union of `AC.verifies` and requires the derived processes to be a subset of `Story.processes` only when the Story is `reviewed` or `approved`. Realized in `src/cli/knowledge.rs`.
- **Remove the UseCase index and sync command.** `knowledge/usecases/` and `givn knowledge sync` disappear; the canonical contract remains `givn/specs/<usecase-id>/usecase.md`. Realized in `src/cli/knowledge.rs`, `src/main.rs`, `src/cli/addons.rs` constants, the schema, and the conventions.
- **Make Term and Persona shared and sole in knowledge mode.** Givn may write them only as `status: draft` with `confidence: assumed`; the review persona gate and persona-reference hygiene resolve `knowledge/personas/PER-*.md` when the knowledge addon is effective. Realized in `src/cli/knowledge.rs`, `src/visual/review.rs`, `src/cli/lint/hygiene.rs`, `assets/instructions/domain-modeling.md`, and the ownership matrix.
- **Slim the Change index and type Feedback.targets.** Change records carry `change_id` and `implements` only; Feedback targets link only `DOMAIN_RECORD_TYPES`. Realized in the schema and `src/cli/knowledge.rs`.
- **Scope `@AC-*` coverage to change-implemented stories.** Every tag resolves to an AcceptanceCriterion record; coverage is required only when the criterion's story appears in a Change record's `implements`. Realized in `src/cli/knowledge.rs`.
- **Type `Term.see_also` to Term and keep mutual references allowed.** Realized in `src/cli/knowledge.rs` and the term templates.
- **No Ise rebuild decision.** The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to `false`; this change does not rebuild and records no rebuild axes.

## Visual Design Contract

- Visual change: none
- Visual change reason: the change refines knowledge vault validation, embedded assets, and CLI findings; no rendered screen changes.

### Persona disposition

No `PERSONAS:` review entry is recorded because the change alters no rendered screen. The existing confirmed Personas remain review lenses for the affected guidance and developer workflow.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Runs `givn knowledge check`, enables the knowledge addon, and relies on the canonical use-case contract under `givn/specs/`. | Delta `check-knowledge-base` and `enable-optional-addons` scenarios |
| `agent--technical-role` | Follows the served knowledge-mode instructions and Kokomo discovery templates; resolves shared Term and Persona records. | Modified `instruction-integrity` scenario and the embedded asset assertions |
| `givn-maintainer--owner` | Maintains the knowledge vault contract, schema, conventions, templates, and Kokomo skill suite. | Delta `check-knowledge-base` scenarios and embedded contract checks |

## Use-Case Traceability

Owning use cases: `givn/specs/govern-knowledge-base/usecase.md` (new, capability `check-knowledge-base`), `givn/specs/initialize-project/usecase.md` (capability `enable-optional-addons`), and the reusable `fragments/fragment.md` capability `instruction-integrity`.

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| govern-knowledge-base goal: keep the vault consistent with its contract | The check validates schema, ownership, link direction, planning gates, body hygiene, and the Givn boundary in one pass. | Delta `check-knowledge-base` scenarios |
| govern-knowledge-base rule: Term and Persona are shared and sole in knowledge mode | Expected-owner maps move Term and Persona to shared; persona consumers resolve `knowledge/personas/PER-*.md`. | Delta `Term and Persona records require the shared owner`; updated persona consumers |
| govern-knowledge-base rule: Command/Policy/Event link Process; only Process carries context | Schema, relation targets, forbidden reverse fields, and planning derivation use the child-owned `process` link. | Delta valid check plus `Process records reject legacy command and policy lists` and `Command and Event records reject a direct context link` |
| govern-knowledge-base rule: Rule.constrains includes Policy; Policy.rules is forbidden | `constrains` accepts Policy; `Policy.rules` is rejected as a reverse field. | Valid check plus `Policy records reject a mirrored rule list` |
| govern-knowledge-base rule: Story planning checks are status-gated and use process inclusion | The check runs only for `reviewed`/`approved` stories; rules compare by equality, processes by inclusion. | Delta draft, uncovered-rule, read-model story, and missing-process scenarios |
| govern-knowledge-base rule: Story bodies are story-only | Story bodies reject wikilinks and copied foreign text while AcceptanceCriterion stays separate. | Delta wikilink and copied-text scenarios |
| govern-knowledge-base rule: no usecases collection or sync command | Scaffold folders/templates omit the index; the CLI removes the sync subcommand. | Delta `enable-optional-addons` scenario, `An obsolete usecases collection record is rejected`, and `The removed knowledge sync subcommand is refused` |
| govern-knowledge-base rule: Change index is slim and Feedback targets are domain records | Schema removes `usecases`; `targets` uses `DOMAIN_RECORD_TYPES`. | Delta `A change index record rejects a usecases relation list` and `Feedback targets are limited to domain records` |
| govern-knowledge-base rule: `@AC-*` coverage is change-scoped | Tags always resolve to AcceptanceCriterion records; coverage requires a tagged scenario only for stories in a Change's `implements`. | Delta change-scoped coverage and tag-without-record scenarios |
| govern-knowledge-base rule: Term.see_also targets Term and stays symmetric | The relation target is Typed to Term; symmetric entries remain accepted. | Valid check with mutual `TERM-001`/`TERM-002` links plus `A term cross-reference to a non-term record is rejected` |
| initialize-project rule: the knowledge addon scaffolds the vault contract | Scaffold loops over the updated folder and template constants. | Delta `Enabling the knowledge addon scaffolds the refined vault without a use-case index` |
| instruction-integrity rule: knowledge-mode guidance describes the refined contract | Served instructions name the direct Givn contract, shared Term/Persona ownership, and the removed sync/index boundary. | Modified `Knowledge mode serves and installs only Kokomo discovery guidance` |
| visual-review-gate: Persona disposition resolves confirmed Personas | In knowledge mode the `PERSONAS:` gate accepts a `knowledge/personas/PER-*.md` record ID and refuses a missing ID that only has an ideation `givn/personas/` file. | Delta `A knowledge-mode visual review resolves a shared persona disposition` and `... rejects a persona missing from the knowledge vault` |
| check-specification-health: persona references resolve project personas | In knowledge mode `## Personas` entries resolve leading `PER-*` tokens against `knowledge/personas/PER-*.md`; ideation persona files no longer satisfy a knowledge-mode reference. | Delta `A knowledge-mode persona reference resolves a shared persona record` and `... ignores an ideation persona file` |

## External contracts and test doubles (mandatory)

No new external service or protocol boundary is introduced. The existing optional `vaultdb` CLI invocation in `check_with_vaultdb` keeps its current contract and failure handling; the change only adds unit and CLI-scenario coverage for the vault model. The fixture vaults are local temporary directories; no network or external service is used.

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing pin; no edition or dependency change. |
| Gherkin runner | Existing cucumber-rs per `Cargo.lock` | `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs`; no new dependency. |
| Test runner commands | Existing `givn/commands.yaml` values | `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. |
| vaultdb | Existing optional external CLI (`vaultdb` 1.6.x per `assets/instructions/knowledge.md`) | Same optional invocation in `check_with_vaultdb`; no version change. |
| Embedded assets | Existing `rust-embed` asset set | Updated schema, conventions, templates, instructions, and Kokomo skill files; no new asset kind. |

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `check-knowledge-base` | `tests/steps/knowledge_vault_steps.rs` | same file |
| `check-knowledge-base` (`@e2e`) | `e2e/tests/steps/knowledge_vault_e2e_steps.rs` | same file |
| `instruction-integrity` | `tests/steps/knowledge_ideation_isolation_steps.rs` | same file |
| `enable-optional-addons` | existing shared steps in `tests/steps/mod.rs` | n/a (existing permanent file) |
| `visual-review-gate` | `tests/steps/visual_review_gate_steps.rs` | n/a (existing permanent file) |
| `check-specification-health` | existing shared steps in `tests/steps/mod.rs` | n/a (existing permanent file) |

The component step module builds a knowledge-enabled temporary project and writes the valid vault fixture, record overrides, tagged Gherkin fixtures, and shared knowledge persona files; the visual-review and lint scenarios reuse their existing capability steps and the shared knowledge fixture vocabulary. The existing shared steps bind the command execution, exit code, stdout, stderr, file and directory assertions. The E2E step module provides only the valid-vault fixture step needed by the new smoke scenario. No delta step copy is added under the change's specs directory.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario run command:

```sh
GIVN_FEATURES="$PWD/givn/changes/refine-knowledge-model/specs" \
GIVN_TEST_RUNNER=cargo \
  cargo test --locked --test features_runner -- \
  --exact "govern-knowledge-base/check-knowledge-base.feature::A valid knowledge vault reports a clean check"
```

## Test Strategy

- **Test runner.** `verify.command` is `./run-tests.sh --non-e2e` and `verify.e2e_command` is `./run-tests.sh --e2e`; both execute the permanent corpus and the change's delta features.
- **Strict mode.** `tests/features_runner.rs` calls `.fail_on_skipped()`; the e2e package keeps the same strict configuration. Every new step asserts concrete file, stdout, stderr, or exit-code state.
- **Fixtures.** `tests/steps/knowledge_vault_steps.rs` and `e2e/tests/steps/knowledge_vault_e2e_steps.rs` initialize a project, enable the `knowledge` addon through the CLI, and write a minimal valid vault: one BoundedContext, Subdomain, Actor, shared Term and Persona, Process, Command, Policy, Event, Rule constraining Command and Policy, Story, AcceptanceCriterion, Change with an empty `implements` list, and Feedback targeting the Story. Scenarios overwrite or add records through the generic docstring step to isolate each rule.
- **Unit tests.** `src/cli/knowledge.rs` unit tests remain for pure validation helpers and embedded-schema consistency; they are updated to the refined model and complement the CLI scenarios.
- **RED/GREEN.** The new delta scenarios fail before the model change: the current schema accepts Process.commands/Policy.rules/Command.context and rejects shared Term/Persona ownership, the Story body accepts wikilinks, `@AC-*` coverage is global, and the sync command still exists. After the schema, validation, scaffold, and persona changes, the scenarios pass; the existing permanent corpus continues to pass.
- **Self-dogfood.** `givn knowledge check` validates the repository's own example vault and the new `CHG-001` index record; the archive gate runs the knowledge check together with the change-scoped and merged suite.

### External Boundary Cases

| Case | Evidence |
|---|---|
| Missing vault folder or missing embedded contract file | Existing `missing folders` unit test and the valid fixture scaffold |
| Malformed frontmatter or unknown collection | `An obsolete usecases collection record is rejected` and existing parse/frontmatter unit tests |
| Unknown field and reverse field | `Process records reject legacy command and policy lists`, `Command and Event records reject a direct context link`, `Policy records reject a mirrored rule list`, `A change index record rejects a usecases relation list` |
| Wrong ownership and cross-owner link | `Term and Persona records require the shared owner` and existing ownership-direction tests |
| Wrong relation target type | `Feedback targets are limited to domain records` and `A term cross-reference to a non-term record is rejected` |
| Story planning mismatch | Draft, uncovered-rule, read-model, and missing-process delta scenarios |
| Story body hygiene | Wikilink and copied-text delta scenarios |
| Givn contract boundary | Scoped `@AC-*` coverage, tag-without-record, and active-change contract scenarios |
| Persona resolution | Knowledge-mode visual review and persona-reference hygiene delta scenarios |
| Optional `vaultdb` CLI absent | Existing `check_with_vaultdb` behavior remains optional; unit and CLI scenarios run without it |

## Strict Mode (mandatory)

`tests/features_runner.rs` and `e2e/tests/e2e_runner.rs` use cucumber-rs with `.fail_on_skipped()`. An undefined or pending step fails the run. Every new step body asserts concrete filesystem, command, or output state and never returns an empty success.

## Local Runnability & Digital Twins (mandatory)

- **Local run command**: `cargo run -- instructions` (from `givn/commands.yaml`).
- **Isolated network**: not applicable; the product is a local CLI and the tests create temporary project roots.
- **Digital twin per external/third-party dependency**: none. The optional `vaultdb` CLI is not required for the fixtures; when present, it runs against the local temporary vault directory.
- **Anticipated interface obstacles and their fix**: none. The component scenarios run in-process through the existing `TestEnv` harness; the `@e2e` scenario spawns the built binary through the existing e2e harness.

## E2E Smoke Test Infrastructure

- **Interface type**: CLI.
- **E2E runner command**: `./run-tests.sh --e2e` (from `verify.e2e_command`).
- **E2E step location**: `e2e/tests/steps/knowledge_vault_e2e_steps.rs`, registered in `e2e/tests/steps/mod.rs`.
- **Local test infrastructure**: existing built `givn` binary and temporary project roots; no browser, server, database, or container.
- **E2E framework choice and justification**: existing cucumber-rs package in `e2e/`; it drives the built binary's real CLI boundary.
- **E2E strict-mode proof**: existing `e2e/tests/e2e_runner.rs` strict configuration (same as the non-e2e runner); the setup task proves an undefined step fails.

### Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `check-knowledge-base`: validate the shared knowledge vault | A valid knowledge vault reports a clean check | CLI | `e2e/tests/e2e_runner.rs` spawns the built `givn` binary with `knowledge check` in a knowledge-enabled fixture and reads exit status and stdout |

The remaining `check-knowledge-base` scenarios are validation variants of the same CLI action; they stay regular scenarios and add no interaction inventory row.

## Architecture Impact

```mermaid
flowchart LR
  SCHEMA["assets/addons/knowledge/vaultdb-schema.yaml"] --> CHECK["src/cli/knowledge.rs"]
  CONV["assets/addons/knowledge/CONVENTIONS.md"] --> CHECK
  TEMPLATES["assets/addons/knowledge/templates/*"] --> ADDONS["src/cli/addons.rs scaffold/refresh"]
  CHECK --> CLI["src/main.rs givn knowledge check"]
  CHECK --> CHECKCLI["givn check and givn archive gates"]
  CHECK --> PERSONAS["knowledge/personas/PER-*.md"]
  PERSONAS --> VISUAL["src/visual/review.rs persona gate"]
  PERSONAS --> HYGIENE["src/cli/lint/hygiene.rs persona refs"]
  INSTR["assets/instructions/*.md"] --> SERVE["givn instructions"]
  KOKOMO["kokomo/skills/*"] --> SYNC["givn skills sync"]
```

| Location | Change |
|---|---|
| `assets/addons/knowledge/vaultdb-schema.yaml` | Remove the `usecases` collection and `Change.usecases`; move Process commands/policies to Command/Policy `process`; remove Command/Event `context`; remove Policy `rules`; add typed `process` target. |
| `assets/addons/knowledge/templates/PERSONA.md` | Set `owner: shared`; remove `USECASE.md`. |
| `assets/addons/knowledge/CONVENTIONS.md` | Update canonical relations, ownership matrix, relation reference, and the use-case/story/AC boundary. |
| `assets/instructions/knowledge.md` | Describe the shared Term/Persona ownership, no usecases index/sync, refined process/rule directions, Story body and planning rules, Feedback targets, and scoped `@AC-*` coverage. |
| `assets/instructions/proposal.md`, `specs.md`, `design.md`, `tasks.md` | Remove the `knowledge/usecases/UC-*.md` index and `givn knowledge sync` instructions; reference the direct Givn contract and shared ownership rules. |
| `assets/instructions/domain-modeling.md` | Allow Givn to write shared Term and Persona records only as draft/assumed; route other Kokomo record gaps through Feedback. |
| `kokomo/skills/process-modelling/**`, `ubiquitous-language/**`, `feature-story/**`, `feature-map/**`, `kokomo/INTEGRATION.md`, `kokomo/CLAUDE.md` | Align record templates and reference docs with child-owned `process`, Process-only `context`, Rule.constrains Policy, persona/term shared ownership, Story body rules, and the direct Givn contract. |
| `src/cli/knowledge.rs` | Update owner maps, folders, templates, relation targets, forbidden reverse fields, semantic validation, scoped AC coverage, body hygiene, and remove sync/index generation. |
| `src/main.rs` | Remove the `knowledge sync` subcommand. |
| `src/cli/addons.rs` | Scaffold and refresh use the updated folder/template constants; no explicit code branch beyond the shared constants. |
| `src/cli/instructions.rs` | Update the knowledge-mode overview text and tests; remove index/sync wording. |
| `src/visual/review.rs` | Resolve `PERSONAS:` entries against `knowledge/personas/PER-*.md` when the knowledge addon is effective. |
| `src/cli/lint/hygiene.rs` | Resolve `## Personas` entries against knowledge persona IDs in knowledge mode; keep ideation file resolution otherwise. |
| `docs/reference.md` | Remove the `givn knowledge sync` row and the usecases collection description. |
| `knowledge/` | Update the example vault to the refined schema, remove `usecases/` and `USECASE.md`, and add the change index record `CHG-001`. |
| `tests/steps/knowledge_vault_steps.rs`, `e2e/tests/steps/knowledge_vault_e2e_steps.rs` | Add the new capability step fixtures. |
| `tests/steps/knowledge_ideation_isolation_steps.rs` | Update the knowledge-mode served-instruction needles. |
| `givn/changes/refine-knowledge-model/specs/**` | Delta use-case documents and feature scenarios. |

### Component interfaces and Components

Deleted. The KISS precedence applies: the change edits an existing single validation module, its embedded assets, and two existing persona consumers; it introduces no external service or new consumer Component interface.

## Data Model Changes

### Embedded vault schema

| Collection | Before | After |
|---|---|---|
| `usecases` | `UseCase` index collection with `actors`, `capabilities`, `rules`, `acceptance_criteria`, `delivers` | Removed |
| `changes` | `implements`, `usecases`, `change_id` | `implements`, `change_id` |
| `processes` | `context`, `commands`, `policies`, `trigger` | `context`, `trigger` |
| `commands` | `actor`, `context`, `produces` | `actor`, `process`, `produces` |
| `policies` | `trigger`, `result`, `rules` | `process`, `trigger`, `result` |
| `events` | `context`, `process`, `data`, `next` | `process`, `data`, `next` |
| `feedback` | `targets` untyped | `targets` limited to `DOMAIN_RECORD_TYPES` |
| `terms` | `see_also` untyped; owner `kokomo` | `see_also` targets `Term`; owner `shared` |
| `personas` | owner `kokomo` | owner `shared` |

### Ownership and relation rules

- Expected owners: `KOKOMO_TYPES` excludes `Persona` and `Term`; `SHARED_TYPES` includes both; `GIVN_TYPES` is `Change` and `Feedback`.
- Typed relation targets: `constrains` accepts `Command`, `Aggregate`, `Policy`, `Rule`; `process` accepts `Process`; `see_also` accepts `Term`; `targets` accepts `DOMAIN_RECORD_TYPES`; the removed `commands`, `policies`, `usecases`, `delivers`, and `acceptance_criteria` relation entries disappear.
- Forbidden reverse fields: `Process.commands`, `Process.policies` (alongside `Process.events`), `Policy.rules`, `Command.context` (alongside `Command.rules`), and `Event.context`.
- `BODY_OPTIONAL_TYPES` is `Change` and `Convention`; Change remains body-empty.

### Semantic checks

- **Story body hygiene.** A Story body containing any wikilink produces a finding listing the targets. It also produces a finding when it contains another record's copied text: every other record's `description`, a `Rule` title or description, a `BoundedContext` responsibility, a `Question` assumption or answer, a `ContextInterface` subject, and an `AcceptanceCriterion` title or description. Vision keeps its repeated-frontmatter-link check.
- **Story planning.** For each Story with `status` equal to `reviewed` or `approved`:
  - `expected_rules = ⋃ AC.verifies` for AcceptanceCriterion records whose `story` is the Story; require `actual Story.rules == expected_rules`.
  - `expected_processes = ⋃` processes of `CMD-*` and `POL-*` records referenced by those criteria's `uses`, where a Command or Policy's process is its `process` link; require `expected_processes ⊆ actual Story.processes`.
  - Draft, deprecated, and other statuses skip the planning comparison.
- **Process links.** `Command.process`, `Policy.process`, and `Event.process` resolve to `Process` through the typed relation target. The previous command/event context equality check is removed because only Process carries `context`.
- **Givn boundary.** Contract capability and E2E title validation remains unchanged for discovered `uc-*` contracts. AcceptanceCriterion records:
  - every `@AC-*` tag in the Givn corpus (specs and active changes) must resolve to an AcceptanceCriterion record;
  - an AcceptanceCriterion record whose `story` is referenced by any `Change.implements` must have at least one tagged Gherkin scenario;
  - records outside change scope need no tag.
- **Persona resolution.** In knowledge mode, `visual::review::persona_finding` accepts a `PERSONAS:` value matching a `knowledge/personas/PER-*.md` record ID or filename stem; `lint::hygiene::check_persona_references` resolves `## Personas` entries by their leading `PER-*` token against the same records. Outside knowledge mode the existing `givn/personas/` and ideation-topic resolution stays unchanged.

### CLI and scaffold surface

- `KnowledgeCommands` loses `Sync`; `givn knowledge sync` exits non-zero as an unrecognized subcommand.
- `KNOWLEDGE_FOLDERS` drops `usecases`; `KNOWLEDGE_TEMPLATES` drops `USECASE.md`; `knowledge/usecases` is no longer scaffolded.
- No new configuration key, persisted schema, or migration file is introduced.

## Coverage Process Boundaries

Coverage is enabled (`addons.coverage: true`). The change edits production source in `src/cli/knowledge.rs`, `src/main.rs`, `src/visual/review.rs`, and `src/cli/lint/hygiene.rs`, plus embedded assets.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented `target/llvm-cov-target` build of `tests/features_runner.rs` and `givn` | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` to `coverage/non-e2e-cobertura.xml` | `check_vault` and `check_givn_contracts` execute through the delta knowledge-vault scenarios |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` through `./run-tests.sh --e2e`) | instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only`, pattern exported through `LLVM_PROFILE_FILE` | `cargo llvm-cov report --cobertura` to `coverage/e2e-cobertura.xml` | the `@e2e` valid-vault scenario runs `givn knowledge check` through the built binary |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

Measured population: production source under `src/`. Excluded: tests, the E2E package, generated code, benchmark-owned probes. Changed after result: forbidden.
