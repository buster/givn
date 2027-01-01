# 11. Risks and Technical Debt

This chapter separates implemented safeguards from open limitations. A
historical measurement is not a current quality claim.

## 11.1 Risks

Rows group related identifiers; scores are the maximum across each group.
Archived reviews cite the identifiers, not the row order.

### Core and Lifecycle

| ID | Risk | Likelihood | Impact | Boundary |
|---|---|---:|---:|---|
| R-1 | Replaced scenarios keep content but not every original docstring delimiter. | Medium | Medium | The text merge preserves content and tables; replacement docstrings render from the parsed AST. |
| R-2 | Overlay semantics are misunderstood. | Medium | High | Artifact patches deep-merge by id; top-level `verify`, `coverage`, and `apply` overlays replace blocks; the effective-manifest order stays documented. |
| R-3 | Static native linking is not proven for every target. | Medium | High | Treat musl, Windows, and release artifacts as unverified until built. |
| R-4 | Users assume Givn owns all of `AGENTS.md`. | Medium | High | Givn owns only matching fenced blocks; surrounding content stays user-owned. |
| R-5 | A failed archive is mistaken for a completed publication, or its candidate state is lost. | Low | Critical | The candidate commit and pending receipt are written before verification; only a reconciling result plus an evidence-only finalization commit completes the archive. |
| R-6 | Arc42 documentation becomes stale or is treated as generated copy. | Medium | High | Completion review compares durable chapters, change assessment, design, tasks, and implementation; missing files remain a helper gap. |
| R-7 | Generated config comments describe old post-hook defaults or nonexistent Arc42 settings. | Low | Medium | The embedded manifest and source are the runtime contract; `givn upgrade` refreshes the commented scaffold. |
| R-8 | E2E detection misses scenarios nested under `Rule:`. | Medium | High | The limitation is stated in review; coverage is required before nested E2E detection is treated as complete. |
| R-23, R-24, R-25, R-26 | Ordinary choices inflate the ADR contract, consolidation loses rationale, the procedure drifts from its canonical source, and the LLM verdict is mistaken for runtime validation. | High | High | Apply the three-question gate and cheaper-home challenge, route the result to `NEW_ADR`, `AMEND_ADR`, `SUPERSEDE_ADR`, or `CANONICAL_ARTIFACT`, keep one procedure source, use the ID-by-ID disposition manifest, and state that the verdict is not machine-enforced. |
| R-46 | Ideation topic state and personas are agent-written conventions without binary validation. | Medium | Medium | Skill contract phrases are spec-asserted at `skills sync`; state structure stays convention and is reviewed at handoff. |
| R-47, R-48, R-49 | A semantic migration can misclassify a mixed domain, replace a narrative from a stale change, or claim completion without self-migration evidence. | Medium | Critical | Require a confirmed ledger, a base SHA-256, stable behavior hashes, explicit operations, migration-gate scenarios, before/after receipts, and a concrete target. |
| R-56, R-59, R-60, R-61 | Visual review can drift into taste judgments, a new screen can omit the design contract or hide behind `Interface: none`, the persona marker can lack operator confirmation, and a deferral can stay out of `review.md`. | Medium | High | The contract is style-level; the gate checks the section, classification, marker, and deferrals; a `PERSONAS:` marker records the operator confirmation; the documentation-only exemption stays open by design. |
| R-57, R-58, R-62 | Visual evidence can bloat the repository, a non-vision harness can degrade silently, and per-state evidence can grow the committed set. | Medium | High | Commit only final-state screenshots for declared states and viewports, with intermediate screenshots under `reports/`; a non-vision harness records `VISUAL-REVIEW: UNVERIFIED` and blocks review. Declared screens add canonical references that archive keeps beside the archived evidence; the visual contract limits canonical files to the declared screens, states, and sizes. |
| R-146, R-147, R-148 | A declared visual contract can be bypassed by a missing declaration, a stale `Visual change: none`, an unembedded canonical reference, or a legacy project that has not migrated before the 1.1.0 cutover; a project holding SVG screen references is refused until it re-records them as PNG. | Medium | High | The declaration is strict and frozen in the change lock; the first UI change requires the durable structure; lint and check design refuse orphans, dead links, extra files, and missing reference steps; archive removes listed references and publishes `docs/design`; Givn 1.1.0 rejects the legacy path with one shared refusal, `givn upgrade` prepares a normal visual migration change with a strong hint, and historical archives stay readable; PNG is the only accepted screen-reference format and SVG references must be replaced through the normal visual change flow; TUI projects must update token entries to pair `cells` with `pixels` and capture real PNG pixel dimensions instead of cell-count PNGs. |
| R-182, R-183 | A prepared visual migration change can be ignored, a project below 1.1.0 gets one instead of a manual migration, and the version trigger can be obscured by a pending release route; self-migration browser evidence can write to the wrong change path. | Medium | High | Every visual gate refuses an undeclared project with the shared message and names the prepared change; upgrade preserves existing changes and release migration precedence; the browser harness resolves the active change from `GIVN_FEATURES`, falls back to `target/visual-evidence`, and the visual gate validates every reference step. |
| R-179, R-180, R-181 | Agent-mediated approval is not cryptographic proof: an agent can invoke the default channel without asking; the version 1 digest excludes screenshot binaries and `tokens.json`, so in-place pixel or token changes do not invalidate a receipt; an adopted rebuild archive can be interrupted after partial promotion. | Medium | High | Instructions and skills require showing the embedded `visual-diff.md` and asking the human; receipts record the channel and digest; the optional `tty` channel requires an interactive terminal; the accepted version 1 limitation is documented and versioned; archive resume is deterministic and idempotent and the digest excludes binaries so promotion cannot stale a receipt. |
| R-67, R-68, R-69 | A delegated context can omit the dialog policy, a term can be confirmed without a collision check, and capability absorption can continue where review is lax. | Medium | Medium | The effective dialog policy has one owner; term records require pasted commands and hit counts; the ideation quality review verifies them; each rejection criterion names the observable section. |
| R-70, R-71 | The qualifier and ledger are prose, and route confidence thresholds can be miscalibrated. | Medium | Medium | The qualifier is a grep-able marker; the question-status rule names three outcomes and design review verifies every `D<n>`; the tie epsilon is 0.01 and fixtures cover ranking and empty overlap. |
| R-72, R-73, R-74 | A scripted init can break on the explicit target requirement, formatted options can be mistaken for consent, and a project override can keep old question guidance. | Medium | High | The refusal names the targets and `--agents` before the first write; distribution evidence is separate from fresh-context review; the owner reviews effective overrides. |
| R-119, R-120 | A title suggestion can differ from the intended identifier, and exact-prefix invalid identifiers now yield no document. | Medium | Medium | The suggestion is advisory; the author confirms the identifier; callers consume the existing `Option` and the diagnostic names the fix. |
| R-129 | No-active guidance reads as a command to create a change, or an active change authorizes unrelated work. | Medium | High | The text recommends `givn-start` and states that the reported step applies only when continuing that change. |
| R-135, R-136, R-137 | Corpus drift can block the next gate, the projection can diverge from the archive merge, and the permanent corpus can carry an unplaceable feature. | High | High | The projection does not subtract pre-existing findings; one merge entry point serves both paths; `givn lint` names every finding and no automatic rewrite is attempted. |
| R-186 | A project coverage script can ignore `GIVN_COVERAGE_LEVELS` or the temporary report path variables, so a single-level scenario run executes both levels or writes outside the temporary paths; a runner that ignores `GIVN_FEATURES` measures the full corpus (R-101). | Medium | Medium | `givn coverage` always passes temporary report paths and never writes archive coverage files or `README.md` itself; single-level runs parse only the selected report and skip merge; the reference and coverage instruction document the environment contract, and scenarios record the received environment and verify archive files are unchanged. |
| R-187 | The coverage knowledge resolver and `givn knowledge check` read the same vault through two YAML parsers (`vaultdb-core`'s `serde_yaml` 0.9 and the CLI's `serde_yaml_ng`), so a frontmatter document one accepts and the other rejects can resolve differently. | Low | Medium | Both parse the YAML subset the vault schema uses; a record that fails to load refuses naming the file, and `givn knowledge check` remains the vault validation gate. |
| R-188 | `vaultdb-core` extracts wikilinks from full record content, including markdown bodies, and keys its graph by filename stem, so a naive use would pull unrelated acceptance criteria into a trace or merge two records that share a stem. | Medium | Medium | `coverage::knowledge` builds the graph over relation-only projections of each record and verifies every traversed hop against the source record type and the relation field; delta scenarios pin body-link isolation, aliased and section-anchored links, and the multi-hop chain, and unit tests pin malformed frontmatter and duplicate identifiers. |

