# Domain Model

## Scope and modeling status

This model covers the working domain of a Givn project: the durable units a change evolves and the external systems the workflow depends on. It is an established structural map at the level of the documented use cases. It does not model internal Rust components, command parsing, or file formats; those belong to the architecture documentation.

## Structural overview

```mermaid
---
config:
  layout: elk
  elk:
    mergeEdges: false
  flowchart:
    nodeSpacing: 45
    rankSpacing: 80
---
flowchart TB
    subgraph workflow["Givn workflow (BC)"]
        change{{"Change<br/>Aggregate"}}
        corpus{{"Permanent specification corpus<br/>Aggregate"}}
        guidance{{"Effective guidance<br/>Aggregate"}}
        history{{"Development record<br/>Aggregate"}}
        change -->|contains| delta["Delta specification"]
        change -->|is archived into| corpus
    end

    subgraph project["Project record (BC)"]
        persona{{"Persona collection<br/>Aggregate"}}
        configuration{{"Project configuration<br/>Aggregate"}}
    end

    scm["Version-control system<br/>External system"]
    harness["Agent harness<br/>External system"]

    corpus -->|declares use cases and capabilities| persona
    guidance -->|renders from| configuration
    change -->|records revisions in| scm
    change -->|reads rebuild evidence from| history
    change -->|freezes declaration in| configuration
    harness -->|requests guidance and runs commands| guidance
    harness -->|implements and reviews| change
    history -->|records harness activity| harness

    classDef aggregateStyle fill:#dbeafe,stroke:#1e40af,stroke-width:3px,color:#172554;
    classDef externalStyle fill:#f3f4f6,stroke:#374151,stroke-width:2px,stroke-dasharray:6 4,color:#111827;
    class change,corpus,guidance,history,persona,configuration aggregateStyle;
    class scm,harness externalStyle;
    style workflow fill:#f0fdf4,stroke:#166534,stroke-width:2px,rx:24,ry:24,color:#14532d
    style project fill:#f0fdf4,stroke:#166534,stroke-width:2px,rx:24,ry:24,color:#14532d
```

Green boxes are bounded contexts, blue hexagons are aggregates, and dashed grey boxes are external systems; labeled arrows are domain relationships, not runtime calls.

## Boundaries and responsibilities

| Bounded context | Responsibility | Explicitly outside its responsibility |
|---|---|---|
| Givn workflow | One change's lifecycle, the permanent specification corpus published from archived changes, the effective guidance served for a project, and the development record | The host repository's build and runtime, and the agent harness's own execution model |
| Project record | Confirmed Personas, the Ise configuration, and the effective configuration that selects artifacts and addons | The content of a single change; a Persona is a stakeholder review lens, not a Gherkin actor |

