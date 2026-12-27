# Instruction: specs

Write Gherkin `.feature` files that serve as the executable specification for
this change. These files are the delta — they will be merged into the permanent
spec on archive.

**Rules (enforced by default):**
- **One scenario = one observable behaviour.** Never combine independent
  behaviours into one scenario; split them.
- Scenarios assert **observable behaviour** in domain language (Given/When/Then
  about inputs, outputs, state visible to a user/client). Never reference internal
  calls, class names, function names, specific code structures, HTTP routes,
  step-definition mechanics, framework details, response-field paths, JSON
  schema keys or literals, raw CLI flag lists, stdout or exit-code mechanics, or
  private helper names.
- **Reuse before adding a step phrase.** Check existing step definitions before
  writing a scenario that needs a new phrase; reuse or parameterize an existing
  step. Add a new definition only when no existing step can express the behavior
  without a material semantic change.
- The only permitted implementation-flavoured content is an aspect that is
  *itself* an externally observable requirement.
- Tag the Feature `@givn.delta @<capability>`.
- Tag each Scenario `@givn.added` (default), `@givn.modified`, or `@givn.removed`.
- Tag `@wip` while step definitions are not yet implemented.
- Tags go on the line **before** `Scenario:`, never inside the scenario body.
- `@givn.removed` scenarios include exactly one placeholder step so the parser
  accepts them; givn lint suppresses warnings for them.

<example caption="Correct tag placement">
@givn.delta @my-capability

Feature: My Capability

  @givn.added @wip
  Scenario: Observable outcome when something happens
    Given some context
    When an action occurs
    Then an observable result is visible
</example>

## Delta layout, capability routing, and use-case preservation

- **One file per capability.** Every delta `.feature` file lives at
  `givn/changes/<id>/specs/<usecase-id>/<capability>.feature` — one file per
  capability under the owning use case directory, never one file for the whole
  change.
- **The proposal's Capability Routing table decides.** Its recorded `Decision`
  column — never its prose — determines the capability each scenario is
  written under. If the table is missing a row for a capability you are about
  to write, run `givn spec route --change <id>` and fill the rows in before
  proceeding. Never invent a capability name from prose.
