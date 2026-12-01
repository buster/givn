# Review: configure-ise-rebuild-guidance

Review kind: self-review
Author: agent--technical-role
Reviewer context: self-review in the authoring context

## Implementation evidence check

### 0. `@e2e` tag integrity

The delta adds no `@e2e` scenario and removes no `@e2e` tag: `grep -rn "@e2e" givn/changes/configure-ise-rebuild-guidance/specs/` returns no match, and `givn check review` reports `net delta: 9 added, 4 modified, 0 removed`. The four modified scenarios are the permanent upgrade and scaffold scenarios, none of which ever carried `@e2e`. No coverage was planned and then removed.

### 1. Empty or trivial step bodies

0 fabricated step bodies found across the 5 step files (`ise_config_steps.rs`, `change_strategy_steps.rs`, `serve_extended_rules_steps.rs`, `run_upgrade_steps.rs`, `enable_optional_addons_ise_steps.rs`). One grep hit at `tests/steps/serve_extended_rules_steps.rs:594` is a pre-existing match arm (`Some((_, other_bytes)) if other_bytes == bytes => {}`) inside the `no project file changed` helper, not a step body, and it is unchanged by this change.

### 2. Scenario commit evidence

| Batch | Revision | Production or regression content |
|---|---|---|
| `ise-guidance-schema` | `3ef7873` | `src/config/ise.rs` (+400 lines: guidance types, resolver, refusals, `GUIDANCE_SCAFFOLD`), `assets/ise.yaml.tmpl`, two step files |
| `instruction-guidance-rendering` | `ba07e4f` | `src/cli/instructions.rs` (+86 lines: renderer), two step files |
| `upgrade-guidance-backfill` | `6baf576` | `src/cli/migration.rs` (+24), `src/config/ise.rs` (+80: `backfill_guidance` and unit tests), `tests/steps/run_upgrade_steps.rs` (+122) |
| `documentation` | `a5319f9`, `45024db`, `f2d044a`/`02d044a`, `f8e156e` | `docs/ise.md`, `docs/reference.md`, `README.md`, `design.md` note |

Every checked scenario records `COMMIT: <hash> -- Batch: <name>` and every cited revision touches production code or a regression test. No revision is comment-only, tag-only, task-only, or feature-only.

### 3. Declared Components exist

| Component interface | Implementing Component | Present | Consumers use only the interface |
|---|---|---|---|
| `IseConfigurationLoader` | `IseConfig`, `IseConfigDocument`, `IseGuidance*`, `IseConfigError` in `src/config/ise.rs` | yes | yes: `cli::instructions`, `cli::migration`, `cli::lint::ise_config`, `cli::check`, `cli::archive`, `ise::*` call `load`, `from_content`, or `backfill_guidance` |
| `InstructionGuidanceRenderer` | `with_configured_guidance`, `effective_guidance`, `configured_guidance_section` in `src/cli/instructions.rs` | yes | yes: only `src/cli/instructions.rs` renders; no other module duplicates the section |
| `IseConfigBackfill` | `backfill_guidance` in `src/config/ise.rs`, called from `apply_managed_upgrade` | yes | yes: `cli::migration` calls the pure function and performs the write itself |

`backfill_guidance` remains a pure text helper behind `IseConfigBackfill`, not a second configuration authority. No consumer imports an implementation type.

### 4. Strict-mode proof

Present in `tasks.md` under `Batch: runner-and-strict-mode`: probe `/tmp/opencode/ise-probe/probe.feature`, command `GIVN_FEATURES=/tmp/opencode/ise-probe cargo nextest run --locked --test features_runner -- 'probe.feature'`, result `1 test run: 0 passed, 1 failed, 0 skipped`, `panic: 1 step failed`, exit 100, baseline restored.

### 5. `@e2e` Then-step assertions

No delta `@e2e` scenario exists. The five touched capabilities keep their existing `@e2e` scenarios, whose Then steps already assert CLI output through `common::run_givn`; this change neither adds to nor weakens them.

