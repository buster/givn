# 6. Runtime View

Execution order, state transitions, and failure paths. Surfaces:
[reference](../reference.md). Lifecycle: [workflow](../workflow.md). Mechanics:
[08](08-crosscutting-concepts.md).

## 6.1 `givn init`

```mermaid
sequenceDiagram
    participant D as Developer
    participant I as givn init
    participant W as Project tree
    D->>I: givn init
    I->>I: resolve agent targets first
    I->>W: create dirs, write config and commands
    I->>W: scaffold addons and their files
    I->>W: sync skills, fences, integrations
    I-->>D: report activation and integrations
```

| Step | Writes | Guard | On failure |
|---|---|---|---|
| Targets | nothing | `--agents`, piped line, or prompt; empty or unknown-only off a terminal refuses | non-zero exit, tree unchanged |
| Scaffolds | dirs, config, commands | absent or `--force` | existing files kept |
| Addons | addon files and flags | `--no-addons` writes explicit `false` | Arc42 never overwritten |
| Integrations | skills, fenced blocks, hook | skills only; existing hook kept | reported, init continues |

Targets are `.opencode`, `.agents`, `.claude`, `.omp`, and `.maki`; the prompt
preselects `.opencode`. Missing keys take declared defaults (six on, `ise` off);
`--no-addons` writes no domain document.

The first `givn-project` insertion lands directly below the leading level-one
heading, or at the top of `AGENTS.md` when no level-one heading exists. Every
later synchronization replaces the block in place, so a developer-chosen
position and the surrounding bytes survive.

## 6.1a Commit attribution

```mermaid
sequenceDiagram
    participant H as Harness
    participant G as Git
    participant P as Existing hook
    participant A as Stamper
    H->>G: revision command with attribution environment
    G->>P: run existing commit-msg hook
    G->>A: run Givn hook after success
    A-->>G: append trailers, or leave the message
```

| Harness | Injection point | Model source | Fallback | Hook/trailer |
|---|---|---|---|---|
| opencode | `shell.create.before` | session model from lifecycle events | last observed, then default, then `unavailable` | shared hook |
| Claude Code | PreToolUse Bash hook | latest assistant entry in `transcript_path` | environment values, then `unavailable` | shared hook |
| omp | `.omp/hooks/pre/givn-attribution.js` | `ctx.models.current()`, then `ctx.model`; `pi.getThinkingLevel()` | `unavailable`, no committer override | shared hook |
| Maki | `tool.bash.input` in `.maki/lua/givn-attribution.lua` | `maki.model.get()` for the focused session | `unavailable`, no committer override | shared hook |

No model selection is written to project config; Maki gates on `run`,
`session_read`, and `session_write` and never widens a manifest that revokes it.

## 6.2 `givn new <change-id>`

1. Validate a non-empty lowercase ASCII id with no edge hyphen; refuse an
   existing directory or an uninitialized `givn/`.
2. Validate `--skip` ids against the effective manifest.
3. When the kokomo addon is enabled, run the knowledge vault check before
   any branch or directory mutation; an invalid vault prints its findings and
   returns `knowledge check failed` without creating the change directory.
4. When `clean-trunk` is enabled, select the SCM backend, resolve the default and current branches, and refuse another or detached branch, a dirty checkout, an active change or unproven archive candidate on the default branch, or an existing `givn/<id>` branch before any mutation; then create and switch to `givn/<id>` from the default branch. Disabled, no SCM branch operation runs.
5. Write `proposal.md` from the cascade unless skipped; the template is verbatim.
6. Record addon values in `config-lock.yaml`; an active change needs
   `--operator --reason` to change them, and review and archive refuse drift.
7. Write `.givn-skip`, one id per line.

The clean-trunk refusal names the blocking branch, paths, or change ids and the
next action (switch branch, commit or stash, archive on `givn/<id>` and
fast-forward merge, remove the existing branch, or initialize Git/Fossil). The
happy path prints the created branch `givn/<id>`.

`givn new -- -foo` reaches the validator; `clap` can reject a bare `-foo`.

## 6.3 `givn instructions`

```mermaid
flowchart TD
    A[givn instructions] --> B{Artifact id?}
    B -- no --> C{Active changes}
    C -- none --> D["state report: givn-start, givn new"]
    C -- one --> E[report that change]
    C -- many --> F[refuse: pass --change]
    B -- yes --> G{Manifest artifact?}
    G -- yes --> L[cascade render, conditionals, extension]
    G -- no --> I{Policy or step?}
    I -- no --> J[unknown-artifact error]
    I -- yes --> L
```

| JSON field | Content |
|---|---|
| `id` | requested id |
| `generates` | manifest paths; empty for policy and step ids |
| `requires` | prerequisites; empty for policy and step ids |
| `instruction` | rendered and extended text, identical to the human path |

