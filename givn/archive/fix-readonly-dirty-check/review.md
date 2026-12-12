Review kind: self-review
Author: maki (deepseek/deepseek-flash)
Reviewer context: maki (deepseek/deepseek-flash)

# Review: fix-readonly-dirty-check

## Implementation evidence check

- **Empty step bodies:** 0 empty or not-implemented bodies across `tests/steps/clean_replaceable_source_steps.rs`. The `{}` occurrences in that file are format placeholders in existing assertion messages, not step bodies.
- **Scenario commit:** `55a2fb12cf1a` contains `src/git.rs`, `tests/steps/clean_replaceable_source_steps.rs`, `tests/steps/mod.rs`, the delta feature, and the durable documentation. It contains the scenario's production change and regression test; it is not comment-only, tag-only, task-only, or feature-only. The bookkeeping revision `2272f6365668` records the batch hash in `tasks.md`.
- **Promised components:** design.md declares no Component interface and no new module. `src/git.rs` carries the changed `run_git`, `changed_since`, `index_path`, and `run_git_with_index`; the two consumer surfaces remain `Worktree::dirty_entries` and `Worktree::changed_since`.
- **Strict-mode proof:** recorded in `tasks.md` with the probe command and the non-zero result: exit 1, `1 scenario (1 failed)`, `1 step (1 failed)`, `Step doesn't match any function`.
- **E2E tags:** the delta adds no `@e2e` scenario and removes no `@e2e` tag. The capability keeps its permanent `@e2e` smoke test, `Developer cleans the whole replaceable source from the working tree`.
- **Design match:** the implementation matches design.md's files, commands, and framework choices. The temporary-index mechanism for `changed_since` is recorded in design.md as an implementation-time adjustment; it leaves observable behavior, external contracts, and Component interfaces unchanged.
- **`verify.e2e_command`:** `./run-tests.sh --e2e`, which runs the standalone `e2e/` package. No parallel `@e2e` implementation exists for `clean-replaceable-source`; the capability's E2E steps live in `e2e/tests/steps/clean_replaceable_source_e2e_steps.rs`.
- **Test levels:** `verification/tasks-verification.json` records `non_e2e` as 1 passed, 0 failed, 0 skipped, and `e2e` as `not_applicable` with 0 scenarios. The full suites passed: the non-e2e corpus ran 1253 scenarios with 0 failed as a non-root user, and the e2e package ran 122 scenarios with 0 failed.
- **No `@wip` tags remain.**
- **No invented exception language:** no sentence excuses a gap outside the three coverage buckets.

### Interaction coverage

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `clean-replaceable-source`: remove the replaceable source, wholly without a path or for named component paths (both backends, the dry run, and every refusal are variants of this action) | Developer cleans the whole replaceable source from the working tree | CLI | spawn the `givn` binary with `givn ise clean` and read stdout and the fixture working tree; the new scenario drives `givn ise clean --dry-run` and compares `.git/index` bytes |

The new delta scenario is a regular dry-run variant of the same action, so it introduces no new inventory entry and no new `@e2e` scenario.

## Ise rebuild decision

This change does not rebuild. It records no `Ise rebuild decision`, no rebuild axis, and no `Rebuild execution` value.

## Architecture conformance

`run_git` and its index-aware variant have one responsibility: start Git with the collision-free query environment. `Worktree::changed_since` owns the revision comparison and the temporary index copy. Its consumers are the backend methods in `src/scm.rs`; no consumer imports Git internals or bypasses the `Worktree` surface. KISS precedence applies: one external dependency, no complex business rules, no Component interface, no adapter, and no composition-root change. The dependency direction remains command to SCM backend to Git helper.

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| The Git clean-state witness is read-only; status uses optional-lock suppression and revision comparison uses a temporary index copy | `docs/arc42/08-crosscutting-concepts.md` section 8.18 | Row 8 Yes: read-only witness, staging locks remain | Overview, Decisions, Architecture Impact | Batch `read-only-witness` | `run_git_command` sets `GIT_OPTIONAL_LOCKS=0`; `changed_since` copies the index and sets `GIT_INDEX_FILE` | Yes |
| No new building block or interface | `docs/arc42/05-building-block-view.md` | Row 5 No: only the Git helper's lock behavior changes | Architecture Impact and Component interfaces subsection deleted | Batch `read-only-witness` | Only `src/git.rs` changes in production; no new module | Yes |
| No qualifying ADR | `docs/arc42/09-architecture-decisions.md` | Row 9 No: reversible implementation choice | Decisions | Batch `read-only-witness` | No ADR file or register change | Yes |
| No new domain term | `docs/glossary.md` | Row 12 No: existing terms cover the change | Data Model Changes | Batch `read-only-witness` | No glossary edit; `index` stays a technical reference term | Yes |

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

