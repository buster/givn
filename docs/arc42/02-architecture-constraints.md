# 2. Architecture Constraints

These constraints describe the current project and its explicit System
boundaries. Rationale and relationships are maintained in the [ADR
register](adr/README.md).

## 2.1 Technical Constraints

| ID | Constraint | Current evidence |
|---|---|---|
| TC-1 | Production implementation is Rust. | `Cargo.toml`, `src/` |
| TC-2 | The default product package is one native binary with embedded assets. | `src/config/embedded.rs`, Cargo package |
| TC-3 | The build contract is one feature-free binary: no Cargo features are declared and no model dependencies exist. | `Cargo.toml` |
| TC-4 | Project lifecycle/configuration data lives under visible `givn/`. | `src/cli/init.rs`, `src/state.rs` |
| TC-5 | Embedded defaults are fallback; project facets and overlays win. | `src/config/cascade.rs`, `src/config/overlay.rs` |
| TC-6 | Manifest/config parsing uses YAML through `serde_yaml_ng`. | `src/config/manifest.rs` |
| TC-7 | Gherkin parsing uses the `gherkin` crate. | `src/gherkin/` |
| TC-8 | CLI parsing uses `clap`; shell completions use `clap_complete`. | `src/main.rs` |
| TC-9 | Lifecycle state is filesystem-derived; there is no state database. | `src/state.rs` |
| TC-10 | Delta tags use the `@givn.*` namespace. | `src/gherkin/delta.rs`, `src/gherkin/merge.rs` |
| TC-11 | `givn lint` is static and never runs the project test suite. | `src/cli/lint/mod.rs` |
| TC-12 | `givn/commands.yaml` is parsed with a dedicated schema for `verify`, `coverage`, and `run`; policy keys there and executable keys in `givn/config.yaml` are refused by name. | `src/config/overlay.rs` |
| TC-13 | The dependency-age policy checks locked registry crates through `scripts/check-dep-age.sh`. | Script and project policy |
| TC-14 | Every registered addon except an Opt-in addon is enabled by default; a missing key in a partial `addons:` block resolves that addon's declared default, and only an explicit `false` disables a default-on addon. | `src/config/manifest.rs`, `src/cli/addons.rs` |
| TC-15 | Generated guidance is skills-only. No command files are generated; recognizable old command files are removed, custom files preserved with a notice. | `src/skills/targets.rs` |
| TC-16 | The selected agent targets are `opencode`, `agents`, `claude`, `omp`, and `maki`; each receives `<dir>/skills/<name>/SKILL.md`. Invocation is harness-owned. | `src/skills/targets.rs` |
| TC-17 | `givn commit` requires explicit paths and uses selected-path publication; it never stages every pending change. | `src/cli/commit.rs`, `src/git.rs`, `src/fossil.rs` |
| TC-18 | Commit attribution is optional and non-blocking. Git may stamp raw commits through the checked-in hook; a raw Fossil check-in has no attribution. | `src/cli/attribution.rs`, `src/cli/git.rs` |
| TC-19 | The outline report is advisory. It has no review/archive gate, verdict vocabulary, waiver, baseline, or forced reviewer context. | `src/cli/outline.rs`, `src/outline/` |
| TC-20 | The shipped migration catalog is empty at the 1.0 baseline; no embedded 0.x route or alias exists. The resolver and bundle-validation contract remain for future routes. | `assets/migrations/catalog.yaml`, `src/cli/migration.rs` |
| TC-21 | Automatic managed upgrades and declared future migrations require a version-controlled project selected at the project root and a clean project working tree; they run on Git and Fossil with the same guarantees. | `src/scm.rs`, `src/cli/migration.rs`, migration E2E scenarios |
| TC-22 | Ignored generated paths are force-staged only through the calculated Givn-owned allowlist. | `src/cli/migration.rs`, ignored-path migration E2E fixture |
| TC-25 | `givn run` signal forwarding (SIGINT/SIGTERM) is unix-only via a direct `libc` dependency; on other platforms server products refuse to start at preflight while cli/library products work. | `Cargo.toml` `[target.'cfg(unix)'.dependencies]`, `src/cli/run.rs` |
| TC-26 | givn never derives run-declaration content from repository sources, build manifests, container files, or framework conventions; the declaration is author-owned configuration validated only by deterministic rules. | `src/cli/run_block.rs`, run-command feature specs |
| TC-27 | Shared commit attribution is checked into `.githooks/`; local Git activation preserves and chains an existing `commit-msg` hook, while attribution failures never block a commit. | `src/cli/git.rs`, `assets/hooks/`, commit-attribution feature specs |
| TC-28 | Runtime attribution is process-scoped and optional; it is never persisted as model selection in `givn/config.yaml`. | OpenCode/Claude/omp/Maki integrations and commit-attribution protocol |
| TC-29 | The OpenCode 2 attribution integration observes the selected provider and model per session through the plugin's session lifecycle, links each shell request to its issuing session, and stamps the environment when the shell is created; payload drift remains a best-effort compatibility risk that never blocks a shell. | `assets/agent-integrations/opencode/givn-attribution.js`, OpenCode plugin scenario |
| TC-30 | The Claude attribution integration resolves the latest assistant model from the PreToolUse payload's transcript before using process fallbacks, exports context for the complete Bash command, and remains non-blocking when transcript metadata is missing or unreadable. | `src/cli/attribution.rs`, Claude attribution scenario |
| TC-31 | Archive publication is forward-only and runs on the selected backend. Givn publishes the merged archive candidate revision before verification, records the pending/proven state in `givn/archive/<id>/verification.json`, and never rolls the permanent corpus back. Publication is witness-bounded: Git stages exactly the candidate paths, Fossil records all changes and commits the witnessed dirty set (ADR-072). | `src/scm.rs`, `src/fossil.rs`, `src/proof.rs`, `src/cli/archive.rs`, archive-proof feature specs |
| TC-32 | The givn project must be the checkout root (the Git worktree top level or the Fossil checkout root); the archive refuses a project nested inside a larger repository. | `src/scm.rs`, archive-proof nested-project scenario |
| TC-33 | Repository-state commands select the backend through one seam: a Git worktree selects Git and a Fossil checkout with the `fossil` executable available selects Fossil; both markers at the root, no version control, a nested Git project root, and a marker without its executable are refused by name before any mutation. No configuration key declares the backend. | `src/scm.rs`, `scm-backend-selection` fragment scenarios |
| TC-34 | The development record is local development data: best-effort, append-only, scope-tagged, never a gate, and kept out of repository history by Givn's own ignore entries. The recorder never writes a versioned file; it re-asserts `.git/info/exclude` for Git and uses the repository-level Fossil `ignore-glob` only while no managed file overrides it. The owning commands (`givn init`, `givn skills sync`, `givn upgrade`) write the tracked `.gitignore` block for Git and the managed `givn/history/*` entry for Fossil. | `src/history.rs`, `src/skills/rules.rs`, `src/cli/history.rs`, `givn/history/events.jsonl` |
| TC-35 | The development report is one self-contained file: no server, no port, no remote resource, and no third-party JavaScript. | `src/cli/timeline.rs`, `assets/timeline/report.html` |
| TC-36 | The Maki target is a full skills target and receives the development reporter and commit-attribution integration: the Lua modules `.maki/lua/givn-timeline.lua` and `.maki/lua/givn-attribution.lua`, grants merged into `.maki/plugin.toml` (including the Maki-required `session_write`), and managed `-- givn:begin:timeline` and `-- givn:begin:attribution` fences in `.maki/init.lua`. It receives no generated command files. Maki loads nothing from `.maki/` in an untrusted folder. | `assets/agent-integrations/maki/`, `src/skills/targets.rs` |
| TC-37 | The record's capture control is one project key, `record.mode: on \| off \| full`, defaulting to `on` when absent or unparseable. `off` is absolute; `on` records bounded metadata and full question text; `full` adds complete LLM-facing content under 64 KiB per field / 256 KiB per entry. The intake enforces the mode and bounds; lowering the mode never purges. The record is not privacy-filtered. | `src/history.rs`, `src/cli/history.rs`, `src/config/overlay.rs` |
| TC-38 | The archive moves the active change into the archive location with one same-filesystem rename and no copy-and-delete fallback. A cross-filesystem or permission failure refuses by name and leaves the active change in place with the pending receipt. | `src/cli/archive.rs`, `src/proof.rs`, archive-proof transition scenarios |
| TC-39 | `givn check tasks --change <id>` requires a clean committed tree except evidence/verification paths and writes a change verification receipt (schema 4) bound to the tested revision, delta-feature digest, per-test-level command digests, tested-content digest, content scope `change-proof/v1`, and green `non_e2e`/`e2e` test-level counts. A test level absent from the delta is `not_applicable`. Review and archive refuse a missing or stale applicable test level; a documentation-only revision may reuse an unchanged proof. A schema-3 receipt remains readable through its `scopes`, `scope_evidence`, and `regular` aliases; a legacy receipt that still carries `e2e_identity` or `e2e_scope` stays readable and those fields are ignored. | `src/cli/check.rs`, `src/cli/archive.rs`, `src/proof.rs`, `src/spec_paths.rs`, `src/config/lock.rs`, `src/scm.rs` |
| TC-40 | A checked scenario names one real, unique revision reachable from `HEAD`; a shared batch revision is valid when the `COMMIT:` line names its batch. Missing, duplicate, placeholder, unreachable, untitled, and unbatch-labelled shared revisions block. | `src/cli/check.rs`, `src/scm.rs`, `src/git.rs`, `src/fossil.rs` |
| TC-41 | Development-record event fields stay additive at schema 1: derived usage is marked, answered questions carry selection/source/time, failed commands carry bounded error text, and provider/variant join model identity. Absent values stay absent; `usage: unavailable` stays explicit. | `src/history.rs`, `src/cli/history.rs`, `src/main.rs` |
| TC-42 | The outline report supports production Rust, Python, Java, TypeScript, and JavaScript, is offline, deterministic, and advisory. `syn` parses Rust; a lazily started `python3` standard-library `ast` extractor parses Python; bundled Tree-sitter Java, TypeScript/TSX, and JavaScript grammars parse the added languages; `SourceAnalyzer` is the neutral Component interface. The report prints each unit's per-component call tree first, then metric hints; it emits no action, recommendation, verdict, or waiver, stores no baseline, and never changes the exit code for a hint. A Rust-only scope never starts `python3`. | `src/outline/`, `src/cli/outline.rs`, outline-report scenarios |
| TC-43 | Outline metrics are optional: an unavailable measurement is `unavailable` in text and `null` in JSON, never zero. LCC is not implemented and is omitted rather than substituted by TCC. | `src/outline/report.rs`, `src/outline/metrics.rs`, outline-report scenarios |
| TC-44 | The review context record (`Review kind`, `Author`, `Reviewer context`) is mandatory when a proposal requests independent review; a self-review is never upgraded by inference. This is independent of the retired outline gate. | `src/review_context.rs`, `src/integrity_hook.rs` |
| TC-45 | With `ise` effective for the change's locked add-on set, `givn check tasks` requires `givn/ise.yaml` to load and the declared `e2e` entries to be disjoint from every `source:` entry by project-relative path and glob, in either direction. It reads no package manifest, dependency graph, import, or runner-token shape, and adds no separate Ise-specific E2E execution; the change-scoped and archive test levels remain the only scenario runs. The advisory Ise-configuration findings stay advisory and veto nothing. | `src/spec_paths.rs`, `src/cli/check.rs`, `src/cli/lint/ise_config.rs` |
| TC-46 | `givn ise clean [<path>...] [--dry-run]` reads the current revision through the SCM seam, requires a clean working tree, a valid `givn/ise.yaml`, and `e2e:` disjoint from `source:`, and deletes every tracked file under a `source:` root that no `keep:` or `e2e:` entry covers; with paths it deletes only the named files and the tracked files beneath the named directories, and a named path is never glob-expanded. It refuses before deleting anything on an addon that is off, a dirty tree, a missing or malformed declaration, an `e2e:`/`source:` overlap, a path outside every `source:` root, and a path that is part of the Specification or is `givn/ise.yaml`; empty parent directories are pruned up to the project root. The report prints `Backend`, `Base revision`, `Removed` or `Would remove`, `Kept specification`, and a `Next` line naming the base revision; a refusal leaves the working tree unchanged. | `src/ise/clean.rs`, `src/ise/mod.rs`, `src/cli/ise.rs`, `src/scm.rs`, `rebuild-in-working-tree` scenarios |
| TC-47 | `givn ise check --since <revision> [<path>...]` reads the declaration and the tracked paths at the base revision, then compares the base Specification (`keep:` + `e2e:` + `givn/ise.yaml`) with the working tree: a path absent from disk is `missing`, a path whose bytes, executable bit, or symlink target differ is `changed`, and a working-tree content path the base revision does not list that a current `keep:` or `e2e:` entry matches is `added`. Presence is proven with `std::fs::symlink_metadata`, so a file deleted only on disk is `missing` even while the Git index still lists it. It prints `Specification`, `Retained files (keep)`, `End-to-end tests (e2e)`, and `Changed outside scope`: the first line combines both sets, the next two are `match` or their non-zero `changed`/`missing`/`added` counts, and the last is an advisory count, each with one `- <path>` line per changed or missing path and one `+ <path>` line per added path. It exits 0 only when both required sets match; outside-scope paths are advisory. The command is read-only: it runs no test command and writes no file. | `src/ise/check.rs`, `src/ise/mod.rs`, `src/cli/ise.rs`, `src/git.rs`, `src/fossil.rs`, `rebuild-in-working-tree` scenarios |
| TC-48 | The four core step instructions (`specs`, `steps`, `design`, `review`) carry the universal rules and name each stack instruction id with the load condition that selects it, and carry no per-runner body. A stack instruction (`steps-rust`, `steps-python`, `steps-node`, `steps-java`, `steps-go`, `steps-ruby`) is a policy instruction id resolved through the same cascade with no change context, overridable per id, and its body reaches the caller only on a request for that id. Instruction length carries no numeric cap; prose that adds no rule is the length defect, and a rule that states valid behavior is not removed or split to satisfy a line count. | `assets/instructions/`, `src/cli/instructions.rs`, `tests/common/instruction_references.rs`, `instruction-integrity` composition and reference scenarios |
| TC-49 | `givn/ise.yaml` stays an implicit Specification entry beside the declared `keep:` and `e2e:` entries: `givn ise clean` never removes it, and `givn ise check` compares it like every other retained file. `clean` reads the Ise configuration at the current revision and refuses when the working copy is absent from or differs from that revision; `check` reads the Ise configuration recorded at the base revision, so an Ise configuration edited during the rebuild cannot redefine the frozen set. A missing or malformed Ise configuration refuses `clean` by path and loader reason; a base revision that cannot supply the Ise configuration refuses `check` by path and revision. | `src/ise/mod.rs`, `src/ise/clean.rs`, `src/ise/check.rs`, `src/config/ise.rs`, `rebuild-in-working-tree` scenarios |
| TC-50 | The End-to-end (E2E) entries are part of the frozen Specification. `givn ise check` compares it as its own `End-to-end tests` set and prints one `+ <path>` or `- <path>` line per added, changed, or missing path; a path matched by `e2e:` belongs to that set even when a `keep:` entry also matches it. `givn ise clean` never removes an `e2e:`-matched path and refuses a declaration whose `e2e:` and `source:` entries overlap, in either direction. | `src/ise/check.rs`, `src/ise/clean.rs`, `src/ise/mod.rs`, `rebuild-in-working-tree` scenarios |
| TC-51 | The repository's black-box acceptance authority is the standalone `e2e` workspace package: `e2e/Cargo.toml` declares its own `[workspace]`, the root package `exclude` list holds `e2e/**`, the package links no product crate, the runner and every `@e2e` step definition live in it, and it reaches the product only by executing the built binary named by `GIVN_BIN`. `verify.e2e_command` is `./run-tests.sh --e2e`; the package runner refuses a committed `Cargo.lock` that names a product crate, and `givn/ise.yaml` names the package under `e2e:`. The repository keeps this package as good project practice; consumer projects need only declare their own `e2e` paths. | `e2e/`, `run-tests.sh`, `measure-coverage.sh`, `givn/commands.yaml`, `givn/ise.yaml` |
| TC-52 | The `ise` addon writes no record and executes no test command: `givn ise clean` and `givn ise check --since <revision>` are the whole surface, and `givn/commands.yaml` carries no `ise`-specific key. A project runs its own component and End-to-end commands; the change-scoped suite and the archive gate remain the only executions Givn performs. | `src/cli/ise.rs`, `src/ise/`, `src/config/manifest.rs`, `rebuild-in-working-tree` scenarios |
| TC-53 | An `ise`-effective change whose design records `Rebuild outcome: adopt` and whose `givn/specs/**` declares at least one component execution unit must carry green component evidence. `givn/commands.yaml`'s `verify.command` executes the retained corpus through `GIVN_FEATURES=givn/specs`, writes a runner result with exactly the declared component units and zero failed or skipped, and the change verification receipt records the separate `component` result. A missing or short result refuses as `component_executed=<executed>/<declared>`; review and archive read the same freshness rule before any archive mutation. A `discard` outcome and a zero-unit corpus are outside the rule. | `src/ise/adopt.rs`, `src/ise/units.rs`, `src/proof.rs`, `src/cli/check.rs`, `src/cli/archive.rs`, `givn-workflow-enforcement` adopted-rebuild scenarios |
| TC-54 | `givn/ise.yaml` is the third configuration authority: three required path keys (`keep:`, `e2e:`, `source:`) plus one optional `guidance:` mapping (`scope` defaulting to `component` or set to `system`, `access` defaulting to `working-tree`, `outcome` defaulting to `adopt`, `fresh_subagent` defaulting to `false`, and `default_rebuild` defaulting to `false`, where `false` means a new change rebuilds only when it explicitly records a rebuild decision and `true` means a new change is expected to rebuild), parsed by one strict read-only loader that refuses unknown, repeated, or missing keys, the unsupported values `clean-room` and `discard`, an unknown `scope` value, a non-boolean `fresh_subagent` or `default_rebuild`, and an unknown nested key by name. The resolved guidance is advisory instruction input that `givn instructions` appends for `design`, `ise`, and `steps`, with the `default_rebuild` line on `design` and `ise`; no gate reads it, and `givn check` and `givn archive` never enforce it. The only managed writes are the absent-file scaffold and the default-guidance backfill in `givn upgrade`: it appends the whole block when the file has no top-level `guidance:` key, and inserts the missing `default_rebuild` line inside a block-style `guidance:` block that lacks it. A flow-style or unparsable document, a block that already declares `default_rebuild`, and a block without a locatable indented guidance key stay byte-for-byte and unstaged. | `src/config/ise.rs`, `assets/ise.yaml.tmpl`, `src/cli/instructions.rs`, `src/cli/migration.rs`, `ise-config`, `serve-extended-rules`, and `apply-a-managed-upgrade` scenarios |

