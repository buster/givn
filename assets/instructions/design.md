# Instruction: design

Write the technical design (the HOW layer). Implementation detail belongs here.

## Scope

- Technology decisions: language, framework, libraries, patterns.
- Architecture impact: modules/components affected, what is new. Any diagram
  (component, sequence, flow, tree) MUST be Mermaid (` ```mermaid ` fenced
  code block), never ASCII art. A plain directory/file-tree listing is not a
  diagram and may stay as plain text.
- Data model changes: schema, structs, database changes.
- Step definition locations, **one file per capability** (e.g.
  `CompanyOnboardingSteps`) — never one file for the whole change. Name the
  exact file(s) and package/module path. When a delta step copy needs a
  permanent home, the `## Step Definitions` table keeps column 2
  (`Step definition file`) as the single path the integrity hook resolves and
  adds a third `Permanent merge target` column; never put two paths in one
  cell.
- Test runner: exact command (e.g. `cargo test --test features_runner`). It
  MUST execute the `.feature` files under `givn/specs/` and the change's
  `specs/` — a bare unit-test runner is not sufficient. If `verify.command`
  is still the `givn missing-testrunner` sentinel, follow its guidance.
  Skipping the change's `specs` removes only the delta files; it never removes
  the obligation to execute the retained `givn/specs/**` corpus whose step
  definitions or fakes the change touches.
- **Strict-mode config** (mandatory — see below).
- **Single-scenario run command**: the exact invocation to run ONE named
  scenario for the change's runner; the stack instruction named by `steps`
  carries that runner's command.
- Any other technical decision the implementer needs before writing tasks.
  A carried decision still names the default the implementer uses.

## Step definitions are durable project source

Step definitions are durable project source: archive merges features and
use-case documents only, and never copies, moves, or deletes a step
definition. A delta step copy under the change's `specs/steps/` is history;
the permanent per-capability step file is its home.

Archive refuses before mutation when a phrase bound by a delta step file has no
permanent binding, so the design names where every delta phrase will be merged.
The permanent test tree is the project root minus the change, archive, history,
version-control, build, and cache directories; a durable definition outside
`givn/specs` (for example `tests/steps/`) counts.

## Decisions ledger (mandatory)

Add a `## Decisions` section resolving the proposal's open questions. Every
`D<n>` either appears there as `Decides D<n>: <decision> — <where it is
realized>`, or is explicitly carried with a named owner.
{{#if addons.knowledge}}
An unresolved, unrecorded `D<n>` is a design-review finding.
{{else}}
A question that originated in an ideation seed records the seed reference
beside the ledger ID (`Decides D2 (seed Q5): …`), so the question-to-decision
link is readable from the proposal and the design alone. An unresolved,
unrecorded `D<n>` is a design-review finding.
{{/if}}

{{#if addons.ise}}
### Ise rebuild decision in the Decisions ledger

Keep `source:` current while designing. Inspect the project layout the change establishes: when it adds, moves, or reveals a path inside a clearly evidenced replaceable boundary, update `source:` in `givn/ise.yaml` in the same change. Reporting the gap is not maintenance, and Givn never infers a `source:` entry. A destructive root that the project and the change do not clearly evidence needs human confirmation before you add it; keep the existing `keep:` and `e2e:` entries and their disjoint boundary intact. An empty or stale `source:` is not a `skip` reason, and `guidance.default_rebuild` is a project setting, not a per-change `skip` switch. `givn instructions ise` owns the rule.

A change that rebuilds records one `Ise rebuild decision` as a `Decides D<n>` entry. A change that does not rebuild records no Ise rebuild decision and no rebuild axis. The entry names one value on each axis (`Rebuild scope`: `component` or `system`; `Rebuild access`: `working-tree` or `clean-room`; `Rebuild outcome`: `adopt` or `discard`) plus the affected consumers, the persisted state, and the rebuild boundary. Read the axes, the two records, and the discard duty from `givn instructions ise`.

A rebuilding change records one `Rebuild execution` value of `fresh context` or `same context`, with the reason when a requested fresh context cannot start. The value follows the configured rebuild-context default unless the human explicitly requests the other context; an explicit request overrides the default and never changes `givn/ise.yaml`.
{{#if ise.default_rebuild}}
`Rebuild execution:` is part of the enforced `Rebuild decision` data recorded in `## Decisions`; the previous three-axis execution note remains advisory and is not a fourth axis. The gate reads valid `Rebuild execution:` lines in the `## Decisions` section and imposes no further placement rule.
{{else}}
It sits beside the three axis lines inside the same entry; it is not a rebuild axis and no gate reads it.
{{/if}}

A `single-component rebuild` with `Rebuild access: working-tree` and `Rebuild outcome: adopt` follows the working-tree sequence in `givn instructions ise`. A `whole-system rebuild` with `Rebuild outcome: adopt` names one step-definition file per capability, the fakes and fixture builders for every external dependency, the component runner command, both test-level commands, and each test level's declared execution-unit count; a design that leaves the retained component corpus without a runner is incomplete.

{{#if ise.default_rebuild}}
### Enforced rebuild decision

The enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`. A skip is valid only when the change has no planned and no actual path under `source:`. Inspect the planned paths in `proposal.md` and `design.md` and the actual change paths: committed, pending, and untracked changes; added, edited, and deleted paths; and both the old and the new path of a rename. A path is under `source:` when the existing `source:` matching in `givn/ise.yaml` covers it. The path name, the file extension, and the way the path is presented do not decide, and this rule adds no exception to that matching. An empty diff before implementation is no evidence, and a previous rebuild, green tests, or a rationale is not an exception. A concrete hit names the hit and forbids the skip. Unclear or contradictory evidence names the missing evidence and forbids the skip. Record the inspected paths and the concrete hit or the missing evidence under the enforced `Rebuild decision` record as prose separate from the `Rebuild skip reason:` line.
{{/if}}

{{/if}}
## Component interfaces and Components (mandatory)

Apply `givn instructions architecture-principles`. Every consumer use case
touched by this change has a Component interface and exactly one implementing
Component. Name each Component interface and adapter when the change has an
external service or more than one external boundary. Add a
`### Component interfaces and Components` subsection under Architecture Impact
with this table:

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| (e.g. `BookLending`) | (e.g. lend a book) | (e.g. `BookDesk`) | (e.g. `LendingDesk`) | (e.g. book and CD policies diverge) |

A Component is a unit with one named responsibility and a consumer outside
itself; internal helpers need no Component interface. A unit that owns more
than one Component interface, capability, or external adapter is split now. A
single-file implementation is valid only when the change has one external
dependency and no complex business rules. Delete the subsection when the
change declares no Component interface.

When a decision is carried, record its default, the trigger that forces the
answer, why switching is cheap, and its owner in the Decisions ledger.

## Use-case traceability

{{#if addons.knowledge}}
Read the selected use-case contract (`givn/specs/<usecase-id>/usecase.md`) and
its generated index record (`knowledge/usecases/UC-*.md`). Add a table
mapping use-case guarantees, rules, events, capability ownership, and confirmed
Persona impact to technical decisions and E2E evidence. Keep Actors in Gherkin
distinct from Personas, which are stakeholder review lenses.
{{else}}
Read the selected use-case contract (`givn/specs/<usecase-id>/usecase.md`) and
relevant ideation change seed. Add a table
mapping use-case guarantees, rules, events, capability ownership, and confirmed
Persona impact to technical decisions and E2E evidence. Keep Actors in Gherkin
distinct from Personas, which are stakeholder review lenses.
{{/if}}

Record the persona impact for every user-visible capability: a rendered interface or CLI text output.
A visual design contract for a rendered interface requires at least one confirmed Persona in the review. `Interface: none` is exempt from the `PERSONAS:` review gate: a change with visible user or CLI text output names relevant Personas when they inform design decisions, but it records no artificial `PERSONAS:` entry.

## Version freshness (mandatory)

Never write a specific version number for a language, runtime, framework,
library, database, browser/driver, or container image from memory. Training
data is a snapshot with an unknown cutoff — a remembered "current" version
can now be old, superseded, or end-of-life. Confidently wrong is worse than
explicitly unresolved. For every technology decision that names a version,
do ONE of:

- **State "latest" or the ecosystem's LTS explicitly**, as the resolution
  strategy rather than a guess at the number, e.g. "Node.js: latest LTS
  (resolve via `nvm install --lts` or nodejs.org at setup time)",
  "PostgreSQL: latest stable major (resolve via the official
  `postgres:<major>` tag on Docker Hub at setup time)". The tasks setup
  task then pins whatever version that resolves to at implementation time.
- **Look up a current version** (web search, the package registry, or — for
  an existing codebase — its own lockfile) and record the version AND how/
  when it was verified, e.g. "Playwright 1.49.x (checked
  npmjs.com/package/playwright — latest stable as of this design)". A
  version number with no lookup note is treated as an unverified guess.

Applies to every version-bearing decision in this document: language/
runtime, framework, test runner and Cucumber/Gherkin library, browser/
driver, digital twin container image tags, database. "Latest"/"LTS" is
always an acceptable answer; a bare specific number with no lookup and no
"latest/LTS" designation is not.

## Strict mode (mandatory)

Most runners treat an undefined or pending step as neither pass nor hard
failure by default; some report an outright PASS for a step that does
nothing. This produces a project where every task is checked off, the runner
exits 0, and nothing is implemented. Name the exact mechanism in the stack
instruction that carries it: use `givn instructions steps-<stack>` for `rust`,
`python`, `node`, `java`, `go`, or `ruby`. This instruction carries no
per-runner strict-mode table.

If the runner cannot fail on undefined/pending steps via config alone, state
that step-body discipline (never empty) is the enforcement mechanism, and
name a mechanical check (grep script or review-time audit) that catches
empty/no-op bodies before archive.

## Canonical E2E policy

Read `givn instructions specs --change <id>` before designing interaction
coverage. That instruction is the only normative source for the user
interaction inventory, one-E2E-per-action scope, real-interface assertions,
and flag-variant classification. Design-specific infrastructure and matrix
details belong here; the policy itself is not restated here.

## Default viewports (mandatory for a Web UI)

A Web UI must be usable at two default viewports: mobile in the Samsung S24
class (360x780 CSS pixels) and desktop in Full HD (1920x1080 CSS pixels). The
contract or the declared design tokens may add sizes; neither may drop these
two.

## Visual Design Contract (mandatory for new or changed screens)

A change that introduces or visibly changes a screen records this section in
its design. The contract is style-level, not pixel-level: it names the rules,
not the pixels.

The visual reference and evidence feature is controlled by `user-interfaces`:
`web` and `tui` enable it, `none` disables it with no screenshots, visual
evidence, or visual gates, and `cli` keeps terminal transcript evidence. With
`web` or `tui`, visual evidence is recorded and checked in review by default.

A project that declares `user-interfaces` uses the declared form, which names
the change's interface and affected screens:

```
- Interface: web | tui | cli | none
- Screens: reader (default, toc-open), vault (default)
- Removed references: docs/design/screens/reader/1920x1080--toc-open.png
```

A backend-only declared change records `Visual change: none` with a reason
once the durable visual structure exists:

```
- Visual change: none
- Visual change reason: no rendered screen changes
```

**Interface classification (fail-closed):** a screen that renders HTML, CSS, or JavaScript in a browser is a Web UI.
Record `- Interface: web` for it even when it needs only a page request and exposes no controls.
`- Interface: none` is reserved for a change with no rendered screen.

**Default browser driver:** Playwright is the default browser driver.
Resolve the current Playwright version at design time and record the source (see Version freshness); givn does not pin a version.
Selenium or WebDriverIO are acceptable only when the design justifies the choice.

- **design tokens**: color roles, spacing scale, typography scale, radii,
  elevation.
- **Component primitives**: each primitive with its component states —
  default, hover, focus, disabled, loading, empty, error.
- **Breakpoints**: the viewport breakpoints and how the layout changes at each.
- **Accessibility**: contrast, keyboard focus, and semantics (landmarks, headings, labels), and how each is verified.
- **Screens covered**: one line per screen the change introduces or visibly
  changes.
- **rendered reference**: at least one rendered reference view for the
  screens covered.
- **Visual reference step and evidence path**: every `@e2e` scenario records
  each affected Screen state with the explicit step
  `Then record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"`.
  The step renders the current state into change evidence under
  `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png`;
  never write canonical references under `docs/design/` during a change.
  Screen references are PNG images only; SVG is refused.
  Intermediate screenshots live under `reports/visual/` and are not review
  evidence.
- **Motion**: record the motion rules; screenshots do not show motion, so
  `prefers-reduced-motion` is asserted and motion-heavy changes may add a
  human-reviewed video.

For a declared `web` or `tui` project the durable visual contract is exactly
three artifacts: `docs/design/tokens.json` for machine-lintable values,
`docs/design/design-system.md` for global rules, and
`docs/design/screens/<screen>.md` for each screen description with canonical
Screen references under `docs/design/screens/<screen>/`. There is no manifest
and no handbook; any other file under `docs/design/` is refused. A screen
description carries the six required sections `Hierarchy`, `Layout`,
`Overlays`, `Focus and keymap`, `Motion`, and `References`, and embeds every
canonical reference of its screen. Each canonical reference in `References`
carries a short visible description of the depicted screen state on the
same line as the image, for example
`- Setup screen: ![inbox setup 80x24](inbox/80x24--setup.png)`. A line
containing only the image and optional list or heading markers is refused;
the image path and alt text alone are not a description. Interaction rules
live there and in `@e2e` assertions on keymap, focus, overlay open or close,
and reduced motion; no video evidence is required, and an optional
human-reviewed motion video is never required.

For a declared `tui` interface, `tokens.json` declares each screen capture
size as an object pairing `cells` (for example `80x24`) with `pixels` (for
example `800x480`). The canonical path uses the cell grid
(`80x24--state.png`) and the PNG dimensions must equal the declared `pixels`
(`800x480`), not the cell count. For a declared `web` interface, screen capture
sizes and canonical paths use viewport pixel dimensions such as `360x780` and
`1920x1080`.

An `@e2e` scenario records each affected Screen state with the explicit step
`Then record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"`.
The step renders the current state into change evidence under
`evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png`; never
write canonical references under `docs/design/` during a change. Screen
references are PNG images only; SVG is refused.

The top-level `visual-approval` policy in `givn/config.yaml` accepts `required`
or `optional`; an absent key resolves `optional` (the default), and the
resolved value is frozen in the change `config-lock.yaml` when the change
starts. The default `optional` policy keeps visual evidence capture and the
generated `visual-diff.md` review active without a human approval receipt;
`required` opts into the flow below. The policy and
the generic approval flow are core visual contract and work without `ise`;
`givn/ise.yaml` never carries the key. For a declared `web` or `tui` change
whose frozen policy is `required`, run `givn visual request --change <id>` to
refresh `visual-diff.md` and write the pending `Visual approval request`, show
`visual-diff.md` (with its embedded before and after screenshots) to the
human in the harness or ACP client in use, and record the answer with
`givn visual approve --change <id>` or `givn visual reject --change <id>`. The
receipt records the decision, digest, request id, timestamp,
`approval_channel` (`agent-mediated` by default; `tty` only from an interactive
terminal command), and an optional note under the change verification
directory.

{{#if addons.ise}}
**Rebuild visual verification obligation:** on a declared `web` or `tui`
rebuild, the retained `@e2e` suite re-records every canonical Screen
reference under `docs/design/screens/` even when the proposal records
`Behavior change: none`. A visual difference between fresh evidence and a
frozen canonical reference requires a recorded `Rebuild finding` outcome
before any fix; canonical references stay frozen during comparison. When the
frozen `visual-approval` policy is `required`, an adopted rebuild requires an
approved `Visual approval receipt`, while a discarded rebuild may proceed with
the visual diff report and no receipt. After a successful archive of an
adopted rebuild, the approved rebuild evidence is promoted to the new
canonical Screen references; a discarded rebuild leaves them unchanged.
{{/if}}

The durable design system lives in `docs/design/` and is updated when the
contract changes. A style improvement that stays within the contract is not
an error: it updates the contract (tokens, primitives, or reference views) in
the same change. Record the improvement and the contract update together;
never silently keep a deviation and never reject a conforming improvement.

## E2E smoke test infrastructure

Every capability with `@e2e` scenarios MUST document:

- **E2E runner command**: the exact `verify.e2e_command` value and its `@e2e`
  tag filter. It may share a runner with `verify.command`, but the `non_e2e`
  command must exclude `@e2e` and the `e2e` command must select only `@e2e`;
  both receive the same `GIVN_FEATURES` path. The result-file contract is owned
  by `givn instructions testrunner`.
- **E2E step definition location**: separate from unit/integration steps, one
  file per capability.
- **Local test infrastructure**: browser driver, CLI invocation, server
  startup/stop, port, test database/seed data, containers, and fake services
  required for local execution.
- **E2E framework choice and justification**: name the framework and why it
  matches the named real interface.
- **E2E strict-mode proof**: the exact configuration and independent proof
  that undefined or pending E2E steps fail, re-proved after a relevant runner
  version or failure-configuration change.

These are design decisions, not a second interaction policy. Apply the
resolved specs instruction for the user-facing inventory and real-interface
fidelity.

## Black-Box-First policy

Prefer the real interface for every behavior. If an internal test is retained,
the design must answer: **which case this test covers that the E2E does not**?
If there is no concrete answer, use the E2E scenario instead. This policy
prevents weaker duplicate scenarios from surviving under a new title.

## External boundary cases (mandatory)

For every external boundary, name the adversarial cases that must exist:
wrong identity, malformed shape, timeout, partial response, and replay. A
boundary without an adversarial case is an incomplete design. An external
input is never "defensive code"; it is testable through its fake or twin.

Examples:

  provider licence: wrong provider id, missing id, non-object payload
  provider attestations: malformed entry, duplicate id, stale timestamp
  persistence: corrupt file, schema mismatch, write failure
  CLI/API: missing argument, unknown option, malformed value

Name the high-risk rules that need sensitivity checks: identity, alternative
coverage, boundaries, lifetime limits, and precedence. A test batch that
cannot distinguish a plausible wrong implementation is incomplete.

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

## Local runnability & digital twins (mandatory)

The system MUST be runnable and testable locally, in full, with one
command. "The browser had a cookie problem so I only checked the database"
is not an acceptable outcome — it is a design gap. If a scenario cannot be
driven through the real interface, that is a defect in this section to fix,
not a reason to test something weaker instead.

- **Local run command**: name the exact command that starts the entire
  system — application, database, queues, and every dependency — in one
  step (e.g. `docker-compose up`, a `Makefile` target, a devcontainer
  script). Document it here even though no `givn` command invokes it; it is
  read by a human (or the e2e setup task) to bring the stack up for manual
  or automated testing.
- **Isolated network**: every dependency runs in a docker-compose (or
  equivalent) network isolated from the host and from other projects — no
  shared dev database, no assumption that a service is "already running."
- **Digital twin per external/third-party dependency**: list every service
  the system talks to that is not part of this codebase (payment processor,
  email/SMS provider, third-party API, external auth provider). For each
  one, name its digital twin — a fake/stub/emulator that runs in the same
  docker-compose network, behaves deterministically, and requires no
  network access outside the isolated network. No scenario, `@e2e` or
  otherwise, may depend on a live third-party service. Examples: a
  Mailhog/Mailpit container for email, a local Stripe mock for payments, a
  WireMock/Prism container for a third-party REST API, an emulator image
  for a cloud service (DynamoDB Local, LocalStack, Firebase emulator).
- **Anticipated interface obstacles get a named fix, not a workaround.** If
  you can foresee a technical obstacle to driving the real interface (e.g.
  session cookies not persisting across Playwright navigation steps,
  redirects losing auth state, a websocket handshake that is hard to
  automate), the fix belongs here: name the concrete technical approach
  (e.g. "reuse one browser context across all steps in a scenario," "run the
  browser headed with a persistent user-data-dir in CI," or, for an API-only
  capability, "use a cookie-jar-aware HTTP client against the public API"). Do not defer this
  decision to tasks.md or to the implementer discovering it mid-scenario —
  a scenario blocked on an undesigned interface problem is a design gap.

{{#if addons.coverage}}
## Coverage process boundaries (mandatory when coverage is enabled)

The design declares one row per production process the tests start — the test
runner and every production process launched by tests — with every column
filled:

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|

For each process:

- Launch the instrumented artifact, not the normal build.
- Use collision-safe profile output.
- Flush data before shutdown.
- Merge its profile before export.
- Name one exercised production path expected to be non-zero.
- Declare the measured population and exclusions here, before the first run.
  Do not change them after seeing the result to hit a threshold.

Example:

  measured: application source under `src/`, plus the CLI entry point
  excluded: tests, generated code, benchmark-owned probes and mocks
  changed after result: forbidden; move the file or fix the measurement instead

{{/if}}
## Interaction Coverage Matrix (mandatory)

After reading the canonical specs policy, the design MUST contain an
Interaction Coverage Matrix that maps every normalized inventory entry to its
matching `@e2e` scenario and driving mechanism. One row per entry:

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| (from the owning use-case document's inventory) | (the @e2e scenario title) | (Web UI / CLI / HTTP API / Library / Message bus) | (specific driver + action) |

A capability that renders HTML, CSS, or JavaScript in a browser is a Web UI row: it needs a browser driver and a concrete action, never an HTTP client.

**Every row must have a non-empty driving mechanism.** For a Web UI, the
driving mechanism MUST name a specific browser driver (Playwright, Selenium,
WebDriverIO) and describe what action it performs (click button X, fill
input Y, navigate to Z). An HTTP client is NOT a valid driving mechanism for
a Web UI — it cannot click buttons or read the DOM. If the interface type is
HTTP/REST API, an HTTP client IS the real interface and that is the correct
driving mechanism.

The matrix is proven at design time and verified at review time. If an
inventory entry has no matching row, the design is incomplete.

## Real-interface design rule

Apply the canonical specs policy for primary assertions, real-interface
fidelity, and normalized action scope. Name the concrete interface and driver
for the capability and document any interface obstacle; do not introduce a
second wording of the policy.

## Executable-spec invariant

`verify.command` executes the non-`@e2e` scenarios from `givn/specs/**` and the
change's `specs/**`; `verify.e2e_command` executes the `@e2e` scenarios from the
same selected path. A bare unit-test runner is not acceptable. Step definitions
are the runner's bindings from `.feature` steps to code, never a parallel
hand-maintained test file. The runner boundary is owned by
`givn instructions testrunner`.

## Test suite shape and the classic unit-test boundary

- The Gherkin runner MUST support `Scenario Outline` with `Examples`,
  `Background`, data tables, shared step definitions reachable across
  capability features, and strict failure for undefined, ambiguous, or pending
  steps. Prove those capabilities during runner setup before relying on them.
- Keep common setup and domain assertions in one shared step module reachable
  from every capability; capability-specific step files hold only that
  capability's glue. Step bodies are thin glue and assert observable results.
- Keep classic unit tests minimal. Plan a classic test only for a production
  path that non-e2e Cucumber cannot reasonably exercise through the real
  interface, such as an OS or filesystem fault, transaction rollback,
  persisted-state migration, or non-string defensive guard. Name the path and
  the reason in the design.
- Do not duplicate behavior observable through the real interface in classic
  unit tests. Protect it with a `.feature` scenario, not with a parallel unit
  test.

## Rules

- Do not duplicate scenario text — reference by title.
- Do not change the WHAT here — if the proposal/spec is wrong, fix those artifacts.
- Justify non-obvious decisions only.
- The runner + strict-mode config must be proven, not assumed — the tasks
  setup task includes a proof-of-strictness check against this exact config.
- No version number from memory — "latest"/"LTS" or a looked-up, noted
  version only (see Version Freshness above).
- State the interface type and driving mechanism for every capability with
  `@e2e` scenarios, applying the canonical policy from the specs instruction.