A sole active change is auto-selected; domain modeling serves `skill_to_load:
givn-domain-modeling`. `ise` appends guidance to `design`, `ise`, and `steps`:
the resolved `fresh_subagent` default, the explicit human override, and the
handover rule are served for both boolean values; a malformed file warns,
serves defaults, exits 0, and writes nothing. Reports direct a fresh context to
load the dialog policy before its first question.

In knowledge mode with no active change, the no-active branch derives the
discovery state from `knowledge/` through `kokomo::flow`: it prints the
step list with the earliest incomplete Kokomo skill, lists draft records and
open `Feedback` records with their IDs, and points to `givn-start` for new
feature requests or technical changes when all steps are done. The JSON
response carries the same state as a `discovery` object; ideation mode keeps
its current output.

## 6.4 `givn lint`

Parses features; runs no tests. Scope is every `.feature` below `givn/` except
`givn/archive/`, or the `--change` delta.

| Scan | Scope | Finding | Exit effect |
|---|---|---|---|
| Parse and shape | feature files in scope | parse errors, `@wip`, `PENDING`, shape matches, subsets, scenarios over 14 steps | parse `1`, WIP `2`, warnings `0` |
| Overlap | default whole-tree | duplicate active titles, empty features | `3` |
| Interaction inventory | default and `--change` | mismatch, unlisted file, unplaceable delta capability | `1` |
| Seeds and personas | advisory scopes | bad `Status:`, missing or archived `proposed by`, dangling persona | advisory |
| Ise configuration | default whole-tree only | unmatched `keep:` or `e2e:`, feature outside `keep:`, overlap | advisory; malformed file `1` |

| Exit | Condition |
|---|---|
| `1` | parse, use-case, interaction, or malformed Ise configuration |
| `3` | duplicate title or empty feature |
| `2` | WIP or pending scenario |
| `0` | clean, or advisory findings only |

`--change` projects the corpus in memory and runs the inventory gate; severity
is descriptive, and flags drive the exit code.

## 6.5 `givn status`

