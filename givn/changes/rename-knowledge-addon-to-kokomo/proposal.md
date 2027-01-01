# Proposal: rename-knowledge-addon-to-kokomo

## Release note

The knowledge addon is renamed to kokomo, exposing givn kokomo check and status while the addon is enabled and keeping the knowledge/ vault directory.

## Use-Case Context

- Use-case ID: initialize-project (`enable-optional-addons`, `initialize-a-project`), govern-knowledge-base (`check-knowledge-base`, `derive-discovery-flow`), measure-scenario-coverage, verify-change (`check-specification-health`, `visual-review-gate`), fragments (`instruction-integrity`)
- Ideation topic: none
- Seed path: none
- Confirmed Personas: none (the change renames an addon identifier in existing configuration keys, CLI output, and generated guidance; it introduces no visual contract)

## Review Context

- Review kind: self-review
- Reason: the change renames one addon across its configuration key, generated guidance, instruction id, and command name. It adds no capability, no architecture decision, and no visual contract.

## Problem / Opportunity

Givn ships two names for the same thing. The addon is called `knowledge`, while the product that owns the vault model, the discovery steps, and the shared records is Kokomo. Every reader of `givn/config.yaml`, `givn addons list`, `givn knowledge check`, and the `givn-knowledge` skill sees the generic word `knowledge` where the product name belongs, and `knowledge` is also the name of the vault directory and of the coverage selector, so one word carries three meanings.

The rename gives the addon the product's own name and leaves the word `knowledge` to the vault: the `knowledge/` directory, `--knowledge` coverage selectors, and the vault record types keep their names.

## Proposed Solution

The addon is named `kokomo`. `givn/config.yaml` carries `addons.kokomo`, and the addon keeps the opt-in posture `ise` has: a declared default of `false`, no key written by a fresh `givn init`, an explicit `false` written by `--no-addons`, and enablement through `givn addons enable kokomo`. `givn addons list` reports the addon under the name `kokomo`, and enabling it scaffolds the same `knowledge/` vault it scaffolds today.

A configuration that still carries the retired `addons.knowledge` key is refused before any write. The refusal names `knowledge` as a retired addon key and names `kokomo` as its replacement. No alias converts the retired key.

The addon installs the skill `givn-kokomo` into each selected agent target and serves the instruction `givn instructions kokomo`. A synchronization on a project that was set up before the rename removes the retired `givn-knowledge` skill from every selected target. With the addon disabled, `givn instructions kokomo` is refused as an unknown instruction.

While `kokomo` is effective, `givn kokomo check` validates the vault and `givn kokomo status` reports discovery progress, each accepting `--json`. `givn kokomo sync` stays refused. While the addon is disabled, `givn kokomo` is absent from the command tree: `givn --help` omits it, and `givn kokomo check`, `givn kokomo status`, and `givn kokomo --help` fail as an unrecognized subcommand.

`givn coverage --knowledge <ID>` keeps the flag name and reads records from the `knowledge/` vault. While `kokomo` is disabled the request is refused with a message naming the `kokomo` addon.

The vault stays where it is. `knowledge/CONVENTIONS.md`, `knowledge/vaultdb-schema.yaml`, `knowledge/.templates/`, and the collection directories keep their paths, so an existing vault keeps working without moving a file.

## Capability Routing

`givn spec route` reported no signal: the top candidates tie. The decision below is recorded with its rationale.

| Proposed capability | Decision | Rationale |
|---|---|---|
| `enable-optional-addons` | `EXTEND enable-optional-addons` | Owns the addon registry, the per-addon declared default, the enable, disable, and list surface, the retired addon key refusal, and the materialized vault scaffold. The rename changes the addon id inside all four. |
| `initialize-a-project` | `EXTEND initialize-a-project` | Owns the fresh-initialization addon posture assertion: an initialized project names no key for the opt-in addons. |
| `check-knowledge-base` | `EXTEND check-knowledge-base` | Owns every scenario that invokes the vault check command, the refused sync subcommand, and the guarded command surface. |
| `derive-discovery-flow` | `EXTEND derive-discovery-flow` | Owns the scenarios that invoke the discovery status command, the instruction guidance in knowledge mode, and the addon toggle that ends discovery reporting. |
| `instruction-integrity` | `EXTEND instruction-integrity` | Owns the scenarios that name the installed addon skill, the addon's instruction, and the skill set a disable restores. |
| `measure-scenario-coverage` | `EXTEND measure-scenario-coverage` | Owns the `--knowledge` selector, its disabled-addon refusal, and every scenario whose precondition enables the addon. |
| `check-specification-health` | `EXTEND check-specification-health` | Owns the persona-resolution scenarios whose precondition sets the addon key. |
| `visual-review-gate` | `EXTEND visual-review-gate` | Owns the visual review scenarios whose precondition enables the addon beside a valid vault. |

## Out of Scope

- Extracting a standalone `kokomo` binary. The addon's behavior is grouped behind one boundary so a later extraction removes no core Givn behavior.
- Renaming the `knowledge/` vault directory, its contract documents, or its collection folders, and moving existing vault files.
- Renaming the `givn coverage --knowledge <ID>` flag, its `Knowledge trace:` output, or the `knowledge` key of the coverage JSON report.
- Aliasing the retired `addons.knowledge` key or keeping the retired `givn-knowledge` skill installed.
- Giving `givn instructions knowledge` a rename refusal: the id resolves as an unknown artifact, whose refusal lists the known instruction ids.
- Changing vault validation rules, discovery steps, the vault schema, or the wording of `knowledge base valid`, `knowledge check failed`, and the `knowledge` collection findings.
- Renaming the "knowledge mode" wording in served guidance and scenario titles.

## Open Questions

None. The CLI surface decision (`givn kokomo check` and `givn kokomo status`, hidden while the addon is disabled, with `--knowledge` kept on `givn coverage`) is resolved.
