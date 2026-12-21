# Proposal: embed-test-quality-rules

## Release note

Make the built-in instructions require business-readable scenarios, reusable shared step definitions with Scenario Outlines for data-only variants, capable Gherkin runners, and classic unit tests limited to production paths Cucumber cannot reasonably reach.

## Use-Case Context

- Use-case ID: obtain-effective-guidance
- Ideation topic: none
- Seed path: none
- Confirmed Personas: agent--technical-role, developer--primary-user, givn-maintainer--owner: the change alters the guidance an authoring agent follows, the rules a developer verifies in review, and the instruction corpus a maintainer checks.

## Review Context

- Review kind: self-review
- Reason: the change edits embedded instruction text and adds guidance-content assertions; no architecture boundary, dependency, data, or runtime model changes.

## Problem / Opportunity

The built-in instructions leave the shape of a test suite to each project and do not state the boundary between Gherkin scenarios and classic unit tests. An authoring agent can satisfy every behavioral requirement while producing:

- scenarios that differ only in sample data instead of one Scenario Outline;
- repeated step phrases with near-duplicate bindings instead of one reusable parameterized step;
- classic unit tests that duplicate behavior already covered through the real interface;
- scenarios that assert response-field paths, JSON schema keys or literals, raw CLI flag lists, stdout or exit-code mechanics, or private helper names instead of observable domain behavior;
- a runner that lacks Scenario Outlines, Background, data tables, or shared step bindings, so the guidance cannot be followed.

A benchmark comparison with the same model and project contract measured the effect of supplying these rules as project extensions: the test-quality score rose from 2.43 to 4.57, classic unit tests fell from 30 to 4, unjustified unit tests from 21 to 0, duplicate step bindings from 149 to 0, runner capability gaps from 4 to 0, line coverage rose from 85.05% to 87.55%, and branch coverage from 64.16% to 73.68%, while behavioral grading stayed at 25/25 and agent spend rose 10% (one trial per condition).

## Proposed Solution

The built-in guidance states the test-suite rules directly, so a project receives them without a project extension:

- The specs instruction requires scenarios to assert observable domain behavior and rejects response-field paths, JSON schema keys or literals, raw CLI flag lists, stdout or exit-code mechanics, and private helper names. It requires checking existing step definitions and reusing or parameterizing an existing step phrase before adding one, and places data-only variants in one Scenario Outline with Examples.
- The design instruction requires a runner that supports Scenario Outlines with Examples, Background, data tables, shared step definitions reachable across capability features, and strict failure for undefined, ambiguous, or pending steps, proven during runner setup. It requires one shared step module reachable from every capability alongside capability-specific glue and thin step bodies. It limits classic unit tests to production paths non-e2e Cucumber cannot reasonably exercise through the real interface, naming the path and reason, and forbids duplicating real-interface behavior in classic tests.
- Design review rejects a runner missing those capabilities, a test plan whose classic unit tests duplicate Cucumber-observable behavior or lack a named production path, copied common step bindings per capability, and scenario-per-data-variant plans.
- The tasks, steps, and steps-python instructions require the shared step module, one literal binding per step phrase, thin shared step bodies, Scenario Outlines for data-only variants, and design-approved classic unit tests only.
- The review instruction requires each remaining classic unit test to protect a distinct production path Cucumber cannot reasonably reach, treats a duplicate scenario or test-infrastructure-only test as a finding, and requires proven runner capabilities, no near-duplicate scenario that belongs in an Outline, and no duplicate or dead step bindings at sign-off.

These rules stay guidance. Givn adds no gate, no runner, no judge, no configuration key, and no addon. The instructions are served through the existing instruction request with no project action or synchronization; project extensions still add to the built-in text and remain untouched.

## Capability Routing

`givn spec route --change embed-test-quality-rules` reported no signal: the top candidates tie at 17.00.

| Proposed capability | Decision | Rationale (if you deviated from route) |
|---|---|---|
| instruction-integrity | `EXTEND instruction-integrity` | fragments: owns the built-in guidance corpus content assertions; the delta scenarios pin the new instruction text. |

## Out of Scope

- No new addon, configuration key, toggle, or default manifest change.
- No Givn gate, lint rule, runner, or judge that enforces test-suite shape.
- No change to how instructions are resolved, extended, or synchronized.
- No change to stack mechanics beyond the existing steps-python update; Rust code and runtime behavior stay unchanged.
- No benchmark harness change and no contract-ambiguity clarification workflow.

## Open Questions

None.
