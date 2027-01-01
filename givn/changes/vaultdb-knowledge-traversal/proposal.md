# Proposal: vaultdb-knowledge-traversal

## Release note

Resolve knowledge coverage selectors through the vaultdb graph engine.

## Use-Case Context

- Use-case ID: measure-scenario-coverage
- Kokomo story and acceptance criterion IDs: none
- Ideation topic: none
- Seed path: none
- Confirmed Personas: none (CLI capability without a persona-specific interface contract)

## Review Context

- Review kind: self-review
- Reason: Replaces the vault reading inside the coverage knowledge resolver with the vaultdb vault engine and pins the resolution invariants. No new selector, gate, output field, or workflow step appears.

## Problem / Opportunity

`givn coverage --knowledge <ID>` resolves knowledge records to their linked
acceptance criteria. The knowledge vault is a vaultdb vault; the coverage
selector reads it with its own markdown walk, YAML frontmatter parse, and
wikilink extraction.

Two readings of the same vault can diverge. A wikilink form the vault engine
resolves (an alias, a section anchor, a path-qualified target) has to be
re-implemented and re-tested in Givn, and a vault change accepted by the engine
can resolve differently in coverage selection. The architecture documentation
records the duplication as R-187.

The link graph of a vault also carries links that are not relations. A record
body can mention another record, and a feedback or decision note can point at a
story. A coverage trace must never grow because of such a mention: the
acceptance criteria of a selector come from the declared relation fields only.

## Proposed Solution

Keep the `--knowledge <ID>` selector contract and move its resolution onto the
vaultdb vault engine, with these observable guarantees:

- **Relation-only resolution**: a wikilink is a relation edge only when it sits
  in a declared relation field of its record (`story`, `verifies`, `uses`,
  `epic`, `milestone`, `processes`, `process`, `context`, `constrains`,
  `source_events`, `relationship`, `upstream`, `downstream`, `subdomain`,
  `implements`). A record body or a record type outside the canonical relation
  table never adds an acceptance criterion to a trace.
- **Wikilink forms resolve as the vault resolves them**: aliased, section
  anchored, and path-qualified targets in relation fields reach the same
  record and the same acceptance criteria.
- **Multi-hop chains stay whole**: `Subdomain` -> `BoundedContext` -> `Epic` ->
  `Story` -> `AcceptanceCriterion` and the other canonical chains resolve to
  the acceptance criteria at the end of the chain.
- **The 14 record types keep their resolution**: `AC`, `ST`, `EP`, `MS`,
  `RULE`, `CMD`, `POL`, `RM`, `IF`, `AGG`, `PROC`, `BC`, `SD`, and `CHG`
  resolve to the same acceptance criteria as today.
- **Refusals stay**: a disabled knowledge addon, an unknown record, a record
  without linked acceptance criteria, duplicate record identifiers, and
  malformed record frontmatter each exit non-zero with the current diagnostic
  naming the record identifier or the record file.
- **Outputs stay**: the `Knowledge trace:` text line, the JSON `knowledge`
  object, and the selection, level, and touched-file report keep their fields
  and ordering.

## Capability Routing

`givn spec route --change vaultdb-knowledge-traversal` reports no signal (the
top candidates tie). The resolution of knowledge selectors belongs to the
existing scenario coverage capability.

| Proposed capability | Decision | Rationale (if deviated from route) |
|---|---|---|
| measure-scenario-coverage | `EXTEND measure-scenario-coverage` | The change adds invariants to the existing knowledge selector of scenario coverage. It introduces no new user goal, command, or capability. |

## Out of Scope

- **Vault content**: new record types, new relation fields, or schema changes in
  `knowledge/`.
- **Vault validation**: `givn knowledge check` rules and findings.
- **Other record types**: resolving events, terms, goals, personas, decisions,
  questions, evidence, feedback, or context relationships directly to
  acceptance criteria.
- **Other selectors and reports**: path, tag, and title selection, coverage
  configuration, archive coverage files, and README badges.
- **General graph queries**: arbitrary traversal commands over the vault.

## Open Questions

None.
