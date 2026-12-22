# Design: external-contract-guidance

## Overview

The change extends four embedded instruction assets and one embedded design
template so the lifecycle requires authoritative external contracts and
schema-enforcing test doubles. Five non-`@e2e` delta scenarios in
`givn/changes/external-contract-guidance/specs/fragments/instruction-integrity.feature`
pin the required wording through the served CLI output and the ejected design
template.

Text and template assets are the product output. No Rust source, command,
configuration key, addon, gate, runner, or JSON shape changes.

The rules have one owner per artifact:

1. `design` owns the external-contract boundary checkpoint before local
   runnability.
2. `design-review` owns the required review branch that rejects a permissive
   double or missing contract source.
3. `challenge` owns the test-quality and robustness lenses for schema-faithful
   doubles.
4. `review` owns mandatory external contract conformance and its sign-off
   check.
5. `assets/templates/design.md` gives authors a concise table to record each
   external boundary.

## Decisions

No proposal `D<n>` question exists: the proposal records none.

- **Decides D1: keep the rules in the existing instruction and template owners
  without a new instruction id, addon, gate, or configuration key.** The
  existing artifacts serve the authoring and review steps that can prevent a
  false-green boundary; no parser, checker, or runtime contract changes.
  Realized in `assets/instructions/design.md`,
  `assets/instructions/design-review.md`, `assets/instructions/challenge.md`,
  `assets/instructions/review.md`, and `assets/templates/design.md`.
- **Decides D2: keep the rules technology-agnostic.** The wording names
  provider schemas, OpenAPI documents, GraphQL SDL, protocol specifications,
  documented host shapes, unions, and interfaces without embedding one
  provider's schema or types. Realized in the exact instruction text below.
- **Decides D3: test the shipped output through the real CLI and ejection
  path.** The design, design-review, challenge, and review scenarios run
  `givn instructions <id> --change instruction-integrity` (without `--change`
  for the policy instruction `challenge`) and assert the served text; the
  template scenario runs `givn eject design:template` and asserts the ejected
  template. Realized in `tests/steps/instruction_integrity_steps.rs` and the
  delta feature.
- **Decides D4: add the external-contract table to the design template.** The
  instruction requires each external boundary to be recorded; the template
  provides one concise row shape with `External boundary`, `Contract source`,
  `Operations and fields`, `Domain mapping`, and `Test-double enforcement`.
  Realized in `assets/templates/design.md`.
- **No Ise rebuild decision.** The project's `givn/ise.yaml` resolves
  `guidance.default_rebuild` to `false`; the change records no rebuild
  decision, no rebuild axes, and no rebuild evidence.

## Visual Design Contract

- Interface: cli

The visible surface is served CLI text and the ejected instruction templates.
No browser screen is involved; the change adds no rendered UI, screenshot, or
visual reference.

### Persona disposition

No `PERSONAS:` review entry is recorded because the change alters no rendered
screen. The owning use case's confirmed Personas remain review lenses for the
served guidance.

| Persona | Relevance | Evidence |
|---|---|---|
| `agent--technical-role` | Follows the served design, design-review, challenge, and review rules while authoring and reviewing changes. | Delta instruction-integrity scenarios |
| `developer--primary-user` | Receives the external-contract rules by default without configuring extensions and reviews the sign-off boundary. | Design, design-review, challenge, review, and template assertions |
| `givn-maintainer--owner` | Maintains the instruction corpus and its content assertions. | Delta instruction-integrity scenarios |

