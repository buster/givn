# 2. Architecture Constraints

Constraints the current implementation must satisfy. Rationale and
relationships live in the [ADR register](adr/README.md).

## 2.1 Stack Constraints

| ID | Constraint | Evidence |
|---|---|---|
| TC-1 | Production implementation is Rust. | `Cargo.toml`, `src/` |
| TC-2 | The default product is one native binary with embedded assets. | `src/config/embedded.rs` |
| TC-3 | The build is one feature-free binary: no Cargo features, no model dependency. | `Cargo.toml` |
| TC-6 | Manifest and configuration parse YAML through `serde_yaml_ng`. | `src/config/manifest.rs` |
| TC-7 | Gherkin parses through the `gherkin` crate. | `src/gherkin/` |
| TC-8 | CLI parsing uses `clap`; completions use `clap_complete`. | `src/main.rs` |
| TC-9 | Lifecycle state is filesystem-derived; there is no state database. | `src/state.rs` |
| TC-10 | Delta tags use the `@givn.*` namespace. | `src/gherkin/delta.rs` |
| TC-13 | The dependency-age policy checks locked registry crates through `scripts/check-dep-age.sh`. | Script and policy |
| TC-25 | `givn run` forwards SIGINT/SIGTERM only on unix, through `libc`; a server product refuses to start on other platforms. | `src/cli/run.rs` |
| TC-35 | The development report is one self-contained file: no server, port, remote resource, or third-party JavaScript. | `assets/timeline/report.html` |

## 2.2 Boundary Constraints