### Config, Addons, and Skills

| ID | Risk | Likelihood | Impact | Boundary |
|---|---|---:|---:|---|
| R-50, R-51, R-52 | OpenCode, Claude, or a shell wrapper can change or drop the context that attribution reads. | Medium | High | Read payloads defensively, keep missing metadata non-blocking, retain environment fallbacks, and exercise a real transcript fixture and the RTK wrapper. |
| R-77, R-78 | The omp hook only rewrites commands that name a revision verb, and its E2E fakes the extension contract. | Low | Medium | The contract was validated against a real omp session; a spelling such as `git merge --no-edit` or `git cherry-pick` degrades to an ordinary unattributed commit. |
| R-79, R-80 | A project extension can contradict built-in guidance, and a committed direction-only file carries no content without Givn. | Medium | Medium | The extension renders under `## Project extension`; `local-only` commits no guidance and `versioned` names the command. |
| R-81 | Legacy coverage keys fail the parse. | Medium | Medium | The refusal names the unknown field and expected keys; the repair is manual. |
| R-82 | A project cannot purge generated agent files from reachable history in-tool. | Medium | Medium | Givn is report-only; a purge uses the project's own SCM tooling. |
| R-126, R-127, R-128 | Default addons can surprise a minimal init, a manual glossary move can leave two authorities, and a stale generated skill can survive or a custom file can be deleted. | Medium | High | The seven default-on addons are explicit; `--no-addons` and `givn addons disable <name>` are the opt-outs; scaffolding never overwrites; sync removes only recognizable generated output. |
| R-132, R-133 | An agent can delete the add-on lock or use a TTY override to bypass a gate. | Medium | High | A missing `config-lock.yaml` is treated as an older change; the override requires a TTY, a reason, and records the change in the lock. |

