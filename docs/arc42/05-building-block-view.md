# 5. Building Block View

## 5.1 Level 0: System

`givn` is one Rust CLI crate. It reads embedded defaults and project-local
configuration, changes lifecycle artifacts, invokes configured commands at gate
points, generates skills for selected agent targets, and produces deterministic
specification, archive, record, and advisory structure evidence.

## 5.2 Level 1: Crate Structure

```mermaid
flowchart TD
    G[givn CLI crate] --> CLI[cli modules]
    G --> CFG[config modules]
    G --> GH[gherkin modules]
    G --> O[overlap modules]
    G --> HOOK[hooks and integrity]
    G --> STATE[state]
    G --> SCM[scm backend selection]
    G --> GIT[git worktree wrapper]
    G --> FOSSIL[fossil checkout wrapper]
    G --> PROOF[proof receipts and runner results]
    G --> HIST[development record and report]
    G --> SKILL[skills renderer and targets]
    G --> ASSET[embedded assets]
    G --> TEST[repository component test level]
    G -. excluded from the published crate .-> E2E[e2e acceptance package]
    G --> SPEC[spec inventory, ownership, routing]
    G --> SP[specification path and overlap helpers]
    G --> ISE[working-tree rebuild]
    G --> READ[outline analysis and report]
    READ --> INTERFACE[SourceAnalyzer Component interface and neutral model]
    INTERFACE --> SYN[syn adapter]
    INTERFACE --> PYA[python ast adapter]
    INTERFACE --> TSA[tree-sitter adapter]
    CLI --> CHECK[mandatory check and archive gates]
    CLI --> ISE
    CLI --> RUNBLK[run-declaration validation and run executor]
    CFG --> GRAPH[manifest overlay, commands schema, facet cascade]
    CFG --> SP
    CHECK --> SP
    PROOF --> SP
    ISE --> SP
    ISE --> SCM
    ISE --> GH
    GH --> MERGE[delta parsing and merge]
    O --> FINGER[Fingerprint evidence]
    GH --> UC[use-case and fragment parser]
    CLI --> UC
```

## 5.3 Production Responsibilities

