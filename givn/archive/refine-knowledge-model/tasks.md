# Tasks: refine-knowledge-model

Owning use cases: the new delta contract at
`givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`,
`givn/specs/initialize-project/usecase.md`, the reusable
`givn/specs/fragments/fragment.md`, and `givn/specs/verify-change/usecase.md`.
Delta features live under `givn/changes/refine-knowledge-model/specs/`.

The project's `givn/ise.yaml` resolves `guidance.default_rebuild: false`; this
change records no rebuild decision and no rebuild axes.

## Setup

- [x] **Proof-of-strictness**: run the runner against an undefined-step probe
      with `GIVN_FEATURES` pointing at the temporary probe feature. Confirm
      non-zero exit before implementation.
      ```
      GIVN_FEATURES=<tmp>/probe.feature GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "probe.feature::Undefined step probe"
      Feature: Strict probe
        Scenario: Undefined step probe
         ✘  Given a phrase no step definition binds
            Step failed:
            Defined: tmp/<tmp>/probe.feature:3:5
            Step doesn't match any function
      [Summary]
      1 feature
      1 scenario (1 failed)
      1 step (1 failed)
      exit=101
      ```
      The probe is removed after the run; the delta baseline returns to exit 0.
- [x] Set up the new capability step modules (`tests/steps/knowledge_vault_steps.rs`,
      `e2e/tests/steps/knowledge_vault_e2e_steps.rs`), register them in both
      step modules, and update the existing knowledge-mode instruction needles.
      Shared steps remain in `tests/steps/mod.rs`; no delta step copies are
      added under the change's specs directory.

## Domain Constraints

| Scenario / capability | Owning `usecase.md` | Design constraints |
|---|---|---|
| `check-knowledge-base` | `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md` | Schema/ownership/relation checks in `src/cli/knowledge.rs`; base fixture builds a knowledge-enabled project with a valid vault; scoped assertion on stdout/exit. |
| `enable-optional-addons` | `givn/specs/initialize-project/usecase.md` | `KNOWLEDGE_FOLDERS` and `KNOWLEDGE_TEMPLATES` drive scaffold; no `usecases` folder or `USECASE.md` template. |
| `instruction-integrity` | `givn/specs/fragments/fragment.md` | Knowledge-mode served instructions name the direct Givn contract and shared ownership, with no index/sync wording. |
| `visual-review-gate` | `givn/specs/verify-change/usecase.md` | In knowledge mode `PERSONAS:` resolves `knowledge/personas/PER-*.md`; missing knowledge persona names `knowledge/personas`. |
| `check-specification-health` | `givn/specs/verify-change/usecase.md` | In knowledge mode `## Personas` entries resolve leading `PER-*` tokens against knowledge personas; ideation persona files are ignored. |

## Batch: usecase-index-removal

### Scenario tasks

- [x] **Scenario: Enabling the knowledge addon scaffolds the refined vault without a use-case index**
  - Owning use case: `givn/specs/initialize-project/usecase.md`.
  - Design constraints: `KNOWLEDGE_FOLDERS` drops `usecases`;
    `KNOWLEDGE_TEMPLATES` drops `USECASE.md`; `assets/addons/knowledge/templates/USECASE.md`
    is deleted; the addon `enable` path runs `scaffold_knowledge_dirs` over the
    updated constants and `refresh_knowledge_contract_assets` over the updated
    template list. Scenario file: `givn/changes/refine-knowledge-model/specs/initialize-project/enable-optional-addons.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `usecase-index-removal`

- [x] **Scenario: An obsolete usecases collection record is rejected**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: `usecases` is absent from the embedded schema and
    `EXPECTED_FOLDER_TYPES`; a record under `knowledge/usecases/` produces
    `unknown knowledge collection \`usecases\``. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `usecase-index-removal`

- [x] **Scenario: A change index record rejects a usecases relation list**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: `Change.usecases` is removed from the schema and
    relation targets; an `usecases` field reports
    `unknown frontmatter field \`usecases\`` and Change keeps only
    `change_id` + `implements`. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `usecase-index-removal`