### Archive and SCM

| ID | Risk | Likelihood | Impact | Boundary |
|---|---|---:|---:|---|
| R-53, R-54, R-55 | Archive proof assumes proven archives are the only writer, review lacks fresh coverage until the receipt, and a user hook can reject an automated commit. | High | High | The archive is the only permanent-spec writer; review classifies from the latest evidence; a rejected commit is reported as an unproven staged tree. |
| R-63, R-64 | A root with both SCM markers is refused, and backend detection depends on external executables. | Low | Medium | The refusal names both markers; a nested project without a root `.git` entry and without `git` on PATH reports the missing executable when the marker is present. |
| R-65, R-66 | Fossil publication commits the whole dirty set, and the suite depends on the `fossil` executable. | Low | High | The SCM interface validates the clean-state witness and dirty set against publication paths; CI and `AGENTS.md` require the executable and scenarios fail loudly. |
| R-99, R-100 | The archive transition assumes one filesystem, and an interrupted merge can double-apply a delta. | Low | High | The rename is atomic; the receipt records completed and in-progress paths; retirement cleanup and tombstone writes are idempotent, and retries compare scenarios. |
| R-101, R-102 | A runner may ignore `GIVN_FEATURES`, and a synthetic batch commit can fake traceability. | Medium | High | The receipt records the features path and digest but not enforcement; a commit must exist, be reachable, and name the scenario or batch. |
| R-116, R-117 | The evidence allowlist is a trust boundary, and tested-content hashing adds I/O plus one schema 1 rerun. | Low | High | The allowlist is closed and named: change Markdown, evidence, narratives, personas, archive, history, Arc42, and README; `change-proof/v1` makes a boundary change a new scope; unreadable paths are named errors. |
| R-118 | Fossil's revision-content interface proves existence, not ancestry. | Low | Medium | The tested-content digest is the proof; Git uses `merge-base --is-ancestor`; the Fossil limit is stated. |
| R-124, R-125 | The review-context record is procedural, and its identity check is string-only. | Medium | High | The gate reads the review kind, rejects a self-review when independence is recorded, and requires differing author and reviewer ids; a legacy record keeps the reviewer-differs rule; a fake or conflicting id fails. |
| R-145 | Fossil entry kinds come from the check-in manifest. | Low | Medium | A failed read, malformed `F` line, or unknown hash length refuses before any write; fixtures assert executable and symlink entries. |
| R-184 | Clean-trunk guards `givn new` and `givn archive`; an agent can still commit change artifacts on the default branch or merge a change branch before archive because no commit hook enforces the boundary. | Medium | Medium | The start guard blocks a new change while the default branch carries an unarchived change; the archive guard requires `givn/<slug>`; refusal guidance names the exact archive and fast-forward merge sequence; `givn addons disable clean-trunk` is the explicit opt-out. |