| Building block | Responsibility |
|---|---|
| `main.rs` | Parse `clap` commands, dispatch, install the development recorder, and map results to process exit. |
| `lib.rs` | Re-export the CLI and history modules for the binary and tests. |
| `cli::init` | Create `givn/{specs,changes,archive}`, write config and commands scaffolds, enable every addon whose declared default is on unless `--no-addons`, prompt/parse agent targets, scaffold addon files, sync, and report `givn-start` as the entry point. A sync failure exits non-zero with the failed destination and leaves the scaffold for retry. |
| `cli::new` | Validate change id, create a change directory, scaffold proposal unless skipped, and write `.givn-skip` when requested. |
| `cli::instructions` | Resolve artifact instructions and non-artifact policy/step instructions through the project-overrides-first cascade, serving an addon-bound id only while its addon is effective; render addon conditionals; append project extensions; append the configured Ise guidance to `design`, `ise`, and `steps` while `ise` is effective; return text or JSON; provide context-aware state and request-routing guidance without an id. The no-active path recommends `givn-start` and names `givn new` as the direct alternative. Domain-skill routing depends only on the `domain_modeling` addon. The policy id set includes the six stack instruction ids (`steps-rust`, `steps-python`, `steps-node`, `steps-java`, `steps-go`, `steps-ruby`), which resolve with no change context and appear in the unknown-id refusal's known list (ADR-077). |
| `cli::lint` | Parse features, report WIP/PENDING, run the default overlap scan with exit precedence 1, 3, 2, 0, project the accepted corpus for `--change` and report interaction-inventory findings, report advisory seed and persona findings, run the Ise-configuration health pass in the default scope (a missing-path finding for both `keep:` and `e2e:` entries, unretained `.feature` files, and `e2e:`/`source:` overlaps, plus one blocking schema error) through `spec_paths`, and classify every finding as `advisory`, `finding`, or `blocking`. Runs no tests. |
| `cli::check` | Run explicit mandatory checks for tasks/review and configured post hooks. Review runs integrity, the run declaration, change-scoped lint, overlap, retirement, routing, receipt, and scenario-commit checks; it executes no suite. Tasks loads `givn/ise.yaml` and refuses an `e2e:`/`source:` path overlap when the change lock has `ise` effective, runs each applicable delta test level, and writes the receipt. The retained corpus is read from `verify.features_path`. Also serves `check rules` (generated agent-file cleanliness; the command name is retained, and the `rules:` key controls generated agent files). |
| `cli::ise` | Render the `ise clean` report (`Backend`, `Base revision`, `Removed` or `Would remove`, `Kept specification`, `Next`) and the `ise check` comparison lines (`Specification`, `Retained files (keep)`, `End-to-end tests (e2e)`, and `Changed outside scope`, each frozen set `match` or its counts with `-`/`+` path lines), and map refusals and frozen-set drift to exit 1 while leaving outside-scope changes advisory. |
| `ise` | Own the `ise` gate, the `keep:`/`e2e:` path matching, and the report types. `clean` resolves the removal set from the tracked paths under `source:` minus the `keep:` and `e2e:` entries and `givn/ise.yaml`, refuses an all-empty Ise configuration and every non-removable path (including a submodule) before the first deletion, deletes the set, and prunes empty parents. `check_since` reads the base Ise configuration and tracked paths, classifies every base Specification and End-to-end path as `changed`, `missing`, or `present` through filesystem metadata and bytes, scans the working-tree content paths for newly added Specification or End-to-end files, and reports changes outside the declared rebuild scope as an advisory count with path lines. An entry of `.` covers every project path. `units` supplies the retained component execution-unit count from `verify.features_path` to `ise::adopt`. `cli::ise` renders the two frozen sets and the advisory outside-scope line. |
| `ise::adopt` | Read the design's Ise rebuild decision through the shared markdown normalizer (fenced examples and comments ignored, bold and wrapped values accepted). A design with none of the three axes records no rebuild; a design with any axis must carry all three with valid values, and a typo or missing axis is refused. Resolve `adopted_component_test_level` from the change lock, the design outcome, and the retained execution-unit count, and give `proof`, `cli::check`, `cli::archive`, and `cli::status` one applicability predicate. |
| `cli::test_result` | Write the four-count runner result to `GIVN_RESULT_FILE` for simple runners. |
| `e2e/` package (repository test building block) | Hold the End-to-end (E2E) runner, every `@e2e` step definition, the fixtures, the browser driver assets, and a committed lockfile in a standalone workspace that links no product crate; reach the product only through the binary named by `GIVN_BIN`. |
| Acceptance support (`tests/common/`) | Drive the built binary against fixture projects; grade file references in installed guidance; grade instruction-id directions in served instruction and effective addon instruction text with `instruction_references` (each id resolved as the CLI resolves it: a policy id with no change context, an artifact id in a change context the CLI auto-selects when the direction names none; a policy id carrying `--change` is a finding, an artifact id without one is not), and grade stack composition as served text presence and absence rather than by line count. |
| `proof` (with the check/archive adapters) | Capture stable verification inputs, validate fresh runner results, persist change and archive receipts (the change receipt records per-test-level `test_levels` and `test_level_evidence` and stays readable when a historical receipt carries retired fields), classify receipt freshness against the delta test levels and the archive corpus, and classify archive provenance. |
| `cli::archive` | Check preconditions and receipt freshness; while `ise` is effective, refuse a missing or unreadable Ise configuration, an `e2e:`/`source:` overlap, or a `keep:` or `e2e:` entry the change move would isolate, naming the entry, the moved path, and the archived path to declare instead; run structural gates; project and check the interaction inventory before mutation; publish the merged candidate; move the change with one rename; recheck the merged permanent inventory before verification; run non_e2e and e2e test levels and the optional coverage gate; refresh managed README blocks; guard finalization; publish the proven receipt. Persists successful test-level evidence for reuse. |
| `cli::status` | Render manifest-aware filesystem state, optional flags, gates, and unproven archive candidates with the resume command. |
| `cli::history` | Read one scope's record; serve `history settings` as a non-recorded query; own the intake contract and its bounds/mode enforcement; map Claude's process-per-hook payloads into record events. |
| `cli::timeline` | Build the report model for one change/topic/project and render one self-contained HTML file; omit the recorder's own command entries; enforce the 8 MiB content budget. |
| `cli::eject` | Materialize an embedded facet, skill, or manifest into project-owned `givn/` content. |
| `cli::commit` | Reject an empty or unsafe explicit path selection, select the backend, stamp optional attribution, and create one revision with exactly the selected paths. |
| `cli::readme` | Scaffold the README from the marked template with development and run managed blocks; run the deterministic completeness check; parse and refresh unique ordered managed marker pairs while preserving surrounding bytes. |
| `config::lock` | Record the effective add-on values when a change starts, compare them at review/archive, resolve whether the change's locked set has `ise` effective, and record an operator override. A missing lock means an older change and is skipped. |
| `cli::addons` | Consume the `config::addons` registry, toggle addon flags against per-addon declared defaults; each registry entry declares its addon materialization (scaffolded paths, a managed block, and the generated skill name); scaffold fixed `docs/arc42/` files, the standalone `docs/glossary.md` and `docs/domain-model.md`, and `givn/ise.yaml` without overwriting existing files; report effective defaults together with the observed materialization state, one literal suggestion per difference, and a project-owned Ise configuration, writing nothing. |
| `cli::skills` | `sync` regenerates selected skills, integrations, `AGENTS.md` blocks, and ignore state, then reconciles old commands and disabled addon skills; `targets add` edits only the targets line and syncs. |
| `cli::agents_block` | Append/replace/remove one named fenced block in `AGENTS.md` while preserving all surrounding content. |
| `cli::project_hint` | Keep the unconditional `givn-project` block current. |
| `cli::attribution` | Stamp commit messages from optional runtime attribution, format Claude Bash hook responses, and install the checked-in Git hook with a local dispatcher. |
| `cli::upgrade` | Refresh managed config comments, preserve uncommented overrides, validate retired/misplaced settings, and dispatch the managed upgrade. |
| `cli::migration` | Load and validate the release migration catalog; resolve ordered future routes; enforce the clean-project-working-tree checkpoint; calculate the managed-path allowlist, including an Ise configuration this upgrade scaffolded or backfilled with the default guidance block or the missing `default_rebuild` line, and never a document the backfill leaves untouched; create the managed revision and an aggregate plan when a route exists; report partial publication honestly. |
| `cli::run_block` | Validate the `run:` declaration with deterministic rules R1–R10 and produce labeled findings for review and archive. |
| `cli::run` | Resolve the start plan, execute the declared command, probe readiness over `std::net`, print the ready line, forward child exit codes, and forward SIGINT/SIGTERM on unix. |
| `cli::outline` | Gate `givn outline report` on the outline addon at runtime, resolve the production roots, run the neutral analysis, and select human/JSON output or the explicit `--out` path. |
| `outline` | Orchestrate production-source discovery, neutral analysis, call-shape resolution, per-component call-tree rendering, shared metric hints, classification, and human/JSON rendering. No action, recommendation, verdict, or gate. |
| `outline::resolve` | Resolve every call against the callee's call shape. A candidate is accepted only when its owner matches the evidence; an unknown receiver stays `name_only`, multiple compatible methods are `ambiguous`, and a contradictory qualifier is `external`. Only resolved same-unit edges join methods for LCOM4. |
| `outline::analyzer` and adapters | Define the `SourceAnalyzer` Component interface and neutral `Analysis` contract; `syn_adapter` parses Rust in-process; `python_adapter` starts a standard-library `python3` `ast` extractor only when a `.py` file is in scope; `tree_sitter_adapter` parses Java, TypeScript/TSX, and JavaScript in-process with bundled grammars. Parser types stay inside each adapter; per-file failures are diagnostics. |
| `config::manifest` | Define artifact, apply, verify, coverage, addon (declared default), hook, run, and retirement data structures. |
| `config::addons` | Own the addon registry: each addon's declared default, consumed by `cli::init`, `cli::addons`, `config::lock`, and `skills::render`. |
| `config::ise` | Load `givn/ise.yaml` through the one strict read-only schema: `keep:`, `e2e:`, and one `source:` list, plus one optional `guidance:` mapping resolved to an `IseGuidance` value (`scope`, `access`, `outcome`, `fresh_subagent`, `default_rebuild`) with defaults when omitted, with unknown, repeated, missing, unsupported, or out-of-project elements refused by name. Two entry points share it: the file loader, and `from_content`, which parses a base revision's bytes for `givn ise check` with the same schema, normalizer, and error variants. One pure text transform, `backfill_guidance`, returns the default `guidance:` block for a block-style document that lacks the key and inserts the missing `default_rebuild` line and its comment inside an existing block-style `guidance:` block; a flow-style or unparsable document, or a block without a locatable guidance key, returns no change. |
| `spec_paths` | Own the bounded project walk (excluding version-control, build, dependency, cache, archive, and active-change trees), the shared glob and parent matcher, the content-entry hash rule, and the pure `e2e`/`source:` path-overlap check. Consumed by `cli::lint`, `cli::check`, `proof`, `ise`, and `cli::archive`; no package manifest, dependency graph, or import is read. |
| `config::overlay` | Apply `givn/config.yaml` policy/graph overlays and the dedicated `commands.yaml` schema; expand Arc42; validate graph references/cycles; resolve targets, the tool-integration policy (`rules:` key), and record mode. |
| `config::cascade` | Resolve project override assets before embedded core or addon assets. |
| `config::extensions` | Load the `extensions:` map, warn and drop unknown ids or malformed entries, and append the marked project-extension section. |
| `config::render` | Render the managed `config.yaml` scaffold. |
| `skills::render` | Render skill templates and addon-conditional sections from one known-addon map. |
| `skills::targets` | Resolve selected targets; write skills; install per-target attribution/reporter integrations and merged Claude/Maki configuration; reconcile legacy commands, disabled addon skills, retired generated explore skills, managed paths, and AGENTS blocks. Retired exploration output is removed only when recognizable; project content is preserved with a manual notice. |
| `skills::rules` | Resolve the tool-integration policy, write file-precise ignore entries in both destinations, transition tracked agent files to local-only without deleting files, and report tracked/reachable-history occurrences. |
| `gherkin::parse` | Parse feature files, collect WIP and E2E tags, and recursively collect `.feature` paths. |
| `gherkin::content` | Encode executable feature content for preservation and duplicate comparisons; preservation selects `@e2e` scenarios and hashes their title and executable content per feature file. |
| `gherkin::usecase_md` | Parse strict `usecase.md` and `fragment.md` documents, identities, goals, interactions, Personas, and typed relationships; collect schema diagnostics in one pass. |
| `gherkin::interaction` | Validate interaction inventories against capabilities and feature files against the declared capability list on a `SpecCorpus`, including a projected in-memory corpus. |
| `gherkin::delta` | Interpret delta tags, operation defaults, and capability identity. |
| `gherkin::merge` | Validate delta preconditions and merge scenario blocks into permanent specs. |
| `overlap::fingerprint` | Produce masked assertion sequences and best-effort exit/contains/table/DONE/TTY facts. |
| `overlap::analysis` | Find title duplicates, shape matches, subsets, long scenarios, overlap classifications, and net-delta receipts. |
| `overlap::disposition` | Validate overlap classifications for deterministic overlap findings; the module name is retained. |
| `hooks` | Execute configured hooks with `GIVN_FEATURES`; built-in hook names are resolved and cannot be made allow-failure. |
| `integrity_hook` | Check revision-identifier/task evidence, promised step files, Arc42 affected-file edits, coverage configuration, the README impact decision, and the visual review contract. |
| `review_context` | Parse `Review kind`, `Author`, and `Reviewer context`; reject an independent proposal satisfied by a self-review, a reviewer equal to the author, and disagreeing design-review/review contexts. |
| `scm::Backend` | Select Git or Fossil at the project root; expose revision identity, clean-state witness, content paths, selected-path publication, revision content, and history/revision operations used by tests and future adapters. `revision_files` returns `RevisionEntry` (path, kind, executable) for every tracked path, so the `ise` commands read one shape on both backends. |
| `git` | Git backend: root-bound worktree checks, clean-state witness, HEAD resolution, selected-path commit (`git commit --only`), allowlist staging for managed upgrades, and revision-content checks; `ls-tree` modes yield the revision entry kind and executable bit. |
| `fossil` | Fossil backend: revision identity, clean-state witness including `EXTRA`, witness-bounded publication, allowlist staging, revision-content checks, explicit selected paths for `givn commit`, and check-in manifest reads for the revision entry kind, executable bit, and symlink flag. |
| `proof` | Change and archive receipt schemas, fail-closed runner-result parsing, tested-content binding, evidence-path predicate, freshness classification, archive provenance, and reusable test-level evidence. |
| `history` / `cli::history` | Own the record entry schema, the append-only local store, scope resolution, capture modes and bounds, the recorder, ignore entries, and the intake. |
| `state` | Derive status from artifact paths, markers, skip files, and the manifest graph; expose archive provenance. |
| `spec::merge_plan` | Build the ordered delta-to-permanent plan, produce merged feature text through one shared merge function, write it through the thin file writer, and delegate narrative overlay and retirement to `SpecCorpus`. Shared by publication and projection. |
| `spec::corpus` | Read the direct use-case/fragments documents and feature files into an in-memory `SpecCorpus` with project-relative paths; own narrative overlay and capability removal. |
| `spec::projection` | Read the permanent specifications into a `SpecCorpus`, overlay a change's accepted deltas and narratives, run the interaction-inventory and undeclared-capability gates, and return findings with project-relative paths. No temporary directory. |
| `spec::owner` | Resolve capability ownership across use cases and fragments. |
| `spec::routing_table` | Parse referenced and delta narratives once, collect routing errors, and group the report by document. |
| `spec::route` | Rank advisory capability-routing candidates with ownership-weighted evidence and an explicit no-signal verdict. |
| `spec::tree` | Walk the permanent corpus by group and capability. |
| Embedded attribution assets | Provide `.githooks/commit-msg` and the generated OpenCode/Claude/omp/Maki integrations. |
| Embedded reporter assets | Provide one reporter per supported harness: omp, opencode, Claude Code, and Maki. |
| Embedded `ise` instruction asset | Provide `assets/instructions/ise.md`, served as the `ise` policy instruction while the addon is effective and compiled into the binary with the other assets. |
| Embedded workflow report asset | Provide the self-contained report document with inline CSS, JavaScript, and SVG; no third-party JavaScript, CDN, build step, or remote resource. |

