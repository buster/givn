<!-- givn:base-sha256:74881ba8f2379946454c113d2ee0a987d2f83e7ad3436bcd2227adc5b6de8939 -->
# Use case: upgrade-a-project

## Level

!

## Actors

- Project maintainer
- Supporting: Authoring agent

## Goal

Cross a supported release gap with reviewable managed revisions, preserving user-owned content and accurately reporting recovery from a committed checkpoint.

The delta: an upgrade below Givn 1.1.0 prepares a normal visual migration change,
reports it strongly, preserves project-authored visual files, and keeps the
release migration path authoritative.

The delta: every project command compares the project's configuration version
with the installed Givn version; a mismatch or unreadable marker refuses work
with both versions and the upgrade instruction, and `givn upgrade` remains the
only path past an older configuration.

## Trigger

The maintainer upgrades Givn.

## Preconditions

- The project configuration and repository state are available.
- Git or Fossil is selected, with a clean-state witness and a committed version-control checkpoint.
- The project's effective addon set is readable; it may or may not make `ise` effective.
- The Ise configuration file is either absent or project-owned content.
- 1.0 is the supported migration baseline; configuration format is a separate concern. During 0.9.10 preparation a manually current-format 0.x project can receive a migration-free managed refresh. Older configurations may require manual repair before managed writes.
- A project command other than `givn upgrade` runs only when the configuration version matches the installed Givn version; an older configuration or unreadable marker allows only `givn upgrade`, and a newer configuration refuses every command.

## Main flow

1. The maintainer requests an upgrade; the system records the committed checkpoint and refuses before writes for dirty projects or missing version control.
2. The system detects the project version and validates configuration ownership. Pre-1.0 projects receive manual transition guidance, not embedded old migration bundles or compatibility aliases; unsupported old keys refuse before writes.
3. For a supported project, the system synchronizes the managed scaffold and thin skills, removes only recognizable generated legacy commands, and leaves project-owned content authoritative. When `ise` is effective and the Ise configuration file is absent, the system writes the documented Ise-configuration scaffold seeded with the durable Specification paths that already exist and reports the write; an existing Ise configuration is left byte-for-byte and reported as project-owned.
4. The system publishes the calculated allowlist-only managed revision, excluding project extensions and custom replacements; improved built-in rules are available at the next instruction request. The revision contains the Ise configuration this upgrade wrote and never an existing one.
5. An applicable future supported migration route produces a reviewable plan recording the actual managed upgrade revision. An existing plan is preserved and reported.
6. On the migration-free managed upgrade path, when the configuration version is below `1.1.0`, the system prepares one normal visual migration change (`migrate-visual-contract-1-1-0`) with `visual-migration.yaml`, `proposal.md`, and `config-lock.yaml`, records the actual managed upgrade revision, commits the prepared change separately, and prints a strong action-required hint; the developer decides whether to carry it out and the preparation changes no `docs/design/` file or project specification. A repeated upgrade or an existing migration change preserves it and reports the existing change.
7. For a project that declares `web` or `tui`, the system preserves every project-authored visual file byte-for-byte and reports a missing `docs/design/**` `keep:` entry in `givn/ise.yaml` or missing visual artifacts as an advisory without rewriting the configuration and without inventing tokens or screen descriptions.
8. The system reports completed writes and revisions, pending work, and any removed commands or manual transitions accurately, naming whether the Ise configuration was written or preserved and naming a prepared visual migration change.

## Extensions

