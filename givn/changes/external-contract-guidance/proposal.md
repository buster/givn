# Proposal: external-contract-guidance

## Release note

Require Givn's design, design-review, challenge, and review guidance to record authoritative external contracts and enforce provider schemas in test doubles.

## Use-Case Context

- Use-case ID: obtain-effective-guidance
- Ideation topic: none
- Seed path: none
- Confirmed Personas: developer--primary-user, agent--technical-role, givn-maintainer--owner — the existing confirmed Personas for the served guidance, the design and review rules, and the instruction corpus; no new Persona.

## Review Context

- Review kind: self-review
- Reason: the change updates embedded instruction and template text plus their content assertions; no runtime behavior, architecture boundary, dependency, or data model changes.

## Problem / Opportunity

The built-in guidance lets an authoring agent design and review an external service boundary without naming the authoritative provider contract or without making the test double enforce it. A test double that accepts an invented or permissive host shape returns canned valid responses and leaves the suite green while the real provider rejects the request.

The existing instructions partially cover this: the challenge instruction says to use documented host shapes and states that a fixture must not invent host fields. That rule lives only in the optional challenge path, not in design or design-review, and it does not require the double to reject requests the provider would reject.

## Proposed Solution

The built-in guidance gains a mandatory external-contract obligation across the lifecycle owners:

- The design instruction requires every external service or protocol boundary to record the authoritative contract source, the exact operations, selections, and response fields used, the mapping from response fields to domain values and failure cases, the shape and validation the test double enforces, and a test proving the double rejects what the provider rejects. It forbids inferring provider shapes from fixtures, doubles, or memory, names a fixture or permissive double as a false-green boundary, and requires fragments or discriminators for union and interface types.
- The design-review instruction adds a required branch that verifies the named contract source, the field-to-domain mapping, and a schema-faithful double that rejects provider-invalid requests. A permissive double, a missing contract source, or missing malformed-request coverage is a finding.
- The challenge instruction requires fixtures and doubles derived from the provider contract, rejects schema-invalid selections, payloads, and enum values, and treats a permissive external-service double as a bug class.
- The review instruction adds mandatory external contract conformance and a sign-off check that a permissive double is not contract evidence.
- The design template gains a concise table for external boundaries, contract sources, operations and fields, domain mapping, and test-double enforcement.

The rules stay technology-agnostic across REST, GraphQL, gRPC, file formats, and other external contracts. Givn adds no gate, configuration key, or addon, and creates no new instruction id.

## Capability Routing

`givn spec route --change external-contract-guidance` reported no signal: the top candidates tie at 17.00.

| Proposed capability | Decision | Rationale (if you deviated from route) |
|---|---|---|
| instruction-integrity | `EXTEND instruction-integrity` | The capability owns the built-in guidance corpus content assertions; the delta scenarios pin the new obligations through the served CLI output and the ejected design template. |

## Out of Scope

- No provider-specific protocol, schema, or type details in the instructions or specs.
- No new instruction id, addon, configuration key, gate, or runtime validation.
- No manual edits to generated skills; generated guidance continues to point at `givn instructions <artifact>`.
- No change to how instructions or templates are resolved, extended, or synchronized.

## Open Questions

None.