### 6. Browser-UI step definitions

Not applicable. The design records `Interface: terminal`; the change renders no HTML, CSS, or JavaScript.

### 7. `verify.e2e_command` and parallel implementations

`givn/commands.yaml` names `e2e_command: "./run-tests.sh --e2e"`, which runs `e2e/Cargo.toml` target `e2e_runner` installed from `e2e/tests/e2e_runner.rs`. A tree search finds no second `@e2e` implementation of the touched capabilities.

### 8. `@e2e` inventory scope

No new inventory entry and no new `@e2e` scenario. The delta scenarios are input variants of actions the permanent `@e2e` scenarios already cover, so the inventory stays one entry per action with one `@e2e` scenario each.

### 9. Two test levels and the receipt

`verify.command` is `./run-tests.sh --non-e2e` (tag `not @e2e and not @givn.removed`); `verify.e2e_command` is `./run-tests.sh --e2e`, both receiving `GIVN_FEATURES`. The receipt at `givn/changes/configure-ise-rebuild-guidance/verification/tasks-verification.json` records `non_e2e` status `passed`, 17 total, 0 failed, 0 skipped, and `e2e` status `not_applicable` with 0 delta `@e2e` scenarios. The full `@e2e` suite was executed separately for the project level: 122 scenarios passed.

### 10. Design match

The implementation matches `design.md`: `src/config/ise.rs` types and refusal text, the template block and `GUIDANCE_SCAFFOLD`, the renderer functions and section text, and the `backfill_guidance` signature. Two small adjustments are recorded in `design.md`: `trim_end_matches(['\n', '\r'])` instead of the closure form (clippy), and the preservation fixture that declares `guidance:` so preservation is distinguishable from backfill. Both leave observable behavior, external contracts, and Component interfaces unchanged, so design-review stands.

### 11. Interaction coverage

| Inventory entry | Design matrix row | `@e2e` scenario | Promised driving mechanism present |
|---|---|---|---|
| `ise-config`: declare `keep:`, `e2e:`, and the replaceable `source:` entries | yes | The declared entries are read by the project-health pass | yes: `common::run_givn(&env, &["lint"])` in `e2e/tests/steps/mod.rs` |
| `ise-rebuild-decision`: read the design guidance for a rebuilding change | yes | The design guidance requires one Ise rebuild decision for a rebuilding change | yes: `request_change_guidance(env, "design")` runs `givn instructions design --change <id>` |
| `serve-extended-rules`: request effective instructions by id | yes | An agent receives the extended instruction through the Givn CLI | yes: `common::run_givn(env, &["instructions", id, ...])`, text and `--json` |
| `apply-a-managed-upgrade`: run a managed upgrade | yes | A clean project without migration requirements receives one managed upgrade commit | yes: `common::run_givn(env, &["upgrade"])` |
| `enable-optional-addons`: enable an optional addon | yes | Consumer enables the outline addon and it is listed as enabled | yes: `givn addons enable outline` then `givn addons list` |

The matrix has no row without an inventory entry and no entry without a row. The delta adds variants only, so no matrix row changes.

### 12. Findings

None. The three batch RED runs produced the expected behavioral failures, and no scenario was weakened to pass.

## Architecture conformance