### Record and Report

| ID | Risk | Likelihood | Impact | Boundary |
|---|---|---:|---:|---|
| R-83, R-85 | The record grows without bound, and best-effort recording can lose entries without failing the work. | High | Medium | The store is local and ignored; one warning, a dropped-event counter, and an `unknown` outcome make loss visible; pruning is D-23. |
| R-84, R-88 | The four reporters depend on external harness surfaces, and Claude reports missing timestamps, usage, and subagent usage. | Medium | Medium | The E2E fakes omp, opencode, and Claude; opencode's V2 plugin and Claude's asynchronous session record are read defensively; missing measurements render as not measured and are excluded from totals. |
| R-86 | The report needs a browser in a suite that had none. | Medium | Medium | One setup script installs Playwright, pinned in `e2e/browser/package.json`; the driver turns errors into failed steps; rendering is deterministic. |
| R-89, R-91, R-92 | The recorder's ignore write can dirty a versioned file, full mode grows fast, and full content carries sensitive material. | Medium | High | The ownership split forbids the write; the default `on` stores metadata; capture is opt-in, capped at 64 KiB per field and 256 KiB per entry, local, and ignored by both backends. |
| R-90, R-134 | The Maki reporter depends on its Lua surface, folder trust, manifest, and headless model exposure. | Medium | Medium | The real Maki 0.8.0 driver fails on a missing module or slot; `maki.model.get()` and a `LuaCtx` shift degrade to `unavailable`; folder trust and headless gaps do the same. |
| R-93, R-94 | Per-subagent logs depend on the harness reporting a session, and a large phase can flood the DOM. | Medium | Medium | Lanes are session groups and never invent parentage; sub-pixel aggregation applies at every zoom and scroll height is capped. |
| R-95, R-96 | Phase boundaries depend on recorded transitions in stores that may have none, and report state is a generation snapshot. | High | Medium | The dispatcher emits one transition per artifact appearance; the 2026-10-17 store had 472 entries and zero transitions; state and link snapshots are embedded and refreshed by rerendering. |
| R-97, R-98 | The proposal is the only ideation link, and phase markers are first-observed rather than historical. | Low | Medium | The link is used only when the topic exists; an empty group says no recorded activity and invents no phase; entries before the first marker are the opening phase; no duration is inferred. |
| R-103 | A derived usage marker can be double-counted, and error text can leak a secret. | Medium | High | The marker and parent link expose duplication; the analyzer skips derived entries; only the bounded first line is emitted. |

### Outline