- [x] **Scenario: The removed knowledge sync subcommand is refused**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: `KnowledgeCommands` drops `Sync` and `src/main.rs` no
    longer dispatches `knowledge sync`; unit tests for sync/index generation
    are removed. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `usecase-index-removal`

## Batch: relation-ownership

- [x] **Scenario: Term and Persona records require the shared owner**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: `SHARED_TYPES` includes `Term` and `Persona`;
    `KOKOMO_TYPES` excludes them; `GIVN_TYPES` is `Change` and `Feedback`;
    ownership finding names the expected `shared` owner. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `relation-ownership`

- [x] **Scenario: Process records reject legacy command and policy lists**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: schema removes `Process.commands` and `Process.policies`;
    `FORBIDDEN_REVERSE_FIELDS` lists both under `Process` and the finding names
    the reverse field and type. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `relation-ownership`

- [x] **Scenario: Command and Event records reject a direct context link**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: schema removes `Command.context` and `Event.context`;
    both are forbidden reverse fields; Command/Policy/Event carry `process`
    targeting `Process`, and the old command/event context comparison is
    removed. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `relation-ownership`

- [x] **Scenario: Policy records reject a mirrored rule list**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: schema removes `Policy.rules`; `Policy.rules` is a
    forbidden reverse field; `Rule.constrains` accepts `Command`, `Aggregate`,
    `Policy`, and `Rule`; `Policy` gains `process`. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `relation-ownership`

- [x] **Scenario: Feedback targets are limited to domain records**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: `RELATION_TARGETS` maps `targets` to
    `DOMAIN_RECORD_TYPES`; a target to `Change` fails the typed target check;
    `Feedback.change` keeps the `Change` target. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `relation-ownership`

- [x] **Scenario: A term cross-reference to a non-term record is rejected**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: `RELATION_TARGETS` maps `see_also` to `["Term"]`;
    mutual `Term.see_also` entries remain accepted without a symmetry check;
    a `BoundedContext` target fails the typed target check. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `relation-ownership`

## Batch: story-planning

- [x] **Scenario: A draft story with partial acceptance criteria is not blocked**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: the Story planning comparison runs only when Story
    status is `reviewed` or `approved`; process derivation uses
    `Command.process` and `Policy.process`. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `story-planning`

- [x] **Scenario: A reviewed story with an uncovered planned rule is rejected**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: for `reviewed`/`approved` Stories compare
    `Story.rules` equality against the union of `AC.verifies`; the finding
    names the missing rule id. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `story-planning`

- [x] **Scenario: A reviewed story keeps its backbone process when acceptance criteria use a read model**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: derived processes come only from `CMD-*` and `POL-*`
    entries in `AC.uses`; the check requires subset containment in
    `Story.processes`, so a ReadModel-only criterion keeps the planned process.
    Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `story-planning`

- [x] **Scenario: A reviewed story missing a derived process is rejected**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: `expected_processes ⊆ Story.processes` produces a
    finding naming the missing process when a Command's `process` link points
    outside the Story's planning list. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `story-planning`

## Batch: story-body-hygiene

- [x] **Scenario: A story body with a wikilink is rejected**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: Story bodies reject every wikilink; Vision keeps the
    repeated-frontmatter-link check; the Story finding mentions `Story body`
    and `wikilink`. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `story-body-hygiene`

- [x] **Scenario: A story body copying another record's text is rejected**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: Story body copy detection checks other records'
    descriptions, Rule title/description, BoundedContext responsibility,
    Question assumption/answer, ContextInterface subject, and
    AcceptanceCriterion title/description; the finding names the source record.
    Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `story-body-hygiene`

## Batch: acceptance-scope

- [x] **Scenario: A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: coverage source is AcceptanceCriterion records whose
    `story` appears in any Change record's `implements`; missing tag finding
    names the criterion id. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `acceptance-scope`

- [x] **Scenario: A change-implemented story passes when its acceptance criteria have tagged scenarios**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: every `@AC-*` tag in the Givn corpus resolves to an
    AcceptanceCriterion record; a matching tag satisfies change-scoped
    coverage. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `acceptance-scope`