`IseConfigurationLoader` keeps one responsibility (parse and validate `givn/ise.yaml`) and stays read-only. `InstructionGuidanceRenderer` keeps one responsibility (render the advisory section for a served instruction). `IseConfigBackfill` keeps one responsibility (transform a document that lacks `guidance:`). Dependency direction is consumer to public function: `cli::migration` and `cli::instructions` do not import private loader internals. No external adapter is involved, so no composition root changes.

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| The Ise configuration gains an optional advisory `guidance:` mapping | `08-crosscutting-concepts.md` 8.2 | Yes | `Decides D1` | `ise-guidance-schema` | `src/config/ise.rs`, `assets/ise.yaml.tmpl` | yes |
| `gvn/ise.yaml` is no longer write-once: `givn upgrade` backfills once | `03-context-and-scope.md`, `08-crosscutting-concepts.md` | Yes | `Decides D2` | `upgrade-guidance-backfill` | `src/cli/migration.rs`, `backfill_guidance` | yes |
| `givn instructions` appends the advisory section | `06-runtime-view.md` 6.3 | Yes | `### Rendered guidance` | `instruction-guidance-rendering` | `src/cli/instructions.rs` | yes |
| `givn upgrade` performs the backfill step | `06-runtime-view.md` 6.13 | Yes | `### backfill_guidance` | `upgrade-guidance-backfill` | `src/cli/migration.rs` | yes |
| The guidance is advisory, no gate reads it | `02-architecture-constraints.md` TC-54 | Yes | `Decides D1` note | all batches | renderer only; `givn check` and `givn archive` unchanged | yes |
| `Ise guidance` is a glossary term | `docs/glossary.md` | Yes | Use-Case Traceability | `documentation` | `docs/ise.md`, `docs/reference.md` | yes |
| ADR-010 amended, no new ADR | `09-architecture-decisions.md`, `adr/ADR-010-manifest-overlay.md` | Yes | `## Decisions` | `documentation` | ADR amendment committed in `0e43b27` | yes |
| Textual append limit for flow-style documents | `11-risks-and-technical-debt.md` R-175 | Yes | `External Boundary Cases` | `upgrade-guidance-backfill` | `backfill_guidance` returns `None`; unit test | yes |

The 12-row assessment has an explicit Yes or No with a reason on every row. Every chapter marked Yes carries current, decision-specific content. No chapter contains ASCII art. No design fact requires a chapter marked No.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` holds `Ise guidance` with genus and differentia, the contrast pair against `Ise rebuild decision`, a concrete sentence, spec wording, the code symbol `IseGuidance`, and anti-terms. The specs, design, code, `docs/ise.md`, and `docs/reference.md` use `Ise guidance`, `Ise rebuild decision`, `Rebuild scope`, `Rebuild access`, `Rebuild outcome`, `working-tree`, `component`, `system`, and `adopt` consistently. No second unqualified definition exists.

Structural impact: none. The value lives inside the existing `Project configuration` aggregate described in `docs/domain-model.md`; no aggregate, boundary, or relationship changes, so the model is left unchanged and no no-op edit is claimed.

## Coverage

`./measure-coverage.sh` measured both scopes: overall line rate 0.852, `src/config/ise.rs` 0.580, `src/cli/migration.rs` 0.907, `src/cli/instructions.rs` 0.733.

| Bucket | Result |
|---|---|
| Dead code | None. `IseGuidance` accessors each have a caller in the renderer or a unit test; `backfill_guidance` is called by the migration path and by its unit tests. |
| Missing test coverage | None found. The defaults, configured values, five refusal mutations, scaffold shape, four instruction-rendering outcomes, four upgrade outcomes, and the idempotence of the backfill each have a scenario or a unit test. |
| Legitimately hard to test | None. |

The project's existing coverage command produces line coverage with a zero branch rate because branch instrumentation is unstable in the pinned stable toolchain. This is a pre-existing measurement limitation, not a gap introduced here, and no instrumentation was removed. The archive receipt carries the authoritative full-suite measurement.

## E2E coverage

The interface is a CLI text surface. The opposite classification fails: nothing renders HTML, CSS, or JavaScript, and the scenarios drive the built `givn` binary as a real subprocess. No HTTP or in-process substitute is used. No delta `@e2e` scenario is required because every touched capability keeps its existing smoke scenario and the delta adds variants only.

## Use-case and Persona conformance

The implementation preserves the goals, rules, capability ownership, and interaction inventory of `configure-ise`, `obtain-effective-guidance`, `create-change`, `upgrade-a-project`, and `initialize-project`. The narrowed `upgrade-a-project` preservation rule is stated in that use case through the delta and reflected in `docs/ise.md`. The scope rejection criteria do not apply: goals and guarantees stay single, the primary actors and triggers are unchanged, extensions keep their step references, and every capability name stays goal-shaped.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Edits `guidance:`, runs `givn upgrade`, reads the served guidance. | The `ise-config`, upgrade, and scaffold scenarios assert the exact CLI text and the file bytes. |
| `agent--technical-role` | Reads the served `design`, `ise`, and `steps` guidance during a change. | The rendering scenarios assert the section text on the text and machine-readable paths. |
| `givn-maintainer--owner` | Owns the configuration contract and the upgrade backfill. | `D1` to `D3` and the ADR-010 amendment record the contract. |

PERSONAS: developer--primary-user

## Visual review

Interface: terminal. The change adds CLI text only: the `## Configured Ise guidance` block in the served instructions and the `updated  givn/ise.yaml  (default guidance backfilled)` report line. The delta contains no `@e2e` scenario, so no new transcript is committed and the evidence rule is satisfied by that absence; the review read the rendered block from a real `cargo run -- instructions design` execution and confirmed it is readable, names no internal identifier in user-facing prose, and duplicates no content. No UI states apply to a text report.

