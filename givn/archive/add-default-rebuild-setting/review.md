# Review: add-default-rebuild-setting

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Implementation evidence check

### 0. `@e2e` tag integrity

No `@e2e` tag is added or removed: `grep -rn "@e2e" givn/changes/add-default-rebuild-setting/specs/` returns no match, and `givn check review` reports no removed scenario. The four modified scenarios never carried `@e2e`.

### 1. Empty or trivial step bodies

0 fabricated step bodies found across the 5 step files. The only `=> {}` occurrence in the changed files is the pre-existing duplicate-skip match arm at `tests/steps/serve_extended_rules_steps.rs:594`, unchanged by this change.

### 2. Scenario commit evidence

| Batch | Revision | Production or regression content |
|---|---|---|
| `ise-guidance-key` | `391064c` | `src/config/ise.rs` (`default_rebuild` field, resolver, refusal, unit tests), `assets/ise.yaml.tmpl`, two step files |
| `served-rebuild-trigger` | `49fd305` | `src/cli/instructions.rs` (section lines), two step files |
| `upgrade-nested-backfill` | `bd8ac7a` | `src/config/ise.rs` (nested insertion and its unit tests), `tests/steps/run_upgrade_steps.rs` (+fixtures) |
| `documentation` | `fc43f44` | `docs/ise.md`, `docs/reference.md` |

Every checked scenario records `COMMIT: <hash> -- Batch: <name>`, and every cited revision touches production code or a regression test.

### 3. Declared Components exist

| Component interface | Implementing Component | Present | Consumers use only the interface |
|---|---|---|---|
| `IseConfigurationLoader` | `IseConfig`, `IseGuidanceDocument` in `src/config/ise.rs` | yes | yes |
| `InstructionGuidanceRenderer` | `configured_guidance_section` in `src/cli/instructions.rs` | yes | yes |
| `IseConfigBackfill` | `backfill_guidance` in `src/config/ise.rs` | yes | yes: only `apply_managed_upgrade` writes |

No consumer imports an implementation type; the backfill stays a pure text helper.

### 4. Strict-mode proof

Present in `tasks.md`: `/tmp/opencode/givn-strict-proof/strict-mode.feature`, `Step doesn't match any function`, `1 scenario (1 failed)`, exit 100, baseline restored at `1078 passed`.

### 5. `@e2e` Then-step assertions

No delta `@e2e` scenario exists. The five touched capabilities keep their existing smoke scenarios, unchanged.

### 6. Browser-UI step definitions

Not applicable: `Interface: terminal`, no HTML, CSS, or JavaScript.

### 7. `verify.e2e_command` and parallel implementations

`givn/commands.yaml` names `e2e_command: "./run-tests.sh --e2e"`, running `e2e/Cargo.toml` target `e2e_runner`. No second `@e2e` implementation of the touched capabilities exists.

### 8. `@e2e` inventory scope

No new inventory entry and no new `@e2e` scenario; the delta scenarios are variants of already covered actions.

### 9. Two test levels and the receipt

The receipt records `non_e2e` `passed`, 9 total, 0 failed, 0 skipped; `e2e` `not_applicable` for the delta. The full project `@e2e` suite ran separately at 122 scenarios passed.

### 10. Design match

Implementation matches `design.md`: the boolean field and resolver, the refusal text, the template block, the `Default rebuild` line and its two sentences on `design` and `ise` only, and the three backfill outcomes. One technical adjustment is recorded in `design.md`: the upgrade fixtures needed `concat!` so the block indentation survives Rust line continuations, and the preservation fixture declares `default_rebuild: true`. The adjustment changes no observable behavior, external contract, or Component interface.

### 11. Interaction coverage

