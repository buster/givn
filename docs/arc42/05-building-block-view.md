# 5. Building Block View

## 5.1 Level 0: System

`givn` is one Rust CLI crate. It reads embedded defaults and project
configuration, changes lifecycle artifacts, invokes configured commands at gate
points, generates skills for selected agent targets, and produces
specification, archive, record, and advisory structure evidence.

## 5.2 Level 1: Layers

```mermaid
flowchart TB
    subgraph CLI[CLI]
        MAIN[main, lib]
        SCAFFOLD[init, new, eject, upgrade]
        GATES[check, archive, status, commit]
        KOKOMO["kokomo::check"]
        KOKOMO_FLOW["kokomo::flow"]
        RUNNERS[ise, run, readme, test_result]
        REPORTS[history, timeline, outline]
        GUIDE[instructions, skills, addons]
        COVERAGE[cli::coverage, coverage]
    end
    subgraph LIFE[Lifecycle and State]
        STATE[state, change lock]
        CONFIG[manifest, overlay, cascade, extensions, render, version, ise]
    end
    subgraph SPEC[Specification and Gherkin]
        GHERKIN[parse, content, delta, merge, usecase_md, interaction]
        SPECS[corpus, projection, merge_plan, owner, route, tree]
        OVERLAP[fingerprint, analysis, disposition]
    end
    subgraph PROOF[SCM, Proof, Ise]
        SCM[backend interface, branch operations, git, fossil]
        PROOFS[proof, hooks, integrity_hook, review_context]
        ISE[ise, scaffold, enforcement, rebuild decision, spec_paths]
        CLEAN[clean_trunk branch policy]
    end
    subgraph CONTRACT[Visual contract]
        VISUAL[config::user_interfaces, config::visual_approval and visual: tokens, screens, contract, reference_steps, approval, review, diff, rebuild, archive, retention]
    end
    subgraph OUT[Reporting and Addons]
        RECORD[history, timeline, outline, analyzer adapters]
        SKILLS[render, targets, rules]
    end
    subgraph ASSETS[Embedded Assets]
        EMBEDDED[instructions, skills, templates, hooks]
    end
    GATES --> KOKOMO
    GATES --> KOKOMO_FLOW
    GUIDE --> KOKOMO_FLOW
    CLI --> LIFE
    CLI --> SPEC
    CLI --> PROOF
    CLI --> CONTRACT
    CLI --> OUT
    LIFE --> SPEC
    PROOF --> SPEC
    OUT --> SPEC
    ASSETS --> CLI
```

## 5.3 Module Responsibilities