VISUAL-REVIEW: PASS

## Deterministic gate classifications

### Overlap dispositions

| Finding pair | Classification |
|---|---|
| `An Ise configuration omitting guidance uses default guidance values` and `An Ise configuration with valid guidance settings is accepted` | variant: same action on two inputs (default vs configured), both retained because one proves default resolution and the other proves the configured value is not hard-coded |
| Permanent `A malformed Ise configuration is refused by name and left unchanged` and delta `An invalid or unsupported guidance setting is refused by name and left unchanged` | boundary: different rule surfaces (top-level keys vs the nested `guidance` mapping) that share the refusal shape |
| 8 delta scenarios paired with 29 upstream scenarios each (239 `subject` advisories: `visual-review-gate`, `givn-workflow-enforcement`, `spec-overlap-gates`, `readme-enforcement`, `validate-change-ids`, `resolve-change-directories`, `review-disposition-gates`, `validate-artifact-ids`, `start-the-declared-product`, `initialize-a-project`, `enable-optional-addons`, `ise-config`) | boundary: unrelated rules that share generic step text such as `the command exits 0` and `Given an ise-enabled project`; no assertion, Given path, or observable state coincides |

### Split-or-keep

`givn lint --change configure-ise-rebuild-guidance` reports no long-scenario finding, so no split-or-keep decision applies.

## README impact decision

README-IMPACT: updated - Configuration

The Configuration section's opt-in addon paragraph now names the optional `guidance:` section, its advisory role, and the one-time `givn upgrade` backfill.

## Sign-off checklist

- Implementation evidence check clean: components exist, consumers use only the declared interfaces, strict-mode proof present, no empty step bodies.
- Scenario evidence recorded in the verification receipt: `non_e2e` 17 total, 0 failed, 0 skipped; `e2e` not applicable for the delta, with the full project `@e2e` suite at 122 passed.
- Every coverage gap classified under the three buckets; no dead code added; no redundant unit test retained.
- No `@wip` tags remain in the delta; no implementation detail in the specifications.
- Canonical E2E policy read; every normalized action keeps one `@e2e` scenario; the delta adds variants only.
- `verify.e2e_command` target and step files read; no parallel `@e2e` implementation exists.
- Design match confirmed; the two small adjustments are recorded in `design.md`.
- Interaction coverage maps every inventory entry to a matrix row, an existing `@e2e` scenario, and the promised driving mechanism.
- The local run command `cargo run -- instructions` starts the CLI with no services or digital twins.
- No finding was excused outside the three buckets.

REVIEW: PASS
