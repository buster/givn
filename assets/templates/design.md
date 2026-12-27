# Design: {{CHANGE_ID}}

## Overview

> How will we implement this change? Summarise the approach.

## Visual Design Contract

> Include this section when the change introduces or visibly changes a screen,
> and also when the change deliberately records `- Interface: none` for a
> non-visual software surface. Delete it only when the change has no visual
> design contract at all; a change without this section is exempt from the
> visual review gate. A visual design contract for a rendered interface
> requires a confirmed Persona in `review.md`; `Interface: none` is exempt
> from the `PERSONAS:` gate.
>
> ```
> - Interface: web | tui | cli | none
> - Screens: reader (default, toc-open)
> - Removed references: docs/design/screens/reader/1920x1080--toc-open.png
> ```
>
> For a declared `web` or `tui` project, the durable contract is exactly
> `docs/design/tokens.json`, `docs/design/design-system.md`, and
> `docs/design/screens/<screen>.md`; there is no manifest and no handbook.
> The visual feature is controlled by `user-interfaces`: `web` and `tui`
> enable it, `none` disables it with no screenshots, visual evidence, or
> visual gates, and `cli` keeps terminal transcript evidence. With `web` or
> `tui`, visual evidence is reviewed by default; human approval is opt-in
> through `visual-approval: required` (the default is `optional`).
> Each affected state is recorded by
> `Then record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"`
> with change evidence under `evidence/visual/screens/`. Screen references are
> PNG images only; SVG is refused. For `tui`, tokens pair `cells` (for example
> `80x24`) with `pixels` (for example `800x480`); the canonical path uses the
> cell grid and the PNG must match the declared `pixels`. A backend-only
> change records `- Visual change: none` with `- Visual change reason: <reason>`
> once the durable structure exists.
>
> Follow with the tokens (color roles, spacing, typography), the component
> primitives and their states, the screens this contract covers, the visual
> reference mechanism, and at least one rendered reference view. Name the Breakpoints
> and the Accessibility checks (contrast, keyboard focus, semantics), each
> with how it is verified. The contract is
> style-level, not pixel-level; a conforming improvement updates it.

## Use-Case Traceability

