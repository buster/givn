# Glossary

`docs/glossary.md` is the sole vocabulary authority for the project's domain terms. Structure and relationships live in [the domain model](domain-model.md); behaviour lives in the governing use-case contracts and specifications. CLI, harness, file-format, and report terms live in the [internals glossary](internals-glossary.md), a technical reference, not a second domain authority.

| Term | Definition |
|---|---|
| **Archive** | The transition that merges a completed change's accepted delta into the permanent specification corpus, then proves the tested revision. Not the archive directory. |
| **Archive verification receipt** | The `verification.json` in `givn/archive/<id>/` binding a proven archive to the tested revision and its test-level counts. It proves the merged candidate after archive, not the change delta. Anti-terms: verification manifest, evidence cache. |
| **Behavior batch** | A coherent group of related scenarios implemented with one test phase, one implementation phase, one refactor phase, and one batch commit. Anti-term: scenario commit. |
| **Capability** | A named behavior unit owned by exactly one use case whose permanent executable form is one `.feature` file. Not the use case itself. |
| **Change** | A unit of work under `givn/changes/<id>/` owning a proposal, delta features, design, tasks, review, and evidence, moving to `givn/archive/<id>/` once proven. |
| **Change verification receipt** | The record `givn check tasks` writes for one change, binding the tested revision, digests, test-level outcomes, evidence, and finish time. It is current while that evidence matches and proves the change before review. Anti-terms: review proof, test cache. |
| **Component** | The replaceable unit behind one Component interface: one named responsibility whose Source code can be replaced without changing its consumers. Not an arc42 building block or a Maven module. |
| **Component interface** | The narrow callable surface through which a consumer uses a Component. Reserve External contract for cross-System agreements and Port for a network port. |
| **Config lock** | The change-local `config-lock.yaml` recording effective add-on values and operator overrides when a change starts; review and archive fail on drift. Anti-term: config snapshot. |
| **Delta** | An active Gherkin feature marked `@givn.delta` that describes Added, Modified, or Removed scenarios for the change. |
| **Design** | The change artifact `design.md`: implementation approach, technology and step locations, decisions, interaction coverage, visual contract, and local runnability. It states how; the proposal states what and why. |
| **Design review** | The mandatory step that interrogates the design before tasks are written and applies the answers as updates. It checks the plan; the review checks the implementation. |
| **Domain model** | The durable thin structural map at `docs/domain-model.md`: bounded contexts, collapsed aggregates, external systems, boundaries, and relationships, linking to contracts rather than copying rules. |
| **End-to-end (E2E) test** | A black-box acceptance test that exercises a product only through real external interfaces, shares no code with production source, and must pass against a rebuild unchanged. A Component test exercises one module boundary and is rewritten. |
| **External contract** | An external interface agreement the System must preserve, such as an OpenAPI document, a schema, or a protocol. It crosses the System boundary; a use-case contract states one actor's goal. Anti-term: bare Contract. |
| **Feature** | A Gherkin `.feature` file holding executable scenarios; a permanent feature carries one capability's behavior, a delta feature carries a change's Added, Modified, or Removed scenarios. |
| **Fragment** | Reusable behavior with no independent user goal, under `givn/specs/fragments/` and included by use cases. Not a use case. |
| **Ise guidance** | The project-owned advisory values in `givn/ise.yaml` that new changes should prefer: `scope`, `access`, `outcome`, `fresh_subagent`, and `default_rebuild`, each with a default. `givn instructions` serves them; no gate enforces them and the change records its own decision. Anti-terms: guidance settings, rebuild policy. |
| **Overlap classification** | The review decision for a deterministic overlap finding: `duplicate`, `variant`, or `boundary`, recorded in `## Overlap dispositions`. It answers what two scenarios are to each other. |
| **Permanent specification corpus** | The durable behavior record under `givn/specs/<usecase-id>/`: use cases, capabilities, and their tag-stripped permanent features, published only by a proven archive. It excludes contracts, limits, and the E2E package. |
| **Persona** | A documented embodiment of one persona segment, kept as a living record of decisions, needs, and open demands, that reviews every artifact affecting it. Not a Gherkin actor. |
| **Persona review** | The review's `PERSONAS:` line naming the confirmed Persona that reviewed a web or terminal visual change. `Interface: none` is exempt; the token is the gate's stable marker. |
| **Primary actor** | The actor whose single goal a use case contracts; named first in `## Actors`, with additional actors marked `Supporting:`. Anti-term: main actor. |
| **Project** | One repository containing Source code, Specification, change records, and configuration. Previous and rebuilt Source code belong to the same Project. |
| **Proposal** | The change artifact `proposal.md`: problem or opportunity, observable solution, release note, capability routing, and open questions with status. It stays in domain language; the design states how. |
| **Question status** | The recorded state of a proposal question: `answered` with its source, `carried` with an owner and deciding artifact, or `out of scope` with a reason. It settles a decision. |
| **Rebuild** | Generating Source code again from the Specification, in the project working tree with the previous implementation in history, or in a clean room without it. A rebuild deletes and regenerates; a refactor changes in place. |
| **Rebuild access** | One of the three `Ise rebuild decision` axes: `working-tree` rebuilds in the current working tree with history available, while `clean-room` rebuilds outside the project without it. It names where, not what happens to the result. |
| **Rebuild execution** | The recorded context of a rebuild: `fresh context` when it holds no prior implementation detail, or `same context` with the reason. It is not an axis and no gate reads it. Anti-terms: execution axis, rebuild mode. |
| **Rebuild finding** | The record of one difference between the frozen E2E result and the declared Specification, holding exactly one of `spec gap`, `implementation bug`, `e2e test bug`, or `irrelevant deviation` before any fix. |
| **Rebuild outcome** | One of the three `Ise rebuild decision` axes: `adopt` enters the verified replacement into the change, while `discard` leaves it outside the project so the rebuild only produces evidence. Scope says how much was replaced. |
| **Rebuild scope** | One of the three `Ise rebuild decision` axes: `component` bounds deletion and regeneration to one Component behind its interface, while `system` replaces every declared `source:` entry. |
| **Release note** | The one complete, user-facing sentence naming what a change does; every revision shares it as the message subject, with the scenario title in the body. |
| **Review** | The change artifact `review.md`: implementation evidence, use-case and Persona conformance, visual review, coverage classification, overlap dispositions, and sign-off. It checks the completed change; design review checks the plan. |
| **Scenario** | One executable example in a Gherkin feature: a title, optional examples, and Given/When/Then steps asserting observable behavior. |
| **Source code** | The application code and internal structure behind a System's external interfaces, including the Component tests under `tests/**` that a rebuild rewrites. It is discarded; the Specification outlives it. |
| **Specification** | The declared durable authoring input a rebuild reads: exactly `keep:` + `e2e:` + `givn/ise.yaml`. It is not replaced; Source code is. |
| **Step definition** | The project source that binds Gherkin step text to executable behavior. The permanent per-capability step file is its home; a delta step file travels into the archive as history. |
| **System** | The built thing behind its external interfaces, including persisted data and public contracts it must preserve. A whole-system rebuild replaces Source code, never the data or interfaces. |
| **Task** | One checklist entry in the change's `tasks.md`: a `Setup task` or a `Scenario task`, with references, design constraints, and commit field. |
| **Testrunner protocol** | The runner boundary Givn supplies and reads: `GIVN_FEATURES` names the corpus, `GIVN_RESULT_FILE` the result file, and the result holds `total`, `passed`, `failed`, and `skipped`. Anti-term: runner contract. |
| **Use case** | A contract between one primary actor and the system: the actor's single goal as observable outcome, with its success and minimal guarantees. A `+` summary owns only child leaves via `Includes`. Anti-terms: group, cluster, folder, bucket. |
| **Use-case contract** | The `usecase.md` document for one use case: primary actor, goal, guarantees, rules, capabilities, interactions, and typed relationships. Anti-terms: bare Contract, user story. |
| **`«extend»` relationship** | A conditional or error-path behavior contribution from one use case to a base use case, recorded under `## Extends`. Extensions cannot target fragments. Anti-term: optional feature. |
| **`«include»` relationship** | A directed dependency from a use case to another use case or typed fragment whose behavior it always needs, recorded under `## Includes`. Anti-terms: depends on, uses (prose). |
