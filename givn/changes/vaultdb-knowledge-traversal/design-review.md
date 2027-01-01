Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

# Design Review: vaultdb-knowledge-traversal

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Does the spec contain exactly what the proposal asked for, nothing extra, nothing missing? | Closed: the delta covers the three proposed invariants (body-link isolation, aliased and section-anchored relation links, the multi-hop `Subdomain` to `AcceptanceCriterion` chain). The 14-type table, the refusals, the trace text, and the JSON object are already pinned by the permanent corpus and stay unchanged. Vault content, `givn knowledge check`, other record types, and other selectors stay out as proposed. |
| 2 | Tech choices | Is linking `vaultdb-core` the right fit, and is there a simpler alternative? | Closed: the three options are the mirrored parser (rejected: R-187 drift), a `vaultdb` subprocess (rejected: external binary and a process boundary for a local read), and the linked library (chosen). The library reads the same vault format the addon already owns, and the relation-only projection keeps the engine's full-content link extraction from widening a trace. |
| 3 | Missing scenarios | Are observable behaviours implied by the proposal absent from the spec? | Closed: the proposal lists relation-only resolution, wikilink forms, multi-hop chains, the unchanged 14-type resolution, the refusals, and the unchanged outputs. The three delta scenarios pin the first three; the remaining items are pinned by the permanent corpus (`A knowledge record resolves to its linked acceptance criteria` outline, the four refusal scenarios, and the trace and JSON report scenarios) and by the classic unit tests for the read-error path. |
| 4 | External contracts and test doubles | Are authoritative contract sources named and are the doubles schema-faithful? | Closed: `design.md` names `vaultdb-core 1.6.1` (locked in `Cargo.lock`), `assets/addons/knowledge/vaultdb-schema.yaml`, and `knowledge/CONVENTIONS.md`, lists every record field read, and fixes the fixture records in `tests/steps/scenario_coverage_steps.rs`. Boundary cases cover wrong identity, malformed frontmatter, empty relation, body-only link, aliased and section-anchored link, multi-hop chain, and disabled addon. |
| 5 | Testability | Can every scenario fail in RED with concrete assertions, and are strict mode, the not-implemented stub, and the single-scenario command named? | Closed: every Then asserts exit status, an exact `Knowledge trace:` substring, or a selected-scenario line. Strict mode is `.fail_on_skipped()` in `tests/features_runner.rs`; the RED stub is `unimplemented!("TODO")`; the single-scenario command is `cargo test --test features_runner -- --name "<title>"`. |
| 6 | Test-suite shape | Does the plan support Outlines with Examples, Background, data tables, shared steps, and strict failure; are classic unit tests bounded? | Closed: the delta uses one Scenario Outline with an Examples table for the two aliased and section-anchored rows and two plain scenarios; no new step phrase is invented and no step definition is copied. Classic unit tests stay limited to five named paths that Cucumber cannot reasonably reach, each named with its reason in `design.md`. |
| 7 | Two-test-level runner coverage | Do both runners execute the retained component corpus and the delta? | Closed: `./run-tests.sh --non-e2e` runs `tests/features_runner.rs` over `givn/specs/**` plus the change delta selected by `GIVN_FEATURES`; `./run-tests.sh --e2e` runs the standalone `e2e` package over the same corpus through `GIVN_BIN`. The permanent knowledge outline is the corpus proof that the library swap is behaviour preserving. |
| 8 | E2E fidelity | Are interface type, real driver, interaction scope, and primary assertions applied without redefinition? | Closed: the capability is CLI; the existing `@e2e` scenario runs the compiled `givn` binary in a temporary project and asserts exit status and report stdout. No browser driver applies because no HTML, CSS, or JavaScript screen renders. This change adds no `@e2e` scenario. |
| 9 | Interaction Coverage | Does every inventory entry of the touched use-case document appear in the matrix? | Closed: the single `measure-scenario-coverage` inventory entry appears in the matrix with the existing `@e2e` scenario title, the CLI interface, and the compiled-binary driving mechanism. No browser, HTTP API, library SDK, or message bus row exists. |
| 10 | Risk | What is the single most likely way this plan fails during implementation? | The library's `LinkGraph` extracts wikilinks from full record content and keys nodes by filename stem, so a direct `LinkGraph::build` (or `Vault::link_graph(GraphScope::All)`) over the loaded records would let an acceptance criterion's body mention of `ST-001` add `AC-004` to the trace, and a merged stem would mix two records. Mitigation: relation-only projections feed the graph, the typed edge check resolves against record IDs, and the delta fixture holds an acceptance criterion and a story whose bodies mention `ST-001` while their relation fields do not. |
| 11 | Use-case and Persona context | Are use-case identity, contract, capability ownership, typed relationships, and Persona coverage consistent? | Closed: the delta use case `measure-scenario-coverage` owns the capability; Includes and Extends stay `none`; the proposal records no confirmed Persona IDs for this CLI contract, and `Interface: cli` requires no `PERSONAS:` marker. The stakeholder lenses are review lenses only. |
| 12 | Decision ledger | Does every proposal question ID resolve or carry an explicit owner? | Closed: the proposal records no open questions (`D<n>`). The design records D1 through D6 with realization sites; no decision is carried, and no `Ise rebuild decision` is recorded because this change does not rebuild. |
| 13 | Component interfaces and Components | Does each touched consumer use case have one consumer-shaped Component interface and one implementing Component? | Closed: `ScenarioCoverage` still serves `measure-scenario-coverage` with one implementation in `src/coverage/`; `coverage::knowledge` stays an internal helper and `vaultdb-core` is a library inside that helper. No consumer imports knowledge implementation details. |
| 14 | Decision timing | Is any foundational question carried or speculative abstraction built? | Closed: no question is carried. The design describes one projection step and one typed check; no general graph API, cache, or query layer is added. |
| 15 | Ise rebuild decision | Does the change record a rebuild decision when it rebuilds? | Closed: `guidance.default_rebuild` is false and the change does not rebuild. No `Ise rebuild decision`, rebuild axis, or `Rebuild execution` value is recorded. |
| 16 | Source boundary | Is `source:` current and are `keep:` and `e2e:` intact? | Closed: source edits live under the existing `source:` (`src/**`, `tests/**`) entries; `Cargo.toml`, `Cargo.lock`, and `docs/arc42/**` are existing `keep:` entries, with chapter 02 carrying its own `keep:` entry. No `keep:`, `e2e:`, or `source:` entry changes and `givn/ise.yaml` is untouched. |
| 17 | Visual design contract | Does the change introduce or visibly change a screen? | Closed: the frozen declaration includes `web`, so the declared form applies. `design.md` records `- Interface: cli` with no `Screens:`, matching the unchanged CLI text and JSON output. No browser or terminal screen changes; `docs/design/**` stays in `keep:`. |
| 18 | Deferrals and Persona review | Are mandatory checks deferred or is a Persona review missing? | Closed: no mandatory check is deferred, so no operator decision is needed. `Interface: cli` requires no `PERSONAS:` marker; the persona disposition records three review lenses with evidence and no confirmed Persona exists to review. |
| 19 | Interface classification | Does the opposite interface classification hold? | Closed: no screen renders HTML, CSS, or JavaScript in a browser; the product surface is CLI text and JSON. `Interface: cli` is correct and is one of the frozen declared interfaces (`cli`, `web`). |
| 20 | ADR qualification | Does the change qualify for an ADR action? | Closed: recorded once in `arc42.md` as `NEW_ADR` targeting `docs/arc42/adr/ADR-084-vaultdb-core-knowledge-graph.md`. ADR-083 owns the vault contract and ADR-069 the feature-free binary; neither covers how Givn reads the vault in process for coverage. |
| 21 | Architecture documentation (arc42) | Does the 12-row assessment hold and are affected chapters updated? | Closed: `arc42.md` has all 12 rows with explicit Yes/No and reasons. Chapters 01, 02, 03, 04, 05, 06, 08, 10, and 11 were updated and ADR-084 was added to the chapter 9 register; chapters 07 and 12 stay unchanged with reasons. No ASCII art was added; chapter 6 keeps a Mermaid flowchart and `design.md` adds a Mermaid component diagram. |
| 22 | Ubiquitous language | Are the design terms consistent and recorded in the authoritative glossary? | Closed: the change uses the existing `Knowledge selector`, `Knowledge trace`, and `Scenario coverage` terms; no new user-facing vocabulary appears, so `docs/glossary.md` and `docs/internals-glossary.md` stay unchanged. The vault engine is named by its locked crate in design and chapters, which the glossary does not own. |
| 23 | Structural model | Does the change alter domain-model boundaries or relationships? | Closed: no aggregate, bounded context, context relationship, or vault schema changes; the relation table is unchanged and no record is added to the demo vault. `docs/domain-model.md` needs no change. |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Current resolver | `src/coverage/knowledge.rs:271-290` walks markdown, `:293-313` parses frontmatter, `:319-340` extracts wikilinks, `:344-375` resolves targets by filename stem; `:146-179` is `resolve`, `:187-269` the canonical per-type table. |
| Library entry point | `vaultdb-core-1.6.1/src/vault.rs:46` `Vault::with_root(root: PathBuf)` does not validate the path, so the existing `knowledge vault not found` check stays before the load. |
| Record loading | `vaultdb-core-1.6.1/src/vault.rs:168-206` `load_records_with_content` returns `LoadResult { records, parse_errors }`; files with invalid YAML land in `parse_errors` (`error.rs:9-13` `ParseError { file, message }`) and files without frontmatter become records with `raw_content` set and empty `fields`. |
| Unclosed frontmatter | `vaultdb-core-1.6.1/src/frontmatter.rs:14-79` `extract_frontmatter` returns `None` when the `---` block is never closed, so the file becomes a field-less record instead of a parse error; the resolver therefore refuses a record whose `fields` are empty while its content opens with `---`, preserving the `malformed_frontmatter_names_the_record_file` unit test. |
| Hidden directories | `vaultdb-core-1.6.1/src/vault.rs:78-111` `list_files(recursive = true)` walks with `walkdir` and skips entries whose name starts with `.` (depth 0 excepted), matching `collect_markdown`'s hidden-directory rule. |
| Link extraction | `vaultdb-core-1.6.1/src/links.rs:39-74` strips fenced and inline code, then matches `[[target]]`, `[[target|alias]]`, and `[[target#section]]`; `record_links` (`:95-100`) runs it over the whole file content, frontmatter included, and `LinkGraph::build_with_root` (`:127-167`) keys nodes by `record.virtual_name()` (filename stem) and resolves path-qualified targets by their last segment. |
| Unsafe shortcut | `vaultdb-core-1.6.1/src/vault.rs:242-264` `link_graph(GraphScope::All)` loads full content, so body mentions would create edges; the design therefore calls `LinkGraph::build_with_root` over relation-only record copies. |
| Traversal | `vaultdb-core-1.6.1/src/links.rs:229-270` `traverse(start, max_depth, direction)` is a BFS that includes the start node at depth 0; `:201-214` expose `outgoing_links` and `incoming_links` keyed by node name. |
| Fixture vault | `tests/steps/scenario_coverage_steps.rs:198-345` holds `KNOWLEDGE_VAULT` with 21 records; `:484-506` writes the corpus and the vault for `a knowledge coverage corpus`. New records must not link any record the permanent outline rows query. |
| Corpus features | `tests/steps/scenario_coverage_steps.rs:164-193` defines `KNOWLEDGE_BOOKING_FEATURE`, `KNOWLEDGE_REBOOKING_FEATURE`, and `KNOWLEDGE_CART_FEATURE`; the new `features/followup.feature` entries are additive and do not change any existing include or exclude assertion. |
| Dependency availability | `vaultdb-core 1.6.1` and its transitives (`csv`, `fs2`, `pest`, `pest_derive`, `regex`, `serde_yaml 0.9`, `tracing`, `url`, `walkdir`) are present in the local cargo registry cache; `deny.toml` allows MIT and sets `multiple-versions = "warn"`. |
| Addon gate | `src/coverage/knowledge.rs:151-156` keeps the `knowledge addon is disabled` refusal before any `knowledge/` access. |

