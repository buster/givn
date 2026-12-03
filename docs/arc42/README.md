# givn: Architecture Documentation (arc42)

Durable architecture documentation, organized by the [arc42](https://arc42.org)
template. One chapter per file. Chapter 9 is a register whose decisions live as
individual MADR files.

## Documentation Ownership

Each contract has one home:

| Subject | Authoritative document |
|---|---|
| Purpose, installation, quick start, brief guarantees | [README](../../README.md) |
| Lifecycle phases, gates, batch flow, recovery | [Workflow](../workflow.md) |
| CLI, configuration, skill invocation, runner and receipt contracts, layout | [Reference](../reference.md) |
| Step obligations an agent follows | Served instructions (`givn instructions <id>`) |
| Current architecture and constraints | These arc42 chapters |
| Decision rationale | [ADR register](adr/README.md) |
| Post-1.0 work | Chapter [11](11-risks-and-technical-debt.md) |

An active change's proposal, design, and specs own its planned behavior until
archive. Docs describe the project; they do not present planned work as pending.

## Current State

- One feature-free Rust binary with embedded defaults; no Cargo features and no model dependency.
- Configuration authority is split: `givn/config.yaml` (policy and graph), `givn/commands.yaml` (`verify`, `coverage`, `run`), `givn/ise.yaml` (declared Specification).
- Skills are the only generated invocation surface; no command files.
- `givn ise clean` and `givn ise check` operate on the working tree and write no copy, lockfile, or record (ADR-081).
- The outline report is advisory: no gate, verdict, waiver, or baseline.

Open limits, unproven targets, and deferred work live in
[chapter 11](11-risks-and-technical-debt.md); this chapter does not restate them.

## Chapters

| # | Chapter | Purpose |
|---|---|---|
| 1 | [Introduction and Goals](01-introduction-and-goals.md) | Purpose, capabilities, quality goals, stakeholders |
| 2 | [Architecture Constraints](02-architecture-constraints.md) | Stack, boundary, and Ise constraints |
| 3 | [Context and Scope](03-context-and-scope.md) | System boundary, external interfaces, scope |
| 4 | [Solution Strategy](04-solution-strategy.md) | Strategic choices and their ADRs |
| 5 | [Building Block View](05-building-block-view.md) | Modules, layers, and responsibilities |
| 6 | [Runtime View](06-runtime-view.md) | Lifecycle, gates, verification, archive, reporting |
| 7 | [Deployment View](07-deployment-view.md) | Binary, footprint, distribution, upgrade |
| 8 | [Cross-cutting Concepts](08-crosscutting-concepts.md) | Cascade, manifest, Gherkin, skills, gates, records |
| 9 | [Architecture Decisions](09-architecture-decisions.md) | [ADR register](adr/README.md) and individual records |
| 10 | [Quality Requirements](10-quality-requirements.md) | Quality tree, scenarios, verification |
| 11 | [Risks and Technical Debt](11-risks-and-technical-debt.md) | Current risks, deliberate debt, backlog |
| 12 | [Glossary](12-glossary.md) | Pointers to domain and internals glossaries |

## Reading Order

1. Chapters 1 and 4 for purpose and strategy.
2. Chapter 8 for cross-cutting mechanics, chapter 6 for runtime order.
3. The [ADR register](adr/README.md), then individual decisions.
4. Chapter 11 for known limits. Proposed, deprecated, and superseded records are
   history, not accepted architecture.

## Related Documents

[README](../../README.md), [workflow](../workflow.md), [reference](../reference.md), [migrations](../migrations/README.md), [outline](../outline.md), [ise](../ise.md).

*[Architecture documentation index](README.md)*