| ID | Risk | Likelihood | Impact | Boundary |
|---|---|---:|---:|---|
| R-104, R-110 | The neutral model is the analyzer compatibility surface, and adapters depend on `syn` and the installed Python `ast`. | Medium | Medium | The contract suite covers the model; parser types stay in adapters; each file failure is a diagnostic. |
| R-105, R-108 | `syn` cannot expand item-position macros or read non-UTF8 files, and conditional compilation and test-module detection are incomplete. | Medium | High | The adapter declares the limits and names unsupported units; a parent `mod tests;` does not propagate `#[cfg(test)]`; the scenario fixes the counted-as-written behavior; a hint never claims exactness. |
| R-106, R-112 | Cohesion metrics use resolved same-unit edges and tuned thresholds, so hints can mislead. | Medium | Medium | Labels expose uncertainty; unresolved edges do not join methods; a false positive never blocks and `rules_version` makes tuning explicit. |
| R-107 | `syn` is a direct linked dependency with a binary-size effect. | Low | Medium | Measure with `cargo bloat` before and after; keep the parser in one adapter. |
| R-109, R-111, R-114 | The report rescans on every run, covers only requested roots, and supports five languages. | Medium | Medium | Run it per batch with narrow `--path` roots; Go and JSX sources are named and reviewed from source; no waiver is needed. |
| R-113, R-121, R-122 | The outline is structural evidence, not a runtime trace; the call tree is forward-only, and a `name_only` candidate can look resolved. | Medium | Medium | Leaves carry resolution, target, and visibility; `[ambiguous]` and `[name_only]` are explicit, LCOM4 ignores unresolved edges, and readers confirm against source. |
| R-115 | The outline JSON schema changed across versions. | Low | Medium | Every breaking change bumps the version once, up to schema 5; removed keys are absent; `resolution` is authoritative. |
| R-130, R-131 | Tree-sitter grammars and their C toolchain are production dependencies for `givn outline report` on Java, TypeScript, and JavaScript, and the Rust/Python evaluation can be mistaken for parity proof. | Medium | High | Grammars are pinned in `Cargo.lock`; upgrades rerun the differential fixtures; Rust uses `syn` and Python uses `ast`; a replacement needs a broader corpus. |

### Ise

| ID | Risk | Likelihood | Impact | Boundary |
|---|---|---:|---:|---|
| R-123 | The archive step-definition preflight is a path-and-token scanner, not a runner parser. | Low | Medium | It reads each binding expression whole; dynamic phrases are skipped; the path rule and prune sets are documented. |
| R-139, R-142 | The `e2e`/`source:` boundary is path-only, and a missing named path removes nothing. | Medium | Medium | The declaration is the contract; `givn ise clean` protects declared paths; the report names files removed so a typo is visible. |
| R-149, R-150, R-152 | The archive guard and `ise clean` read different content sets, a symlinked entry can be invisible, and an uncommitted declaration refuses the commands. | Medium | Medium | The clean-state witness and finalization revision align the readers; canonicalizing would disagree with `givn ise check`; the refusal names the path and revision. |
| R-155, R-156, R-157 | The coverage group can run an uninstrumented binary, copied rules can drift, and browser output can dirty the tree. | Medium | High | `measure-coverage.sh` exports the exact instrumented path; assertions compare product output; Playwright is pinned and a drift fails the gate. |
| R-158, R-159 | The qualification script runs the suite twice, and the package can acquire a registry or product dependency. | Low | Medium | The script is a maintainer check, not a gate input; the runner refuses a committed lock naming Givn crates. |
| R-163, R-164 | The Specification does not cover some repository files, and the toolchain pin can fail offline. | Low | Medium | Each difference is a `Rebuild finding`; a missing toolchain is a setup error; `nix build` uses nixpkgs and is out of scope. |
| R-165, R-166 | A worktree rebuild keeps prior implementation in history, and a runner can count scenarios differently. | Medium | High | Instruction-only enforcement with ADR-081's limit; the exact-count refusal names `component_executed` and the runner is corrected. |
| R-174, R-175, R-176 | The component result is count-based, the guidance backfill is textual, and `Rebuild execution` is self-reported. | Medium | High | The receipt binds the subject and corpus digest; the loader resolves defaults without the section; review flags a fresh-context claim without a fresh-context task. |
| R-177 | An agent records a one-off human request by editing `guidance.fresh_subagent`, changing the default for later changes. | Medium | High | The served guidance states the override never edits the configuration; design review flags a default edit made for a one-off request. |
| R-178 | The development record is best-effort and a local file or token can be copied, so a valid `ise clean`/`ise check` can be missing or unproven; the evidence proves a clean/check pair, not implementation provenance; a skip reason can be subjective. | Medium | High | The targeted `step` entry records `source: givn`, the declared command targets, the actual removed paths, the revision, the match states, and the change-instance token; a target with no matching removal, a later clean without a check, a missing, incomplete, agent-reported, or instance-mismatched entry is a named refusal, never a pass; the gate never runs the commands; the verification receipt and review cover behavior; design-review and review confirm the skip reason and the fresh-context record. |