## Open questions

None. No branch required user input; every question was answered by the existing codebase, the library source, and the proposal contract.

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `measure-scenario-coverage` owns the same capability; the delta adds the three traversal invariants to the knowledge selector of the same contract. | Closed |
| Typed Includes / Extends relationships | Both remain `none`; no include or extend edge is invented. | Closed |
| Confirmed Persona coverage | The proposal records no confirmed Personas for the CLI interface contract; `Interface: cli` requires no `PERSONAS:` marker. | Closed |
| Actor and Persona distinction | The actor is `Developer`; the review lenses use stakeholder roles, not Gherkin actors. | Closed |

### Persona review

| Persona | Relevance | Evidence |
|---|---|---|
| Developer | Selects a knowledge record and reads the trace and touched files. | D2, D4; the three delta scenarios. |
| Agent | Relies on exact refusal diagnostics and on traces that name only relation-linked acceptance criteria. | D2, D3, D5; body-link isolation scenario and existing refusal scenarios. |
| Givn maintainer | Maintains the resolver, the fixture vault, and the new dependency. | D1, D3, D6; unit tests and fixture records. |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 01 introduction-and-goals | `docs/arc42/01-introduction-and-goals.md` | Yes: the Scenario coverage row names the resolution through relation fields. | None |
| 02 architecture-constraints | `docs/arc42/02-architecture-constraints.md` | Yes: TC-62 carries the relation-only rule and TC-63 the `vaultdb-core` boundary. | None |
| 03 context-and-scope | `docs/arc42/03-context-and-scope.md` | Yes: the coverage scope bullet names the vault link graph and declared relation fields. | None |
| 04 solution-strategy | `docs/arc42/04-solution-strategy.md` | Yes: the coverage paragraph names the `vaultdb-core` link graph over relation-only projections. | None |
| 05 building-block-view | `docs/arc42/05-building-block-view.md` | Yes: §5.5 lists `vaultdb-core` and the coverage row names the graph and ADR-084. | None |
| 06 runtime-view | `docs/arc42/06-runtime-view.md` | Yes: §6.27 flowchart node and Knowledge resolution row match the design. | None |
| 08 crosscutting-concepts | `docs/arc42/08-crosscutting-concepts.md` | Yes: §8.9 carries the library load, the relation-only graph, and the typed hop check. | None |
| 09 architecture-decisions | `docs/arc42/adr/README.md`, `docs/arc42/adr/ADR-084-vaultdb-core-knowledge-graph.md` | Yes: ADR-084 is registered with status accepted and the register count is 34. | None |
| 10 quality-requirements | `docs/arc42/10-quality-requirements.md` | Yes: QC-24 covers the traversal invariants. | None |
| 11 risks-and-technical-debt | `docs/arc42/11-risks-and-technical-debt.md` | Yes: R-187 is narrowed to the two YAML parsers and R-188 covers the full-content link extraction. | None |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches `design.md`, not placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked "No"; chapters 07 and 12 record reasons and need no confirmation.
- [x] Every qualified ADR candidate in `design.md` has its recorded route in `arc42.md`; the route is `NEW_ADR` to `docs/arc42/adr/ADR-084-vaultdb-core-knowledge-graph.md` and the chapter 9 register carries it.
- [x] Every actionable, unresolved downside of a decision is reflected in chapter 11 (R-187, R-188).
- [x] No ASCII art diagrams were added; the chapter 6 flowchart and the new `design.md` diagram are Mermaid.
- [x] The repository already establishes all twelve chapters; this change verifies only its affected chapters and the two unchanged chapters with recorded reasons.