| Module | Responsibility | Chapter |
|---|---|---|
| `main.rs`, `lib.rs` | Parse commands, enforce the configuration version gate, dispatch, install the recorder, map results to exit. | [6](06-runtime-view.md), [6.25](06-runtime-view.md#625-command-version-gate) |
| `cli::init`, `cli::new`, `cli::eject` | Scaffold the project, create changes (including the clean-trunk branch guard and the knowledge-mode vault gate), materialize embedded facets. | [6.1](06-runtime-view.md#61-givn-init) |
| `cli::upgrade`, `cli::migration`, `cli::visual_migration` | Refresh the managed scaffold; resolve release-owned migration routes; prepare the normal visual migration change below 1.1.0. | [7.5](07-deployment-view.md#75-upgrade) |
| `cli::addons`, `config::addons`, `config::lock` | Registry, declared defaults, materialization report, per-change lock. | [8.11](08-crosscutting-concepts.md#811-addons-and-the-arc42-documentation-artifact) |
| `cli::instructions` | Resolve artifact, policy, and stack instructions through the cascade; serve the enforced rebuild section and the `implement` alias. | [8.3b](08-crosscutting-concepts.md#83b-machine-readable-instruction-contract) |
| `cli::skills`, `skills::render`, `skills::targets`, `skills::rules` | Render skills and integrations, merge `AGENTS.md` fences, write ignore state. | [8.7](08-crosscutting-concepts.md#87-skill-and-agent-file-generation) |
| `cli::agents_block`, `cli::project_hint`, `cli::attribution` | Maintain one fenced block, insert the project block below the leading heading on first insertion, refresh it in place, and write optional attribution. | [8.7](08-crosscutting-concepts.md#87-skill-and-agent-file-generation) |
| `cli::lint` | Static Gherkin, overlap, seed, persona, Ise, and declared visual contract findings; runs no tests. | [6.4](06-runtime-view.md#64-givn-lint) |
| `cli::check` | Mandatory design, task, and review checks, including the rebuild-decision and declared visual gates; writes the change receipt. | [6.6](06-runtime-view.md#66-givn-check) |
| `kokomo::check` (`src/kokomo/check.rs`) | Shared Kokomo/Givn knowledge vault validation: embedded schema, collection membership, ownership, canonical relation direction, planning fields, Story body and planning rules, hard gates, and Givn boundary; renders `givn kokomo check`. | [8.32](08-crosscutting-concepts.md#832-the-shared-knowledge-vault-contract) |
| `kokomo::flow` (`src/kokomo/flow.rs`) | Read-only discovery-state derivation from the vault: steps 3 through 8, next step, next story, ready stories, open questions, open feedback, and draft records; renders `givn kokomo status`. | [8.32](08-crosscutting-concepts.md#832-the-shared-knowledge-vault-contract), [6.26](06-runtime-view.md#626-knowledge-mode-discovery-flow) |
| `kokomo::vault` (`src/kokomo/vault.rs`) | Scaffolds and refreshes the `knowledge/` collections, the vault contract documents, and the embedded `kokomo/` suite. | [8.32](08-crosscutting-concepts.md#832-the-shared-knowledge-vault-contract) |
| `cli::archive`, `cli::status`, `cli::test_result` | Archive stages (including the clean-trunk branch guard), visual promotion and removal, state rendering, four-count runner result. | [6.7](06-runtime-view.md#67-givn-archive---change-id) |
| `cli::run`, `cli::run_block`, `cli::readme` | Run declaration validation and execution; README scaffold and check. | [8.16](08-crosscutting-concepts.md#816-the-run-declaration-and-givn-run) |
| `cli::ise`, `ise`, `ise::scaffold`, `ise::enforcement`, `ise::adopt` | Working-tree clean and check; Ise configuration scaffold seed; rebuild decision resolution and the enforced decision/evidence gate; one targeted evidence entry per successful command. | [8.29](08-crosscutting-concepts.md#829-the-working-tree-rebuild-and-the-frozen-specification) |
| `cli::history`, `cli::timeline`, `history` | Record schema, intake, local store, one self-contained report. | [8.25](08-crosscutting-concepts.md#825-the-development-record-and-the-development-report) |
| `cli::outline`, `outline`, `outline::resolve`, `outline::analyzer` | Discovery, neutral analysis, call trees, metric hints, output. | [8.26](08-crosscutting-concepts.md#826-the-outline-report-and-the-source-analysis-boundary) |
| `config::version` | Read the active configuration version marker, compare release versions, and enforce the command-entry version gate. | [6.25](06-runtime-view.md#625-command-version-gate), [8.10](08-crosscutting-concepts.md#810-configuration-versioning-and-command-files) |
| `config::manifest`, `config::overlay`, `config::cascade`, `config::extensions`, `config::render`, `config::ise`, `config::user_interfaces`, `config::visual_approval` | Schemas, overlay, cascade, extensions, scaffold, strict Ise loader, the strict `user-interfaces` declaration and lock lookup, and the strict `visual-approval` policy and lock lookup. | [8.1](08-crosscutting-concepts.md#81-the-cascade-engine-override-files), [8.2](08-crosscutting-concepts.md#82-manifest-and-overlaypatch), [8.17](08-crosscutting-concepts.md#817-visual-review-discipline) |
| `cli::visual` | CLI adapter for `givn visual request\|approve\|reject`; enforces the `tty` interactive-terminal channel check. | [6.23](06-runtime-view.md#623-declared-visual-interface-contract), [8.17](08-crosscutting-concepts.md#817-visual-review-discipline) |
| `visual` (`tokens`, `screens`, `contract`, `reference_steps`, `approval`, `review`, `diff`, `rebuild`, `archive`, `retention`, `migration`, `paths`, `image`) | Durable visual contract validation, change contract, reference-step scan, TUI cell-to-pixel capture resolution, approval request/receipt/digest, evidence gate, embed-aware diff report, rebuild comparison, archive promotion, retention check, visual migration metadata/change detection, and internal path and image helpers. | [8.17](08-crosscutting-concepts.md#817-visual-review-discipline) |
| `gherkin::parse`, `gherkin::content`, `gherkin::delta`, `gherkin::merge` | Parse features, encode executable content, interpret deltas, merge. | [8.3](08-crosscutting-concepts.md#83-the-gherkin-delta-model) |
| `cli::coverage`, `coverage` | Scenario selection (paths, tag expression, title substring, knowledge records resolved to `@AC-*` tags through `coverage::knowledge`, which reads the vault through `vaultdb-core` and builds its link graph over relation-only record projections, level detection), temporary filtered feature corpus, temporary coverage command execution, and text/JSON knowledge-trace and touched-file report. | [6.27](06-runtime-view.md#627-givn-coverage), [8.9](08-crosscutting-concepts.md#89-coverage-gate), ADR-084 |
| `cobertura` | Cobertura XML parsing and validation, per-file line hit retention, touched-file counts and compact line ranges, and report rendering. | [8.9](08-crosscutting-concepts.md#89-coverage-gate), [6.27](06-runtime-view.md#627-givn-coverage) |
| `gherkin::usecase_md`, `gherkin::interaction` | Parse use cases and fragments; check interaction inventories. | [8.21](08-crosscutting-concepts.md#821-use-case-model-discipline) |
| `spec::merge_plan`, `spec::corpus`, `spec::projection` | One merge-text path, in-memory corpus, pre-acceptance projection. | [8.3c](08-crosscutting-concepts.md#83c-projected-interaction-integrity) |
| `spec::owner`, `spec::route`, `spec::tree`, `spec::routing_table` | Ownership, advisory routing, permanent tree, grouped diagnostics. | [6.17](06-runtime-view.md#617-givn-spec-route) |
| `spec_paths` | Bounded project walk, glob and parent matcher, `e2e`/`source:` overlap. | [8.29](08-crosscutting-concepts.md#829-the-working-tree-rebuild-and-the-frozen-specification) |
| `overlap::fingerprint`, `overlap::analysis`, `overlap::disposition` | Masked assertion sequences and deterministic overlap findings. | [ADR-037](adr/ADR-037-deterministic-overlap-fingerprint.md) |
| `scm::Backend`, `git`, `fossil` | Backend selection, default/current branch resolution, branch lookup and creation, revision reads, clean witness, publication. | [8.18](08-crosscutting-concepts.md#818-scm-backend-selection) |
| `clean_trunk` | Clean-trunk policy: start guard, unarchived-change collection, branch creation, archive branch guard, and guidance text. | [6.2](06-runtime-view.md#62-givn-new-change-id), [6.7](06-runtime-view.md#67-givn-archive---change-id) |
| `proof`, `hooks`, `integrity_hook`, `review_context` | Receipts, freshness, configured hooks, mandatory evidence checks. | [8.12](08-crosscutting-concepts.md#812-hooks-command-execution-and-mandatory-checks) |
| `state` | Derive status from paths, markers, skip files, and the manifest graph. | [8.6](08-crosscutting-concepts.md#86-filesystem-derived-state) |

The three `kokomo` files sit behind one `src/kokomo/mod.rs` façade; no core
`cli`, `skills`, or `visual` module imports `kokomo::check`, `kokomo::flow`, or
`kokomo::vault` directly.

## 5.4 Repository-Owned Acceptance Blocks

All `@e2e` step definitions, the runner, and its fixtures live in the
standalone `e2e` package. The root Cucumber binary holds the regular step
modules and invokes the compiled CLI in temporary project roots. The
`ready_fixture` harness-false target is a test-only child process that binds a
port, answers a readiness path, and can self-exit or trap signals. These are
test building blocks, not production modules; the installed binary ships none
of them.

## 5.5 Dependencies

| Dependency | Use |
|---|---|
| `clap`, `clap_complete` | CLI parsing and shell completion |
| `dialoguer` | Interactive agent-target selection in `givn init` |
| `serde`, `serde_yaml_ng`, `serde_json` | Manifest, config, record, and machine-readable output |
| `gherkin` | Feature parsing and AST access |
| `syn`, `proc-macro2` | Rust parsing in the `syn` adapter; `proc-macro2` supplies span locations |
| `tree-sitter`, `tree-sitter-java`, `tree-sitter-typescript`, `tree-sitter-javascript` | In-process Java, TypeScript/TSX, and JavaScript parsing |
| `anyhow`, `thiserror` | Application context and typed errors |
| `rust-embed` | Embedded defaults and addon assets |
| `quick-xml` | Cobertura coverage parsing |
| `vaultdb-core` | Knowledge vault record loading, wikilink extraction, and link graph traversal in `coverage::knowledge` (ADR-084) |
| `sha2` | Tested-content and verification digests |
| `libc` (unix) | Signal forwarding and process-group control in `givn run` |
| `tempfile` | Declared under `[dependencies]` because unit tests in `src/` use it; test fixtures and temporary directories |

No dependency is added for the visual contract. PNG headers are parsed by internal code in `src/visual/image.rs` and compared with the declared pixel size resolved from `CellSize` and `PixelSize`; SVG screen reference paths are refused, and unrelated SVG content stays outside the screen-reference contract. JSON and YAML keep using `serde_json` and `serde_yaml_ng`.

*[Architecture documentation index](README.md)*