{{#if addons.knowledge}}
> Owning use-case ID: <usecase-id or none>
> Kokomo story and acceptance criterion IDs: <ST-* / AC-* IDs or none>
> Confirmed Persona IDs: <ids or none>
{{else}}
> Owning use-case ID: <usecase-id or none>
> Ideation source: <topic-id or none>
> Confirmed Persona IDs: <ids or none>
{{/if}}
>
> Map the use-case guarantees, rules, events, capability ownership, and Persona
> impact to technical decisions and E2E evidence. Actors remain distinct from
> Personas.

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| | | |

## Technology Decisions

> What language, framework, libraries, or patterns will be used?
> Justify decisions made here (why this approach over alternatives?).
> Technology-decision justification belongs in `design.md`. An ADR
> candidate refers to the concise change assessment (`arc42.md`) and does not
> repeat its qualification tests here. Promote a decision to an ADR only when
> the assessment records that all three qualification questions pass, together
> with its existing-decision route.
>
> **Version freshness (mandatory):** never write a version number from
> memory. For each versioned choice below, state "latest" / the ecosystem's
> LTS as the resolution strategy, OR record a looked-up version with how/
> when it was checked:
> | Technology | Version | Resolution |
> |---|---|---|
> | (e.g. Node.js) | (e.g. latest LTS) | (e.g. resolve via `nvm install --lts` at setup time) |
> | (e.g. Playwright) | (e.g. 1.49.x) | (e.g. checked npmjs.com/package/playwright at design time) |

## Decisions

{{#if addons.knowledge}}
> The ledger resolving the proposal's open questions. One entry per question
> ID; every `D<n>` either appears here or is explicitly carried with a named
> owner.
{{else}}
> The ledger resolving the proposal's open questions. One entry per question
> ID; every `D<n>` either appears here or is explicitly carried with a named
> owner. A question that originated in an ideation seed records the seed
> reference beside the ledger ID.
{{/if}}

- Decides D1: <decision> — <where it is realized>
{{#if addons.knowledge}}
- Carried D2: <why it stays open> — owner: <who>, decided in: <artifact>
{{else}}
- Carried D2 (seed Q5): <why it stays open> — owner: <who>, decided in: <artifact>
{{/if}}

## Step Definitions

Location of step definition files — **one file per capability**, never one
file for the whole change. Column 2 is the single path the integrity hook
resolves and validates; add column 3 only when a delta step copy has a
separate permanent merge target, and never put two paths in one cell.

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| | | |

Test runner command (from `verify.command` in givn/commands.yaml):

```
{{VERIFY_COMMAND}}
```

Single-scenario run command (exact invocation to run ONE named scenario, not
the whole suite; used for focused RED/GREEN checks while `tasks.md` records
scenario status and the batch commit only):

```
(e.g. cargo test --test features_runner -- --name "<title>",
 mvn test -Dcucumber.filter.name="<title>", cucumber-js --name "<title>",
 behave -n "<title>")
```

## Internal Primitives

> Internal data structures and abstractions this change introduces or modifies.
> These are the "what lives inside" — not public API surface, but the internal
> building blocks the step definitions and production code share:
>
> | Primitive | Type | Purpose |
> |---|---|---|
> | (e.g. `ChangeState`) | `struct` | Holds per-scenario artifact statuses |
> | (e.g. `parse_tasks_progress`) | `fn` | Extracts completed/total counts from tasks.md |

## Strict Mode (mandatory)

> Undefined/pending steps must FAIL the runner, never silently pass or skip.
> Exact mechanism for the chosen runner:
> ```
> (e.g. cucumber-rs: .fail_on_skipped(); cucumber-js: --strict, pinned in
>  cucumber.js; cucumber-jvm CLI: --strict; cucumber-jvm JUnit Platform
>  Suite: no native flag — never leave a step body empty, plus
>  <plugin/listener> failing on UNDEFINED/PENDING; behave: every new step
>  starts with raise NotImplementedError(...))
> ```
>
> **Not-implemented stub for this language** (every step without a real
> assertion yet — never an empty body):
> ```
> (e.g. Java: throw new io.cucumber.java.PendingException("TODO");
>  Python: raise NotImplementedError("TODO");
>  JS/TS: return "pending"; or throw new Error("TODO");
>  Rust: unimplemented!() or todo!(); Go: return godog.ErrPending;
>  Ruby: pending("TODO"))
> ```

## External contracts and test doubles (mandatory)

> For every external service or protocol boundary, name the authoritative
> contract source, the exact operations and fields used, the mapping to domain
> values, and the schema validation the test double enforces. Delete the table
> when the change has no external boundary.

| External boundary | Contract source | Operations and fields | Domain mapping | Test-double enforcement |
|---|---|---|---|---|
| | | | | |

## Local Runnability & Digital Twins (mandatory)

> **Local run command** — the single command that starts the entire system
> (app + every dependency) for local testing:
> ```
> (e.g. docker-compose up, make dev-up, ./scripts/local-env.sh up)
> ```
>
> **Isolated network:** confirm every dependency runs in a docker-compose
> (or equivalent) network isolated from the host — no shared dev database,
> no service assumed to already be running.
>
> **Digital twin per external/third-party dependency** — one row per
> service this system talks to that is NOT part of this codebase:
> | External dependency | Digital twin (fake/stub/emulator) | Runs where |
> |---|---|---|
> | (e.g. email provider) | (e.g. Mailpit container) | (e.g. docker-compose service `mailpit`) |
> | (e.g. payment processor) | (e.g. local Stripe mock) | |
> | (e.g. third-party REST API) | (e.g. WireMock/Prism container) | |
>
> No scenario may depend on a live third-party service. If there are no
> external dependencies, state that explicitly — do not leave this blank.
>
> **Anticipated interface obstacles and their fix** — name any foreseeable
> technical obstacle to driving the real interface (browser session/cookie
> persistence across steps, auth redirects, websocket handshakes) and the
> concrete fix. A scenario blocked on an undesigned interface problem during
> implementation is a design gap, not an excuse to test something weaker:
> ```
> (e.g. "Browser context is created once per scenario and reused across all
>  steps so session cookies persist; the e2e harness never opens a second
>  browser context mid-scenario.")
> ```

## E2E Smoke Test Infrastructure

> **Interface type** (Web UI / CLI / HTTP API / Library / Message bus):
> ```
> (e.g. "Web UI — Playwright drives the rendered page." or
>  "HTTP API — an HTTP client is the public consumer interface.")
> ```
> **E2E runner command** (→ `verify.e2e_command`):
> ```
> (e.g. npm run test:e2e, behave --tags=@e2e, cargo test --test e2e_runner)
> ```
> **E2E step location** (separate from unit/integration, one file per capability):
>
> **Local test infrastructure:** browser driver (Playwright default,
> headless), CLI invocation, server start/stop/port, test DB/seed
> data/Testcontainers/fakes.
>
> **E2E framework choice and justification:**
>
> **Interaction Coverage Matrix** — one row per User Interaction Inventory
> entry, mapping to its matching `@e2e` scenario and driving mechanism:
> | Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
> |---|---|---|---|
> | (from spec's inventory) | | | |
>
> **Real-interface assertion rule:** every `@e2e` scenario's primary
> assertions are on what the real interface returned/displayed (page
> content, HTTP response, redirect, CLI output) — repository/database
> assertions are secondary and additional only, never a replacement.
>
> **Real-interface driving rule:** for a browser-UI capability, step
> definitions drive the actual browser (click/type/navigate via the driver
> named above) — never an HTTP request to the backend route, and never
> `fetch()`/`XMLHttpRequest` called from the page's own JS context. Either
> shortcut only exercises the API, not the UI. For an API-only capability, a
> real HTTP client genuinely is the real interface.
>
> **E2E test level:** read `givn instructions specs --change <id>` for the
> canonical one-E2E-per-distinct-action policy; do not redefine it here.

## Architecture Impact

> What existing modules/components are affected?
> Are any new modules introduced?

## Data Model Changes

> Any schema, struct, or database changes required?

## Open Technical Questions

> List unresolved HOW decisions before moving to tasks.
