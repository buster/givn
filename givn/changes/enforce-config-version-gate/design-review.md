# Design Review: enforce-config-version-gate

Review kind: self-review
Author: maki (deepseek/deepseek-flash)
Reviewer context: maki (deepseek/deepseek-flash)

## Design review log

| # | Branch | Finding / question | Outcome |
|---|---|---|---|
| 1 | Scope | Does the plan cover the proposal's older, newer, missing, and unparseable configuration outcomes, the upgrade-only exception, read-only refusal, global commands, and a matching-version pass without adding automatic upgrade or downgrade behavior? | Closed: no change. The gate and delta scenarios cover each proposal decision; automatic upgrade and marker lowering are excluded. |
| 2 | Tech choices | Is a single new `src/config/version.rs` module with the existing Rust stack the simplest fit? | Closed: no change. KISS precedence applies: one external dependency, simple comparison rules, no new dependency, and no Component interface or adapter. |
| 3 | Missing scenarios | Are all boundary cases covered, including `givn init` on an existing older configuration and an unreadable configuration path? | Closed: added the `Initialization refuses an existing older configuration` scenario and the unreadable-path unit case; the refusal scenarios also assert no file, revision, or development-record change. |
| 4 | Testability | Are strict mode, the not-implemented stub pattern, concrete Then assertions, and a single-scenario command named? | Closed: no change. `fail_on_skipped()` is named for both runners, step bodies are concrete, `@wip` tags are removed in the implementation batch, and the single-scenario command is recorded. |
| 5 | Two-test-level runner coverage | Do both runner commands execute the retained component corpus and delta? | Closed: no change. `./run-tests.sh --non-e2e` executes `givn/specs/**` plus delta through `tests/features_runner.rs`; `./run-tests.sh --e2e` drives the standalone package. |
| 6 | E2E fidelity | Is the new `@e2e` scenario driven through the real CLI with one action and no duplicate coverage? | Closed: no change. `e2e_runner` spawns the built binary with `givn status` in an older-config fixture; the other outcomes are regular variants of the same action. |
| 7 | Interaction Coverage | Does every normalized inventory entry have a matrix row? | Closed: no change. The new `apply-a-managed-upgrade` action row maps to the e2e refusal scenario; all five existing inventory rows remain mapped. |
| 8 | Risk | What is the most likely implementation failure? | Closed: existing fixture leakage. Many permanent scenarios set an old `givn_config_version` and then run non-upgrade commands, including visual-migration archive/lint fixtures and config-shape fixtures for `skills sync` and `addons`. The design now requires an old-marker fixture audit: fixtures that model post-upgrade state record the installed version while keeping `visual-migration.yaml` source version `1.0.0`, and upgrade scenarios keep old markers. |
| 9 | Use-case and Persona context | Do the use case, capability ownership, typed relationships, and confirmed Personas hold? | Closed: no change. `upgrade-a-project` owns the gate extension; `developer--primary-user` and `givn-maintainer--owner` are existing confirmed Personas. |
| 10 | Decision ledger | Does every proposal question D1-D5 resolve in the design ledger? | Closed: all D1-D5 are recorded with their realization; none is carried or unresolved. |
| 11 | Component interfaces and Components | Does the single-file design pass the KISS precedence test? | Closed: no change. One external dependency (configuration file) and simple rules; no external service or complex business rules, so no Component interface is declared and the consumers call the helper directly. |
| 12 | Decision timing | Are any foundational questions carried or speculative abstractions built? | Closed: no change. No carried questions and no speculative abstraction. |
| 13 | Ise rebuild decision | Does the change maintain `source:` and avoid an unrecorded rebuild? | Closed: no change. `src/**` and `tests/**` already cover the new code; `e2e/**` is retained; `default_rebuild: false` and no rebuild axes are recorded. |
| 14 | Visual design contract | Does the change record `Visual change: none` with a reason? | Closed: no change. CLI text and exit behavior only; Persona disposition is recorded without a `PERSONAS:` gate entry. |
| 15 | Deferrals | Are any mandatory checks deferred without an operator decision? | Closed: none. |
| 16 | Persona review | Are relevance and evidence recorded per Persona? | Closed: no change. Developer and maintainer relevance map to the refusal, newer-config, and upgrade scenarios. |
| 17 | Interface classification | Does the opposite classification change the result? | Closed: no change. The interface is CLI, not a rendered web/tui screen. |
| 18 | ADR qualification | Is ADR-023 the right existing decision to amend rather than creating a new ADR? | Closed: no change. ADR-023 already owns `givn_config_version` and the managed upgrade boundary; the gate is a refinement, recorded as `AMEND_ADR`. |
| 19 | Architecture documentation (arc42) | Does the 12-row assessment match the affected chapters, and do affected chapters reflect the design? | Closed: all 12 rows carry Yes/No with reasons; chapters 2, 3, 5, 6, 8, 9, 10, 11, and 12 were updated; no ASCII diagrams were introduced. |
| 20 | Ubiquitous language | Are configuration version, marker, and version gate recorded and used consistently? | Closed: terms added to `docs/glossary.md` and `docs/internals-glossary.md`; design and specs use them consistently. |
| 21 | Structural model | Does `docs/domain-model.md` reflect the configuration-version responsibility? | Closed: updated the Project configuration consistency row to name the configuration version and command gating. |

## Design updates applied

- Added `Initialization refuses an existing older configuration` to `specs/upgrade-a-project/apply-a-managed-upgrade.feature`.
- Added the old-marker fixture audit requirement and fixture files to `design.md`.
- Added `docs/reference.md` and `README.md` to the architecture-impact table.
- Recorded the unreadable configuration path unit case and the initialization refusal boundary case.

## Sign-off

DESIGN-REVIEW: PASS