## Design updates

Edits applied as a result of this review:

| Artifact | Change summary |
|---|---|
| `givn/changes/vaultdb-knowledge-traversal/design.md` | Recorded the unclosed-frontmatter handling that `VaultdbError::NoFrontmatter` requires, the reason `Vault::link_graph(GraphScope::All)` is not used, the envelope depth of 5 with the `Change` special case, and the fixture records that keep the permanent outline rows unchanged. |
| `givn/changes/vaultdb-knowledge-traversal/arc42.md`, `docs/arc42/01`, `02`, `03`, `04`, `05`, `06`, `08`, `10`, `11`, `docs/arc42/adr/README.md`, `docs/arc42/adr/ADR-084-vaultdb-core-knowledge-graph.md` | Recorded the full 12-row assessment, updated the affected chapters, and added the ADR. |

## Small technical adjustments after sign-off

A small technical detail adjustment during implementation (a renamed internal
helper, an equivalent library call) that leaves observable behavior, external
contracts, and component interfaces unchanged is recorded directly in
`design.md` and checked by the final review; it does not un-gate design-review.
A substantive plan change requires design-review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner (the proposal has none; D1 through D6 are decided).
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified (none were missing; the delta spec stays unchanged).
- [x] `givn lint --change vaultdb-knowledge-traversal` exits 0 (advisory findings only, no parse errors).
- [x] Architecture documentation (arc42) check completed above.

**DESIGN-REVIEW: PASS**
