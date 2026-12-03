# Review: ise-default-keep

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Implementation evidence check

- **Empty step bodies:** 0 empty or not-implemented bodies across the changed step file `tests/steps/enable_optional_addons_ise_steps.rs`. The only `{}` matches are format placeholders in assertion messages (`"givn addons disable outline failed: {}"` and `"givn addons enable ise failed: {}"`), not step bodies.
- **Scenario commits:** `051467e7a2` contains `src/ise/scaffold.rs`, `src/ise/mod.rs`, `src/cli/addons.rs`, `assets/ise.yaml.tmpl`, and the enable step file. `da222eca0d` contains `src/cli/migration.rs`. Both revisions carry production code for the recorded scenarios; neither is comment-only, tag-only, task-only, or feature-only.
- **Promised components:** design.md declares no Component interface and one new module, `src/ise/scaffold.rs`. The module exists with `keep_entries`, `render`, `render_keep_block`, and `directory_holds_a_file`; `src/ise/mod.rs` declares it, and both CLI entry points call it.
- **Strict-mode proof:** recorded in `tasks.md` with the probe command and the non-zero nextest result (`1 scenario failed`, `Step doesn't match any function`).
- **E2E tags:** the delta adds or modifies no `@e2e` scenario and removes no `@e2e` tag.
- **Design match:** the implementation matches design.md's commands, file layout, and framework choice. The seed table, probes, `{{KEEP_BLOCK}}` rendering, and the two entry points match the reviewed plan. No small or substantive deviation was needed.
- **`verify.e2e_command`:** `./run-tests.sh --e2e`, which runs the standalone `e2e/` package. The tree has no parallel `@e2e` implementation for this capability; `tests/e2e/` contained only an untracked `node_modules` directory and was removed as generated state.
- **Test levels:** the change verification receipt records `non_e2e` 4 passed, 0 failed, 0 skipped, and `e2e` `not_applicable` with 0 scenarios. The full suites also passed: non-e2e 1095 passed, 116 skipped; e2e 122 passed.
- **No `@wip` tags remain.**

### Interaction coverage

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `enable-optional-addons`: enable an optional addon (the Ise-configuration scaffold is a variant) | Consumer enables the outline addon and it is listed as enabled | CLI | spawn the `givn` binary with `addons enable ise` and read stdout and `givn/ise.yaml` |
| `apply-a-managed-upgrade`: run a managed upgrade (an absent, an edited, and an `ise`-disabled Ise configuration are precondition variants) | A clean project without migration requirements receives one managed upgrade commit | CLI | spawn the `givn` binary with `upgrade` and read stdout and the published revision |

The new delta scenarios are regular variants of those actions, so they introduce no new inventory entry and no new `@e2e` scenario.

## Ise rebuild decision

This change does not rebuild. It records no `Ise rebuild decision`, no rebuild axis, and no `Rebuild execution` value, as required by the proposal and design.

## Architecture conformance

`ise::scaffold` has one responsibility: derive the `keep:` seed and render the Ise configuration template. Its consumers are the two CLI entry points, which call only the declared `render` function. No consumer imports an implementation detail. KISS precedence applies: one filesystem boundary, no complex business rules, no Component interface, no adapter. The module is cohesive and the dependency direction is CLI to Ise, never the reverse.

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| Building block `ise::scaffold` owns the seed and rendering | `docs/arc42/05-building-block-view.md` | Row 5 Yes: new module owns seed selection and template rendering | Affected modules table names `src/ise/scaffold.rs`, `src/ise/mod.rs`, `src/cli/addons.rs`, `src/cli/migration.rs` | Batch `ise-seed-enable` and `ise-seed-upgrade` | `src/ise/scaffold.rs` exists; `src/ise/mod.rs` declares it; both CLI files call `render` | Yes |
| `givn/ise.yaml` is a strict read-only configuration apart from the scaffold and guidance backfill | `docs/arc42/08-crosscutting-concepts.md` | Row 8 Yes: missing-file scaffold is now seeded | Overview boundary 3 and Data Model Changes | Batch `ise-seed-enable` | `src/cli/addons.rs` and `src/cli/migration.rs` use the shared renderer; existing-file branches are unchanged | Yes |
| The seed term is durable vocabulary | `docs/glossary.md` | Row 12 Yes: glossary defines the seed | Decisions D1 and Data Model Changes | Batch `ise-seed-docs` | `docs/glossary.md` carries `Ise configuration seed`; design and specs use it | Yes |

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

The glossary now holds `Ise configuration seed` with its definition and anti-terms `default keep` and `template keep`. The design, proposal, delta specs, `docs/ise.md`, `docs/reference.md`, and both use-case contracts use `Ise configuration`, `keep`, `Specification`, and `seed` consistently. No undocumented term or conflicting reuse remains. The change introduces no component boundary or relationship, so `docs/domain-model.md` is unchanged; a no-op edit was not made.