The change uses the established terms clean-state witness, working tree, and version-control backend. `index` is a technical Git term documented for users in `docs/reference.md`; it is not added to the domain glossary. The structural model is unchanged because no boundary, aggregate, or relationship changed; `docs/domain-model.md` receives no no-op edit.

## Coverage

Static inspection finds no dead code. The unit test `read_only_queries_do_not_rewrite_the_index` exercises `dirty_entries`, `changed_since` on an unchanged file, and `changed_since` on a content edit, including the temporary-index path and the real-index byte comparison. The delta scenario exercises the user-visible dry run. The archive coverage gate measures the committed candidate and is the authoritative measured report.

## Classification

- Dead code: none.
- Missing test coverage: none. The statistic-only touch, the content edit, the clean dry run, and the index byte comparison are all covered.
- Legitimately hard to test: none.

## Use-case and Persona conformance

The change preserves the goal, primary actor, capabilities, guarantees, and typed relationships of `rebuild-in-working-tree`. The added rule and example state the read-only witness without changing the actor model. None of the use-case scope rejection criteria applies: the goal is one outcome, the Developer is the primary actor, the capability is goal-shaped, and the new rule stays inside the existing `clean-replaceable-source` capability. The relevant confirmed Personas are `developer--primary-user`, `agent--technical-role`, and `givn-maintainer--owner`; none is invented or promoted. No `PERSONAS:` gate applies because the interface is none.

## Visual review

The design declares `Interface: none`. The change introduces no browser-rendered or terminal-rendered screen; the existing clean report text is unchanged. A rendered page is not involved, so the opposite classification (Web UI) does not hold. No screenshot or transcript evidence is required.

VISUAL-REVIEW: NOT APPLICABLE

## Deferrals

None.

## Overlap dispositions

No shape-match finding involves the change. The only advisory is a subset match between two permanent scenarios outside the change; the gate does not treat it as a shape match.

## Split-or-keep

No delta scenario exceeds the long-scenario threshold; the new scenario has 7 steps.

## README impact decision

README-IMPACT: none

The change does not alter a top-level command, flag, configuration key, or consumer-observed output. The durable behavior note belongs in `docs/reference.md` and the arc42 crosscutting chapter, which were updated.

## Sign-off

- [x] Implementation evidence check clean: 0 empty step bodies, the batch commit carries production code and the regression test, no Component interface was promised, and the strict-mode proof is recorded.
- [x] Scenario execution evidence is recorded in the change verification receipt; `non_e2e` is 1 passed and `e2e` is not applicable, and the full non-e2e and e2e suites passed.
- [x] Every coverage gap is classified under the three buckets: no dead code, no missing test coverage, no hard-to-test gap.
- [x] No `@wip` tags remain; the delta spec contains no implementation-layer detail.
- [x] Canonical E2E policy: the touched action keeps its single permanent `@e2e` scenario; the new scenario is a regular variant.
- [x] The exact `verify.e2e_command` file was read (`./run-tests.sh --e2e` to the `e2e/` package), and no parallel `@e2e` implementation exists.
- [x] Design match: commands, file layout, and framework choices match design.md; the temporary-index adjustment is recorded there.
- [x] Interaction coverage maps the inventory entry to a matrix row, the existing `@e2e` scenario, and CLI step definitions.
- [x] Local run command `cargo run -- instructions` starts the CLI without a service, database, or digital twin.
- [x] No finding is excused outside the three buckets.

REVIEW: PASS
