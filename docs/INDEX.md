# Documentation Index

Central entry point for the durable documentation under `docs/`.

| Status | Meaning |
|---|---|
| current | Current project, contract, or evidence document. |
| reference | Current operational or optional-tool reference. |

## Using Givn

- [Project README](../README.md): purpose, installation, quick start, guarantees, and agent targets.
- [Contributing](../CONTRIBUTING.md): acceptance package, development scripts, and self-dogfood sequence.
- [Workflow Overview](workflow.md): lifecycle, phases, behavior batches, gates, test levels, and archive recovery.
- [Workflow Diagram](workflow.svg): three-column lifecycle view, embedded in the workflow overview.
- [Reference](reference.md): CLI, configuration authority, skills, addons, runner and receipt contracts, recovery, and generated layout.
- [Java/Maven quick start](java-quickstart.md): Cucumber-JVM and Maven setup, both test levels, cucumber JSON, and coverage scripts.
- [Use-Case Model](use-case-model.md): use-case definition, scoping rules, authoring requirements, and rejection criteria.
- [Glossary](glossary.md): sole vocabulary authority for domain terms.
- [Domain Model](domain-model.md): bounded contexts, aggregates, and relationships.
- [Ise addon](ise.md): opt-in Specification, worktree rebuild, SCM view, and clean-room check.
- [Outline addon](outline.md): advisory call-tree report, supported languages, measurement limits, and no gate.
- [Development Record and Report](development-report.md): local recording, sensitivity limits, report screens, and analytics.
- [Design System](design/design-system.md): report tokens, primitives, breakpoints, accessibility rules, and reference views.
- [Manual Transition to 1.0](migrations/README.md): migration baseline, manual repair, skills-only transition, and recovery.
- [Visual Interface Contract Ideation](ideation/visual-interface-contract.md): UI as a first-class interface contract for changes and ISE rebuilds.

## Architecture

- [Arc42 README](arc42/README.md): entry point, documentation ownership, chapter map, and unknowns.
- [ADR Register](arc42/adr/README.md): accepted decisions, status rules, amendments, evidence, and archived records.
- [01 Introduction and Goals](arc42/01-introduction-and-goals.md): purpose, requirements, quality goals, and stakeholders.
- [02 Architecture Constraints](arc42/02-architecture-constraints.md): technical, configuration, and process constraints.
- [03 Context and Scope](arc42/03-context-and-scope.md): system boundary, external interfaces, and scope.
- [04 Solution Strategy](arc42/04-solution-strategy.md): strategic choices and their consequences.
- [05 Building Block View](arc42/05-building-block-view.md): crate, module, and responsibility decomposition.
- [06 Runtime View](arc42/06-runtime-view.md): init, guidance, checks, verification, archive, upgrade, reporting, and analysis flows.
- [07 Deployment View](arc42/07-deployment-view.md): distribution, installation, target environments, and release channels.
- [08 Cross-cutting Concepts](arc42/08-crosscutting-concepts.md): cascade, manifest, Gherkin, state, guidance, hooks, verification, addons, records, and analysis.
- [09 Architecture Decisions](arc42/09-architecture-decisions.md): register pointer and amendment map.
- [10 Quality Requirements](arc42/10-quality-requirements.md): quality tree, scenarios, and verification signals.
- [11 Risks and Technical Debt](arc42/11-risks-and-technical-debt.md): current risks, deliberate debt, and the post-1.0 backlog.
- [12 Glossary](arc42/12-glossary.md): link to the standalone glossary.

## Internals

- [Internals Glossary](internals-glossary.md): CLI, configuration, harness, file format, and report vocabulary.

## Maintenance Rule

A current document owns one contract and links to the authority for the rest.
