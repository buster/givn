# Instruction: architecture-principles

Answer questions at their last responsible moment. Design the consumer's
Component interface now. Split a Component when it owns more than one current
responsibility; do not carry the split.

**Always active.** This guidance is built-in core behavior; it has no addon
switch. The workflow pointers and gate checks always apply.

For every user-facing question, follow the effective policy from
`givn instructions dialog`; load it once per context before the first question.

**Terminology.** This instruction uses *Component interface* for the narrow
callable surface a consumer uses. A *Contract* is
an external interface agreement: an OpenAPI document, a consumer-driven
contract, a schema, or a protocol. The product's external interface (Web UI,
CLI, HTTP API, library) is a different thing. It uses *Component* for the
replaceable unit behind one Component interface, and *implementation* for the
code inside it. "Cell-based architecture" is an informal name for the same
pattern.

## Precedence: KISS before Component interfaces

A minimal change with one external dependency and no complex business rules
stays in one file. Do not add Component interfaces, adapters, or a composition
root for it. This rule takes precedence over every Component interface
obligation below. Only a change with an external service or complex business
rules applies the Component interface duty.

Do not reject a sound solution because the refactor costs effort. After the
full analysis, cut unnecessary layers and interfaces.

## Modular boundaries from the first implementation

Build cohesive responsibility modules with narrow Component interfaces, keep
external adapters separate, compose them in one explicit root, and make
dependency direction explicit. A narrow module API is acceptable unless
isolation or substitution needs an explicit interface.

## Decision timing

Answer a question at its last responsible moment: late enough that use has
supplied the evidence, early enough that the answer is still cheap or possible.
Not the earliest moment someone is willing to choose, and not never.

- **Foundational — answer now.** A business or enterprise rule, a
  differentiator, a feasibility constraint, a reversal that needs a migration or
  a broken external contract, or anything a scenario in this change depends on.
  Do not carry it and let usage decide by accident.
- **Carried — answer on a trigger.** The change needs a default, but usage will
  supply the real answer. Name the default, the trigger that forces the answer,
  why switching is cheap, and the owner. A carried decision is not an unowned
  question. If a scenario depends on the answer, it is foundational.
- **Out of scope — do not decide it here.** The change does not need it. Record
  it as future scope and do not design for it.

A Component split is not a carried decision. Split now when a unit owns more
than one current responsibility. The Component interfaces already exist, so the
split changes no consumer.

Technology choices and business rules follow the same test: answer now when
reversal needs a migration, a broken external contract, or a rewrite; carry
them when usage supplies the answer.

A Component interface is not a deferred decision. It is the current consumer
use case. Decide narrowly: keep the commitment local and named once. A later
change of direction must not become a rewrite, but do not build the
alternative now.

## Component interfaces are current requirements

A Component interface is the consumer's use case, expressed as the narrowest
callable surface. It is not a prediction about the implementation and not an
abstraction over it. Design it from the consumer's side:

- Use the consumer's language, parameters, and return values.
- Include only what the current use case needs. Do not add methods for imagined
  future use cases.
- Keep implementation types, framework types, and implementation-shaped
  methods out.
- The implementation adapts to the Component interface. The Component
  interface does not mirror the implementation's internal methods.

The consumer's use case is known now. If the use case changes later, the
Component interface and the consumer change; that cost is the same as without
one. The Component interface protects against changing implementations, not
against changing requirements.

## Components, Component interfaces, and adapters

A consumer is any caller with a distinct use case: another Component, a UI, an
external system, or a test harness. A **Component interface** is the narrow
callable surface a consumer uses. A **Component** is a replaceable unit behind
one Component interface. An
**adapter** is a Component that translates between a Component interface and
one external mechanism: terminal/CLI, HTTP service, database or file, CSV
import, message broker, or equivalent. An adapter contains no business rules
and exposes no mechanism types to the domain.

- **One Component interface, one Component.** One Component interface per
  consumer use case or consumer role; one Component implements that interface.
  A unit that implements more than one Component interface, owns more than one
  capability, or implements more than one external adapter is split now.
- **A responsibility is a cohesive capability or mechanism.** "Maintain the
  register" is not one responsibility when the same unit also parses commands,
  talks HTTP, persists state, and imports CSV. Those are separate
  responsibilities and separate Components.
- **ISP splits Component interfaces now.** One Component interface per consumer
  use case or consumer role. `BookLending` and `CdLending` are separate. A
  consumer must not depend on a method it does not use.
- **SRP governs the Component.** One named responsibility per Component. A
  Component with two current responsibilities is split now.
- **Use only the Component interface.** Consumers import Component interfaces,
  never implementations. The Component interface never imports the
  implementation. Only the composition root names implementations. The
  implementation's own tests may use it; consumer tests use the Component
  interface.
- **Co-locate, separate files.** Put the Component interface and the first
  implementation in the same directory, preferably in separate files. Follow
  the project's existing boundary convention; do not add a second one.
- **Adapters and scope.** The one-file precedence rule above decides whether
  this change uses Component interfaces and adapters at all. When it does, the
  domain Component imports only Component interfaces, each adapter implements
  one Component interface, and the composition root wires them.
- **Enforce mechanically where possible.** Use the language's visibility rules
  (internal package, private module, non-exported implementation). If the
  language cannot enforce it, add a mechanical import check or a review check.
- **Not a bulkhead.** A Component is a replacement boundary, not a
  failure-isolation boundary. Do not add retries, circuit breakers, process
  isolation, or messaging in its name.

A unit is a Component when it has a named responsibility and a consumer outside
itself. Internal helpers inside a Component are not separate Components and
need no Component interface.

## Recording

- Record Component interfaces in `design.md`: interface, consumer use case,
  consumers, implementing Component today, split trigger.
- When the arc42 addon is enabled, a durable Component interface belongs in the
  building-block view; a change-local Component interface stays in `design.md`.
- When the arc42 addon is enabled, a durable Component interface that passes
  the ADR qualification gate is recorded as an ADR. A
  Component-interface/adapter boundary, a Component split, and the durable
  storage mechanism are ADR candidates. Settling a Component interface early
  does not make it an ADR.
- Carrying a decision is not deferring a mandatory check; evidence gates stay
  mandatory.