- [x] **Scenario: A Gherkin acceptance tag without an acceptance criterion record is rejected**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: the reverse check always runs when tags exist and
    reports the unknown tag id with `no knowledge acceptance criterion record`;
    it is independent of Change scope. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `acceptance-scope`

## Batch: persona-resolution

- [x] **Scenario: A knowledge-mode visual review resolves a shared persona disposition**
  - Owning use case: `givn/specs/verify-change/usecase.md`.
  - Design constraints: in knowledge mode `VisualReviewGate` resolves a
    `PERSONAS:` value against `knowledge/personas/PER-*.md` record ids/stems;
    no `givn/personas/` file is required. Scenario file:
    `givn/changes/refine-knowledge-model/specs/verify-change/visual-review-gate.feature`.
    Shared fixture steps live in `tests/steps/knowledge_vault_steps.rs`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `persona-resolution`

- [x] **Scenario: A knowledge-mode visual review rejects a persona missing from the knowledge vault**
  - Owning use case: `givn/specs/verify-change/usecase.md`.
  - Design constraints: knowledge mode ignores `givn/personas/`; a missing
    shared persona produces a finding naming `knowledge/personas` and the
    requested value. Scenario file:
    `givn/changes/refine-knowledge-model/specs/verify-change/visual-review-gate.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `persona-resolution`

- [x] **Scenario: A knowledge-mode persona reference resolves a shared persona record**
  - Owning use case: `givn/specs/verify-change/usecase.md`.
  - Design constraints: `check_persona_references` in knowledge mode resolves
    each `## Personas` entry by its leading `PER-*` token against
    `knowledge/personas/PER-*.md`; the finding stays advisory. Scenario file:
    `givn/changes/refine-knowledge-model/specs/verify-change/check-specification-health.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `persona-resolution`

- [x] **Scenario: A knowledge-mode persona reference ignores an ideation persona file**
  - Owning use case: `givn/specs/verify-change/usecase.md`.
  - Design constraints: in knowledge mode a `givn/personas/` file does not
    satisfy a `## Personas` reference; the advisory finding names the persona.
    Scenario file:
    `givn/changes/refine-knowledge-model/specs/verify-change/check-specification-health.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `persona-resolution`

## Batch: knowledge-guidance

- [x] **Scenario: Knowledge mode serves and installs only Kokomo discovery guidance**
  - Owning use case: `givn/specs/fragments/fragment.md`.
  - Design constraints: served instructions remove `knowledge/usecases/UC-*.md`
    and `givn knowledge sync`; they name `givn/specs/<usecase-id>/usecase.md`,
    shared Persona/Term ownership, `knowledge/changes/CHG-*.md`, the Givn to
    Kokomo link direction, and `givn knowledge check`. Update the isolation
    step needles and embedded instruction assets. Scenario file:
    `givn/changes/refine-knowledge-model/specs/fragments/instruction-integrity.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `knowledge-guidance`

## E2E Smoke Tests

- [x] Bring up the local environment: the product is a local CLI; the run
      command is `cargo run -- instructions`; no server, database, network, or
      digital twin is required.
- [x] Set up the e2e step module `e2e/tests/steps/knowledge_vault_e2e_steps.rs`,
      register it in `e2e/tests/steps/mod.rs`, and confirm the e2e runner
      strict-mode behavior (existing `.fail_on_skipped()` and the undefined-step
      proof above).
- [x] **@e2e Scenario: A valid knowledge vault reports a clean check**
  - Owning use case: `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/usecase.md`.
  - Design constraints: the e2e Given initializes a project, enables the
    knowledge addon through the CLI, writes the valid vault fixture, and the
    When runs `givn knowledge check`; the Then asserts exit 0 and stdout
    `knowledge base valid` through the built binary. Scenario file:
    `givn/changes/refine-knowledge-model/specs/govern-knowledge-base/check-knowledge-base.feature`.
  - [x] COMMIT: `24420b2fa5e1ba10cdb12eeea2b731dcc7353c43` -- Batch: `knowledge-check-smoke`

---

**Done when:** every box checked with a batch commit, both
`./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` exit 0 on the full suite,
and the strict-mode proof above is recorded.