- 1: uncommitted changes exist → refuse before writes, naming dirty paths and preserving user work; protects the minimal guarantee.
- 1: no supported version-control system or committed checkpoint exists → refuse before writes and name the checkpoint requirement; protects the minimal guarantee.
- 2: unsupported old configuration exists → name offending keys and applicable manual communication_policy, challenge, and skills-only transitions without converting them; protects the minimal guarantee.
- 3: the project is already current and no managed file differs → report state and publish no revision; protects the success guarantee.
- 3: the project is already current and an effective `ise` has no Ise configuration → the scaffold is written and published as the one managed revision; protects the success guarantee.
- 3: the Ise configuration already exists → preserve it byte-for-byte, stage nothing for it, and report it as project-owned; protects the minimal guarantee.
- 3: `ise` is not effective → write no Ise configuration and touch none; an Ise configuration left in the tree is preserved and no `ise` gate reads it; protects the success guarantee.
- 3: the Ise configuration scaffold cannot be written → exit nonzero, name the path and the writes already completed, and offer checkpoint-based recovery without a rollback claim; protects the minimal guarantee.
- 3: a project-owned replacement, extension, or customized legacy command exists → preserve it byte-for-byte and report any manual transition; protects the minimal guarantee.
- 4: writing or publication fails after some work completed → exit nonzero and identify the failed operation, checkpoint, completed writes (including a written Ise configuration), actual published revisions, and pending work; offer operator restoration or fix-forward without automatic reset or clean; protects the minimal guarantee.
- 5: a migration plan already exists → preserve and identify its proposal and design; protects the success guarantee.
- 6: a pending release migration or a resolved release catalog route exists → keep that release path authoritative and prepare no visual migration change; protects the success guarantee.
- 6: the configuration version is below `1.1.0` on the migration-free path → prepare the visual migration change in a separate commit after the managed revision and report the strong hint; protects the success guarantee.
- 6: a prepared visual migration change or its deterministic change directory already exists → preserve its files byte-for-byte, report the existing change, and create no second migration commit; protects the minimal guarantee.
- 6: preparing or committing the visual migration change fails after the managed revision was published → exit nonzero, name the failed operation, the published managed revision, the partial change state, and checkpoint-based operator recovery without reset; protects the minimal guarantee.
- 7: a declared `web` or `tui` project has project-authored visual files → preserve them byte-for-byte and report no invented content; protects the minimal guarantee.
- 7: a declared `web` or `tui` project has `ise` effective and `givn/ise.yaml` lacks `docs/design/**` in `keep:` → report the missing retention entry as an advisory without rewriting the file; protects the minimal guarantee.
- 7: a declared `web` or `tui` project lacks a durable visual artifact → report the missing artifact without creating or rewriting tokens or screen descriptions; protects the minimal guarantee.
- 8: a consumer invokes a removed command → report it unavailable rather than silently substituting another action; protects the success guarantee.
- 9: a project command runs with a configuration version below the installed version, or with a missing or unreadable marker → refuse before any work, name both versions and `givn upgrade`, write no project file or development record, and allow only `givn upgrade`; protects the minimal guarantee.
- 9: a project command or `givn upgrade` runs with a configuration version above the installed version → refuse before any work, name both versions and instruct a matching or newer Givn, and never lower the marker; protects the minimal guarantee.

## Rules

