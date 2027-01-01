<!-- givn:base-sha256:28735dc0eca7f272946f96bef00d0d5da9526cf8210ae62f7ed83b38b4dc43a7 -->
# Use case: govern-knowledge-base

## Level

!

## Actors

- Developer
- Supporting: Authoring agent

## Goal

Keep the shared Kokomo/Givn knowledge vault consistent with its schema, ownership, link-direction, and Givn-boundary contract.

## Trigger

The developer validates the shared knowledge vault.

## Preconditions

- The kokomo addon is effective and `knowledge/` holds a vaultdb vault.

## Main flow

1. The developer requests the knowledge vault check.
2. The system reads every record and the Givn specification corpus and validates schema fields, record identity, collection membership, ownership, typed relation targets, canonical link direction, planning consistency, body hygiene, and the Givn-to-Kokomo boundary.
3. A valid vault reports its record count and exits successfully; an invalid vault reports each finding with its record path and exits non-zero.

## Extensions

- 1: a record or contract violates the knowledge contract -> the system reports the finding without modifying any record; protects the minimal guarantee.

## Rules

- The vault validates against the embedded schema and the embedded conventions and template contract.
- Term and Persona are shared records and the sole vocabulary and persona source in knowledge mode; Givn writes them only as `status: draft` with `confidence: assumed`.
- Command, Policy, and Event link their Process through `process`; only Process carries the BoundedContext `context` link.
- Rule.constrains targets Command, Aggregate, Policy, or Rule; Policy carries no rule list.
- Story.rules and Story.processes remain the planning view; the check enforces rule coverage and process inclusion only for `reviewed` or `approved` Stories.
- Story bodies carry no wikilinks and no copied text from other records; AcceptanceCriterion remains a separate record.
- The vault contains no usecases index collection and the CLI exposes no kokomo sync command; the canonical use-case contract lives under `givn/specs/<usecase-id>/usecase.md`.
- The `kokomo` command offers `check` and `status` while the `kokomo` addon is effective; while the addon is disabled the command is absent from the CLI command tree, so its name reads as an unrecognized subcommand and its help text is unavailable. The `--knowledge` selector on `givn coverage` keeps its name and is refused with a message naming the `kokomo` addon.
- Change index records carry `change_id` and `implements` only; Feedback targets link only Kokomo and shared domain records.
- Every `@AC-*` tag in the Givn corpus resolves to an AcceptanceCriterion record; coverage is required only for stories implemented by a Change record.
- Term.see_also targets only Term records; mutual references remain allowed.

## Examples

- A valid vault stores process links on Command, Policy, and Event records, keeps Rule.constrains on the Rule, and reports a clean check.
- A Story body with a wikilink or copied foreign text fails the check with a named finding.
- A Feedback record targeting a Change record fails the typed relation check.

## Minimal guarantee

An invalid vault produces findings and exits non-zero without modifying any record.

## Success guarantee

The vault passes the check with no findings and reports the record count.

## Personas

- none

## Capabilities

- check-knowledge-base
- derive-discovery-flow

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| check-knowledge-base | validate the shared knowledge vault | A valid knowledge vault reports a clean check |
| derive-discovery-flow | inspect Kokomo discovery progress from the knowledge vault | Discovery status reports step progress and next story from the knowledge vault |

## Includes

- none

## Extends

- none

## Out of scope

Changing records automatically, migrating other projects' vaults, querying or traversing the graph, and authoring domain models on behalf of the user.

## Diagram

```mermaid
flowchart LR
  Developer((Developer)) --> Check[[Run kokomo check]]
  Check --> Validate[[Validate vault contract]]
  Validate --> Report[[Report valid or findings]]
```