Derives state from the filesystem; state and receipt provenance:
[08 §8.6](08-crosscutting-concepts.md#86-filesystem-derived-state). Status never
writes. Text and JSON output report the effective `user-interfaces`
declaration and `visual-approval` policy; a named active or archived change
reports the policy frozen in its `config-lock.yaml`, while a project-wide view
reports the current project configuration (`optional` when absent or
unconfigured).

Status reports change-receipt freshness under `Changed-scenario verification`
as a labeled text block and as a structured `changed_scenario_verification`
JSON object. The block names the receipt condition, the commands that require
the receipt, and any detail required to act on it:

```text
Changed-scenario verification:
  Receipt:     valid for the current inputs (127 scenarios at 40fdc0d8)
  Required by: givn check review, givn archive
```

| Receipt | Meaning |
|---|---|
| `not created yet (first required in tasks)` | No receipt exists and the `tasks` artifact is not complete yet |
| `missing` | A required receipt is absent after `tasks`; the block names `givn check tasks --change <id>` |
| `cannot be read` | The receipt file cannot be parsed; the block carries the error detail; JSON state `unreadable` |
| `cannot be checked` | The receipt cannot be evaluated because the project root or SCM backend is unavailable; JSON state `unavailable` |
| `valid for the current inputs` | A green receipt matches the current features, command, tested content, and revision; JSON state `valid` |
| `valid, only documentation changed since the test` | A green receipt is reusable across documentation-only revisions; tested and current revisions are reported; JSON state `documentation_only` |
| `stale` | A receipt exists but tested inputs or revision differ; reasons and the rerun command are reported |
| `not required (Behavior change: none)` | The proposal declares `Behavior change: none` and specs are skipped; `Required by: none`; JSON state `not_required` |

`Required by: givn check review, givn archive` names the lifecycle commands
that reject a missing or stale change-scoped receipt. `status` itself runs no
verification and changes no gate outcome.

When the kokomo addon is enabled, `givn status` prints a compact `Discovery`
section (next step, next story, open feedback) and JSON views add a top-level
`discovery` object with the derived steps, next step, next story, ready
stories, open questions, and open feedback. Ideation mode prints neither and
reads no vault file.

## 6.6 `givn check`

`givn check review` runs no tests; gate order:

| Order | Gate | Refuses when |
|---|---|---|
| 1 | Integrity | task revision ids, promised files, Arc42 or coverage gate, visual fields |
| 2 | Review-context record | kinds disagree, or an independent record names the author |
| 3 | Run declaration | the `run:` contract is incomplete |
| 4 | Change lint | a blocking finding exists |
| 5 | Overlap, retirement, routing | overlap unclassified, retirement undisclosed, routing missing |
| 6 | Verification receipt | missing, stale, or mismatching (6.7.1) |
| 7 | Scenario commits | missing, duplicate, unreachable, untitled, or unlabelled shared |

Checks live in `src/cli/check.rs`; removing a `post` entry cannot drop them, and
built-in hooks ignore `allow_failure`. Without an artifact, `givn check` prints
guidance and executes nothing; `givn check tasks` fails when `@e2e` is in scope
and `verify.e2e_command` is unconfigured.

```mermaid
flowchart TD
    D[design.md] --> S{Visual Design Contract?}
    S -- no --> L{Effective user-interfaces legacy?}
    L -- yes --> X[Refuse: legacy visual path rejected in Givn 1.1.0]
    L -- no --> E[Declared web/tui: refuse missing contract; none/cli exempt]
    S -- yes --> V{Interface}
    V -- none --> Y[Pass: no persona, no verdict, no evidence]
    V -- web --> W[Require verdict, Persona, screen reference evidence]
    V -- terminal --> T[Require verdict, Persona, transcript]
```

A `web` or `terminal` contract needs a Persona, declared evidence, and
`VISUAL-REVIEW: PASS`; `UNVERIFIED` fails, and a `DEFERRAL:` needs
`OPERATOR-DECISION:`. An undeclared effective project is refused with the
shared legacy-path message; on a declared `web` or `tui` project the gate uses
the declared visual contract flow in [6.23](#623-declared-visual-interface-contract).

## 6.7 `givn archive --change <id>`

Forward-only, two published stages against the selected backend.

| Archive directory state | Meaning | Command behavior |
|---|---|---|
| absent | no publication yet | fresh archive |
| active change with pending receipt, no archive directory | interrupted before the move | rerun gates and retry the rename |
| present, no receipt or proven | already archived or proven | refuse |
| receipt `status: pending` | unproven candidate | resume merge and verification |
| active and archived, pending receipt, artifacts match | interrupted transition | remove the duplicate active directory, stage, merge when needed, publish once if changed |
| active and archived, pending receipt, content differs | corrupted transition | refuse and name the conflict |
| active and archived, no receipt or proven | corrupted transition | refuse: both directories exist |
| archive only, unreadable receipt | corrupted archive | refuse: receipt unreadable |

```mermaid
sequenceDiagram
    participant D as Developer
    participant A as givn archive
    participant S as SCM backend
    D->>A: givn archive --change id
    A->>S: select backend, clean-state witness
    alt fresh archive
        A->>A: structural gates before any mutation
        A->>A: pending receipt, then move the directory
        A->>S: publish merged candidate revision
    else resume
        A->>A: finish rename or merge, then republish
    end
    A->>A: run test levels, coverage, written proven receipt
    A->>S: publish evidence-only finalization revision
    A-->>D: proven archive
```

Declared evidence paths keep a failed attempt resumable. With `clean-trunk`
enabled, fresh archive and resume refuse before mutation unless the current
branch is `givn/<id>`, and name the branch plus the post-archive fast-forward
merge. Gates cover `apply.requires`, step definitions, hooks, run declaration,
README, prevalidation, e2e configuration, receipt freshness, and inventory;
`ise` also checks that each `keep:` or `e2e:` match survives the move.

| Failure point | State left | Recovery |
|---|---|---|
| before the rename | active change, pending receipt | rerun gates, retry rename |
| after the rename | pending candidate in `givn/archive/<id>` | rerun; merge when `merge_completed` is false (idempotent) |
| finalization rejected | working-tree receipt restored to `pending` | rerun finalization |

Identical both-directory states reconcile; conflicting ones refuse. Checks are
hard-coded in `src/cli/archive.rs`.

### 6.7.1 Change-scoped verification receipt

`givn check tasks --change <id>` is the only change-scoped test execution. It
writes schema 4 with the tested revision, digests, content scope, and test-level
records; the content digest covers non-ignored paths outside the documentation
and evidence allowlist.

| Check | Mismatch | Outcome |
|---|---|---|
| Every applicable level green | failure or skip | stale |
| Command digest | edited `verify.command` or `verify.e2e_command` | stale |
| Delta feature digest | edited delta features | stale |
| Tested-content digest | edited non-allowlisted file | stale |
| Raw result digest | edited result file | stale |
| Tested revision available | Git not an ancestor of `HEAD`, or Fossil revision absent | stale |
| Content scope and schema | unknown scope or schema | refused without reuse |

| Schema | Read rule |
|---|---|
| 1, 2 | legacy strict rule |
| 3 | legacy aliases |
| 4 | current rule; a missing content scope is refused |
| unknown | refused without reuse |

A failed check reports every stale reason and routes to `givn check tasks
--change <id>`; unchanged content under another available revision reuses proof.

`givn status` projects this freshness rule into the `Changed-scenario
verification` block and the `changed_scenario_verification` JSON object. Its
`Receipt` values map to the table in [§6.5](#65-givn-status), and each stale
reason is rendered in the block after `Reasons:`.

### 6.7.2 Scenario commit evidence

`givn check tasks` requires one recorded revision per checked scenario,
reachable from `HEAD` and titled with the scenario. A shared revision needs
`Batch: <name>` on each line. Missing, duplicate, placeholder, unreachable,
untitled, and unlabelled-shared revisions block; review repeats the gate.
A batch may cover several scenarios; no visual contract means
`VISUAL-REVIEW: NOT APPLICABLE`.

### 6.7.3 Development-record quality

A turn stores inline usage once and marks a linked entry `derived: true`.
Answered questions store `selected`, `source`, and `answered_at`; unanswered
ones store none. A failed command stores the first line of its dispatch error.

## 6.12 Addons and Completion Commands

Defaults, effects, and the change lock:
[08 §8.11](08-crosscutting-concepts.md#811-addons-and-the-arc42-documentation-artifact)
and [§8.11a](08-crosscutting-concepts.md#811a-the-add-on-configuration-lock).
`givn new` writes the lock; review and archive refuse drift.

## 6.13 `givn upgrade` and the migration baseline

```mermaid
sequenceDiagram
    participant D as Developer
    participant U as givn upgrade
    participant S as SCM backend
    D->>U: givn upgrade
    U->>S: stage the allowlist, commit the checkpoint
    U->>U: refresh config, run scaffold, skills, fences, ise guidance
    U->>S: commit one managed revision
    U-->>D: report checkpoint and revisions
```

Malformed config, a retired key, a dirty tree, or a missing backend refuse
before any write. Backfills are idempotent and leave a project-owned shape
alone; a repeated upgrade produces no second revision. The dispatch version
gate admits `givn upgrade` for an older or unreadable marker and refuses it
for a newer configuration ([6.25](#625-command-version-gate)).

Failure reports the remaining state; there is no rollback. Catalog `migrations: []` writes
no aggregate plan at baseline; a routed plan archives with `.givn-skip` for
`specs` and runs against the permanent features.

## 6.14 Repository-Owned Acceptance Flow

The `e2e` package runs `GIVN_BIN` against a temporary project; `ready_fixture`
plays the product for `givn run`. Contract:
[08 §8.31](08-crosscutting-concepts.md#831-the-declared-e2e-package-and-the-binary-only-harness)
and [reference](../reference.md).

## 6.15 `givn run`

```mermaid
sequenceDiagram
    participant C as Caller
    participant G as givn run
    participant P as Product
    C->>G: givn run
    G->>G: preflight, resolve port
    G->>P: spawn command with inherited stdio
    loop until 2xx or ready_timeout_s
        G->>P: GET ready_path
    end
    G-->>C: ready at http://127.0.0.1:<port><ready_path>
    alt signal or child exit
        G-->>C: 130, 143, or the child code
    else no 2xx
        G-->>C: exit 2
    end
```

| Exit | Condition |
|---|---|
| `0` | ready then clean shutdown, `--print`, or a library product |
| `1` | preflight refusal, including a server product on non-unix |
| `2` | no 2xx by `ready_timeout_s` |
| `130` / `143` | SIGINT or SIGTERM forwarded |
| child code | forwarded exactly |

`--print` emits `PORT=<port> <command>` when `port_env` is set, else `<command>`.
An ephemeral port binds `127.0.0.1:0`, reads the port, and drops the listener.

## 6.16 SCM backend selection

Probes, ambiguity, and nested-root refusal:
[08 §8.18](08-crosscutting-concepts.md#818-scm-backend-selection). The seam
also answers the current branch, the default branch, branch existence, and
branch creation for the clean-trunk policy. Nothing is written before
selection returns.

## 6.17 `givn spec route`

Scoring and no-signal rule:
[08 §8.24](08-crosscutting-concepts.md#824-finding-severity-and-route-confidence).
Advisory only; the surface is in [reference](../reference.md).

## 6.18 `givn history` and `givn timeline`

```mermaid
sequenceDiagram
    participant D as Dispatch
    participant R as HistoryRecorder
    participant S as events.jsonl
    participant H as Hook or shell
    D->>R: resolve scope
    D->>S: command entry opened
    D->>H: run phase, hook, or shell step
    H-->>R: label, duration, outcome
    R->>S: child entry parented to the command
    D->>S: command entry closed
```

| Harness | Capture | Flush | Known gaps |
|---|---|---|---|
| omp | `pi.on` handlers for turn, tool, message, question, subagent | turn end and `session_shutdown`, 2 s | tool events need harness timestamps |
| opencode | `setup(ctx)` hooks plus one event iterable | step end and `session.execution.*` | events carry their own `created` time |
| Claude Code | one process per hook, piped to `givn history harness-hook` | each hook, through the intake | no duration on pre-tool events or permission waits |
| Maki | autocmds fill a bounded buffer | temporary file piped to `givn history ingest`, awaited in the callback | an unawaited task-scope job is lost |

Writes are best-effort and append-only; ignore files are re-asserted. `givn
history ingest` validates events individually, exits `0` when read and `2` when
stdin is not JSON, and is the single `record.mode` enforcement site. Lowering
the mode keeps entries.

`givn timeline` writes one self-contained HTML file (default
`givn/history/reports/<scope>.html`) with an 8 MiB content budget and prints the
path. `givn history --json` is the machine-readable view; an empty scope renders
the empty state.

## 6.19 `givn outline report`

```mermaid
sequenceDiagram
    actor Developer
    participant CLI as givn outline report
    participant O as orchestration
    Developer->>CLI: report [--json] [--out]
    alt disabled
        CLI-->>Developer: exit 1, stderr names the command
    else enabled
        CLI->>O: scan, analyze, classify, render
        O-->>Developer: outline and hints, exit 0
    end
```

| Step | Operation | Failure mode |
|---|---|---|
| Dispatch | load effective configuration | addon off: exit 1 naming the enabling command |
| Scan | `src/` or every `--path`; excludes test, build, dependency, cache, virtualenv, `#[cfg(test)]` | no root: refusal; missing `python3`: per-file diagnostic |
| Analyze | Rust, Java, TypeScript, JavaScript in process; Python through `python3` | read or parse failure: diagnostic; unsupported-only scope: refusal |
| Resolve and classify | match call shapes, then one classification and evidence per unit | `name_only`, `ambiguous`, or `external`; unsupported units named |
| Render | human text or schema-v5 JSON with `callee`, `resolution`, `target` | hints never change the exit code; only `--out` writes |

The tree is forward-only, with no data, bodies, or comments. Nothing is stored.

## 6.21 `givn ise clean` and `givn ise check`

Both refuse by name when `ise` is off; the change lock gates only the boundary
check.

| Command | Preconditions | Mutation | Output | Exit |
|---|---|---|---|---|
| `ise clean --dry-run` | backend; `givn/ise.yaml` committed byte-identically; no overlap | none | `Would remove: <n>` plus backend, revision, kept set, next | `0`; refusal `1`; usage `2` |
| `ise clean` | same | deletes tracked `source:` matches outside the Specification set, prunes empty parents | `Removed: <n>` plus the same report | `0`; refusal `1`; usage `2` |
| `ise check --since <rev>` | `ise` on; revision exists | none | `match`, or `changed`, `missing`, `added` with `-`/`+` lines, then `Changed outside scope` | `0` only when both sets match; drift `1`; usage `2` |

The Specification set is every `keep:` match plus `givn/ise.yaml`; `e2e:` matches
compare separately. Procedure: served `ise` and [ise](../ise.md). Surface:
[reference](../reference.md).

## 6.22 The enforced rebuild decision

When the project has `ise` enabled, the change lock does not record `ise: false`, and a present `givn/ise.yaml` resolves `guidance.default_rebuild` to true, four surfaces share one gate. With the project off or the lock false the new code returns before reading or validating `givn/ise.yaml`; with the guards passed and a missing, invalid, false, or absent setting the surfaces keep their current behavior. A project-wide off dominates the lock for every Ise function, so a recorded `ise: true` cannot revive them; while the project is on, the change lock remains the per-change authority. The gate reads the design, the two review records, and the change's development record; it never runs a rebuild command.

```mermaid
sequenceDiagram
    actor Developer
    participant CLI as givn check/archive
    participant E as IseRebuildEnforcement
    participant FS as design/review/history
    Developer->>CLI: check design/tasks/review or archive
    CLI->>E: effective(change lock, givn/ise.yaml)
    alt ise off or default_rebuild false
        E-->>CLI: inactive
    else active
        CLI->>E: decision(design.md)
        E->>FS: read design.md
        CLI->>E: targets and execution
        alt rebuild
            CLI->>E: evidence(history)
            E->>FS: read ise clean and ise check entries
        else skip
            CLI->>E: confirm_skip(design-review.md, review.md)
            E->>FS: read Rebuild skip confirmed
        end
        E-->>CLI: decision or named refusal
    end
```

| Surface | Reads | Refuses |
|---|---|---|
| `givn check design` | project guard, change context, and lock guard first; only when active, `design.md` and the strict Ise configuration | project off or lock false: current result without an Ise read and without an Ise success line; guards passed but inactive: current result; active: missing/repeated decision, invalid or missing targets, missing execution, empty skip reason, and the active boundary preflight |
| `givn check tasks` | the same decision preflight, then the change verification | the same, before any runner executes |
| `givn check review` | the decision, the latest clean/check evidence, `design-review.md`, `review.md` | the decision cases plus a missing per-target removed path, a later clean without a check, unconfirmed skip, missing fresh-context proof |
| `givn archive` | the same review gate before any mutation | the same; the active change stays under `givn/changes/` |
| `givn instructions implement` | only when the project has `ise` enabled, the change lock does not record `ise: false`, and opt-in resolves true; then the `tasks` instruction and the enforced section | inactive: pre-change unknown-id output with no `implement` in the known list; active: no change context, as `tasks` |

The event-log evidence has two layers: the ordinary `command` entry proves the CLI invocation, and, only when opt-in is active, the command runs in a change scope, and the existing recording mode permits writing, one targeted `step` entry per successful command carries the base revision, declared command targets, actual removed paths, removed count, check match states, and the change-instance token. The gate requires `source == "givn"` for both, a successful command entry with the same process-local `invocation` for each targeted entry, and check targets equal to the latest clean's declared targets; it never matches targets from the bounded label. The token file `givn/changes/<id>/.ise-rebuild-instance` binds the entries to the current change instance, so an archived change's old evidence with the same id is refused. A missing, incomplete, agent-reported, instance-mismatched, or insufficient entry is a refusal with the missing evidence name, not a pass. With recording off, no entry or token is written and the gate refuses missing evidence. The exact fields and refusal text are in [chapter 8](08-crosscutting-concepts.md#829-the-working-tree-rebuild-and-the-frozen-specification).

## 6.23 Declared visual interface contract

A project's `user-interfaces` declaration enables or disables the visual
reference and evidence feature and selects the visual contract in
`givn/config.yaml` and its frozen copy in the change lock. Declared `web` and
`tui` projects enable the feature and fail closed; `none` disables it
completely, with no screenshots, visual evidence, or visual gates, and applies
to libraries, APIs, and machine-only tools; `cli` keeps the transcript
contract without screenshots. An undeclared project is refused with the shared
legacy-path refusal in Givn 1.1.0, while historical archived changes stay
readable.

When the feature is enabled, visual evidence is produced and checked in review
by default. `visual-approval` defaults to `optional`: review checks evidence
completeness, PNG dimensions, `visual-diff.md`, the `VISUAL-REVIEW: PASS`
verdict, and a confirmed Persona without requiring a human approval receipt.
Setting `visual-approval: required` opts into the digest-bound receipt gate
before review and archive pass.

For `tui`, `tokens.json` entries pair a terminal cell grid with its PNG pixel
size (`{"cells": "80x24", "pixels": "800x480"}`). Canonical TUI paths use
the cell grid (`80x24--state.png`) and review and rebuild validate the PNG
IHDR dimensions against the declared `pixels`; web entries and canonical keys
stay viewport pixel sizes.

```mermaid
flowchart TD
    C[givn/config.yaml user-interfaces] --> D[UserInterfaceDeclaration]
    D --> L[change config-lock.yaml freeze]
    D --> G{declared web or tui?}
    G -- no --> LEGACY[declared none/cli or refuse undeclared legacy path]
    G -- yes --> N[givn new / givn check design]
    N --> S[tokens.json, design-system.md, screens/*.md, reference steps]
    S --> R[givn check review / evidence and visual-diff.md with embeds]
    R --> P{frozen visual-approval required?}
    P -->|no, default optional| A[givn archive: promote or remove canonical references]
    P -->|yes| Q[givn visual request, approve or reject / receipt and digest]
    Q --> A
    A --> B[ISE rebuild: re-record every canonical reference; frozen during comparison; promote adopted evidence on archive]
```

| Command | Declared visual behavior |
|---|---|
| `givn new <id>` | Freezes the effective `user-interfaces` list and `visual-approval` policy in `config-lock.yaml`; a lock without the `user-interfaces` key follows the current project declaration and a lock without the policy resolves `optional`. |
| `givn check design` | Refuses a missing contract, `Interface: none`, a mismatched interface, a missing `Screens:` line, a missing reason, an ISE rebuild with `Visual change: none`, an incomplete first-change structure, a missing reference step for an affected state/size, and `docs/design` outside `keep:`. |
| `givn lint` (project) | Validates tokens, screen descriptions, embedded and canonical references, reference descriptions, orphans, extra files, and invalid declarations without rewriting config; an undeclared effective project is a blocking legacy-path finding. |
| `givn lint --change` | Validates reference-step paths, duplicates, `@e2e` membership, removed-reference paths, and pending/orphan allowances. |
| `givn visual request\|approve\|reject` | Refreshes `visual-diff.md`, computes the version 1 digest over `visual-diff.md`, `design-system.md`, and `screens/**/*.md`, writes the pending request, and records an approved or rejected receipt with request id, timestamp, `approval_channel`, and optional note under `verification/`. |
| `givn check review` | Validates evidence completeness, PNG headers and dimensions against declared pixels (viewport pixels for web, mapped pixels for TUI cells), `VISUAL-REVIEW: PASS`, the confirmed Persona, removed references, rebuild completeness, and when `visual-approval: required` is frozen, an approved receipt matching the current digest; writes `visual-diff.md` with before/after embeds fresh. |
| `givn archive` | Runs the visual and required-approval gate on fresh archive and resume; refuses an orphan or invalid removal before mutation; promotes evidence for a non-rebuild change and for an adopted rebuild (leaving a discarded rebuild unchanged); removes listed canonical files; validates the resulting contract; and publishes `docs/design` in the candidate revision. |

A declared visual rebuild re-records every canonical screen reference from the
retained `@e2e` suite even when the proposal records `Behavior change: none`;
a missing, extra, or cell-count-pixel-invalid-dimension reference refuses, and a content
difference requires a recorded `Rebuild finding` outcome. Served design,
steps, specs, and review guidance and ejected templates prescribe `.png` screen
references only; SVG screen reference paths are refused. Canonical references
stay frozen during comparison; after a successful archive of an adopted
rebuild, approved evidence is promoted to canonical references, while a
discarded rebuild leaves them unchanged and may proceed with the visual diff
report. The `visual-approval` policy is frozen in the change lock; the default
`optional` policy keeps visual evidence, `visual-diff.md`, the verdict, and a
confirmed Persona required without a human approval receipt. When `required`,
review and archive (including resume) require an approved `Visual approval
receipt` matching the version 1 digest, and an agent `VISUAL-REVIEW: PASS` is
insufficient. The policy and generic request/approve/reject mechanism are core
visual contract; ISE rebuild approval rules and guidance appear only while
`ise` is effective.

## 6.24 Upgrade visual migration preparation

`givn upgrade` keeps pending release `migration.yaml` detection and release
catalog routes authoritative. On the migration-free managed upgrade path, a
configuration version below `1.1.0` prepares one normal visual migration
change after the managed revision:

```mermaid
flowchart TD
    U[givn upgrade] --> P{pending release migration or route?}
    P -- yes --> R[Preserve release migration behavior]
    P -- no --> V{visual-migration.yaml or change exists?}
    V -- yes --> E[Report existing change; no overwrite; no second commit]
    V -- no --> C{config version below 1.1.0?}
    C -- no --> M[managed upgrade only]
    C -- yes --> A[Managed upgrade revision A to 1.1.0]
    A --> B[Write visual-migration.yaml, proposal.md, config-lock.yaml]
    B --> H[Commit prepared change B and print ACTION REQUIRED hint]
```

The prepared change id is `migrate-visual-contract-1-1-0`; `visual-migration.yaml`
records schema version 1, source/target/tool versions, and the managed upgrade
revision. Preparation changes no `docs/design/` file or project specification,
and the developer decides whether to complete it. For a declared `web` or
`tui` project, upgrade preserves visual files byte-for-byte and reports missing
`docs/design/**` retention in `givn/ise.yaml` or missing artifacts as
advisories without rewriting. `none` and `cli` migrations need no screen
references.

## 6.25 Command version gate

Before any project flow in this chapter runs, dispatch compares the active
`givn_config_version` with the installed Givn release. The gate runs after
argument parsing and before the history recorder or command dispatch, so a
refusal writes no file, revision, or development-record entry.

```mermaid
flowchart TD
    P[parsed command] --> S{scope}
    S -->|global| G[run command]
    S -->|upgrade| U{config version relative to binary}
    S -->|project| C{config version relative to binary}
    C -->|equal| G
    C -->|older, missing, or unreadable| R[refuse: name versions and givn upgrade]
    C -->|newer| N[refuse: name versions and matching or newer Givn]
    U -->|equal or older| G
    U -->|newer| N
```

| Scope | Commands | Outcome |
|---|---|---|
| Global | `completions`, hidden `attribution` helpers; clap-handled `--help` and `--version` | Gate skipped |
| Upgrade | `upgrade` | Equal or older configuration and unreadable marker proceed; newer configuration refuses |
| Project | Every other subcommand | Equal proceeds; older configuration or unreadable marker refuses with `givn upgrade`; newer configuration refuses |

A missing `givn/config.yaml` is not gated, so initial setup is unchanged. An
unreadable existing configuration returns the filesystem error with the path as
context. Exact marker parsing and message shapes are in
[chapter 8.10](08-crosscutting-concepts.md#810-configuration-versioning-and-command-files).

## 6.26 Knowledge-mode discovery flow

While the kokomo addon is enabled, `kokomo::flow` derives the
knowledge-mode state from the vault and feeds three CLI surfaces. The API
command is `givn kokomo status [--json]`; `givn instructions` and
`givn status` call the same `DiscoveryState::from_vault` derivation. With the
addon disabled the derivation is not called, no discovery output appears, and
`givn kokomo` is absent from the command tree so the word parses as an
unrecognized subcommand.

```mermaid
flowchart TD
    VAULT["knowledge/**/*.md records"] --> CHECK["givn kokomo check"]
    CHECK -->|invalid| STOP["findings, exit non-zero, no change directory"]
    CHECK -->|valid| NEW["givn new (knowledge mode)"]
    VAULT --> DERIVE["kokomo::flow::DiscoveryState::from_vault"]
    DERIVE --> KSTATUS["givn kokomo status [--json]"]
    DERIVE --> INSTR["givn instructions (no active change)"]
    DERIVE --> STATUS["givn status Discovery section + JSON discovery"]
    INSTR --> SKILLS["Kokomo skill of the earliest incomplete step"]
    SKILLS --> VAULT
```

| Surface | Output |
|---|---|
| `givn kokomo status [--json]` | Step checklist (steps 3 through 8 with skill names), next step, next story, ready stories, open questions, open feedback, draft records; the `kokomo` command is absent from the command tree while the addon is off, and the library guard refuses with stderr `kokomo addon is disabled` |
| `givn instructions` (no active change) | Earliest incomplete Kokomo skill, draft records with `(Type, draft)`, open feedback IDs, `givn-start` fallback when all steps are done |
| `givn status` | Compact `Discovery` text block and `discovery` JSON object only in knowledge mode |
| `givn new` | Vault check before the clean-trunk guard and the change directory; invalid findings stop the command |

## 6.27 `givn coverage`

`givn coverage [PATH...] [--tags <EXPR>] [--title <TEXT>...] [--knowledge <ID>...] [--json] [--dry-run]`
selects scenarios in Givn, resolves requested knowledge records to linked
`@AC-*` acceptance criteria, materializes a temporary filtered feature corpus,
runs the configured coverage commands against temporary report paths, and
prints the knowledge trace when requested, the selected scenarios, and the
touched files.

```mermaid
flowchart TD
    A["givn coverage PATH... --tags EXPR --title TEXT --knowledge ID --json --dry-run"] --> K{"--knowledge used?"}
    K -->|no| B["ScenarioCoverage::select"]
    K -->|yes| KR["coverage::knowledge::resolve: addon gate, vaultdb-core load, relation-only link graph, typed hops"]
    KR -->|"disabled, unknown, or empty"| R["refuse naming the record or addon; exit non-zero"]
    KR -->|resolved trace| B
    B --> C{"matched scenarios?"}
    C -->|none| R2["refuse naming the selectors and resolved AC IDs"]
    C -->|matched| D["detect level: non-e2e, e2e, or both"]
    D -->|"--dry-run"| P["print knowledge trace, selected scenarios, and level; exit 0"]
    D -->|run| E["materialize temporary filtered feature corpus"]
    E --> F["run coverage.measure_command with GIVN_FEATURES, GIVN_COVERAGE_LEVELS, temporary report paths"]
    F -->|non-e2e or e2e| G["parse and validate that level's Cobertura report"]
    F -->|both| H["parse both reports, run coverage.merge_command, parse merged report"]
    G --> I["render text or JSON: knowledge trace, scenarios, level, touched files"]
    H --> I
```

| Input or output | Rule |
|---|---|
| Selectors | Paths or directories (default `verify.features_path`), `--tags` boolean expression (`and`, `or`, `not`, parentheses, feature plus scenario tag inheritance), repeatable case-insensitive `--title` substring, repeatable `--knowledge <ID>`. Same-kind OR, different-kind AND, at least one selector, `@givn.removed` excluded. |
| Knowledge resolution | `--knowledge <ID>` requires the kokomo addon before touching `knowledge/`; the vault is loaded with `vaultdb-core` and each requested record is resolved through the canonical relations to sorted unique `AC-*` IDs. The link graph is built over relation-only record projections, so a body wikilink creates no edge, the traced relation fields come from `knowledge/vaultdb-schema.yaml` when the project carries one and otherwise from the embedded addon schema, and each traversed hop counts only when the source record type and relation field match the typed edge set the projection recorded. An unknown record, an empty resolution, or no matching scenario exits non-zero naming the record or AC ID and invokes no coverage command. |
| Level | `non-e2e` when all matched scenarios are non-e2e, `e2e` when all inherit `@e2e`, `both` when mixed. |
| Temporary corpus | `<temp>/corpus/<relative path>` with feature tags, header, description, `Background:`, and matched `Scenario`/`Scenario Outline` blocks with `Examples`; features with no match are omitted. |
| Environment | `GIVN_FEATURES` points at the temporary corpus; `GIVN_COVERAGE_LEVELS` carries the level; `GIVN_COVERAGE_NON_E2E_PATH`, `GIVN_COVERAGE_E2E_PATH`, and `GIVN_COVERAGE_OUTPUT_PATH` are temporary paths. |
| Single level | Parse and validate only that level's report; skip `coverage.merge_command`. |
| `both` | Parse both reports, run `coverage.merge_command`, parse and validate the merged report. |
| Text report | `Knowledge trace: <records> -> <acceptance criteria>` when knowledge selection is used, then `Selected scenarios (<n>, level: <level>):` lines `<feature> :: <title>`, then `Touched files (covered/valid lines):` lines sorted by covered lines descending then path, omitting files with zero covered lines, with `covered/valid` counts and compact ranges such as `L45-62, L118-130`. |
| JSON report | `level`, `scenarios` (`feature`, `title`, `level`), `files` (`path`, `covered`, `valid`, `covered_lines`, `line_ranges`), and `knowledge` (`records`, `acceptance_criteria`) only when knowledge selection is used; `files` is omitted for `--dry-run`. |
| Archive files | The configured archive coverage files and `README.md` are never written; temporary paths live under a `tempfile::TempDir` removed at exit. |

The archive coverage gate in [6.7](#67-givn-archive---change-id) keeps its
configured project report paths and distinctness check. `measure-coverage.sh`
reads `GIVN_COVERAGE_LEVELS` with default `both`.
