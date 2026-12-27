# Proposal: refine-knowledge-model

## Release note

Align the shared Kokomo/Givn knowledge vault contract around one stored link direction, one owner per fact, and change-scoped acceptance-criterion coverage.

## Use-Case Context

- Use-case ID: govern-knowledge-base (new capability check-knowledge-base), initialize-project (EXTEND enable-optional-addons), obtain-effective-guidance (EXTEND fragment instruction-integrity)
- Kokomo story and acceptance criterion IDs: none (Givn repository tooling and its example knowledge vault)
- Confirmed Personas: none — the change refines the knowledge contract and developer CLI validation; it introduces no new user role and needs no persona review lens.

## Review Context

- Review kind: self-review
- Reason: the change updates the embedded knowledge contract, CLI validation, templates, instructions, and Kokomo skill guidance against decisions already settled with the user; no new architecture boundary or external dependency is introduced.

## Problem / Opportunity

The shared knowledge vault currently permits facts to be stored twice and links to run in both directions:

- Story bodies embed wikilinks and copy text from BoundedContext, ContextInterface, Question, and AcceptanceCriterion records, turning the graph into a hub and creating a bidirectional `AC <-> ST` edge.
- Process, Command, Policy, and Event mix directions: Process lists commands and policies, while Event points back to its Process, creating five cycles in the example vault. Command and Event also copy the Process context.
- Rule bindings are inconsistent: Rule.constrains targets Command, Aggregate, and Rule, while Policy lists rules in the opposite direction.
- Story planning fields duplicate AcceptanceCriterion relations without a release-status gate, blocking draft work and ReadModel/ContextInterface stories.
- The generated `knowledge/usecases/UC-*.md` index duplicates the canonical Givn use-case contract and requires a sync command, without holding any fact of its own.
- Term and Persona are stored under Kokomo ownership while Givn maintains a second persona directory for its review gates.
- Change index records duplicate use-case references, Feedback targets are untyped, and `@AC-*` coverage forces every future acceptance criterion into Givn scope.
- Term.see_also accepts any record type and therefore hides accidental cross-collection edges.

## Proposed Solution

The system treats the shared knowledge vault as a single-source-of-truth graph with explicit ownership and one stored direction per fact:

- Acceptance criteria remain separate `AcceptanceCriterion` records. Story bodies carry only story-owned content (goal and value, UX notes, out of scope and assumptions, definition of done): no wikilinks and no copied text from other records.
- Command, Policy, and Event each link their owning Process through `process`. Process records no longer list commands or policies, and only Process carries the BoundedContext link; Command and Event no longer carry `context`.
- `Rule.constrains` targets Command, Aggregate, Policy, or Rule. Policy carries no `rules` list.
- Story.rules and Story.processes remain the planning view. The check enforces rule coverage and process inclusion only when the Story is `reviewed` or `approved`; derived processes must be contained in Story.processes so ReadModel- and ContextInterface-only stories keep their backbone process.
- The shared vault has no `usecases` collection and Givn exposes no `knowledge sync` command. The canonical use-case contract stays under `givn/specs/<usecase-id>/usecase.md` and references Kokomo IDs unidirectionally.
- Term and Persona records are `owner: shared` and are the sole vocabulary and persona source in knowledge mode. Givn may create or update them only as `status: draft` with `confidence: assumed`; review gates and persona-reference hygiene resolve the knowledge persona records instead of `givn/personas/`.
- Change index records carry `change_id` and `implements` only; Feedback targets link only domain records (Kokomo and shared).
- Every `@AC-*` tag in Givn must reference an AcceptanceCriterion record. The requirement that every AcceptanceCriterion has a tagged Gherkin scenario applies only to stories referenced by a Change record's `implements`.
- `Term.see_also` links only Term records; mutual term references remain allowed.
- The knowledge addon scaffold omits the usecases collection and the UseCase template; schema, conventions, templates, served instructions, and Kokomo skills describe the refined model.

## Capability Routing

`givn spec route --change refine-knowledge-model` reported no signal: the top candidates tie at 17.00.

| Proposed capability | Decision | Rationale |
|---|---|---|
| check-knowledge-base | `NEW in govern-knowledge-base` | The knowledge vault has no owning use case yet; validating its schema, ownership, link directions, planning gates, and Givn boundary is a distinct maintainer goal. |
| enable-optional-addons | `EXTEND enable-optional-addons` | The knowledge addon scaffold no longer materializes a usecases collection or UseCase template. |
| instruction-integrity | `EXTEND instruction-integrity` | The served knowledge-mode guidance changes its ownership, link-direction, and boundary contract. |
| visual-review-gate | `EXTEND visual-review-gate` | The visual review persona disposition resolves shared knowledge persona records in knowledge mode. |
| check-specification-health | `EXTEND check-specification-health` | Persona-reference hygiene resolves shared knowledge persona records in knowledge mode. |

## Out of Scope

- Rewriting archived change records in any repository.
- Splitting Gherkin acceptance criteria into another representation; AcceptanceCriterion records remain the catalogue.
- Changing Kokomo discovery workflow stages beyond updating their templates and reference docs to the refined record fields.
- Automatic migration of other projects' vaults; kokomotest is migrated separately after this change is archived.
- Adding new vaultdb query or graph features.

## Open Questions

None. The nine model decisions were settled with the user on 2026-12-27:

1. AcceptanceCriterion stays a separate record; Story bodies carry no wikilinks or copied foreign text.
2. Process links live on Command/Policy/Event through `process`; only Process carries `context`.
3. Rule.constrains includes Policy; Policy.rules is removed.
4. Story.rules and Story.processes stay as the planning view; the check runs from `reviewed`/`approved` and uses process inclusion.
5. The usecases collection and `givn knowledge sync` are removed; the Givn contract remains under `givn/specs/`.
6. Term and Persona become `owner: shared`; `givn/personas/` is unused in knowledge mode; Givn writes only draft/assumed records.
7. Change records carry `change_id` and `implements` only; Feedback targets are limited to domain records.
8. `@AC-*` coverage is required only for stories implemented by a Change record.
9. Term.see_also targets only Term records; mutual references stay allowed.