| Aggregate | Owning context | Consistency responsibility |
|---|---|---|
| Change | Givn workflow | A change's proposal, delta specifications, design (including its Visual Design Contract, the three-axis `Ise rebuild decision`, and the distinct enforced `Rebuild decision`), visual evidence, visual approval request and receipt, review, and task evidence stay together and leave the active area only through archive. With the clean-trunk addon enabled, the change starts on its change branch from the default branch and archives there before merge. The enforced decision reads its clean/check evidence from the Development record, bound by the change-instance token. See [create-change](../givn/specs/create-change/usecase.md), [verify-change](../givn/specs/verify-change/usecase.md), [archive-change](../givn/specs/archive-change/usecase.md), and [rebuild-in-working-tree](../givn/specs/rebuild-in-working-tree/usecase.md). |
| Permanent specification corpus | Givn workflow | Use cases, capabilities, and their executable scenarios remain the durable behavior record. The corpus is the behavior aggregate of the Specification; it does not include contracts, limits, or the `e2e` package. See [make-usecases-canonical](../givn/specs/make-usecases-canonical/usecase.md), [discover-specifications](../givn/specs/discover-specifications/usecase.md), and [measure-scenario-coverage](../givn/specs/measure-scenario-coverage/usecase.md). |
| Effective guidance | Givn workflow | The instruction, skill, and addon-conditional guidance a project actually receives. See [obtain-effective-guidance](../givn/specs/obtain-effective-guidance/usecase.md). |
| Development record | Givn workflow | The local, best-effort record of agent activity and revisions. See [inspect-development-history](../givn/specs/inspect-development-history/usecase.md). |
| Persona collection | Project record | Confirmed stakeholder review lenses survive individual changes. See [persona identity reuse](../givn/specs/fragments/fragment.md). |
| Project configuration | Project record | Addon flags (including the default-enabled clean-trunk branch discipline), artifact graph, command settings, the Ise configuration, the User interface declaration, the Visual approval policy, the configuration version, and the durable visual contract under `docs/design/` resolve to one effective project record; each addon's materialization is the filesystem effect its registry entry declares, observed separately from the flag. The configuration version gates project commands against the installed Givn release. In Givn 1.1.0 the legacy visual path is rejected and upgrade prepares a normal visual migration change below 1.1.0. See [initialize-project](../givn/specs/initialize-project/usecase.md), [declare-user-interfaces](../givn/specs/declare-user-interfaces/usecase.md), [describe-screens](../givn/specs/describe-screens/usecase.md), [upgrade-a-project](../givn/specs/upgrade-a-project/usecase.md), and [verify-change](../givn/specs/verify-change/usecase.md). |

## Relationships

| Relationship | Domain meaning | Governing contract or specification |
|---|---|---|
| Change -> permanent specification corpus | An archived, proven change publishes its accepted deltas into the durable corpus. The corpus is not a copy of the change. | [archive-change](../givn/specs/archive-change/usecase.md) |
| Change -> delta specification | A change owns the executable delta that describes only its behavior changes. | [author-change](../givn/specs/author-change/usecase.md) |
| Permanent specification corpus -> Persona collection | A use case names confirmed Personas as review lenses; the corpus does not own their biographies. | [make-usecases-canonical](../givn/specs/make-usecases-canonical/usecase.md) and [personas](../givn/personas/) |
| Guidance -> project configuration | Effective guidance is the built-in asset plus the project's extension and addon-conditional sections. | [obtain-effective-guidance](../givn/specs/obtain-effective-guidance/usecase.md) |
| Change -> version-control system | Revisions are recorded through the selected SCM; archive history and attribution depend on it. With clean-trunk enabled, the default branch and change branch separate unarchived work from archived history. | [create-change](../givn/specs/create-change/usecase.md), [archive-change](../givn/specs/archive-change/usecase.md), and [attribute commits](../givn/specs/fragments/fragment.md) |
| Change -> Development record | A rebuild's enforced decision reads the successful `givn ise clean` and later `givn ise check --since` entries scoped to the change and bound by the change-instance token. The record stays best-effort and does not become a second change store. | [verify-change](../givn/specs/verify-change/usecase.md) and [inspect-development-history](../givn/specs/inspect-development-history/usecase.md) |
| Change -> Project configuration | A change lock freezes the project's User interface declaration, Visual approval policy, and add-on values at change start; a mid-change edit applies to later changes only. | [declare-user-interfaces](../givn/specs/declare-user-interfaces/usecase.md), [verify-change](../givn/specs/verify-change/usecase.md), and [create-change](../givn/specs/create-change/usecase.md) |
| Agent harness -> effective guidance | The harness requests instructions, loads generated skills, and invokes the CLI. | [obtain-effective-guidance](../givn/specs/obtain-effective-guidance/usecase.md) |
| Agent harness -> change | The harness authors, implements, reviews, and commits the change under the served rules. | [author-change](../givn/specs/author-change/usecase.md) and [verify-change](../givn/specs/verify-change/usecase.md) |
| Development record -> agent harness | The record observes harness activity; it never invents missing attribution. | [inspect-development-history](../givn/specs/inspect-development-history/usecase.md) |

*[Documentation index](INDEX.md)*