| ID | Constraint | Evidence |
|---|---|---|
| TC-4 | Lifecycle and configuration data live under visible `givn/`. | `src/cli/init.rs`, `src/state.rs` |
| TC-5 | Embedded defaults are fallback; project facets and overlays win. | `src/config/cascade.rs` |
| TC-11 | `givn lint` is static and never runs the project test suite. | `src/cli/lint/` |
| TC-12 | `givn/commands.yaml` uses a dedicated schema for `verify`, `coverage`, and `run`; policy keys there and executable keys in `givn/config.yaml` are refused by name. | `src/config/overlay.rs` |
| TC-14 | Every registered addon except an opt-in addon is enabled by default; a missing key resolves the declared default, and only an explicit `false` disables a default-on addon. | `src/config/manifest.rs` |
| TC-15 | Generated guidance is skills-only; recognizable old command files are removed, custom files are preserved with a notice, and no command files are generated. | `src/skills/targets.rs` |
| TC-16 | The selected targets are `opencode`, `agents`, `claude`, `omp`, and `maki`; each receives `<dir>/skills/<name>/SKILL.md`, and invocation is harness-owned. | `src/skills/targets.rs` |
| TC-17 | `givn commit` requires explicit paths and publishes exactly those paths; it never stages every pending change. | `src/cli/commit.rs` |
| TC-18 | Commit attribution is optional and non-blocking; Git may stamp raw commits through the checked-in hook, and a raw Fossil check-in has no attribution. | `src/cli/attribution.rs` |
| TC-19 | The outline report is advisory: no review or archive gate, verdict vocabulary, waiver, baseline, or forced reviewer context. | `src/cli/outline.rs` |
| TC-20 | The 1.0 migration catalog is empty; no embedded 0.x route or alias exists, and the resolver stays for future routes. | `assets/migrations/catalog.yaml` |
| TC-21 | Managed upgrades and declared migrations require a version-controlled project selected at the root and a clean working tree, with the same guarantees on Git and Fossil. | `src/scm.rs`, `src/cli/migration.rs` |
| TC-22 | Ignored generated paths are force-staged only through the calculated Givn-owned allowlist, never a directory or the worktree. | `src/cli/migration.rs` |
| TC-26 | `givn run` never derives the declaration from repository sources, build manifests, container files, or framework conventions; the author owns it and deterministic rules validate it. | `src/cli/run_block.rs` |
| TC-27 | Shared commit attribution is checked into `.githooks/`; local activation preserves and chains an existing `commit-msg` hook, and attribution failures never block a commit. | `assets/hooks/`, `src/cli/git.rs` |
| TC-28 | Runtime attribution is process-scoped and optional; it is never persisted as a model selection in `givn/config.yaml`. | Commit-attribution protocol |
| TC-29 | The OpenCode 2 integration observes the selected provider and model per session, links each shell request to its issuing session, and stamps the environment when the shell is created; payload drift never blocks a shell. | `assets/agent-integrations/opencode/` |
| TC-30 | The Claude integration resolves the latest assistant model from the PreToolUse transcript before process fallbacks, exports context for the complete Bash command, and stays non-blocking when transcript metadata is missing. | `src/cli/attribution.rs` |
| TC-31 | Archive publication is forward-only and witness-bounded on the selected backend: publish the merged candidate, verify, record pending or proven state in `givn/archive/<id>/verification.json`, and never roll back the permanent corpus. | `src/proof.rs`, ADR-072 |
| TC-32 | The Givn project must be the checkout root; the archive refuses a project nested inside a larger repository. | `src/scm.rs` |
| TC-33 | Repository-state commands select the backend through one interface: a Git worktree selects Git, a Fossil checkout with `fossil` on `PATH` selects Fossil, and both markers, no version control, a nested root, or a marker without its executable are refused by name. No configuration key selects the backend. | `src/scm.rs` |
| TC-34 | The development record is local, best-effort, append-only, and scope-tagged; it is never a gate, it never writes a versioned file, and Givn keeps it out of repository history through `.git/info/exclude` and the tracked ignore entries its owning commands write. | `src/history.rs`, `src/skills/rules.rs` |
| TC-36 | The Maki target receives the development reporter and commit-attribution integration (`.maki/lua/givn-timeline.lua`, `.maki/lua/givn-attribution.lua`), merged grants in `.maki/plugin.toml` including `session_write`, managed fences in `.maki/init.lua`, and no command files; Maki loads nothing from `.maki/` in an untrusted folder. | `assets/agent-integrations/maki/` |
| TC-37 | `record.mode: on \| off \| full` is the one capture control: `off` is absolute, `on` records bounded metadata and full question text, and `full` adds complete LLM-facing content under 64 KiB per field and 256 KiB per entry; lowering the mode never purges and the record is not privacy-filtered. | `src/history.rs`, `src/cli/history.rs` |
| TC-38 | The archive moves the active change with one same-filesystem rename and no copy-and-delete fallback; a cross-filesystem or permission failure refuses by name and leaves the change active with the pending receipt. | `src/cli/archive.rs` |
| TC-39 | `givn check tasks` writes a schema-4 receipt bound to the tested revision, delta and per-level command digests, tested-content digest, `change-proof/v1` scope, and green counts; review and archive refuse a missing or stale applicable level, while a documentation-only revision reuses an unchanged proof. | `src/cli/check.rs`, `src/proof.rs` |
| TC-40 | A checked scenario names one real, unique revision reachable from `HEAD`; a shared batch revision is valid only when the `COMMIT:` line names its batch. | `src/cli/check.rs` |
| TC-41 | Development-record event fields stay additive at schema 1: derived usage is marked, answers carry selection/source/time, failed commands carry bounded error text, and absent values stay absent rather than zero. | `src/history.rs` |
| TC-42 | The outline report is offline, deterministic, and advisory over production Rust, Python, Java, TypeScript, and JavaScript; `syn`, a lazy `python3` `ast` extractor, and bundled Tree-sitter grammars parse them behind the `SourceAnalyzer` interface, and no hint changes the exit code. | `src/outline/` |
| TC-43 | Outline metrics are optional: an unavailable measurement is `unavailable` in text and `null` in JSON, never zero; LCC is omitted, not substituted by TCC. | `src/outline/metrics.rs` |
| TC-44 | The review context record (`Review kind`, `Author`, `Reviewer context`) is mandatory when a review names a kind; the gate compares recorded review kinds and never recorded context values, and a self-review is never upgraded by inference. | `src/review_context.rs` |
| TC-48 | The four core step instructions carry the universal rules and name each stack instruction id with its load condition; a stack instruction body reaches the caller only on a request for that id, and instruction length carries no numeric cap. | `assets/instructions/`, ADR-077 |
| TC-51 | The black-box acceptance authority is the standalone `e2e` workspace package: own workspace root, no product crate link, runner and every `@e2e` step definition inside it, product reached only through `GIVN_BIN`. | `e2e/`, ADR-079 |
| TC-52 | With the default-enabled `clean-trunk` addon, `givn new` requires a clean Git or Fossil checkout on the default branch with no active change or unproven archive candidate, then creates and switches to `givn/<slug>`; `givn archive` requires that change branch before mutation. Disabled, both commands are unchanged. Givn performs no rebase or merge. | `src/clean_trunk.rs`, `src/scm.rs`, `src/cli/new.rs`, `src/cli/archive.rs`, ADR-082 |
| TC-59 | Before dispatch, a project command compares `givn_config_version` with the installed Givn release: matching versions proceed; an older configuration or unreadable marker refuses every project command except `givn upgrade`; a newer configuration refuses every command including `givn upgrade`; help, version, shell completions, and hidden attribution helpers are exempt; refusal is read-only, names both versions, and writes no file or development record. | `src/config/version.rs`, `src/main.rs`, ADR-023 |
| TC-60 | The shared knowledge vault under `knowledge/` stores each relation once in its canonical direction: Command, Policy, and Event carry `process`, only Process carries `context`, Rule.constrains includes Policy, Term and Persona are shared records, and the vault has no `usecases` index or sync command. Givn-owned records link to Kokomo and shared records, never the reverse. `givn knowledge check` validates the embedded schema, ownership, link direction, Story body and status-gated planning rules, and change-scoped `@AC-*` coverage. | `assets/addons/knowledge/`, `src/cli/knowledge.rs`, ADR-083 |
| TC-61 | While the knowledge addon is enabled, the knowledge vault is the only discovery-state source: `givn` derives discovery steps 3 through 8 from `knowledge/` and never reads or creates `kokomo/state`; a leftover `kokomo/state` path fails the vault check. Planning fields `Process.backbone_order`, `Process.backbone_role`, `Story.order`, `Story.depends_on`, and `Decision.affects` belong to the vault schema. Four hard gates apply: the state-directory ban, a `givn new` vault gate before the change directory exists, a `Change.implements` gate requiring approved Stories with at least one approved AcceptanceCriterion and non-draft, non-deprecated upstream records plus an acyclic Story dependency graph, and a reviewed/approved deprecated-target ban with unique `Story.order` per milestone. With the addon disabled no gate runs and no discovery output appears. | `assets/addons/knowledge/`, `src/cli/knowledge.rs`, `src/cli/knowledge_flow.rs`, `src/cli/new.rs`, ADR-083 |