## Use-Case Traceability

Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`. The
`instruction-integrity` capability lives in the reusable `fragments` document
included by `obtain-effective-guidance` and `create-change`.

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| Goal: obtain the rules governing the work at hand | The built-in guidance now carries mandatory external-contract and schema-faithful test-double rules for design, design-review, challenge, and review. | Delta `instruction-integrity` scenarios assert the served guidance and ejected template. |
| Rule: improved built-in guidance is served at the next request after an upgrade | Assets remain embedded and served by the existing instruction path; no project action or synchronization is added. | Existing `instruction-integrity` machine-readable and session-start smoke scenarios remain the interface evidence. |
| Rule: built-in guidance stays technology-agnostic | The rules speak in contract-source, request, payload, selection, enum, union, and interface terms; project-specific protocols and types stay out. | Delta scenarios assert general obligations and the design forbids provider-specific details. |
| Rule: text and machine-readable paths carry the same content | Both paths read the same embedded asset; no renderer change is made. | Existing `serve-extended-rules` and `instruction-integrity` parity scenarios remain unchanged. |
| Capability `instruction-integrity` keeps guidance complete and machine-readable | Five focused scenarios pin the new obligations in four assets and one template. | `fragments/instruction-integrity.feature` delta scenarios. |

## External contracts and test doubles (mandatory)

No issue found: this change has no external service or protocol boundary. It
edits embedded documentation assets and adds test assertions; the product
under test is the local `givn` CLI, and its test fixtures are temporary local
project roots.

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing pin; no toolchain, edition, or source change. |
| Gherkin runner | Existing cucumber-rs per `Cargo.lock` | `tests/features_runner.rs`; no new dependency. |
| Test commands | Existing `givn/commands.yaml` | `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. |
| Instruction assets | Embedded Markdown assets | Existing `assets/instructions/*.md` cascade and `assets/templates/design.md`; no new asset id. |

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| instruction-integrity | `tests/steps/instruction_integrity_steps.rs` | n/a (existing permanent file) |

Test runner command (from `verify.command` in givn/commands.yaml):

```
./run-tests.sh --non-e2e
```

Single-scenario run command (exact invocation to run ONE named scenario):

```
GIVN_FEATURES="$PWD/givn/changes/external-contract-guidance/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "fragments/instruction-integrity.feature::Design guidance requires authoritative external contracts and schema-enforcing test doubles"
```

## Strict Mode (mandatory)

cucumber-rs: `.fail_on_skipped()` in `tests/features_runner.rs`. An undefined
or pending step fails the run. The setup task proves this with an out-of-tree
probe.

## Local Runnability & Digital Twins (mandatory)

- **Local run command**: `cargo run -- instructions` (from `givn/commands.yaml`).
- **Isolated network**: not applicable; the product is a local CLI and the
  tests create temporary project roots.
- **Digital twin per external/third-party dependency**: none. The change
  introduces and touches no external service dependency; the guidance about
  external doubles is documentation, not a runtime integration.
- **Anticipated interface obstacles and their fix**: none. The scenarios call
  the built CLI binary directly through the existing test harness.

## E2E Smoke Test Infrastructure

- **Interface type**: CLI.
- **E2E runner command**: `./run-tests.sh --e2e` (from `verify.e2e_command`).
- **E2E step location**: `e2e/tests/steps/` (existing; unchanged).
- **Local test infrastructure**: existing built binary and temporary project
  roots.
- **E2E framework choice and justification**: existing cucumber-rs package in
  `e2e/`; no new framework.
- **Interaction Coverage Matrix**:

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `instruction-integrity` resolve an instruction and expose the machine contract | An agent requests machine-readable artifact guidance | CLI | `givn instructions ... --json` through the built binary |
| `instruction-integrity` request normal session-start instructions | Author starts a session with the universal dialog obligation | CLI | `givn instructions` through the built binary |

The new content assertions are regular variants of shipped instruction
content, not new user actions; they add no inventory entry and no `@e2e` tag.

## Architecture Impact

```mermaid
flowchart LR
  DESIGN["assets/instructions/design.md"] --> CORPUS["embedded instruction corpus"]
  DREVIEW["assets/instructions/design-review.md"] --> CORPUS
  CHALLENGE["assets/instructions/challenge.md"] --> CORPUS
  REVIEW["assets/instructions/review.md"] --> CORPUS
  TEMPLATE["assets/templates/design.md"] --> TEMPLATES["embedded template corpus"]
  CORPUS --> SERVE["existing givn instructions serving"]
  TEMPLATES --> EJECT["existing givn eject design:template"]
  DELTA["instruction-integrity delta scenarios"] -->|pin| CORPUS
  DELTA -->|pin| TEMPLATES
```

