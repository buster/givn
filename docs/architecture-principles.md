# Architecture Principles addon

**TL;DR:** Answer questions at their last responsible moment, late enough for
evidence, early enough to stay cheap. Treat each consumer use case as a
Component interface; one Component implements that interface. Split a Component
when it owns more than one current responsibility. Use Component interfaces and
adapters for external boundaries in a complex change; keep a minimal change
simple.

Canonical rule: `givn instructions architecture-principles`.

## Status

Enabled-by-default guidance, not a gate. It adds no artifact, generated skill,
or review or archive gate. Its rules evolve with observed changes. Disabling it
removes every served workflow reference without deleting project content.

## BookLending and CdLending

```text
BookLending.lendBook(bookId)   implemented by BookLendingDesk
CdLending.lendCd(cdId)         implemented by CdLendingDesk
```

Interface Segregation splits these Component interfaces now: a consumer never
depends on a method it does not use. Single Responsibility governs each
Component: one named responsibility behind one Component interface. `BookDesk`
and `CdDesk` depend only on their Component interface.

A Component is a replacement boundary, not a failure-isolation boundary. Do not
add retries, circuit breakers, process isolation, or messaging in its name. A
minimal change with one external dependency and no complex business rules may
stay in one file; the instruction states that precedence rule.

## Signals that the rules need revision

- **Component-interface sprawl.** One interface per module or helper, or many
  one-method interfaces with one consumer and no replacement trigger.
- **Implementation-shaped Component interfaces.** Interfaces mirror internal
  methods or expose framework, database, AST, or HTTP types.
- **Speculative design.** Methods for future use cases, a generic `lendMedia`,
  or a second implementation built now.
- **Decorative Component interfaces.** Consumers still import implementations,
  or tests bypass the Component interface.
- **SRP erosion.** One unit owns several capabilities or external adapters
  without a split.
- **Deferred foundation.** A business rule is carried without a trigger or
  owner, or a scenario depends on a carried answer.
- **No cheaper change.** A real replacement or split still forced consumer
  changes.
- **Process overhead.** Design reviews find no boundary problems and the table
  becomes boilerplate.
- **Duplicate record.** Component interfaces duplicate arc42 or ADR content and
  drift.
- **Readability regression.** More indirection, longer design documents, or a
  larger surface for the consumer to understand.

Any of these is evidence to narrow, revise, or retire the rule, not a reason to
add more abstraction.

## Where it applies

| Phase | Effect when enabled |
|---|---|
| Proposal | Classifies open questions; a Component interface is not a question and follows the consumer use case. |
| Design | Adds the `### Component interfaces and Components` table under Architecture Impact and the carried-decision fields. |
| Design review | Adds the "Component interfaces and Components" and "Decision timing" branches. |
| Tasks / implementation | A scenario touching a Component names the Component interface it uses; the implementer never imports the Component's implementation. |
| Review | Checks that every consumer uses only its declared Component interface. |
| Dialog | Points architecture questions at the canonical instruction. |

A durable Component interface is recorded in the building-block view when arc42
is enabled. A Component-interface or adapter boundary, a Component split, and
the durable storage mechanism are ADR candidates.

## Enable and disable

```sh
givn addons enable architecture_principles
givn addons disable architecture_principles
```

`givn init` enables it with the other default addons. When disabled, the
workflow references above are omitted; the instruction text remains retrievable
by explicit id.

*[Documentation index](INDEX.md)*