### Release and Packaging

| ID | Risk | Likelihood | Impact | Boundary |
|---|---|---:|---:|---|
| R-27, R-28 | Automatic upgrade can commit a user-owned file, and the aggregate plan revision can fail after the managed revision. | Medium | High | Require a clean worktree, stage an explicit allowlist, expose the diff, and never reset history; report remaining files. |
| R-29, R-30 | A project can treat `givn_config_version` as migration proof, and a future catalog can contain a broken edge. | High | High | The 1.0 baseline ships no pre-1.0 route; validate schema, IDs, versions, assets, and paths, and fail once a route starts. |
| R-31, R-33 | Bundle phases can be treated as concurrent changes, and force-staging an ignored path can include unrelated content. | Medium | Critical | Materialize one aggregate change with sequence numbers; resolve individual paths, force only under `versioned`, and never stage directories or `AGENTS.md`. |
| R-41, R-42 | The `port_env` port can be claimed between probe and bind, and signal forwarding is unix-only. | Medium | Medium | Accept the narrow race and report early exit or timeout; a Windows server product gets a preflight refusal. |
| R-43, R-44, R-45 | A project can spoof `product_type: library`, signal forwarding reaches only the direct child, and the run contract is a durable public obligation. | Medium | High | The declaration is versioned and visible; start commands should use `exec`; ready line, exit codes, and signals are pinned by `run-execution` scenarios. |
| R-75, R-76 | Changelog dedupe can merge identical release notes, and the release base guard requires a matching tag. | Low | Medium | Revisions share the release-note subject; the guard names the missing tag and stops before mutation. |
| R-185 | The version gate blocks every project command on a stale configuration, including read-only inspection, and an older binary or manual marker edit can still bypass it; global help/version/completions and hidden attribution helpers are exempt. | Medium | Medium | The refusal names both versions and `givn upgrade`, global commands stay available, and the gate runs before history/dispatch with no writes; the marker is a compatibility boundary, not proof that configuration format is valid. |

## 11.2 Deliberate Technical Debt

Rows follow the subsystem order above.