- 1.0 is the supported migration baseline. Embedded pre-1.0 bundles and catalog routes are removed; 0.x configurations may break and need manual repair, not automatic conversion or compatibility aliases.
- Version detection and the future migration mechanism remain available for applicable supported routes; historical migration rationale remains reviewable.
- The installed Givn package version is the upgrade target. On the migration-free managed upgrade path, a configuration version below `1.1.0` is sufficient to prepare the visual migration change; a missing or unparseable marker is treated as below `1.1.0`.
- The release migration catalog and pending `migration.yaml` detection keep precedence and their existing idempotence. The visual migration uses `visual-migration.yaml` and change id `migrate-visual-contract-1-1-0` so the two pending signals never collide.
- The prepared visual migration change is a normal change scaffold: `visual-migration.yaml` records schema version 1, source and target versions, tool version, and the actual managed upgrade commit; `proposal.md` asks for project-specific task derivation and contains no fabricated design-review, review, or implementation evidence; `config-lock.yaml` records the change start. Preparation creates or rewrites no `docs/design/` file, token, screen description, reference step, or project specification.
- Repeating an upgrade or finding an existing prepared visual migration change or deterministic change directory preserves its proposal, design, and metadata byte-for-byte and creates no second migration commit. Only the developer decides whether to complete the change; the archive and review gates remain required.
- For a declared `web` or `tui` project, upgrade preserves project-authored tokens, `design-system.md`, screen descriptions, and canonical references byte-for-byte, reports missing `docs/design/**` `keep:` coverage in `givn/ise.yaml` as an advisory without rewriting the file, and never invents tokens or screen descriptions.
- A `none` or `cli` migration needs no screen references; a plain CLI keeps its transcript contract. The legacy visual path stays rejected for both.
- Managed upgrades use a clean committed checkpoint on both Git and Fossil. Ignored managed paths are staged only through the calculated allowlist.
- The managed revision refreshes thin skills and managed integration only; it never stages, merges, rewrites, or injects into project extensions or custom replacements and never destroys specifications or user-owned files.
- `givn/ise.yaml` is written only when `ise` is effective and the file is absent. Its content is the documented shape plus a seed of the durable Specification paths that already exist; the next Ise-configuration edit owns the content. The seed names no absent, generated, or historical path and leaves `e2e:` and `source:` empty.
- An existing Ise configuration is project-owned: byte-for-byte, never rewritten, never staged as a modification, and reported as project-owned. An Ise configuration left behind after `ise` was disabled is preserved and never read.
- The write and the staged set extend together. An Ise configuration this upgrade wrote joins the calculated allowlist and the failure snapshot, so the published revision and the failure report both name it; an existing Ise configuration joins neither. The revision is never empty of a file the upgrade wrote.
- The upgrade reads the effective addon set and changes no addon state; `ise` depends on no other addon.
- Ise-configuration findings are advisory at upgrade time. A declared path that does not exist yet is reported by `givn lint` and never refuses the upgrade; the change check remains the blocking gate for a change.
- The Ise configuration is not a migration plan: it adds no change, no plan revision, and no migration bundle. A repeated upgrade on an unchanged project produces no diff and no revision.
- Recognizable generated legacy commands may be removed, but no new command surface is generated. Custom commands stay byte-for-byte and are reported for manual transition.
- A successful managed refresh reports the manual 1.0 transition work that remains: every built-in-core addon key still declared under `addons:` is named as built-in core and removable, and the two-level runner contract (`verify.command` excludes `@e2e`, `verify.e2e_command` runs only `@e2e`, no `GIVN_RESULT_SCOPE` branch) is named as unverifiable manual work. The upgrade still succeeds and publishes its revision.
- The no-change instructions report names the same remaining built-in-core keys as an advisory until they are removed; it changes no state and no exit code. Detection uses the declared keys, never the `givn_config_version` marker.
- Improved built-in rules are served at the next request without another rule-content synchronization revision.
- A future supported migration plan records the actual managed upgrade revision. A migration-free supported upgrade publishes exactly one allowlist-only revision and no plan revision.
- Local-only upgrades can remove generated guidance from tracking while keeping refreshed local skills, without modifying committed human-authored AGENTS.md.
- A failure can leave partial writes or published revisions. Report actual state and recovery from the checkpoint, distinguishing pending from completed work; never perform automatic reset/clean or promise complete rollback.
- Operator-controlled restoration or fix-forward is the recovery contract; no expanded transaction or history-rewrite subsystem is implied.
- Every project command compares the configuration version with the installed Givn version before performing its work; matching versions proceed, an older configuration or unreadable marker refuses every command except `givn upgrade`, and a newer configuration refuses every command including `givn upgrade`.
- The refusal names the installed version, the recorded configuration version or unreadable marker, and `givn upgrade` for an older configuration; a newer configuration instructs the developer to install a matching or newer Givn binary.
- The refusal is read-only: it writes no project file, creates no development record entry, and never runs an upgrade automatically.
- Help, version, and shell completion output remain available without project configuration; a directory without a project configuration is not version-gated, so initial setup and existing non-project behavior are unchanged.
- `givn upgrade` advances an older configuration marker to the installed version through the existing managed upgrade flow; it never lowers a newer configuration marker.

## Examples