## 5.4 Repository-Owned Acceptance Blocks

The Cucumber test binary contains regular step modules and separate compiled-CLI
E2E step modules. They invoke the public binary in temporary project roots. They
are test building blocks, not production modules, and are intentionally owned by
this repository. The `ready_fixture` harness-false test target is a test-only
child process that binds a port, answers a readiness path, and can self-exit or
trap signals; it exists so `givn run` scenarios exercise a real HTTP-ready
product without shipping any test surface in the binary.

## 5.5 Dependencies

| Dependency | Use |
|---|---|
| `clap`, `clap_complete` | CLI parsing and shell completion |
| `dialoguer` | Interactive agent-target selection in `givn init` |
| `serde`, `serde_yaml_ng`, `serde_json` | Manifest, config, record, and machine-readable output |
| `gherkin` | Feature parsing and AST access |
| `syn` | Rust source parsing in the first `SourceAnalyzer` adapter; parser types confined to `syn_adapter/` |
| `anyhow`, `thiserror` | Application context and typed errors |
| `rust-embed` | Embedded defaults and addon assets |
| `quick-xml` | Cobertura coverage parsing |
| `sha2` | Tested-content and verification digests |
| `libc` (unix) | Signal forwarding and process-group control in `givn run` |
| `tempfile` | Test fixtures and temporary test directories; no production archive gate depends on it |

*[Architecture documentation index](README.md)*