## 2.3 Ise Constraints

| ID | Constraint | Evidence |
|---|---|---|
| TC-45 | With `ise` effective, `givn check tasks` requires `givn/ise.yaml` to load and `e2e:` entries to be disjoint from every `source:` entry by path and glob; it reads no package manifest and adds no Ise-specific test run. | `src/spec_paths.rs`, `src/cli/check.rs` |
| TC-46 | `givn ise clean [<path>...] [--dry-run]` requires a clean tree and a valid declaration, then deletes every tracked file under a `source:` root that no `keep:` or `e2e:` entry covers; named paths are never glob-expanded, and every refusal happens before the first deletion. | `src/ise/clean.rs` |
| TC-47 | `givn ise check --since <revision> [<path>...]` reads the declaration and tracked paths at the base revision and reports the frozen Specification (`keep:` + `e2e:` + `givn/ise.yaml`) as `match` or `changed`/`missing`/`added`; it exits 0 only when both sets match and reports outside-scope changes as advisory. | `src/ise/check.rs` |
| TC-49 | `givn/ise.yaml` stays an implicit Specification entry: `clean` never removes it and reads it at the current revision, while `check` reads it at the base revision and compares it like every other retained file. | `src/ise/mod.rs` |
| TC-50 | `e2e:` entries are part of the frozen Specification and are reported as their own set with one `+ <path>` or `- <path>` line per added, changed, or missing path; a `keep:` match does not move an `e2e:` path out of that set. | `src/ise/check.rs` |
| TC-52 | The `ise` addon writes no record and runs no test command: `clean` and `check` are the whole surface, and `givn/commands.yaml` carries no `ise` key. | `src/cli/ise.rs` |
| TC-53 | An `ise`-effective change whose design records `Rebuild outcome: adopt` and whose corpus declares a component unit must carry green component evidence; the receipt records the separate `component` result, and a short result refuses as `component_executed=<executed>/<declared>`. | `src/ise/adopt.rs`, `src/proof.rs` |
| TC-54 | `givn/ise.yaml` is the third configuration authority: required `keep:`, `e2e:`, and `source:` keys plus an optional `guidance:` mapping (`scope`, `access`, `outcome`, `fresh_subagent`, `default_rebuild`), read by one strict read-only loader that refuses unknown, repeated, missing, or unsupported values by name. | `src/config/ise.rs` |
| TC-55 | With the project on, the change lock not `ise:false`, and `guidance.default_rebuild: true`, `givn check design` and `givn check tasks` require one `Rebuild decision: rebuild|skip`. A rebuild requires non-empty `Rebuild targets` under `source:` and outside `keep:`/`e2e:` plus `Rebuild execution`; `givn check review` and `givn archive` then require the latest Givn-recorded successful `givn ise clean` with a matching removed path for every declared target and a later `givn ise check --since` against its base, a matching change-instance token, and a matching session or subagent record for a `fresh context` claim. A skip requires a non-empty `Rebuild skip reason` and matching `Rebuild skip confirmed` in design-review and review; it needs no clean/check evidence. With the project off or the change lock `ise:false` the new code reads no Ise file; with the guards passed and `default_rebuild` false, absent, missing, or invalid, the enforcement gate stays inactive and the existing surfaces are unchanged. A project-wide off dominates the lock for every Ise function, so a recorded `ise: true` cannot revive them. | `src/ise/enforcement.rs`, `src/cli/check.rs`, `src/cli/archive.rs` |
| TC-56 | `givn/config.yaml` declares `user-interfaces` as a scalar or list of `web`, `tui`, `cli`, and `none`; the bare `interfaces` key and every invalid value are refused by name without rewriting the file. The declaration is frozen in `config-lock.yaml` as `user-interfaces` when a change starts. Givn 1.1.0 rejects the undeclared legacy path: visual gates and checks refuse with the shared missing-declaration message, while `givn status` stays readable and reports the rejection and any pending prepared change. On the migration-free managed upgrade path, a configuration version below `1.1.0` prepares one normal visual migration change (`migrate-visual-contract-1-1-0`, `visual-migration.yaml`) with a strong upgrade hint and no `docs/design/` content; existing changes and release migration routes are preserved. | `src/config/user_interfaces.rs`, `src/config/overlay.rs`, `src/config/lock.rs`, `src/visual/migration.rs`, `src/cli/visual_migration.rs`, `src/cli/upgrade.rs` |
| TC-57 | A declared `web` or `tui` project carries exactly `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/<screen>.md` with canonical PNG references at `<screen>/<screen-capture-size>--<state>.png`; for `tui` tokens pair each cell grid (`cells`) with its PNG pixel size (`pixels`) and canonical paths use the cell grid while review and rebuild validate PNG dimensions against the declared pixels, for `web` tokens and canonical keys use viewport pixels; SVG screen references are refused, and served guidance and templates prescribe `.png` only; no manifest and no handbook; each embedded canonical reference carries a short visible description of its screen state on the same line as the image, and a reference without visible description is refused by `givn lint`. The first UI change must establish the structure before `Visual change: none` passes; a change carries a fail-closed `## Visual Design Contract`, reference steps, evidence validation, `visual-diff.md` with before/after embeds, and archive promotion/removal; a rebuild re-records every canonical reference even with `Behavior change: none`, keeps canonical references frozen during comparison, requires a `Rebuild finding` before any fix, and promotes approved rebuild evidence to canonical references after a successful archive of an adopted rebuild while a discarded rebuild leaves them unchanged. The undeclared legacy path is rejected in 1.1.0; migration is a normal visual change with no baseline import, and historical archives stay readable and untouched. | `src/visual/`, `src/cli/lint/`, `src/cli/check.rs`, `src/cli/archive.rs`, `src/integrity_hook.rs`, `src/visual/migration.rs` |
| TC-58 | The top-level scalar `visual-approval` key in `givn/config.yaml` accepts `required` or `optional`; an absent key resolves `optional`, an invalid value is refused by name without rewriting the file, and `givn/ise.yaml` never carries the key. The policy is frozen in the change `config-lock.yaml` at change start (a lock without the field resolves `optional`). When `required`, `givn check review` and `givn archive` (fresh and resume) refuse a missing, rejected, malformed, unsupported-version, or stale `Visual approval receipt` for a declared visual change or adopted ISE rebuild; an agent `VISUAL-REVIEW: PASS` is insufficient. Optional or absent policy, `Visual change: none`, declared `none`, and `cli` require no receipt; an undeclared legacy project is refused by the visual gate and archive. A discarded ISE rebuild may proceed with the visual diff report. The digest is version 1 SHA-256 over deterministic `visual-diff.md`, `docs/design/design-system.md`, and `docs/design/screens/**/*.md`, excluding binaries, `tokens.json`, source, tests, `review.md`, `design.md`, verification files, and commit hashes; in-place pixel changes with unchanged Markdown do not invalidate a version 1 receipt. ISE rebuild approval rules and guidance appear only when `ise` is effective; the policy and generic request/approve/reject mechanism are core visual contract. | `src/config/visual_approval.rs`, `src/config/lock.rs`, `src/visual/approval.rs`, `src/cli/visual.rs`, `src/visual/review.rs`, `src/cli/archive.rs` |

## 2.4 Configuration and Gate Order

The effective manifest is the embedded default, then `givn/config.yaml`, then
the dedicated `givn/commands.yaml` schema. Artifact `post` lists add hooks only:
mandatory checks are binary-owned, built-in hook names cannot be `allow_failure`,
and a no-argument `givn check` executes nothing. Mechanics live in
[chapter 8](08-crosscutting-concepts.md); the gate boundary is ADR-028.

## 2.5 Acceptance Boundary

Regular and E2E acceptance invoke the compiled CLI in temporary projects in one
feature-free pass; coverage keeps separate reports. The standalone package is
the E2E authority (TC-51); verification state is read from `givn status`.

## 2.6 Documentation Constraints

The architecture register is selective: one independent durable boundary per
ADR, and a refinement amends the governing record instead of creating a
parallel one. Observable behavior belongs to Gherkin, current facts to these
chapters, implementation details to code and design, and process rules to their
own guidance. The qualification procedure is owned by the resolved Arc42 instruction ([ADR register](adr/README.md)); release and upgrade mechanics live in [chapter 7](07-deployment-view.md).

*[Architecture documentation index](README.md)*
