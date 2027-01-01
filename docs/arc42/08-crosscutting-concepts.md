# 8. Cross-cutting Concepts

Mechanisms shared by the lifecycle, generated guidance, and gates. Source code
wins where an older ADR disagrees. Chapter 6 owns command order;
[the reference](../reference.md) owns keys and defaults.

## 8.1 The Cascade Engine (Override Files)

Every facet resolves project content first, embedded content second:

```text
1. project override under givn/artifacts/<id>/
2. embedded core or addon asset in the binary
```

Templates, instructions, and skill assets override under `givn/artifacts/<id>/`.
Ejection is per facet; `givn eject` fills a missing path and only `--force`
replaces a file. An override survives a binary upgrade.

## 8.2 Manifest and Overlay/Patch

```text
embedded default-manifest.yaml      graph, defaults, sentinels
  + givn/config.yaml                policy, structure, addons, targets
  + givn/commands.yaml              verify, coverage, run
  = effective manifest

givn/ise.yaml                       separate authority, read-only loader
givn/changes/<id>/config-lock.yaml  per-change addon record
```

| File | Parser | Owns |
|---|---|---|
| `default-manifest.yaml` | embedded loader | graph, defaults, sentinels |
| `givn/config.yaml` | generic overlay plus scaffold, strict `user-interfaces` and `visual-approval` readers | addons, artifact and `apply:` patches, `post`, `skills.targets`, `rules`, `record.mode`, `extensions`, `user-interfaces`, `visual-approval` |
| `givn/commands.yaml` | dedicated schema | `verify`, `coverage`, `run` |
| `givn/ise.yaml` | strict read-only loader | `keep`, `e2e`, `source`, optional `guidance` |
| `config-lock.yaml` | lock reader | effective addon values (an off `ise` is omitted), frozen `user-interfaces`, frozen `visual-approval`, operator overrides |

Patches key on `id`: merge field by field, append new, `remove: true` drops;
`requires` forms the lifecycle DAG, `optional` affects completion, and
`apply.requires` sets the archive gate. A dangling reference or cycle refuses the
graph, and a key in the wrong authority is refused by name.