| Inventory entry | Design matrix row | `@e2e` scenario | Driving mechanism present |
|---|---|---|---|
| `ise-config`: declare `keep:`, `e2e:`, and the replaceable `source:` entries | yes | The declared entries are read by the project-health pass | yes: `givn lint` subprocess |
| `ise-rebuild-decision`: read the design guidance for a rebuilding change | yes | The design guidance requires one Ise rebuild decision for a rebuilding change | yes: `givn instructions design --change <id>` |
| `serve-extended-rules`: request effective instructions by id | yes | An agent receives the extended instruction through the Givn CLI | yes: `givn instructions <id>` text and `--json` |
| `apply-a-managed-upgrade`: run a managed upgrade | yes | A clean project without migration requirements receives one managed upgrade commit | yes: `givn upgrade` subprocess |
| `enable-optional-addons`: enable an optional addon | yes | Consumer enables the outline addon and it is listed as enabled | yes: `givn addons enable` plus `givn addons list` |

No row without an entry, no entry without a row.

### 12. Findings

None.

## Architecture conformance

`IseConfigurationLoader` stays read-only and is still the only parser. `InstructionGuidanceRenderer` stays the only producer of the section. `IseConfigBackfill` owns the only write that can modify a project-owned file, and it remains a pure transform whose result `cli::migration` writes. Dependency direction is consumer to public function.

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| `default_rebuild` is an advisory boolean with default false | `02` TC-54, `08` 8.2 | Yes | `Decides D1` | `ise-guidance-key` | `src/config/ise.rs`, `assets/ise.yaml.tmpl` | yes |
| A non-boolean value is refused by name | `02`, `08` | Yes | `Decides D1` | `ise-guidance-key` | refusal unit test and lint scenario | yes |
| `design` and `ise` serve the trigger line, `steps` does not | `06` 6.3 | Yes | `Decides D3` | `served-rebuild-trigger` | `configured_guidance_section` | yes |
| Upgrade inserts the line into an existing block | `03`, `06` 6.13, `08` | Yes | `Decides D2` | `upgrade-nested-backfill` | `backfill_guidance` and its unit tests | yes |
| Flow-style and unparsable documents stay untouched | `11` R-175 | Yes | `Decides D2` | `upgrade-nested-backfill` | `None` paths plus unit tests | yes |
| ADR-010 amendment extended | `09`, `adr/ADR-010` | Yes | `## Decisions` | `documentation` | amendment committed in `1d96d5f` | yes |
| `Ise guidance` names the key | glossary, chapter 12 link | Yes | Use-Case Traceability | `documentation` | `docs/glossary.md`, `docs/ise.md`, `docs/reference.md` | yes |

Every row carries an explicit Yes or No with a reason. Chapters marked Yes were opened and carry current content. No ASCII art.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`Ise guidance` now names `default_rebuild`; the contrast with `Ise rebuild decision` is preserved. Specs, design, code, `docs/ise.md`, and `docs/reference.md` use `default_rebuild`, `Ise guidance`, and the three axis names consistently. No second unqualified definition exists.

Structural impact: none. The value sits inside the existing `Project configuration` aggregate; no aggregate, boundary, or relationship changes.

## Coverage

`./measure-coverage.sh` measured both scopes: overall line rate 0.852, `src/config/ise.rs` 0.684, `src/cli/instructions.rs` 0.756.

| Bucket | Result |
|---|---|
| Dead code | None. The accessor has a caller in the renderer and a unit test; every backfill branch has a unit test. |
| Missing test coverage | None found. The absent key, the `true` value, the non-boolean refusal, the served lines for both values, the insertion, preservation, and the untouched shapes each have a scenario or a unit test. |
| Legitimately hard to test | None. |

The project's existing coverage command produces line coverage with a zero branch rate because branch instrumentation is unstable in the pinned stable toolchain. Pre-existing measurement limitation, no instrumentation was removed.

## E2E coverage

CLI text interface; the opposite classification fails because nothing renders a page. No delta `@e2e` scenario is required since every touched capability keeps its existing smoke scenario and the delta adds variants only.