- A `1.0.0` project runs `givn upgrade`: the managed revision advances the configuration to the installed Givn version, a second commit prepares `migrate-visual-contract-1-1-0` with `visual-migration.yaml`, and the output prints the strong action-required hint; no `docs/design/` file is created.
- Repeating `givn upgrade` on that project reports the prepared change already exists and creates no second migration commit.
- A newly declared web project with edited `docs/design/tokens.json` and `docs/design/design-system.md` runs upgrade; both files and its screen descriptions stay byte-identical, and a missing `docs/design/**` keep entry is reported as an advisory while `givn/ise.yaml` stays untouched.
- A declared web project with no `docs/design/tokens.json` receives an advisory naming the missing artifact; upgrade creates no tokens or screen descriptions.
- A legacy project with `ise: true` but no `docs/design/**` in `keep:` gets an advisory about the missing retained visual contract; its `ise.yaml` stays untouched.
- Absent Ise configuration, `ise: true`: `givn upgrade` writes `givn/ise.yaml` with a `keep:` seed of the durable Specification paths that exist and empty `e2e:` and `source:` lists, then publishes one allowlist-only revision containing it; `givn lint` afterwards reports any declared path missing from the tree as advisory.
- Edited Ise configuration: a project that added `docs/reference.md` to `keep:` and its crate roots to `source:` receives a revision with no diff for `givn/ise.yaml`, and the report calls it project-owned.
- Ise configuration deleted on a current project: the upgrade writes and publishes it as the one managed revision; running the upgrade again produces no diff and no revision.
- `ise` disabled with a leftover Ise configuration: the upgrade preserves the file untouched and writes nothing; `givn addons enable ise` is the next step and also preserves it.
- Dirty project: the upgrade refuses before writes and an existing Ise configuration stays byte-for-byte.
- Publication failure after the Ise configuration was written: the report names the written path, the completed writes, the checkpoint, and any revision actually published; the operator restores or repairs forward.
- A clean Git project at the supported baseline receives one managed revision containing only allowlisted integration changes; a Fossil project receives the corresponding check-in shape.
- A project that kept `challenge: true`: the upgrade publishes its managed revision and names `addons.challenge` as built-in core and removable, together with the runner contract; a repeated upgrade repeats the names until the key is removed.
- A 0.7 project receives 1.0-baseline and manual key/skills transition guidance, not an aggregate embedded 0.x plan.
- A future supported route adds a reviewable migration plan naming the actual upgrade revision; an existing proposal and design are never overwritten.
- A custom legacy command and an extension saying "Keep proposals under 500 words" remain byte-for-byte unchanged.
- A `1.2.0` binary runs `givn status` against a `1.0.0` configuration: the command exits non-zero, prints both versions and `Run \`givn upgrade\` before other commands`, and changes no file or development record; `givn upgrade` then advances the marker and `givn status` succeeds.
- A `1.2.0` binary runs `givn upgrade` against a `1.3.0` configuration: the command refuses and the `1.3.0` marker remains byte-for-byte unchanged.

## Minimal guarantee

Preflight refusal preserves project files, including an existing Ise configuration.
Later failures preserve user-owned specifications, extensions, and replacements
and report actual partial state and checkpoint-based operator recovery without
claiming rollback; an upgrade never writes an Ise configuration when `ise` is not
effective and never rewrites one that exists.
A version-gate refusal leaves project files and the development record unchanged.

## Success guarantee

Supported upgrade work is explicit in version history, future migration plans
are reviewable and revision-bound, and thin skills reach current effective
rules while user-owned content remains unchanged; the project receives the
seeded Ise configuration of the Specification when `ise` is effective and it was
absent, with an existing Ise configuration unchanged; pre-1.0 transitions are explicitly manual,
and remaining manual transition work is named at the next upgrade or instruction request.
A developer never runs a mismatched project command against an un-upgraded
configuration: the refusal names both versions and the upgrade path.

## Personas

- developer--primary-user
- givn-maintainer--owner

## Capabilities

- apply-a-managed-upgrade

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| apply-a-managed-upgrade | run a managed upgrade (a below-1.1.0 project preparing a visual migration change, a declared web project preserving its files, and an absent, edited, or `ise`-disabled Ise configuration are precondition variants) | A clean project without migration requirements receives one managed upgrade commit |
| apply-a-managed-upgrade | run a project command while the configuration version differs from the installed Givn version (older, newer, and unreadable markers are variants) | A project command refuses an older configuration and directs to upgrade |
| apply-a-managed-upgrade | request project-state instructions with an unfinished 1.0 transition | Instructions surface an unfinished 1.0 transition |
| apply-a-managed-upgrade | invoke a retired engine command | A consumer invoking a retired engine command is told it does not exist |
| apply-a-managed-upgrade | invoke the retired history rewrite command | A consumer invoking the retired history rewrite command is told it does not exist |
| apply-a-managed-upgrade | archive a maintenance migration | A completed maintenance migration can be archived without a product specification |

## Includes

- fragment: support

## Extends

- none

## Out of scope

Changing product specifications during an upgrade; publishing releases
(`publish-a-release`); the Ise configuration's content and validation
(`configure-ise`); the first enable that scaffolds the Ise configuration
(`initialize-project`); repairing addon configuration by hand (the addon
commands); running an upgrade automatically from another project command;
downgrading a newer configuration to an older binary.

## Diagram

```mermaid
flowchart LR
  Maintainer((Maintainer)) --> Witness[[Witness the clean state]]
  Witness --> Sync[[Synchronize scaffold and skills]]
  Sync --> Decl[[Write the Ise configuration when ise is effective and absent]]
  Decl --> Upgrade[[Publish the allowlist-only revision]]
  Upgrade --> Plan[[Publish the plan revision]]
  Upgrade --> Report[[Report writes, revisions, and preserved content]]
```