`ise.yaml` is not an overlay: one read, strict keys, no write except a
seeded missing-file scaffold and the one-time guidance backfill. Archive refuses a
missing file, an `e2e:`/`source:` overlap, and an entry that would match nothing
after the move ([details](../reference.md#givniseyaml)). `addons.arc42` adds a
required `arc42-docs` artifact after `design`.

## 8.3 The Gherkin Delta Model

The `.feature` file is the behavior specification. Active changes use:

| Tag | Level | Meaning |
|---|---|---|
| `@givn.delta` | Feature | active delta |
| `@givn.added` | Scenario | append on archive |
| `@givn.modified` | Scenario | replace a same-title permanent scenario |
| `@givn.removed` | Scenario | delete a same-title permanent scenario |
| `@wip` | Scenario | unfinished implementation |

```mermaid
flowchart LR
  D["delta feature, @givn.delta"] --> P{"operation"}
  P -->|"none or @givn.added"| A["Added"]
  P -->|"@givn.modified"| M["Modified"]
  P -->|"@givn.removed"| R["Removed, placeholder required"]
  A --> C["merge plan"]
  M --> C
  R --> C
  C --> V{"preconditions hold?"}
  V -->|no| X["refuse before mutation"]
  V -->|yes| O["permanent text, @givn.* stripped"]
```

**Step definitions are durable source.** Archive never copies, merges, or
deletes a step file, and it refuses a phrase bound by a delta step file but not
by the permanent tree before mutation and before verifying an unproven candidate
(text-level; chapter 11, R-123). Merge keeps the permanent header and renders a
changed scenario from the AST.

### 8.3a Normative Authoring Guidance

`specs` is the only normative source for interaction inventories and E2E
evidence; `dialog` for user-facing questions. See [the workflow](../workflow.md).

### 8.3b Machine-readable Instruction Contract

`givn instructions <artifact> --json` emits exactly `id`, `generates`,
`requires`, and the resolved `instruction`, with addon flags applied and the
project extension appended. A policy id emits empty arrays.

### 8.3c Projected Interaction Integrity

| Finding | Condition |
|---|---|
| `undeclared_capability` | a feature is absent from `## Capabilities`, or features exist without a document |
| `usecase_interaction_invalid` | a declared capability has no feature |
| `interaction_mismatch` | a delta capability cannot be placed in the projected corpus |

`spec::projection` gates an in-memory corpus in both directions after the merge
plan; review, change lint, and archive report its findings. Pre-existing drift
is not subtracted: a red corpus is not a baseline.

## 8.4 Project Directory Layout

The layout, including `config-lock.yaml`, `history/`, `personas/`, `ideation/`,
`evidence/`, `verification/`, and `results/`, is owned by
[the generated project layout](../reference.md#generated-project-layout).

## 8.5 The Behavior Batch

```text
TESTS:    bind the scenarios; observe a meaningful RED for new behavior
GREEN:    implement the minimum code following design constraints
REFACTOR: clean up without changing behavior, optionally using the outline
COMMIT:   one coherent completed batch, explicit paths
```

- **RED must be assertion RED.** Discovery, binding, or fixture failure is setup
  failure.
- **Existing protection is valid.** Record it as such and make no edit.
- **Evidence is recorded, never reconstructed.** The commit subject is the
  release note; `tasks.md` holds status and the revision.
- **`@e2e` tags are immutable.** Change lint and review catch removal.
- **Design deviation stops the batch.** Update `design.md` and rerun review.

### 8.5f Permanent Duplicate Audit

`givn spec duplicates` reads permanent scenarios with no stored state: exact
behavior plus Fingerprint structural evidence.

## 8.6 Filesystem-derived State

| Layer | Value | Meaning |
|---|---|---|
| filesystem | absent | `Pending` |
| filesystem | partial | some paths exist, or `tasks.md` has unchecked boxes |
| filesystem | present | all ordinary paths exist, or the required marker is present |
| filesystem | skipped | id in `.givn-skip`; counted as satisfied |
| receipt | absent / `pending` / `proven` | never moved / moved, not proven / verified and published |

`state` walks the manifest graph; `apply.requires` sets the archive gate. An
active change and a pending candidate coexist only after an interrupted
transition: recoverable when their artifacts match byte for byte, corrupt
otherwise.

## 8.7 Skill and Agent-File Generation

| Surface | Generated? | Authority |
|---|---|---|
| `SKILL.md` per target | rewritten on sync | trigger metadata, orchestration, an instruction direction; no policy body |
| served instruction | rendered at call time | embedded asset plus addon condition plus project extension |
| `AGENTS.md` blocks | fenced blocks only | `givn-project` always (first insertion below the leading level-one heading, or at the top), `communication-policy` when enabled |
| tool integration | on shell targets | attribution hook or reporter |

Targets are `.opencode/`, `.agents/`, `.claude/`, `.omp/`, and `.maki/`, each
receiving `skills/<name>/SKILL.md`. Extensions are additive; `skills.targets`
persists the selection; `givn-start` is the entry skill.

`rules: local-only` (default) keeps generated files out of the repository through
a fenced ignore block plus a local exclude; `versioned` removes the block.
`givn check rules` exits non-zero on a released violation.

The Claude Code hook registrations follow the active policy: synchronization
merges the attribution and development reporter hooks into
`.claude/settings.json` under `versioned` and into
`.claude/settings.local.json` under `local-only`. Only the selected file is
read, merged, or written; the other file stays untouched. Under `versioned`
the managed-upgrade allowlist stages the shared settings file and never stages
the local one, while the ignore entry for the local settings file stays in the
local-only fence.

## 8.8 Error Handling and Exit Codes

| Command | Code | Condition |
|---|---|---|
| `givn lint` | `0` | clean, including advisory seed, persona, and Ise placement findings |
| `givn lint` | `1` | parse error, invalid use-case document, interaction mismatch, undeclared or unplaceable capability, malformed `givn/ise.yaml` |
| `givn lint` | `3` | duplicate scenario title, empty feature |
| `givn lint` | `2` | `@wip` or pending |
| other | `0` / non-zero | success / failure |

Precedence is `1 > 3 > 2 > 0`; shape, subset, and long-scenario findings are
warnings.

## 8.9 Coverage Gate

Two project-owned commands produce a distinct non-E2E and E2E Cobertura report
and one fresh merged report ([shapes](../reference.md#givncommandsyaml)). Givn
validates both, requires them to differ, and validates the merge before
publishing; arithmetic belongs to the project. A failure leaves the candidate
unproven, and a zero branch denominator renders `n/a`.

The coverage command environment is shared by the archive gate and
`givn coverage`:

| Variable | Archive gate | `givn coverage` |
|---|---|---|
| `GIVN_FEATURES` | `givn/specs` (relative) | temporary filtered feature corpus (absolute) |
| `GIVN_COVERAGE_LEVELS` | not passed (script default `both`) | `non-e2e`, `e2e`, or `both` |
| `GIVN_COVERAGE_NON_E2E_PATH`, `GIVN_COVERAGE_E2E_PATH`, `GIVN_COVERAGE_OUTPUT_PATH` | configured project paths (relative, no `..`) | temporary paths under the run's `TempDir` (absolute) |

Scenario coverage (`givn coverage`) selects scenarios with path selectors
(feature files or directories, default `verify.features_path`), a boolean tag
expression (`and`, `or`, `not`, parentheses, `@tag`; feature tags apply to every
scenario), repeatable case-insensitive title substrings, and repeatable
`--knowledge <ID>` selectors that require the kokomo addon and resolve
knowledge vault records through the canonical relations to sorted unique `AC-*`
IDs. The vault is loaded through `vaultdb-core`, and the link graph is built
over relation-only projections of the records, so a wikilink in a record body
or in a field the schema does not mark `coverage_trace: true` creates no edge;
a traversed hop counts only when the source record type and relation field
match the typed edge set the projection recorded. The traced relation fields
come from `knowledge/vaultdb-schema.yaml` when the project carries one and
otherwise from the embedded addon schema. A scenario matches a knowledge
selector when one inherited tag
equals a resolved acceptance criterion ID; knowledge IDs combine with OR.
Same-kind selectors combine with OR and different kinds with AND; at least one
selector is required; `@givn.removed` records are excluded; zero
matches exit non-zero naming the selectors and, for knowledge selection, the
requested records and resolved AC IDs. An unknown record, a record with no
linked acceptance criteria, or a disabled kokomo addon exits non-zero naming
the record or addon and invokes no coverage command. The level comes from the
selected scenarios' inherited `@e2e` tag.

The filtered corpus is materialized by source-block splice: feature tags,
`Feature:` header, description, and `Background:` verbatim, then the matched
`Scenario`/`Scenario Outline` blocks with their tags, steps, docstrings, data
tables, and `Examples`; unmatched scenarios and features are absent. A
single-level run parses and validates only that level's report and skips
`coverage.merge_command`; `both` parses both reports and runs the merge command.
A missing, malformed, or empty report and a non-zero command exit fail without
writing the archive coverage files or `README.md`.

`CoberturaReport` retains per-file `@number` and `@hits` values and sums hits per
`(filename, line number)` across duplicate classes and duplicate lines. The
touched-file report omits files with zero covered lines, sorts by covered lines
descending then filename ascending, and compresses covered line numbers into
`L<a>-<b>` runs (`L<a>` for a single line) joined with `", "`.

When knowledge selection is used, text output prepends `Knowledge trace:
<records> -> <acceptance criteria>` before the selected scenarios and touched
files, and JSON output adds a `knowledge` object with `records` and
`acceptance_criteria`; runs without `--knowledge` keep the existing text and
JSON shape.

The repository coverage script reads `GIVN_COVERAGE_LEVELS` with default `both`:
`non-e2e` runs only the regular instrumented group and writes the non-e2e report,
`e2e` builds the instrumented binary and ready fixture and runs only the e2e
group, and `both` runs both groups. An unknown value exits 2.

## 8.9a README Completeness Gate and Managed Blocks

| Marker | Role |
|---|---|
| `<!-- givn:todo: <expectation> -->` | open placeholder, blocks archive |
| `<!-- givn:begin:development -->` / `end` | generated development block |
| `<!-- givn:begin:run -->` / `end` | generated run block |

A README is managed when it carries a `givn:begin:` marker, a `givn:todo:` line,
or legacy scaffold text. `givn readme check` reports open placeholders,
remnants, and damaged markers, exits non-zero, and never rewrites the file.
Archive runs it before mutation, then refreshes both blocks, requiring exactly
one ordered pair. Review records `README-IMPACT:`.

## 8.10 Configuration Versioning and Command Files

`givn upgrade` re-renders the scaffold, preserves uncommented user blocks, bumps
`givn_config_version`, syncs integrations, and reports values it cannot map.
Before dispatch, every project command compares the active
`givn_config_version` with the installed release: matching versions proceed;
an older configuration or unreadable marker refuses every project command
except `givn upgrade`; a newer configuration refuses every command including
`givn upgrade`. Help, version, shell completions, and hidden attribution
helpers are exempt. The refusal is read-only, names both versions, and runs
before the history recorder and dispatch.

- **Preconditions.** No usable backend or a dirty working tree refuses.
- **Scope.** Checkpoint, calculated allowlist, one commit if files changed.
- **Migration.** A declared bundle adds a maintenance change plus a second
  commit with its plan.
- **Failure.** Report writes, revisions, and pending work; never reset.
- **Detection.** A built-in-core addon key is reported by key.

`migrations/catalog.yaml` is the release policy; 1.0 ships `migrations: []`. A
maintenance change adds no synthetic scenario; a `specs` skip marker is the
no-product-delta signal.

## 8.11 Addons and the Arc42 Documentation Artifact

| Addon | Default | Effect |
|---|---|---|
| `arc42` | on | `arc42-docs` artifact after `design`; scaffolds chapters and a missing glossary |
| `communication_policy` | on | `communication-policy` block in `AGENTS.md` |
| `readme` | on | managed README plus the completeness gate |
| `coverage` | on | archive coverage gate |
| `domain_modeling` | on | glossary, domain model, skill |
| `outline` | on | advisory outline report; no gate |
| `clean-trunk` | on | `givn new` requires a clean default branch with no unarchived change and creates `givn/<slug>`; `givn archive` requires that change branch; disabled behavior is unchanged |
| `ise` | opt-in | `givn/ise.yaml`, `givn instructions ise`, `givn ise clean|check`; absent from the command and instruction surface while the project disables the addon |

A missing key in an explicit `addons:` block resolves to the declared default;
only an explicit `false` disables a default-on addon. A project without `ise`
reads no Ise configuration and gets no new file, finding, or gate; it also
exposes no `ise` command or instruction, and its new changes record no `ise`
lock key.

`givn addons enable arc42` creates `docs/arc42/`, fills missing chapters without
overwriting, creates a missing `docs/glossary.md`, and makes `arc42-docs`
effective between `design` and archive. Chapter 12 links the glossary.

### 8.11a The Add-on Configuration Lock

`givn new` records the effective addon values in
`givn/changes/<id>/config-lock.yaml` (format version 1), including
`clean-trunk`; an off project omits `ise`. It also records the canonical `user-interfaces` list when the project
declares one and omits the key for an undeclared project; a lock without the key
follows the current project declaration. It records `visual-approval: required|optional`
for every new change; a lock without the field resolves `optional`, and a
mid-change policy edit affects later changes only. The project-wide off
dominates the lock, so a recorded `ise: true` cannot re-enable an Ise function.
While a locked change is active, `givn addons enable|disable` refuses;
`--operator --reason "<reason>"` records the override. Review and archive fail
on add-on drift except Ise drift while the project is off; the
`user-interfaces` and `visual-approval` keys are not add-on drift. A missing
lock marks a change that predates the lock.

## 8.12 Hooks, Command Execution, and Mandatory Checks

The tracked `commit-msg` hook consumes attribution variables only when
`GIVN_ATTRIBUTION_ACTIVE` is present, stamps only the managed co-author line,
and never blocks a commit.

An artifact may declare `post` entries naming `lint`, `integrity`, or a shell
command run through `sh -c` with `GIVN_FEATURES` set. Only custom shell hooks may
set `allow_failure: true`; the retired `verify` names are refused.

| Checked artifact | Mandatory checks, before any `post` |
|---|---|
| `tasks` | change-delta WIP protection, `e2e:`/`source:` overlap with `ise` locked, verification receipt |
| `review` | `integrity`, run declaration, change lint, overlap and retirement gates, capability routing, receipt freshness, scenario commits |

These checks cannot be disabled by removing a hook entry. `givn check` without
an artifact prints guidance, and `verify`, `coverage`, and `run` come from
`givn/commands.yaml`.

## 8.13 Reverse-engineering Flow

A peer flow: descriptive feature file, `tasks.md`, `review.md`, with proposal,
design, and design-review skipped. It characterizes behavior and fixes none.
See [the workflow](../workflow.md).

## 8.14 Arc42 Implementation Conformance Review

`design-review` checks the twelve-row chapter assessment once and opens only
rows marked `Affected: Yes`; completion review checks those rows against design,
tasks, and evidence. Each resolvable row must name a chapter file differing from
the template, and the reviewer records `ARC42 CONFORMANCE: CLEAN` before
`REVIEW: PASS`.

## 8.15 ADR Qualification and Canonical Sources

A decision qualifies only when three questions answer yes:

1. **Architectural commitment:** a lasting boundary, contract, or constraint.
2. **Real alternatives:** at least two materially different options.
3. **Durable consequence:** reversal needs migration or broad interface change.

| Route | Meaning |
|---|---|
| `NEW_ADR` | new record for one independent decision |
| `AMEND_ADR` | refine an existing record |
| `SUPERSEDE_ADR` | replace an existing record |
| `CANONICAL_ARTIFACT` | keep the rationale in the owning document |

The route follows the existing-decision search and is not a fourth question.
Facts have one home, and design-review names the cheaper home for every
`NEW_ADR`. Procedure: [ADR register](adr/README.md).

## 8.16 The Run Declaration and `givn run`

`run:` declares `command`, `product_type` (`server`, `cli`, `library`), exactly
one port source for servers, `ready_path`, and `ready_timeout_s` (default 60).

| Rule | Condition | Kind |
|---|---|---|
| R1 | command empty or sentinel (library exempt) | `UNCF` |
| R2 | `product_type` unset | `UNCF` |
| R3 | server without `ready_path` | `MISS` |
| R4 | server with neither port source | `MISS` |
| R5 | server with both port sources | `FORB` |
| R6 | server-only field on a cli or library product | `FORB` |
| R7 | server with `ready_timeout_s: 0` | `MISS` |
| R8 | relative `ready_path` | `MISS` |
| R9 | first token a no-op (`true`, `:`, `echo`, `printf`, `sleep`, `cat`, `test`, `[`) or `exit 0` | `NOOP` |
| R10 | library with a real command | allowed, rendered |

With `product_type` unset, R3 to R8 are skipped and R9 still runs; the findings
block review and archive.

| `givn run` exit | Condition |
|---|---|
| `0` | library, or clean shutdown after `givn run: ready at http://127.0.0.1:<port><ready_path>` |
| `1` | preflight finding, or `--port` without `port_env` |
| `2` | readiness timeout |
| child's code | early server exit or cli product |
| `130` / `143` | SIGINT / SIGTERM, forwarded first (unix only) |

## 8.17 Visual Review Discipline

A visual interface is one whose evidence is what the consumer sees (web) or
reads (terminal); rendering HTML, CSS, or JavaScript makes it a Web UI.

**Activation and default.** `web` and `tui` enable the visual reference and
evidence feature; `none` disables it completely, with no tokens, screen
descriptions, screenshots, visual evidence, or visual gates, and applies to
libraries, APIs, and machine-only tools; `cli` keeps the transcript contract
without screenshots. When enabled, visual evidence is captured for every
affected Screen state and checked in review by default. The default
`visual-approval` policy is `optional`: visual evidence, `visual-diff.md`, the
`VISUAL-REVIEW: PASS` verdict, and a confirmed Persona remain required, but no
human approval receipt is required. `required` opts into the request, approve,
and reject receipt gate.

**Declaration and durable contract.** A project declares `user-interfaces` at
the top level of `givn/config.yaml` as a scalar or list of `web`, `tui`, `cli`,
and `none`. The bare `interfaces` key, an empty value, an unknown value, a
duplicate, and `none` mixed with another value are refused by name without
rewriting the file. The declaration is frozen in the change
`config-lock.yaml` as `user-interfaces`; a lock without the key follows the
current project declaration. Givn 1.1.0 rejects the undeclared legacy path with
the shared missing-declaration refusal in `givn lint`, `givn check design`,
`givn check review`, and `givn archive`; `givn status` stays readable and
reports the rejection and any pending prepared visual migration change.
`none` is exempt and `cli` keeps the transcript contract.

A declared `web` or `tui` project carries exactly three durable artifacts under
`docs/design/`: `docs/design/tokens.json` (colors, spacing, typography, motion
with `reduced_motion`, contrast pairs, and declared screen capture sizes: web
viewport pixel strings and TUI objects pairing `cells` with `pixels`),
`docs/design/design-system.md`, and `docs/design/screens/<screen>.md`. A screen
description has `Hierarchy`, `Layout`, `Overlays`, `Focus and keymap`, `Motion`,
and `References` sections and embeds every canonical `Screen reference` under
`docs/design/screens/<screen>/<screen-capture-size>--<state>.png`. Each
reference line carries a short visible description of the depicted screen
state on the same line as the image, for example
`- Setup screen: ![inbox setup 80x24](inbox/80x24--setup.png)`; a line with
only the image and optional list or heading markers is refused. There is
no manifest and no handbook; any extra file, dead link, cross-screen reference,
malformed file name, or orphan is refused by `givn lint`. The first UI change
must establish tokens, the design system, at least one screen description, and
at least one visual reference step; while that structure is absent,
`Visual change: none` is refused. A library may start with
`user-interfaces: [none]` and later change the declaration; from that point the
first UI change triggers the same requirement.

**Change contract and evidence.** A declared visual change records a
style-level `## Visual Design Contract` in `design.md`:

```text
- Interface: web | tui | cli | none
- Screens: reader (default, toc-open), vault (default)
- Removed references: docs/design/screens/reader/1920x1080--toc-open.png
```

or records `- Visual change: none` with a non-empty `- Visual change reason:`.
An ISE rebuild never records `Visual change: none`. `Interface: none` on a
declared visual change, a mismatched interface, a missing `Screens:` line, and a
missing reason are refused. An `@e2e` scenario records a visible state with the
explicit step `record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"`;
every affected screen state and screen capture size needs one, duplicates and
non-`@e2e` steps refuse, and a rename is a removal plus a new reference.
Screen references are PNG images only; an SVG path is refused as malformed,
and served design, steps, specs, and review guidance plus ejected templates
prescribe `.png` without a format placeholder or SVG option. Change evidence
lives under `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png`;
review validates non-empty files, PNG headers, dimensions matching the
declared pixel size (viewport pixels for web, mapped `pixels` for TUI cells),
the `VISUAL-REVIEW: PASS` verdict, and a confirmed Persona in `PERSONAS:`. Interaction and animation requirements live in the screen
description and `@e2e` assertions on keymap, focus, overlay open or close, and
reduced motion; video is optional and not required. Review writes a fresh
`visual-diff.md` listing new, changed, and removed references with relative
before and after screenshot embeds; a listed removed reference must be
canonical, exist, and not be embedded by the current screen description. When
the frozen `visual-approval` policy is `required`, review and archive also
require an approved `Visual approval receipt` bound to the version 1 digest over
`visual-diff.md`, `docs/design/design-system.md`, and
`docs/design/screens/**/*.md`; the digest excludes screenshot binaries,
`tokens.json`, source, tests, `review.md`, `design.md`, verification files, and
commit hashes, so an in-place pixel change with unchanged Markdown does not
invalidate a version 1 receipt. `givn visual request` writes a pending request,
the agent-mediated human question records `approve` or `reject` with an
`agent-mediated` default channel and optional `tty` terminal channel, and no
cryptographic unforgeability is claimed. An optional or absent policy,
`Visual change: none`, declared `none`, and `cli` need no approval receipt; the
default `optional` policy still requires visual evidence and the generated
diff, while declared `none` disables visual references and visual gates. An
undeclared legacy project is refused by the visual review gate instead.

**Archive and rebuild.** Archive refuses an orphan or invalid removal before
mutation. For a non-rebuild declared visual change it promotes change evidence
into the canonical paths and removes the listed canonical files; a rebuild
keeps canonical references frozen during comparison and re-records every
canonical reference from the retained `@e2e` suite even when the proposal
records `Behavior change: none`. Missing, extra, or dimension-invalid rebuild
evidence refuses, and a content difference requires a recorded `Rebuild
finding` outcome. After a successful archive of an adopted rebuild, approved
rebuild evidence is promoted to the new canonical references; a discarded
rebuild leaves canonical references unchanged and may proceed with the visual
diff report. Review and archive (fresh and resume) enforce a required approval
receipt. The legacy visual path is rejected in Givn 1.1.0; migration is a normal
visual change with no baseline import, and historical archived changes stay
readable and untouched. The declared `cli` contract keeps the
`evidence/visual/<scenario-slug>/transcript.txt` terminal transcript layout.
On the migration-free managed upgrade path, a configuration version below
`1.1.0` prepares `migrate-visual-contract-1-1-0` with `visual-migration.yaml`,
an honest proposal, and the strong action-required hint; release migration
pending detection and routes keep precedence, and preparation creates no
`docs/design/` content.

**Granting a contract.** A change that introduces or visibly changes a screen
on a declared visual project records the declared contract form; a style
improvement within the contract updates tokens, primitives, or reference views
in the same change. `givn instructions design`, `steps`, `review`, and `specs`
serve the declared artifact names, canonical path, evidence location,
interaction assertions, the core request/approve/reject approval flow, and the
ISE rebuild obligation; ISE rebuild approval rules appear only inside the
effective `ise` condition.

## 8.18 SCM Backend Selection

```mermaid
flowchart TD
  Cmd[repository-state command] --> GitProbe["git rev-parse --is-inside-work-tree"]
  GitProbe -->|"git executable missing, .git present"| Missing[refusal: git not on PATH]
  GitProbe -->|"true"| FossilProbe{".fslckout / _FOSSIL_ at root?"}
  GitProbe -->|"false / no repo"| FossilProbe
  FossilProbe -->|"yes and Git true"| Ambiguous[refusal: ambiguous markers]
  FossilProbe -->|"yes and Git false"| FossilExec{"fossil executable on PATH?"}
  FossilExec -->|no| FossilMissing[refusal: fossil not on PATH]
  FossilExec -->|yes| Fossil[Fossil backend]
  FossilProbe -->|"no and Git true"| Boundary{root == worktree top level?}
  FossilProbe -->|"no and Git false"| None[refusal: no version-controlled project]
  Boundary -->|yes| Git[Git backend]
  Boundary -->|no| Nested[refusal: nested root]
```

One interface (`src/scm.rs::select`) probes, decides, and returns before any write;
no config key declares the backend (ADR-071). Order is Git, then Fossil, and an
ancestor Fossil marker is ignored. The same seam answers `current_branch`,
`default_branch` (`origin/HEAD`, existing `init.defaultBranch`, `main`,
`master`, then the current local branch for Git; `trunk` for Fossil),
`branch_exists`, and `create_branch` for the clean-trunk policy (ADR-082). Both
publish only a witness-bounded dirty set (ADR-072). The Git clean-state witness is read-only: Givn runs status with
`GIT_OPTIONAL_LOCKS=0` and compares revisions through a temporary index copy, so
the real `.git/index` is not refreshed or rewritten. Required locks for staging
and committing remain.

## 8.19 The Change Seed Lifecycle

A seed is one change whose guarantee is true end to end and can ship alone. Its
first status line moves `ready` (handoff) to `proposed by <change-id>`
(planning), then `implemented in <change-id>` or `withdrawn` (archive), or
`superseded by <reference>`. Lint reports advisory `[SEED ]` findings for a
missing status and a change that is unknown or already archived.

## 8.20 Term Introduction Discipline

A `domain-terms.md` entry carries term, status, one-sentence definition, contrast
("X, not Y"), first use, and collision check. A `confirmed` term adds the
introduction test (genus and differentia, contrast pair, one domain sentence)
and a recorded search-before-coin check with commands and hit counts. A
`rejected` term keeps its definition and reason.

## 8.21 Use-Case Model Discipline

A use case is a contract between one primary actor and the system: that actor's
single goal as observable outcome, with success and minimal guarantees. Eight
scoping rules gate authoring: one goal and one actor, goal-shaped names, level
discipline (`!` owns capabilities; a leaf with three or more actor goals is
promoted), mutation containment, extension discipline, flow consistency,
implementation independence, relationship semantics. Criteria and placement
test: [the use-case model](../use-case-model.md).

## 8.22 Persona Identity and Reuse

A persona differs from an existing one only by authority boundary, evaluation
capability, or own vocabulary; topic demands stay in an append-only record.
Reuse first: inventory `givn/personas/` and sibling topics, match by id or
justify a new segment, and append at handoff through a user-confirmed diff.
Lint reports advisory `[PERS ]` findings; review enforces resolution for `web`
and `terminal` contracts.

## 8.23 Guarantee Qualifiers and the Decision Ledger

A rule or guarantee depending on an open question carries `(open: Q<N>)`; the
qualifier leaves in the edit that closes the question. Proposal questions carry
stable `D<n>` ids and one status: answered, carried with owner and deciding
artifact, or out of scope with reason. A seed-sourced change records every
intersecting seed question before specs, and design records
`Decides D<n>: <decision>; <where it is realized>` for each.

## 8.24 Finding Severity and Route Confidence

| Severity | Kinds |
|---|---|
| blocking | parse errors, duplicate titles, empty features, use-case document and graph errors, interaction mismatches, undeclared capabilities |
| finding | `@wip`, e2e intent |
| advisory | shape matches, subsets, long scenarios, seed status, persona references |

Exit-code flags still drive the code, so advisory-only runs exit 0. JSON carries
a `severity` field. `givn spec route` weights ownership evidence above lexical
overlap and reports no signal on no candidates, a top-two tie within `0.01`, or
a below-floor new-use-case affinity.

## 8.25 The Development Record and the Development Report

```mermaid
flowchart LR
  H["harness reporter: omp, opencode, Claude Code, Maki"] --> I["givn history ingest"]
  I -->|"bounded, validated"| E[("givn/history/events.jsonl")]
  E --> J["givn history --json"]
  E --> T["givn timeline: one self-contained HTML"]
  T --> B["browser test level"]
```

One append-only JSONL file, one entry per line: id, timestamp, one scope, kind,
bounded label, duration, outcome, optional parent. Entries order by their `at`
end timestamp; the id is minted under the append lock.

| Property | Rule |
|---|---|
| Format owner | `src/history.rs`; reporters deliver through `givn history ingest` (ADR-073) |
| Gates | The record is not derived state and recording never changes the work. The enforced rebuild gate reads only its targeted ISE clean/check step entries and never writes them (ADR-014). |
| Scope | exactly one of change, ideation topic, project; resolved in that order, each only when unambiguous |
| Engagement | only once the root carries `givn/`; unscoped work is recorded in its own band |
| Mode | `off`, `on` (default: bounded metadata plus question text), `full` (adds LLM-facing content) |

Writes are best-effort, and a missing signal is recorded as missing, never zero.
This is not a privacy guarantee: a credential inside captured work travels with
it, which is why `on` stores no LLM-facing content (R-92). `givn timeline` embeds
full content up to 8 MiB in one file; the machine view is `givn history --json`.
Content and Playwright acceptance:
[the development report](../development-report.md).

## 8.26 The Outline Report and the Source Analysis Boundary

```mermaid
flowchart LR
  R["syn adapter (Rust)"] --> P["SourceAnalyzer port"]
  Y["Python ast adapter"] --> P
  J["Tree-sitter adapters (Java, TS/TSX, JS)"] --> P
  P --> M["metrics"]
  P --> K["classification"]
  M --> O["text and JSON renderers"]
  K --> O
```

The outline addon is on by default. Its report is an advisory read view: no
record entry, review or archive gate, verdict vocabulary, or stored state.

| Boundary | Binary | Guidance |
|---|---|---|
| exit code | `0` regardless of hints | none |
| hints | evidence only, never a gate | source-confirmed architecture judgment |
| readability | not inferred | ordinary review finding |
| versions | `schema_version` for breaking shape only, `rules_version` for thresholds | none |

- **Outline first, hints second.** Each unit prints as a call tree, then metrics
  and classification, with no bodies, comments, or advice line. JSON schema is
  version 5.
- **Shape-aware resolution.** An adapter supplies free-function or method shape
  plus receiver evidence; a candidate needs an agreeing owner. Unknown receiver
  is `name_only`, several compatible methods `ambiguous`, a contradictory
  qualifier `external`.
- **Diagnostics are data.** An unreadable file is reported and the report
  continues; an incomputable metric is `unavailable` in text and `null` in JSON.

Report contents, source scope, language limits, and accounting rules:
[the outline guide](../outline.md).

`SourceAnalyzer` is a Component interface with parser types inside adapters, so
discovery, metrics, classification, and both renderers run above the port
(ADR-074). A new adapter passes the same contract suite unchanged. The 0.9.14
evaluation kept `syn` for Rust and Python's `ast` module because parallel
Tree-sitter facts missed required units, methods, calls, and spans; later
releases added Tree-sitter adapters for Java, TypeScript, and JavaScript.

### 8.26a Advisory Outline Use in REFACTOR and Review

- **Readable from the outline.** State each changed unit's responsibility in one
  sentence and its call flow from declarations, signatures, and order alone. A
  generic name where a domain noun exists is a readability finding.
- **Once per batch.** Run one report for changed supported components and their
  neighbors during REFACTOR; review reuses it until structure makes it stale.
- **Never gating.** No `OUTLINE:` marker, verdict line, identity, or separate
  reviewer context is required. Both blocks render behind `{{#if addons.outline}}`.

The blocking gate and its verdict vocabulary are retired; see
[the outline guide](../outline.md).

### 8.26b The Review Context Record

| Proposal records | Review must record | Gate accepts |
|---|---|---|
| nothing | `Review kind: self-review` | self-review; never labeled independent |
| `independent` | `Review kind: independent` and a recorded `Reviewer context` on both records, with no value comparison | independent only |
| nothing, legacy record without the line | unchanged | the previous result |

Givn prescribes no execution topology. A major change may use exactly one fresh
context covering design-review and final review; when that context cannot be
resumed, the replacement fresh context is recorded. The gate compares recorded
review kinds, never recorded context strings: a reviewer context that matches
the author, and two records naming different contexts, both pass. Independence
is never inferred, and a missing fresh context is a question to the user.

## 8.27 Standalone Domain Documentation

| File | Authority |
|---|---|
| `docs/glossary.md` | only vocabulary authority; `docs/internals-glossary.md` holds internal CLI and format terms |
| `docs/domain-model.md` | structural map of contexts, aggregates, external systems, boundaries, relationships; links to contracts instead of copying rules |
| `docs/arc42/12-glossary.md` | a heading and a link to `../glossary.md` |

The `domain_modeling` instruction checks ownership, added value, and change
impact. `givn init` scaffolds missing files; enabling creates, disabling deletes
none. Migration from an older chapter 12 is agent-directed: preserve wording,
then replace the chapter with the link.

## 8.28 Proportionate Entry and Retired Skill Reconciliation

`givn-start` is the entry for unclassified work. It recommends one outcome:
answer and stop, direct work without a change, durable ideation, or a formal
change, and creates no workflow artifact. Direct work skips change
administration, not correctness.

With no active change, `givn instructions` recommends `givn-start` and names
`givn new`; with one, the reported step applies only to that change. Sync removes
a recognizable generated `givn-explore` or `givn-dev-principles` and preserves a
same-named custom file, reporting it for manual transition to `givn-start` or
`givn-steps` respectively. A retired instruction id is refused before the
cascade and names its replacement instruction.

## 8.29 The Working-Tree Rebuild and the Frozen Specification

The `ise` addon has two path operations and no separate rebuild record store;
its targeted clean/check evidence lives in the development record. The served
instruction owns the procedure; [the Ise guide](../ise.md) owns the workflow.

| Term | Definition |
|---|---|
| Specification set | union of `keep:` and `e2e:` matches plus `givn/ise.yaml`, an implicit member |
| Replaceable file | tracked, matched by `source:`, not matched by the Specification set |
| `givn ise clean` | deletes replaceable files; named paths narrow the set |
| `givn ise check --since <rev>` | compares every base Specification file and E2E test with the working tree |

A `keep:` match retains a file inside a source root; an `e2e:`/`source:` overlap
refuses the command. A base path is `missing`, `changed`, or `added`; the rest is
an advisory `Changed outside scope` count. Version control protects the previous
state: no rebuild directory, lockfile, or plan exists.

The first effective enable, and a managed upgrade that finds `ise` effective
without the file, seeds `keep:` with the durable Specification paths that
already exist. The seed names explicit paths, omits absent, generated, and
historical paths, and leaves `e2e:` and `source:` empty; the project may edit
the seeded list. When a durable visual contract exists, `docs/design/**` is
seeded in `keep:`; an uncovered `docs/design` file is an advisory on `givn
lint` and a refusal on `givn check design` for a declared visual change, and
`givn ise check --since` compares retained screen descriptions and canonical
references like every other `keep:` entry.

The rebuild context is a decision, not a permission. `guidance.fresh_subagent`
sets the default: `false` rebuilds in the current context, `true` starts a fresh
subagent with no prior implementation detail. An explicit human request
overrides either default, and the override never edits `givn/ise.yaml`; the
change records the selected execution as `Rebuild execution` inside its `Ise
rebuild decision`. A configuration edit for a one-off request is a design-review
finding.

`guidance.default_rebuild: true` turns the guidance into an enforced stance only
when the project has `ise` enabled and the change lock does not record `ise:false`. `givn check design` and `givn check tasks` require one
`Rebuild decision: rebuild|skip`; a rebuild names `Rebuild targets` under
`source:` and outside `keep:`/`e2e:` plus `Rebuild execution`; a skip names a
non-empty `Rebuild skip reason`. Only when opt-in is active and the command
runs in a change scope, a successful `ise clean` and `ise check --since` record
one targeted step entry each. The targeted entry and the command entry carry the
same process-local `invocation`, and the check copies its declared targets from
the latest clean for the instance and base revision. `givn check review` and `givn archive` select the
latest Givn-source `ise clean` step entry for the change instance that has a
matching removed path for every declared target and removed at least one file,
then require a later Givn-source `ise check --since` step entry with the same
base revision and both frozen sets at `match`; the command entry alone is not
enough, and a later clean without a check invalidates an earlier pair. Both
entries must carry the same `givn/changes/<id>/.ise-rebuild-instance` token, so
an archived id cannot certify a new change. Archive moves the token with the
change directory; it remains at `givn/archive/<id>/.ise-rebuild-instance`. A skip requires a matching
`Rebuild skip confirmed` in `design-review.md` and `review.md`; a `fresh context`
claim requires the same `Rebuild execution` value in review and design plus a
change-scoped session title or subagent name. A name-only session entry, or a
same-named entry from another change, does not match. A missing, incomplete, agent-reported,
instance-mismatched, or insufficient record is a named refusal, never a pass.
The targeted entry and token respect the existing `record.mode`: with recording
off, none is written and the gate refuses missing evidence. The evidence proves
a non-empty clean, a matching removed path for every declared target, and a
later frozen-set match; it does not prove implementation provenance, a rebuild run, a
restored old implementation, or passing tests, and the session/subagent record
is not proof that the rebuild ran there or that the context was uncontaminated.

The appended enforcement prose is served only by the active `## Configured Ise
guidance` section; the instruction assets carry active and inactive branches,
and the active branch renders only when `default_rebuild` is true. With the
project off or the lock false the new code returns before reading or
validating `givn/ise.yaml`; with the guards passed and `default_rebuild` false,
absent, missing, or invalid, the enforcement gate stays inactive and the
current surfaces and history remain. A project-wide off dominates the lock for every Ise function, so a recorded
`ise: true` cannot revive them. The existing `check tasks`, `check review`, and
`ise` configuration errors are unchanged.

## 8.30 Stack Instruction Composition

```mermaid
flowchart LR
  C["core instruction: universal rules + id map"] --> R["resolved text"]
  P["stack or policy instruction: steps-rust, dialog-examples"] --> R
  A["addon condition: ise, outline, arc42"] --> R
  X["project extension for the id"] --> R
  R --> S["served by givn instructions <id>"]
```

| Core instruction | Names these stack ids |
|---|---|
| `steps`, `design` | `steps-rust`, `steps-python`, `steps-node`, `steps-java`, `steps-go`, `steps-ruby` |
| `specs`, `review` | none; no stack body |

Each stack instruction (`cucumber-rs`, `behave`, `cucumber-js`, `cucumber-jvm`,
`godog`, `cucumber-ruby`) carries that runner's step file, binding form,
empty-body stub, strict-mode mechanism, and command. A stack id is a policy
instruction: no change context, overridable per id, and a change on an unnamed
stack never loads another stack's rows (ADR-077, `Q-126`).

Instruction length has no numeric cap. A `givn instructions <id>` direction must
resolve, so a policy direction carrying `--change` is a finding.

## 8.31 The Declared E2E Package and the Binary-Only Harness

Givn's black-box acceptance authority is the standalone `e2e` package.

- **Own workspace.** It declares `[workspace]`, so its lockfile resolves without
  the product workspace.
- **Not shipped.** The root `exclude` list keeps it out of the published crate,
  and it links no product crate.
- **Contents.** Runner, every `@e2e` step definition, fixtures, and the browser
  driver. Feature files stay in `givn/specs/`.
- **Binary-only.** The runner refuses a `Cargo.lock` naming a product crate,
  filters `@e2e`, excludes `@givn.removed`, fails on a skipped step, and exits
  non-zero on a failed, skipped, or zero count.

| Runner variable | Meaning |
|---|---|
| `GIVN_BIN` | required executable path to the built product binary |
| `GIVN_READY_FIXTURE` | built ready fixture; required by run-execution scenarios |
| `GIVN_FEATURES` | feature path to execute; defaults to `givn/specs/` |
| `GIVN_RESULT_FILE` | where the runner writes `{"total", "passed", "failed", "skipped"}` |

`verify.features_path` selects the retained corpus, and the change check, the
component test level, the receipt digest, and the documentation boundary read
that value. `./run-tests.sh --e2e` canonicalizes both paths, builds the binary
and fixture unless an instrumented `GIVN_BIN` is supplied, and runs the package
in one process.

## 8.32 The Shared Knowledge Vault Contract

When the `kokomo` addon is effective, `knowledge/` is a vaultdb vault shared
by Kokomo and Givn. The embedded schema, conventions, and templates live under
`assets/addons/kokomo/` and are refreshed into the project by `givn skills
sync`; records stay project-owned. The vault contract, its validation, the
discovery-state derivation, and the scaffold live behind one `src/kokomo/`
module boundary.

Ownership and direction:

| Collection group | Owner | Writer |
|---|---|---|
| Kokomo requirement and domain collections except `personas` and `terms` | kokomo | Kokomo skills |
| `terms`, `personas`, `questions`, `decisions`, `evidence` | shared | Kokomo skills and step-1 workshop; Givn may write `Term` and `Persona` only as `status: draft` with `confidence: assumed` |
| `changes`, `feedback` | givn | Givn proposal writes `Change`; Givn instructions write `Feedback` |

- Every relation is stored once in its canonical direction and read in reverse
  through `vaultdb links` or `vaultdb traverse`. Command, Policy, and Event
  carry `process`; Process carries `context` and `trigger`; Rule.constrains
  targets Command, Aggregate, Policy, or Rule; Policy carries no rule list;
  Term.see_also targets only Term and may stay symmetric.
- AcceptanceCriterion remains a separate record with `story`, `verifies`, and
  `uses`. Story bodies carry no wikilinks and no copied foreign text;
  `Story.rules` and `Story.processes` are checked against acceptance criteria
  only for `reviewed` or `approved` Stories, with rule equality and process
  inclusion.
- Givn-owned records may link to Kokomo and shared records; Kokomo and shared
  records never link to Givn-owned records. Change index records carry
  `change_id` and `implements` only; Feedback targets link only domain records.
- No `usecases` index collection and no `givn kokomo sync` command exist.
  The canonical use-case contract lives under
  `givn/specs/<usecase-id>/usecase.md`; every `@AC-*` tag in the Givn corpus
  resolves to an AcceptanceCriterion record, and coverage is required only for
  Stories referenced by a Change record's `implements`.
- In knowledge mode, persona gates and persona-reference hygiene resolve
  `knowledge/personas/PER-*.md` record IDs instead of `givn/personas/`.
- The planning fields are optional schema fields:
  `Process.backbone_order` (integer), `Process.backbone_role` (`fluss` or
  `rand`), `Story.order` (integer), `Story.depends_on` (list of Story
  wikilinks), and `Decision.affects` (list of domain-record wikilinks). The
  check validates field types, enums, and wikilink lists.
- Four hard gates apply while the kokomo addon is enabled: a leftover
  `kokomo/state` directory or file fails the vault check and the addon
  scaffold creates none; `givn new` runs the vault check before the change
  directory exists; a `Change.implements` Story must be approved with at least
  one approved `AcceptanceCriterion`, its upstream records and `depends_on`
  targets must be neither draft nor deprecated, and Story dependency cycles are
  rejected; reviewed or approved records may not reference deprecated targets
  and `Story.order` is unique per milestone. When the addon is disabled no gate
  runs and no discovery output appears.
- Discovery state is derived from the vault, never from a state file.
  `kokomo::flow` (`src/kokomo/flow.rs`) maps steps 3 through 8 (`process-modelling`,
  `ubiquitous-language`, `context-mapping`, two `feature-map` steps, and
  `feature-story`) from record presence and status: missing required record
  types make a step pending, draft records or open `Feedback` targeting the
  step make it in progress, and complete reviewed records make it done. The same
  derivation names the next step, next story, ready stories, open questions,
  and open feedback, and feeds `givn kokomo status [--json]`, the
  knowledge-mode no-active-change `givn instructions` branch, and the compact
  `Discovery` section plus `discovery` JSON field of `givn status`. The
  Kokomo skills resume from this output and the draft records or open
  `Feedback` in `knowledge/`; `kokomo/state/` is not created and is rejected.

`givn kokomo check` validates this contract and runs as part of `givn check`
(other than `rules`), `givn archive`, and the knowledge-mode `givn new` gate.
The command surface is `givn kokomo check|status` while the `kokomo` addon is
effective; while the addon is disabled the word `kokomo` is absent from the
command tree and reads as an unrecognized subcommand. The `--knowledge`
selector on `givn coverage` keeps its name and is refused with a message
naming the `kokomo` addon when it is disabled. A synchronization on a project
set up before the rename removes the retired `givn-knowledge` skill from every
selected target, and `addons.knowledge` is refused as a retired key with
`kokomo` as its manual replacement.
The ownership, link-direction, and discovery-flow decisions are recorded in
[ADR-083](adr/ADR-083-knowledge-vault-contract.md).

*[Architecture documentation index](README.md)*