## Coverage

Static inspection finds no dead code and no uncovered branch that the scenarios or unit tests do not exercise. `keep_entries` and its probe branches are covered by the unit tests in `src/ise/scaffold.rs`; `render`, `render_keep_block`, the empty and non-empty forms, and the two entry points are covered by the delta scenarios. The archive coverage gate measures the committed candidate again and is the authoritative report.

## Classification

- Dead code: none.
- Missing test coverage: none. The exact seed list, absent paths, generated and historical exclusions, empty lists, and the upgrade entry point all have scenarios; the probe branches have unit tests.
- Legitimately hard to test: none.

## Use-case and Persona conformance

The change preserves the goals, primary actors, capabilities, and typed relationships of `initialize-project` and `upgrade-a-project`. The use-case scope rejection criteria are not triggered: each goal is one outcome, each primary actor is named, the capabilities are goal-shaped, and the rule changes stay inside their owning use cases. The relevant Personas are the existing `developer--primary-user`, `agent--technical-role`, and `givn-maintainer--owner` review lenses; none is invented or promoted. No `PERSONAS:` gate applies because the interface is none.

## Visual review

The design declares `Interface: none`. The change introduces no browser-rendered or terminal-rendered screen; the visible output is the generated YAML file and the existing CLI stdout line that names it. A rendered page is not involved, so the opposite classification (Web UI) does not hold. No screenshot or transcript evidence is required.

## Deferrals

None.

## Overlap dispositions

| Scenario A | Scenario B | Decision |
|---|---|---|
| givn addons disable when already disabled is idempotent | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| givn addons disable when already disabled is idempotent | Enabling ise seeds the durable Specification paths that exist | boundary |
| givn addons disable when already disabled is idempotent | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | Enabling ise seeds the durable Specification paths that exist | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A disabled addon needs no impact decision | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A disabled addon needs no impact decision | Enabling ise seeds the durable Specification paths that exist | boundary |
| A disabled addon needs no impact decision | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A recorded impact decision passes the review | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A recorded impact decision passes the review | Enabling ise seeds the durable Specification paths that exist | boundary |
| A recorded impact decision passes the review | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| The check passes on a complete README | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| The check passes on a complete README | Enabling ise seeds the durable Specification paths that exist | boundary |
| The check passes on a complete README | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| Updated impact decision passes the review | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| Updated impact decision passes the review | Enabling ise seeds the durable Specification paths that exist | boundary |
| Updated impact decision passes the review | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A CLI product forwards the product's exit code | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A CLI product forwards the product's exit code | Enabling ise seeds the durable Specification paths that exist | boundary |
| A CLI product forwards the product's exit code | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A legacy review record without a kind keeps its existing gate result | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A legacy review record without a kind keeps its existing gate result | Enabling ise seeds the durable Specification paths that exist | boundary |
| A legacy review record without a kind keeps its existing gate result | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| An independent review by a different context is accepted | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| An independent review by a different context is accepted | Enabling ise seeds the durable Specification paths that exist | boundary |
| An independent review by a different context is accepted | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A recorded self-review is accepted | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A recorded self-review is accepted | Enabling ise seeds the durable Specification paths that exist | boundary |
| A recorded self-review is accepted | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| Integrity hook passes on edited arc42 chapter | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| Integrity hook passes on edited arc42 chapter | Enabling ise seeds the durable Specification paths that exist | boundary |
| Integrity hook passes on edited arc42 chapter | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| Integrity hook passes when arc42 is disabled | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| Integrity hook passes when arc42 is disabled | Enabling ise seeds the durable Specification paths that exist | boundary |
| Integrity hook passes when arc42 is disabled | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | Enabling ise seeds the durable Specification paths that exist | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | Enabling ise seeds the durable Specification paths that exist | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| Review passes when a shape match exists only between permanent scenarios | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| Review passes when a shape match exists only between permanent scenarios | Enabling ise seeds the durable Specification paths that exist | boundary |
| Review passes when a shape match exists only between permanent scenarios | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A modified delta matching its merge target in the same capability is allowed | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A modified delta matching its merge target in the same capability is allowed | Enabling ise seeds the durable Specification paths that exist | boundary |
| A modified delta matching its merge target in the same capability is allowed | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A removed delta referencing its target by title is allowed | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A removed delta referencing its target by title is allowed | Enabling ise seeds the durable Specification paths that exist | boundary |
| A removed delta referencing its target by title is allowed | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| The default scope excludes the archive tree | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| The default scope excludes the archive tree | Enabling ise seeds the durable Specification paths that exist | boundary |
| The default scope excludes the archive tree | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| givn check with known artifact proceeds to run hooks | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| givn check with known artifact proceeds to run hooks | Enabling ise seeds the durable Specification paths that exist | boundary |
| givn check with known artifact proceeds to run hooks | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A change that declares no visual interface is exempt | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A change that declares no visual interface is exempt | Enabling ise seeds the durable Specification paths that exist | boundary |
| A change that declares no visual interface is exempt | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A change that declares the interface none passes with a reasoned none | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A change that declares the interface none passes with a reasoned none | Enabling ise seeds the durable Specification paths that exist | boundary |
| A change that declares the interface none passes with a reasoned none | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A change without a visual contract is exempt from the visual gate | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A change without a visual contract is exempt from the visual gate | Enabling ise seeds the durable Specification paths that exist | boundary |
| A change without a visual contract is exempt from the visual gate | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A change without a visual interface passes review with a reasoned none | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A change without a visual interface passes review with a reasoned none | Enabling ise seeds the durable Specification paths that exist | boundary |
| A change without a visual interface passes review with a reasoned none | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A deferral with an operator decision passes review | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A deferral with an operator decision passes review | Enabling ise seeds the durable Specification paths that exist | boundary |
| A deferral with an operator decision passes review | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A machine-only CLI records not applicable and passes review | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A machine-only CLI records not applicable and passes review | Enabling ise seeds the durable Specification paths that exist | boundary |
| A machine-only CLI records not applicable and passes review | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A terminal change passes review with a transcript | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A terminal change passes review with a transcript | Enabling ise seeds the durable Specification paths that exist | boundary |
| A terminal change passes review with a transcript | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A visual change with a confirmed persona disposition passes review | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A visual change with a confirmed persona disposition passes review | Enabling ise seeds the durable Specification paths that exist | boundary |
| A visual change with a confirmed persona disposition passes review | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A visual change with complete evidence passes review | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A visual change with complete evidence passes review | Enabling ise seeds the durable Specification paths that exist | boundary |
| A visual change with complete evidence passes review | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |
| A web contract with complete state evidence passes review | Enabling ise seeds neither an absent path nor a generated or historical path | boundary |
| A web contract with complete state evidence passes review | Enabling ise seeds the durable Specification paths that exist | boundary |
| A web contract with complete state evidence passes review | Enabling ise writes the setting and scaffolds the Ise configuration | boundary |