| Location | Change |
|---|---|
| `assets/instructions/design.md` | Insert `## External contracts and test doubles (mandatory)` between `## External boundary cases (mandatory)` and `## Local runnability & digital twins (mandatory)`, outside conditional blocks. |
| `assets/instructions/design-review.md` | Insert the `External contracts and test doubles` required branch between `Missing scenarios` and `Testability`. |
| `assets/instructions/challenge.md` | Extend the `Test quality` bullets and add the permissive-double bug-class bullet under `Robustness`. |
| `assets/instructions/review.md` | Insert `## External contract conformance (mandatory)` before `## Coverage`, outside conditional blocks, and add the sign-off bullet. |
| `assets/templates/design.md` | Add `## External contracts and test doubles (mandatory)` with the five-column table. |
| `tests/steps/instruction_integrity_steps.rs` | Add the CLI-backed external-contract guidance loader and assertions. |
| `givn/changes/external-contract-guidance/specs/fragments/instruction-integrity.feature` | Five added delta scenarios pinning the guidance and template content. |
| `givn/specs/fragments/instruction-integrity.feature` | Archive merge target for the five scenarios. |

### Component interfaces and Components

Deleted. This change declares no Component interface: it edits embedded
instruction and template assets and adds scenario content assertions; no Rust
module, command, dependency, or external boundary changes.

## Data Model Changes

No Rust type, schema, persistent store, configuration key, or JSON shape
changes. The changed artifacts are instruction text, template text, and test
assertions. The exact new instruction text is:

```text
## External contracts and test doubles (mandatory)

For every external service or protocol boundary, record in `design.md`:

- the authoritative contract source (provider schema, OpenAPI document,
  GraphQL SDL, protocol specification, or documented host shape) and the exact
  operations, selections, and response fields used;
- the mapping from response fields to domain values and failure cases;
- the shape and validation enforced by the test double or fixture;
- the test that proves the double rejects requests or payloads the provider
  would reject.

Do not infer provider shapes from existing fixtures, test doubles, or memory.
A fixture that returns fields the provider schema forbids, or a double that
accepts requests the provider rejects, is a false-green boundary. For union or
interface types, name the required fragments or discriminators; a direct
selection of member fields is invalid.

When the contract is durable, record the constraint in the project reference
and in `docs/arc42/02-architecture-constraints.md` when the arc42 addon is
enabled.
```

```text
- **External contracts and test doubles**: identify every external service or
  protocol boundary. Verify that `design.md` names the authoritative contract
  source and the exact operations and fields used, and maps them to domain
  values. Verify that the test double is schema-faithful: it does not invent
  fields, combined shapes, or enum values the provider forbids, and it rejects
  requests the provider would reject. A design that relies on a permissive
  double, cannot cite the contract source, or has no malformed-request coverage
  is a finding. When there is no external boundary, record "no issue found".
```

```text
### Test quality
- Use documented host shapes and real contexts.
- Derive fixtures and test doubles from the provider contract, not from the
  implementation or an existing fixture.
- Require the double to reject schema-invalid selections, payloads, and enum
  values, not only return canned valid responses.
- For union or interface types, assert that the double rejects direct member
  field selections and accepts the required fragments.
- Say which requirement survives consolidation.
- Fixture must not invent host fields.
```

```text
### Robustness
- Treat a permissive external-service double as a bug class: it hides contract
  drift behind green tests. Enforce the provider schema at the double boundary.
```

```text
## External contract conformance (mandatory)

When the change has an external service or protocol boundary, read every
adapter and its test double or fixture. Confirm the request matches the
authoritative contract named in `design.md`, and the double enforces the same
schema: it rejects selections, payloads, and enum values the provider rejects.
A green suite behind a permissive double is not contract evidence. When the
change has no external boundary, record "no issue found".
```

```text
- External adapters and their test doubles match the documented provider
  contract; a permissive double does not count as contract evidence.
```

```text
## External contracts and test doubles (mandatory)

> For every external service or protocol boundary, name the authoritative
> contract source, the exact operations and fields used, the mapping to domain
> values, and the schema validation the test double enforces. Delete the table
> when the change has no external boundary.

| External boundary | Contract source | Operations and fields | Domain mapping | Test-double enforcement |
|---|---|---|---|---|
| | | | | |
```

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `served_instruction_requested_for_external_contracts` | test step fn | Creates the fixture project and change, runs the served instruction through the CLI, and stores its output. |
| `external_contract_guidance` | test helper fn | Returns the loaded served instruction text for assertions. |
| `assert_external_contract_guidance_contains` | test helper fn | Normalizes whitespace and fails with the loaded text when a required guidance marker is missing. |

No production internal primitives are added.

## Open Technical Questions

None.