## Use-case and Persona conformance

Goals, rules, capability ownership, and inventories of the five use cases are preserved. The `upgrade-a-project` preservation rule gains one stated insertion condition, reflected in `docs/ise.md` and `docs/reference.md`. Scope rejection criteria do not apply: single goals and guarantees, unchanged actors and triggers, extensions with step references, goal-shaped capability names.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Sets `default_rebuild`, reads the served stance, runs `givn upgrade`. | Config, rendering, and upgrade scenarios assert the exact text and bytes. |
| `agent--technical-role` | Reads the served guidance before a rebuild decision. | Rendering scenarios assert the trigger line and both sentences. |
| `givn-maintainer--owner` | Owns the config contract and the nested backfill. | `D1` to `D3` and the ADR-010 amendment. |

PERSONAS: developer--primary-user

## Visual review

Interface: terminal. The change adds one CLI line, `- Default rebuild: \`false\``, plus one sentence in `design` and `ise`, and the existing `updated  givn/ise.yaml  (default guidance backfilled)` report line for the nested insertion. No delta `@e2e` scenario exists, so no transcript is required; the review read the rendered block from a real `givn instructions ise` run and confirmed it is readable, names no internal identifier in user-facing prose, and duplicates no content.

VISUAL-REVIEW: PASS

## Deterministic gate classifications

### Overlap dispositions

| Finding pair | Classification |
|---|---|
| `An Ise configuration omitting default rebuild resolves to no rebuild by default` and `An Ise configuration with default rebuild enabled is accepted` | variant: same action with and without the key; both retained because one proves default resolution and the other proves a configured `true` is not the default |
| `An Ise configuration omitting guidance uses default guidance values` and `An Ise configuration omitting default rebuild resolves to no rebuild by default` | boundary: different keys of the same section, one proving section-level defaults and the other key-level defaults |
| `An Ise configuration omitting guidance uses default guidance values` and `An Ise configuration with default rebuild enabled is accepted` | boundary: unrelated inputs whose steps coincide |
| `An Ise configuration with valid guidance settings is accepted` and `An Ise configuration omitting default rebuild resolves to no rebuild by default` | boundary: a fully configured file versus an omitted key |
| `An Ise configuration with valid guidance settings is accepted` and `An Ise configuration with default rebuild enabled is accepted` | boundary: the earlier change's full-block acceptance versus this change's single-key acceptance |
| 186 `subject` advisories across the permanent corpus and the delta | boundary: unrelated rules sharing generic step text such as `the command exits 0` and `the Ise configuration bytes equal the recorded bytes`; no assertion, Given path, or observable state coincides |

### Split-or-keep

`givn lint --change add-default-rebuild-setting` reports no long-scenario finding, so no split-or-keep decision applies.

## README impact decision

README-IMPACT: none

The README `### Opt-in addons` section names no guidance key and delegates to `docs/ise.md`; the key documentation and the nested backfill were added to `docs/ise.md` and `docs/reference.md`. No README section stated a fact this change falsifies.

## Sign-off checklist

- Implementation evidence check clean: components exist, consumers use only the interfaces, strict-mode proof present, no empty step bodies.
- Scenario evidence recorded in the receipt: `non_e2e` 9 total, 0 failed, 0 skipped; `e2e` not applicable for the delta, full project suite at 122 passed.
- Every coverage gap classified; no dead code; no redundant test retained.
- No `@wip` remains in the delta; no implementation detail in the specs.
- Canonical E2E policy read; one smoke per action retained; delta adds variants only.
- `verify.e2e_command` target and step files read; no parallel implementation.
- Design match confirmed; the fixture-indentation adjustment is recorded in `design.md`.
- Interaction coverage maps every entry to a matrix row, smoke scenario, and driving mechanism.
- Local run command `cargo run -- instructions` starts the CLI with no services or digital twins.
- No finding was excused outside the three buckets.

REVIEW: PASS