Each pair is `boundary`: the permanent scenario exercises an unrelated linter, gate, README, or addon behavior, while the delta scenario asserts the Ise configuration seed. The shared step shape is generic Given/Then text; no assertion, precondition, or observable state coincides.


## Split-or-keep

| Long scenario | Decision | Reason |
|---|---|---|
| Enabling ise writes the setting and scaffolds the Ise configuration | keep | The scenario asserts one scaffold result: the key and guidance shape plus the exact six-path seed and the empty `e2e:`/`source:` lists. Splitting would separate assertions on the same written file. |
| Enabling ise seeds the durable Specification paths that exist | keep | The scenario asserts one rule: the exact ordered seed list. Splitting per path would fragment the exact-list requirement and weaken the count assertion. |
| Enabling ise seeds neither an absent path nor a generated or historical path | keep | The scenario asserts one exclusion rule across absent, generated, and historical paths. Splitting per path would fragment the rule. |
| An upgrade writes and stages the Ise configuration when ise is effective and it is absent | keep | The scenario asserts one managed-upgrade result: the staged revision and the seeded configuration content. Splitting would separate the revision evidence from the content it carries. |

## README impact decision

README-IMPACT: none

The README names the Ise addon and links the guide, but states no scaffold content, `keep:` rule, command, or flag that this change falsifies. The durable detail lives in `docs/ise.md`, `docs/reference.md`, and the glossary, which were updated.

## Sign-off

- [x] Implementation evidence check clean: 0 empty step bodies, both scenario commits carry production code, the promised module exists, and the strict-mode proof is recorded.
- [x] Scenario execution evidence is recorded in the change verification receipt; both test levels are accounted for (`non_e2e` 4 passed, `e2e` not applicable), and the full non-e2e and e2e suites passed.
- [x] Every coverage gap is classified under the three buckets: no dead code, no missing test coverage, no hard-to-test gap.
- [x] No `@wip` tags remain; the delta spec contains no implementation-layer detail.
- [x] Canonical E2E policy: both touched actions keep their existing single `@e2e` scenario; the new scenarios are regular variants.
- [x] The exact `verify.e2e_command` file was read (`./run-tests.sh --e2e` to the `e2e/` package), and no parallel `@e2e` implementation exists.
- [x] Design match: commands, file layout, and framework choices match design.md; no adjustment was needed.
- [x] Interaction coverage maps both inventory entries to a matrix row and an existing `@e2e` scenario.
- [x] Local run command `cargo run -- addons enable ise` starts a temporary CLI project; no service, database, or digital twin is involved.
- [x] No finding is excused outside the three buckets.

REVIEW: PASS