| ID | Debt | Current state | Repayment |
|---|---|---|---|
| D-1 | No `givn migrate` from OpenSpec. | Clean break is current. | Add a reviewed migration command if demand justifies it. |
| D-4, D-5, D-6, D-7 | `givn new` writes the placeholder, checks the change before `givn/`, rejects `-foo` differently from `-- -foo`, and `givn init` does not create `givn/artifacts/`. | Characterized CLI behavior. | Add a reviewed template delta and reorder or unify the checks if the distinctions matter. |
| D-8, D-9 | Replaced docstrings may lose delimiter formatting, and Rule-nested checks use direct-scenario traversal. | No nested `Rule:` scenario is in the current corpus. | Carry source formatting and extend traversal before a nested `@e2e` enters the frozen corpus. |
| D-13, D-17 | ADR qualification has no semantic validator, and the README legacy matcher hard-codes old placeholder text. | Review applies the policy; detection is exact-text. | Add a validator only if runtime enforcement is justified; update the matcher with scaffold wording. |
| D-18, D-19 | The visual gate checks markers and presence, and state evidence is per state and viewport rather than per scenario. | Assertion quality and persona judgment are guidance-level. | Keep implementation evidence authoritative; add runtime checks only if justified. |
| D-20, D-21 | The guidance reference check grades rooted backticked references, and per-target coverage checks only one source. | Known dead references were rooted; the check closes zero-contribution blindness. | Root wording and widen to per-skill comparison only after evidence or an incident. |
| D-22, D-23 | The record has no repair path and no pruning, compaction, or retention. | Recording is best-effort; the store is local and ignored. | Add a spool or retention command only if the gap notice or store size justifies it. |
| D-24, D-25 | The outline report has no stored classification and its usefulness is judged manually. | No stale watchlist or frozen rules version. | Add comparison or aggregation only if trend evidence becomes necessary. |
| D-26, D-27 | The report cannot judge responsibility or call order, and the outline is a per-component call tree, not a project graph. | The tool is deterministic and offline; callers are never printed. | Keep review questions authoritative; add a reverse view only if source confirmation cannot reconstruct callers. |
| D-2 | Release binaries, Homebrew, installer, and target matrix are not wired. | crates.io and the GitHub release work. | Implement and verify each channel before claiming it. |

D-28 is resolved: the advisory `e2e` dependency-edge finding was removed with `src/e2e_boundary/`, so no Cargo manifest is read and no ecosystem-specific reader is missing.

## 11.3 Post-1.0 Backlog

This is the concrete backlog for work deferred past 1.0. It is not a release
policy and carries no target release.

| Item | Evidence | Effect if left | Why deferred |
|---|---|---|---|
| Matching quality for duplicate and overlap evidence | `src/overlap/analysis.rs`, `src/overlap/fingerprint.rs`, R-104/R-105 | Structural matching stays a deterministic heuristic; similar scenarios can be missed. | Matching is explainable and advisory; a semantic model needs evidence that the heuristic is insufficient. |
| Outline coverage, adapters, and workspace discovery | `src/outline/scan.rs`, `src/outline/analyzer.rs`, R-111/R-114 | Production outside the requested roots and Go/JSX files get source assessment only. | Rust/Python/Java/TypeScript/JavaScript cover the current codebase; another language needs a grammar and a mapping. |
| Outline metric parity and unavailable measurements | `src/outline/metrics.rs`, `src/outline/report.rs`, R-106/R-112 | LCC is absent and TCC stays a hint; complexity or nesting can be unavailable. | The report must not invent a metric; LCC needs a reviewed definition. |
| Interrupted or concurrent recording recovery | `src/history.rs`, `src/cli/history.rs`, D-22/D-23/R-85 | A killed flush, unwritable store, or overflow loses entries; the report shows a gap. | Recording must not block work; repair needs an incident showing the gap notice is insufficient. |
| Optional Gherkin and YAML extensions | `src/gherkin/merge.rs`, `src/gherkin/usecase_md.rs`, `src/config/overlay.rs` | `Rule:` publication, non-English dialects, and some flow-style YAML are refused. | Supporting them needs a content model and preservation tests. |
| Optional probes and custom artifact instructions | `src/cli/run.rs`, `src/config/manifest.rs`, `src/cli/instructions.rs` | Readiness is HTTP-only; a custom artifact without an instruction has no guidance. | No current consumer needs another protocol or instruction source. |
| Internal cleanup: dormant SCM history operations | `src/scm.rs` | Dead backend methods confuse future readers. | Removal is safe only after confirming no test or adapter depends on them. |
| Minor findings from review closure | Current and archived `review.md` files | Small naming and style observations accumulate. | They are not acceptance blockers; collect them here. |

*[Architecture documentation index](README.md)*