## 2.2 Configuration and Gate Constraints

The effective manifest is assembled in this order:

1. Parse the embedded default manifest.
2. Apply `givn/config.yaml` as the policy/graph overlay.
3. Apply `givn/commands.yaml` through its dedicated `verify`/`coverage`/`run`
   schema.

Artifact `post` lists are configurable additional hooks. They do not replace
the binary's mandatory behavior:

- `givn check tasks` runs WIP protection and change verification.
- `givn check review` runs integrity, the run-declaration check, change-scoped
  lint, overlap, retirement, routing, the receipt, and scenario-commit checks.
- Built-in hook names cannot be made best-effort with `allow_failure`.
- `givn check` without an artifact executes nothing.
- `givn archive` runs configured hooks for `apply.requires` and then its own
  candidate, verification, coverage, and finalization stages.

The embedded manifest has empty `post` lists for the standard `tasks` and
`review` artifacts. Documentation in an older generated config may still show
former hook defaults; the source code and effective manifest are the runtime
contract.

## 2.3 Addon Constraint

Every registered addon except an Opt-in addon is enabled by default; `ise` is
the one Opt-in addon. Givn itself is `ise`-effective: `givn/ise.yaml`
names the build manifest and lockfile, the toolchain pin, the domain
vocabulary and structural model, the document and report templates, and the
served instruction, skill, integration, hook, addon, and project-hint text
under `keep:`. The `e2e` package's own `Cargo.toml` and lockfile are the test
build's inputs and stay under `e2e:`. `src/**` and `tests/**` are the
replaceable source roots. A whole-system rebuild removes every tracked file
under those roots; the `keep:` entries, the `e2e:` package, and the declaration stay. The `arc42` addon:

- expands to a required `arc42-docs` artifact after `design`;
- adds `arc42-docs` to `apply.requires` and to `design-review` dependencies;
- scaffolds missing chapters at the fixed `docs/arc42/` path;
- does not implement `arc42.output_dir`, a chapter list, or a chapter-file
  cascade; and
- leaves existing Arc42 files when disabled.

The `outline` addon is advisory and adds no gate. The `communication_policy`
addon controls only a presentation and documentation block; the dialog
obligation is independent.
The `challenge` addon supplies a skill and instruction, not a lifecycle gate.

## 2.5 Acceptance Boundary

Regular and E2E tests invoke the compiled CLI in temporary projects and run as a
single feature-free pass; coverage still produces distinct non-E2E and E2E
reports. The current verification state is not inferred from this document; it
is read from `givn status` and the active change tasks.

## 2.6 Architecture Documentation Constraints

The architecture register is selective. The complete qualification procedure,
including its mandatory dimensions and verdict schema, is owned by the resolved
Arc42 addon instruction; this chapter does not duplicate it. One ADR records
one independent durable boundary or trade-off. Refinements amend the governing
ADR instead of creating parallel records. Observable behavior is owned by
Gherkin specifications, current architecture facts by the relevant Arc42
chapter, implementation details by code/design, and process rules by their own
guidance. The qualification policy is authoring guidance and is not inferred or
enforced by the runtime.

## 2.7 Migration Ownership Constraint

The managed upgrade may write and commit only the config scaffold, generated
agent integrations, Givn-owned fenced blocks, and its own allowlisted paths. It
may force-stage an ignored managed path only after the path has been calculated
explicitly, and only under the `versioned` tool-integration policy; under the
default `local-only` policy the managed revision carries the scaffold, the
ignore-block changes, and the removals of tracked agent files, and never stages
`AGENTS.md` or a generated agent file. It must refuse a dirty or non-version-controlled project before
writing and must never force-stage a directory or the complete worktree.

The 1.0 baseline ships no pre-1.0 route. Retired configuration requires manual
repair; Givn names the replacement and refuses before writing. Future routes are
release-owned bundles resolved by the same catalog contract. Domain specs,
source code, ejected facets, durable Arc42 content, and architecture decisions
remain project-owned and are changed only through normal project changes.

*[Architecture documentation index](README.md)*