- **Preserve the owning use case.** Read the owning
  `givn/specs/<usecase-id>/usecase.md` (in knowledge-base mode its Givn-owned
  index record is `knowledge/usecases/UC-*.md`) and preserve its goal,
  guarantees, rules, typed relationships, Persona references, and capability
  interaction inventory. Gherkin names domain actors and observable actions;
  it never embeds Persona biographies.
{{#if addons.knowledge}}
- **Shared knowledge base mode.** The canonical use-case contract is the Givn
  document at `givn/specs/<usecase-id>/usecase.md` (or the change delta under
  `givn/changes/<id>/specs/<usecase-id>/usecase.md`); keep the Interaction
  Inventory there. Do not hand-edit `knowledge/usecases/UC-*.md`: run
  `givn knowledge sync` after changing the contract or feature tags; it
  regenerates the index relations (`actors`, `capabilities`, `rules`,
  `acceptance_criteria`, `delivers`) from the contract, the `@AC-*` tags, and
  `AC.story`, with an empty body and no file paths. Write `.feature` files
  under `givn/specs/` as usual and tag each scenario only with its `@AC-*`
  ID from `knowledge/acceptance-criteria/`; several Gherkin scenarios may
  share one `@AC-*` ID, and relation tags (`@RULE-*`, `@CMD-*`, `@POL-*`,
  `@RM-*`, `@IF-*`) are rejected because `AC.verifies` and `AC.uses` are the
  sole source of the acceptance criterion's rule and model relations. There is
  no `Realization` record. Link Kokomo IDs from Givn records only; Kokomo
  records never point to Givn records. When Kokomo requirements are missing or
  wrong, write a Givn-owned `Feedback` record (`knowledge/feedback/FB-*.md`)
  instead of editing Kokomo records. Run `givn knowledge sync` after spec
  changes and `givn knowledge check` before finishing.
{{/if}}

## User Interaction Inventory (mandatory, before writing any scenario)

This section is the canonical E2E and interaction-inventory policy. Other
artifact instructions, skills, and slash commands reference it and must not
define competing wording.

Enumerate every interaction a consumer performs against the system's black-box
boundary — before writing any scenario text. An interaction is a discrete
action that triggers an observable state change through the real interface.
What counts as "the real interface" depends on the system type:

| System type | Real interface | Inventory must include |
|---|---|---|
| **Web UI** | Rendered browser (via Playwright, Selenium) | Every button click, form submission, navigation link, SSE/WebSocket event that changes visible content. |
| **CLI / terminal** | Real subprocess invocation | Every distinct user action; output-affecting flags are recorded as variants unless they change the action or side effect. |
| **HTTP/REST API** | Real HTTP client against the deployed server | Every endpoint, every side-effect-permitting operation. |
| **Library / SDK** | Public API surface called from real consumer code | Every public function or method a consumer invokes. |
| **Message/event bus** | Real producer/consumer against running services | Every message type consumed, every side-effect-producing message published. |

Record the inventory in the owning use-case contract (`givn/specs/<usecase-id>/usecase.md`; in knowledge-base mode its Givn-owned index record is `knowledge/usecases/UC-*.md`), under the
`## Interactions` capability-aware table. Every row names the capability, the
consumer action, and exactly one matching E2E scenario:

```
## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| <capability-id> | <action description> | <scenario title> |
```

The use-case document is the durable home of the inventory: it is never merged
into a `.feature` file, so it survives the archive merge. When authoring a
delta for an existing capability, read the owning use-case contract (`givn/specs/<usecase-id>/usecase.md`; in knowledge-base mode its Givn-owned index record is `knowledge/usecases/UC-*.md`); when
the change introduces a `NEW in <usecase-id>` capability (per the proposal's
Capability Routing table), create or update that use-case document as part of
the change. A reusable fragment keeps its own document and its interactions
are not copied into every including use case.

### Capability placement

Before recording a `NEW in <usecase-id>` capability, apply the placement test:
which actor goal does completing this capability advance? Channel is never an answer —
a browser or CLI variant of an action lives under the action's goal.
Capability names are goal-shaped, never component- or channel-shaped (no
server, backend, store, service, panel, browser, or CLI names).

Each normalized inventory entry MUST have exactly one matching `@e2e` scenario
in the capability's `.feature` file. If an entry has no corresponding scenario, the
spec is incomplete. Variants, error cases, and flag combinations of the same
user action do not create additional inventory entries or additional `@e2e`
scenarios. The inventory is exhaustive after this normalization.

A `Scenario Outline` tagged `@e2e` counts as the e2e evidence for exactly ONE
inventory entry: the tag marks that the outline as a whole proves the
interaction; its Examples rows are input variation, not additional distinct
interactions. Tagging one Outline with many Examples rows never covers many
inventory entries. `givn lint` compares the capability-aware inventory with the
actual `@e2e` titles and reports missing or unlisted mappings per use case.

## Executable-spec invariant

The `.feature` file is the executable specification. `verify.command` and
`verify.e2e_command` execute these files through a Gherkin/Cucumber runner,
never a parallel hand-maintained test file; step text is the contract and step
definitions are the shared glue. The runner boundary is owned by
`givn instructions testrunner` and its commands by the design.

## End-to-end smoke tests (`@e2e`)

Every capability MUST include at least one `@e2e` smoke-test scenario that
exercises the real interaction surface — browser, CLI, API, message queue,
or whatever the user actually touches. These are not unit-level or
in-process tests; they drive the system the way a real user or external
client would.

**Tag `@e2e`** on any scenario that is an end-to-end smoke test. The `@e2e`
tag goes alongside the delta tag (`@givn.added @e2e @wip`). These scenarios
run via `verify.e2e_command` (configured in `givn/commands.yaml`), not
`verify.command`.

**What makes a scenario `@e2e`:**
- It interacts through the real external boundary: a browser (via Playwright,
  Selenium, etc.), a real CLI invocation, a real HTTP client, a public library
  API, or a real message producer/consumer — whatever the system exposes.
{{#if addons.ise}}
  A library consumer's real public API calls may run in process only from the
  declared `e2e` package, which links no production source; a call that needs
  production source becomes a component scenario. Do not require artificial
  services, containers, or browser infrastructure the product does not have.
{{else}}
  A library consumer's real public API calls may run in process; do not require
  artificial services, containers, or browser infrastructure the product does
  not have.
{{/if}}
- It may require local test infrastructure: a running application server,
  a test database, fake containers (Testcontainers), stub services.
- It covers the critical happy path: "can a consumer actually do the thing
  through the real interface?"

{{#if addons.ise}}
**Declared E2E package.** The declared `e2e:` entry names the package that
holds the E2E runner and every `@e2e` step definition. The package links no
production source, and `verify.e2e_command` runs it. An unbound or skipped
step fails the E2E run. Feature files stay shared: the package boundary, not
the file, selects what the E2E runner executes.
{{/if}}

**Primary assertion rule:** each `@e2e` scenario's primary assertion is on what
the named real interface returned, displayed, acknowledged, or made visible.
Repository/database checks are secondary evidence and are never the sole
assertion when the system exposes a higher-level consumer interface. Database
state is a valid primary boundary only when the database itself is the public
interface used by the consumer.

**Web UI classification (fail-closed):** a capability whose interface renders HTML, CSS, or JavaScript in a browser is a Web UI — even when it needs only a page request, exposes no controls, and keeps no server-side state.
For a Web UI the browser driver rule below applies, and an HTTP client is not a valid driver.
The HTTP client is the real interface only for a pure REST/HTTP API.

**Real-interface driving rule:** for a browser-UI capability, drive the actual
browser through a real browser driver: click, type, navigate, and read the
rendered page. An HTTP request to a backend route, or `fetch()`/
`XMLHttpRequest` from page JavaScript, exercises an API rather than the UI and
is not a valid browser E2E substitute. For an API-only capability, a real HTTP
client is the correct interface.

**Test levels are separate commands.** `verify.command` runs the `non_e2e`
test level and `verify.e2e_command` runs only `@e2e`; both receive the same
`GIVN_FEATURES` path and write their own result. Equal test counts or identical
command strings do not invalidate honestly isolated test levels, and no extra
isolation run is required; both required executions must report zero failed or
skipped tests. The result-file contract is owned by
`givn instructions testrunner`.
{{#if addons.ise}}
The E2E execution runs the declared `e2e` package, which links no production
source; a shared runner that links production source is not a valid E2E target.
{{/if}}

**Justified E2E reclassification.** Moving an existing scenario out of `@e2e` is
allowed only when it is shown to be a variant rather than a distinct user
action. Record the reason and align the interaction inventory, tasks, and review
records. Every retained real user action still has exactly one `@e2e` smoke
scenario; tags are never removed merely to evade verification, and regular
scenarios still protect requirements distinct from the retained smoke.

**No silent deferral:** a mandatory check is never deferred because of a project constraint.
When a constraint conflicts with a mandatory check (for example "no dependencies" versus a browser driver), the conflict is put to the operator as an operator question; only the operator's recorded decision may allow the deferral, and a review without that record fails the review.

**Interface obstacle rule:** an interface obstacle is a design gap, not a
reason to weaken the assertion or switch to a lower-level boundary. Apply the
concrete fix documented in `design.md` before implementing the scenario.

**Rendered state:** a real browser rendering static content is valid interface
evidence: the scenario asserts a value the browser actually produced by loading
and rendering the page. Require a rendered-state change only when the product
interaction actually changes state; do not require artificial clocks, counters,
or asynchronous content merely to manufacture a change. When the interaction
does change state, assert the browser-observed change. A successful raw page
request is not by itself browser evidence.

**Canonical scope: one E2E evidence scenario per distinct real user action.**
Each normalized inventory entry has exactly one matching `@e2e` scenario that
exercises that action through the real interface. Input variants, error cases,
validation rules, enum values, and output-affecting flag combinations of the
same action are regular scenarios. Before adding a second `@e2e` scenario, ask
whether it is a genuinely different action or only a variant. Under-covering
and over-covering are both defects.

**Non-e2e scenarios must differ from their action's `@e2e` scenario.** A
regular scenario asserts an invariant distinct from that `@e2e` scenario: a
variant rule, edge precondition, or genuinely different end state. A regular
scenario that only re-asserts the `@e2e` outcome (the same observable result
against the module instead of through the browser) is a duplicate: the layer is a driver, not an invariant. The overlap review flags it; distinguish it or
delete it.

Scenarios are derived from the rules already present in the owning use case
and its authoritative requirements. One scenario covers each distinct outcome,
boundary, refusal, or precedence case; do not create a second rule catalogue or
a rule-to-scenario ratio.

Data-only variations belong in one `Scenario Outline` with `Examples`. Do not
add a second scenario when only an ID, date, status, tenant, enum value, or
other data differs and the Given/When path and expected outcome are identical.
A test that passes against the current implementation is valid when it protects
a distinct requirement, such as the second acceptable alternative in a set of
equivalent choices; keep it. Do not record a test-first or RED history.

Two scenarios are duplicates only when the same rule and the same Given/When
path produce the same assertion and observable state, and removing one loses no
distinct failure detection. The same expected error, status, or value is not
enough: unrelated rules may share an outcome and must stay separate. Merge
data-only cases; delete only a scenario that is genuinely redundant.
Do not narrow correct production code merely to force a failure, and do not use
`CHARACTERIZATION` to avoid writing tests.

Every scenario title is globally unique in the active corpus. A modification
replaces exactly one permanent scenario; an addition must not reuse a title.
Duplicate titles are a hard error, never resolved by runner precedence.

Add the smallest set of scenarios that distinguishes every rule and boundary.
If a new case differs only in data, use one parameterized case. If it asserts
the same invariant as an existing case, delete or merge. Stop when no new
decision changes.

Examples:

```gherkin
# Duplicate identity: a delta addition reusing a permanent title is an error.
# Use @givn.modified with the exact permanent title instead.

# Data variant: one parameterized case, not N scenarios.
Scenario Outline: A citizen younger than five is refused
  Given an empty register
  And a citizen "<id>" born "<birth>"
  When the clerk issues a certificate for citizen "<id>" and cat "k1"
  Then the command fails with "citizen_too_young"

  Examples:
    | id | birth      |
    | c1 | 2026-01-01 |
    | c2 | 2025-12-31 |
```

**What an `@e2e` scenario is NOT:**
- Not a unit test wrapped in Gherkin.
- Not an in-process integration test.
- Not a duplicate of an existing non-e2e scenario with the same assertions —
  it must test something that only a real end-to-end interaction can verify
  (e.g. "the page renders", "the CLI prints output to a terminal",
  "the record appears in the database after the form submission").

**`@e2e` scenarios use separate step definitions.** The e2e step definitions
live in a project-specific location documented in `design.md`. They are
separate from the unit/integration step definitions because they use
different infrastructure (browser driver, HTTP client, test harness).

## Visual evidence and baseline (Web UI and terminal)

A visual interface is one whose evidence is what the consumer sees or reads.
The visual reference and evidence feature is controlled by `user-interfaces`:
`web` and `tui` enable it, `none` disables it with no screenshots, visual
evidence, or visual gates, and `cli` keeps terminal transcript evidence. With
`web` or `tui`, visual evidence is captured and reviewed by default; human
approval is opt-in through `visual-approval: required` (the default is
`optional`).

For a declared `web` or `tui` interface, each `@e2e` scenario records each
affected Screen state through the explicit step
`Then record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"`.
The canonical path names the Screen reference under `docs/design/screens/`,
and the change-scoped visual evidence lives under
`evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png`
relative to the active change. Screen references are PNG images only; SVG is
not accepted. For a declared `tui` interface, tokens pair `cells` with
`pixels` (for example `80x24` cells with `800x480` pixels); the reference
path uses the cell grid and the PNG dimensions must equal the declared
`pixels`, not the cell count. For `web`, the path and PNG dimensions use
viewport pixels such as `360x780`. Screenshots are taken after the final
assertion with animations frozen and fonts and network settled; intermediate
screenshots live under `reports/` and are debug artifacts, not review evidence.
A declared `cli` interface keeps the transcript contract; API-only
capabilities are exempt from visual evidence: the HTTP response is their
interface, and its assertions already cover it.

For a Web UI, every `@e2e` scenario asserts the visual baseline at every
interaction, in addition to its primary assertion:

- every control has a visible label;
- no internal identifier or state name appears in visible text;
- the page has a real title and heading;
- no visible content is duplicated;
- the error state has a heading and a way back;
- the interface uses the configured language;
- `prefers-reduced-motion` is honored.

These are ordinary scenario assertions, not a separate tool. They run at every
assertion of a visual capability, so a mid-flow defect cannot hide behind a
clean final state.

The design's `## Visual Design Contract` names the affected screens and
states; `docs/design/tokens.json` names the screen capture sizes and evidence
kind. This policy owns the evidence rule, not the design's format: see
`givn instructions design` for the contract and visual reference mechanics.

**Merge semantics:**
- `@givn.added`: appended to the permanent spec (error if title already exists).
- `@givn.modified`: replaces scenario by title (error if not found).
- `@givn.removed`: deletes scenario by title (error if not found).
- On archive, all `@givn.*` tags are stripped, leaving clean runnable Gherkin.
  The `@e2e` tag is preserved (it is not a `@givn.*` tag).
