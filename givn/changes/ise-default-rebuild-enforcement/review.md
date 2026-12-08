# Review: ise-default-rebuild-enforcement

Review kind: independent
Author: orchestrator
Reviewer context: deepseek/deepseek-flash (native review, thinking max)

Rebuild skip confirmed: The existing CLI components are not rebuilt for this change; it adds the gate check and proves the rebuild and skip paths in isolated test projects.

## Revision and verification receipt

- HEAD: `3597eb26c59862000868ad35981ea2971b7330b4`
- Working tree before this review artifact: clean (`git status --short` empty).
- Tested revision in the receipt: `1419a8b36de639c4ce6680ae82dc289b71c79329`.
- `givn status`: `tasks-done`, `Verification: documentation-only reuse`, tasks `175/175`.
- Receipt: `non_e2e` 121/121 passed; `e2e` 4/4 passed; zero failed or skipped.
- `features_digest`: `b24d616dc6cbe32562c274ac75293128aea6cfdac004f6b0f625e231f9658943`.
- `tested_content_digest`: `022f597b855b35629fdf6dacd7603acd455ffade4aca296a29a5e653e033141b`.

`givn check review` reported, before this artifact existed:

```text
change verification receipt reused across documentation-only revision
3597eb26c59862000868ad35981ea2971b7330b4
(tested at 1419a8b36de639c4ce6680ae82dc289b71c79329, 125 scenario(s))
scenario commits passed (87 scenario(s))
```

Re-run with this artifact present: the only `givn check review` failure is
`review.md actual verdict is FAIL`; receipt reuse, scenario commits, overlap
dispositions, visual evidence, persona disposition, and README impact pass.

`git diff 1419a8b36de639c4ce6680ae82dc289b71c79329..HEAD` contains only
`verification/tasks-verification.json` and the four terminal transcripts.
No source, test, specification, design, or configuration file changed after
the tested revision. The receipt refresh moved the recorded head from
`aba29867` (the intermediate receipt) to `1419a8b3` and updated the tested
content digest after the two test-fixture fixes; it did not hide stale
evidence. `documentation-only reuse` is legitimate for this revision.

The HEAD commit `3597eb26` changes only the transcript fixture working
directories. The E2E result count and the four transcript scenarios remain the
same.

## Implementation evidence check

**Step definition scan.** 0 new empty or no-op step bodies were introduced
across the ten changed step-definition and support files. The scan found three
pre-existing narrative no-ops in `tests/steps/workflow_enforcement_steps.rs`
(`human_review_confirms`, `no_separate_revision`,
`no_semantic_classifier`); `git diff 110c5df0^..HEAD` does not change those
functions. The `unimplemented!()` / `todo!()` matches in
`tests/steps/serve_extended_rules_steps.rs` are test-mirror strings, not step
bodies.

**Commit cross-check.** The six unique task revisions all carry production or
regression-test content:

| Batch | Commit | Evidence |
|---|---|---|
| enforcement-design-and-lock; enforcement-gates; config-activation | `110c5df0874a09bfc34ed495084119384943edfe` | `src/ise/enforcement.rs`, `src/cli/check.rs`, `src/cli/ise.rs`, history recording, and the regular step definitions |
| evidence-recording | `5584d35e5e87e9957b7805d778c3636af8af9dc9` | `src/ise/check.rs` base-revision error and the evidence scenarios |
| archive-gate | `68dcc5d3a3dd5a0f91cf09bbdd8a92920a0ad610` | `src/cli/archive.rs` review gate and the archive use-case rule |
| enforcement-review-evidence | `8bc7f722f9a5e22f642000b1e4b17029c20e660e` | review gate, evidence reader, token, and the evidence scenarios |
| instruction-serving; design-guidance; instruction-integrity | `9bfdd667b05ac7b60574bac58f2c44fde55b3750` | instruction renderer, E2E implement steps, documentation, and served-guidance scenarios |
| design-guidance (E2E binding) | `d475c1b3ce1dc01fe089d58f575910b475ee589f` | `e2e/tests/steps/change_strategy_e2e_steps.rs` and the create-change use-case inventory |

All 87 checked scenarios resolve through these batch revisions. No
`CHARACTERIZATION` marker is used.

**Promised components.** Both Component interfaces exist and consumers use
their declared surfaces:

| Component (design.md) | Exists? | Path |
|---|---|---|
| `IseRebuildEnforcement` | yes | `src/ise/enforcement.rs` (`opt_in`, `require_design_gate`, `require_review_gate`, evidence reader, token, skip confirmation, fresh-context proof) |
| `ConfiguredIseGuidance` | yes | `src/cli/instructions.rs` (`with_configured_guidance`, `configured_guidance_section`, `GUIDANCE_INSTRUCTION_IDS`) |

**Strict-mode proof.** Present in `tasks.md` Setup: the undefined-step probe
under `/tmp/opencode` exited 100 with `Step doesn't match any function`; the
probe was outside the repository, and the baseline remained green.

**@e2e scenario scan.** All four delta `@e2e` scenarios assert CLI output or
exit status and drive the built binary:

| @e2e scenario | Real-interface assertion | Driving mechanism | Downgraded? |
|---|---|---|---|
| The design guidance requires one Ise rebuild decision for a rebuilding change | stdout contains the design decision, axes, and evidence commands | compiled `givn` binary via `GIVN_BIN`; `givn instructions design --change <id>` | no |
| The implement instruction is served as its own id | stdout contains the tasks instruction and `## Enforced Rebuild decision` | compiled `givn` binary; `givn instructions implement --change <id>` | no |
| Consumer runs check design on an enforced change and is blocked without a decision | exit non-zero; stderr names `Rebuild decision`; transcript | compiled `givn` binary; `givn check design --change <id>` | no |
| Consumer runs check review on an enforced rebuild and receives the evidence failure | exit non-zero; stderr names `ise clean`; transcript | compiled `givn` binary; `givn check review --change <id>` | no |

**Test levels.** `givn/commands.yaml` declares:

| `verify.command` | `verify.e2e_command` | `non_e2e` evidence | `e2e` evidence | Zero failed/skipped? |
|---|---|---|---|---|
| `./run-tests.sh --non-e2e` | `./run-tests.sh --e2e` | 121/121 passed | 4/4 passed | yes |

`./run-tests.sh --non-e2e` uses `not @e2e and not @givn.removed`;
`./run-tests.sh --e2e` runs the standalone `e2e/` package, which filters
`@e2e` and `not @givn.removed` through `e2e/tests/e2e_runner.rs`. Both receive
the same `GIVN_FEATURES` path from the caller. The parent receipt records both
test-level inputs with the same `features_digest` and `content_digest`.

**Duplicate implementation check.** `./run-tests.sh --e2e` invokes
`e2e/tests/e2e_runner.rs` and the `e2e/tests/steps/` tree. No parallel
`@e2e` implementation of these capabilities was found; `git status` was clean
before this artifact. The E2E step tree links no product crate and drives the
built binary.

**Local environment.** This is a CLI product. `givn instructions design
--change ise-default-rebuild-enforcement` and the check commands run from the
repository without a server, database, container, or digital twin.

## Design.md conformance

| Design decision | design.md says | Actually built | Matches? | Recorded design change? |
|---|---|---|---|---|
| D1/D2/D7: skip reason, `Rebuild skip confirmed`, instance token | Skip requires the exact reviewed confirmation; token binds clean/check entries | Yes; `review.md`/`design-review.md` both carry the exact reason; `.ise-rebuild-instance` is read and written | yes | n/a |
| D3/D8: additional project/lock/default opt-in | Project off or lock false returns before any Ise read; false/absent/missing/invalid is inactive; old lock behavior unchanged | Yes; `opt_in` returns before config load on project-off/lock-false; lenient config read otherwise | yes | n/a |
| D4: `implement` id | Resolve change first, then lock and `default_rebuild`; inactive follows the unknown-id path | Yes; `implement_instruction` and `run_artifact` | yes | n/a |
| D5/Evidence reader: command entry, targeted step entry, token | Requires the existing `command` entry plus the targeted `step` entry plus the token | Only `step` entries are selected; command entries are not read or required | **no** | no |
| D5 check data: declared command targets | The check step entry carries the declared command targets | `check_history_data` writes `"declared_targets": []`; `record_check_evidence` receives no paths | **no** | no |
| D9/D10: per-target, latest-clean, later-check | Latest clean for the instance; matching removed path per target; later check against the same base | Yes; `require_evidence` selects the greatest clean id, matches target prefixes, requires a later same-revision check with both sets at match | yes | n/a |
| D11: recording off | No command entry, targeted step, or token; review refuses missing evidence | Yes; `recording_enabled` guards the targeted write; review refuses | yes | n/a |
| D12: active-only prose | Static assets unchanged; active path replaces the placement and `no gate reads them` clauses | Yes; `git diff` shows no static asset change; focused active/inactive scenarios pass | yes | n/a |
| Fresh-context proof: scoped session or subagent record | `Rebuild session: <id>` requires `kind == "session"` with `session == <id>` scoped to the change; subagent also scoped | No scope filter; session also accepts `entry.name == value`; the test fixture records only `name`, not `session` | **no** | no |

## Findings

### F1 — the evidence gate does not require the documented command entry

`design.md:47` and `design.md:155-157` require the existing `command` entry,
the targeted `step` entry, and the token. The durable use case
`givn/specs/rebuild-in-working-tree/usecase.md:72` says the gate reads the
command and targeted entries. `docs/arc42/06-runtime-view.md:442` says the gate
requires `source == "givn"` for both layers.

The implementation does not read command entries. `src/ise/enforcement.rs:507`
skips every entry whose `kind` is not `step`; the command entry is therefore
invisible to `require_evidence`. The accepting regular scenario
`Check review accepts a rebuild with clean and check evidence` builds only
`step` entries (`tests/steps/default_rebuild_support.rs:423-565`) and asserts
success. A process that writes the targeted step and token but is interrupted
before the command flush, or a hand-edited history file with only a `step`
entry, can satisfy the gate without a successful command entry. The design's
positive evidence claim is therefore not implemented.

Required: require a matching Givn-source, change-scoped `command` entry with
the `ise clean` or `ise check --since` label and a non-dry-run clean label, and
add a discriminating scenario. Alternatively, remove the command-entry claim
from the design, use case, and arc42 chapter 06, record the weaker evidence
contract, and re-run design review. The review does not prescribe which; the
contract and implementation must agree.

### F2 — fresh-context proof is not scoped to the change and accepts a name-only session

`design.md:196-197` and `:435-436` require the session entry to have
`session == <id>` and the subagent entry to be scoped to the change.
`docs/arc42` and `create-change/usecase.md:62` describe the reference as
belonging to the change.

`src/ise/enforcement.rs:406-423` reads the whole history and checks only the
entry kind and value. It never compares `entry.scope` with
`Scope::Change { id }`, and the session branch accepts `entry.name == value` as
well as `entry.session == value`. The fixture
`tests/steps/default_rebuild_support.rs:534-551` records a session with
`name: "session-1"` and no `session` field; the accepting scenario
`Check review accepts a fresh-context rebuild with a matching session record`
therefore passes through the weaker fallback. A session or subagent entry from
another change, or a bare name match, can certify the fresh-context claim.

Required: filter the session/subagent entries by the change scope and require
the documented `session` field (or update the design and tests to define the
name-based record), then add a cross-scope and a name-only negative scenario.

### F3 — the check step entry omits the declared command targets

`design.md:47` and the durable use case `rebuild-in-working-tree/usecase.md:72`
record the declared command targets alongside the check match states and
instance token. `src/ise/enforcement.rs:686-694` writes
`"declared_targets": Vec::<String>::new()`; `src/cli/ise.rs:80-105` does not
pass the command paths into `record_check_evidence`. The recorded check entry
therefore cannot show which targets the check covered.

The gate does not currently select on this field, so the missing data does not
change acceptance, but it falsifies the evidence record's defined shape. The
delta scenario `Clean and check runs are recorded as change evidence` asserts
the base revision, both match states, and the token, not the declared targets.

Required: pass the command paths into `check_history_data` and assert them in
the evidence scenario, or narrow the design and use-case record contract and
re-run design review.

## Use-case and Persona conformance

The change preserves the goals, primary actors, capabilities, and typed
relationships of the owning use cases. The goals remain single outcomes, the
primary actors are identified, and the new rules stay inside their owning
capabilities. The three confirmed Personas remain stakeholder lenses:
`developer--primary-user` (sets the setting and reads the refusal),
`agent--technical-role` (writes the decision and runs the evidence commands),
and `givn-maintainer--owner` (maintains the gate and served text). No Persona
was invented or promoted.

The F1/F2/F3 contract differences above mean the use-case guarantees are not
fully preserved yet: the durable `rebuild-in-working-tree` and `create-change`
texts describe more than the implementation checks.

PERSONAS: developer--primary-user

## Interaction coverage

The design's matrix has one row for every entry in the owning use-case
inventories and no extra rows. The changed actions map to these `@e2e`
scenarios; the unchanged permanent `@e2e` anchors remain in place.

| Inventory entry | Matrix row | @e2e scenario | Driving mechanism | Match |
|---|---|---|---|---|
| create-change / read the design guidance for a rebuilding change | yes | The design guidance requires one Ise rebuild decision for a rebuilding change | compiled `givn`; `givn instructions design --change <id>` | yes |
| create-change / request canonical E2E guidance | yes | Canonical E2E policy is emitted by specs instructions | compiled `givn`; `givn instructions specs --change <id>` | yes |
| create-change / synchronize and inspect generated E2E guidance | yes | Generated guidance points to the canonical E2E policy | compiled `givn`; `givn skills sync` and file read | yes |
| obtain-effective-guidance / request effective instructions by id | yes | An agent receives the extended instruction through the Givn CLI | compiled `givn`; `givn instructions <id>` | yes |
| obtain-effective-guidance / request the implementation-step guidance by its own id | yes | The implement instruction is served as its own id | compiled `givn`; `givn instructions implement --change <id>` | yes |
| verify-change / run the change-scoped checks | yes | Consumer runs check tasks and receives a change verification receipt | compiled `givn`; `givn check tasks --change <id>` | yes |
| verify-change / request bare-check guidance | yes | Consumer invokes bare check and receives explicit non-executing guidance | compiled `givn`; `givn check` | yes |
| verify-change / write a runner result | yes | The result helper writes four counts without a scope | compiled `givn`; `givn test-result` | yes |
| verify-change / run the review check with use-case schema errors | yes | Consumer runs review and receives every use-case schema problem in one pass | compiled `givn`; `givn check review --change <id>` | yes |
| verify-change / run the design check on an enforced change | yes | Consumer runs check design on an enforced change and is blocked without a decision | compiled `givn`; `givn check design --change <id>` | yes |
| verify-change / run the review check on an enforced rebuild | yes | Consumer runs check review on an enforced rebuild and receives the evidence failure | compiled `givn`; `givn check review --change <id>` | yes |
| archive-change / archive a completed change | yes | Consumer archives a completed change and receives a proven archive | compiled `givn`; `givn archive` | yes |
| archive-change / repair a blocked archive | yes | Consumer repairs a blocked archive and the rerun proves it | compiled `givn`; `givn archive` | yes |
| archive-change / inspect an unproven archive candidate | yes | Consumer inspects an unproven archive candidate | compiled `givn`; `givn status` | yes |
| archive-change / archive after documentation-only review edits | yes | Consumer archives a change after documentation-only review edits and the proof is reused | compiled `givn`; receipt reuse and `givn archive` | yes |
| configure-ise / declare `keep:`, `e2e:`, and `source:` | yes | The declared entries are read by the project-health pass | compiled `givn`; `givn lint`/`givn check` | yes |
| rebuild-in-working-tree / remove the replaceable source | yes | Developer cleans the whole replaceable source from the working tree | compiled `givn`; `givn ise clean` | yes |
| rebuild-in-working-tree / confirm the Specification stayed frozen | yes | Verifier confirms the Specification stayed frozen during the rebuild | compiled `givn`; `givn ise check --since` | yes |
| rebuild-in-working-tree / report a sibling change as outside scope | yes | A component check reports a sibling source change as outside scope | compiled `givn`; `givn ise check --since` | yes |
| inspect-development-history / run a lifecycle command | yes | Consumer runs a lifecycle step and reads its recorded actions | compiled `givn`; command plus history read | yes |
| inspect-development-history / read the development record | yes | Consumer reads the development record as machine-readable output | compiled `givn`; history/JSON read | yes |
| fragments / resolve an instruction and expose the machine contract | yes | An agent requests machine-readable artifact guidance | compiled `givn`; `givn instructions <id> --json` | yes |
| fragments / request normal session-start instructions | yes | Author starts a session with the universal dialog obligation | compiled `givn`; `givn instructions` | yes |

## Visual review

The design declares `Interface: terminal`, with the four delta `@e2e`
scenarios captured through `e2e/tests/harness/terminal_evidence.rs`.

| @e2e scenario | Evidence file | Present and non-empty? |
|---|---|---|
| The design guidance requires one Ise rebuild decision for a rebuilding change | `evidence/visual/the-design-guidance-requires-one-ise-rebuild-decision-for-a-rebuilding-change/transcript.txt` | yes |
| The implement instruction is served as its own id | `evidence/visual/the-implement-instruction-is-served-as-its-own-id/transcript.txt` | yes |
| Consumer runs check design on an enforced change and is blocked without a decision | `evidence/visual/consumer-runs-check-design-on-an-enforced-change-and-is-blocked-without-a-decision/transcript.txt` | yes |
| Consumer runs check review on an enforced rebuild and receives the evidence failure | `evidence/visual/consumer-runs-check-review-on-an-enforced-rebuild-and-receives-the-evidence-failure/transcript.txt` | yes |

The transcripts show real stdout/stderr and exit codes. The design-guidance and
implement transcripts show the active sections; the two check transcripts show
the refusal text. The `argv:` line is abbreviated to the top-level command
(`givn check` / `givn instructions`) by the shared transcript step; the
scenarios themselves drive the full commands. That is an evidence-metadata
limitation, not a product-output baseline failure. The product output has
labels, no internal identifier in place of the user-facing rule, no duplicated
content, and a clear refusal naming the missing record or evidence.

The three confirmed Personas can reach their goals from the transcripts:
the developer sees the refusal and the missing decision; the agent sees the
missing clean/check evidence; the maintainer sees the gate's refusal text.
No Persona finding changes the contract.

VISUAL-REVIEW: PASS

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` treatment | `tasks.md` treatment | Implementation evidence | Match? / finding |
|---|---|---|---|---|---|---|
| 1 working-tree capability | `docs/arc42/01-introduction-and-goals.md:26` | Yes: enforced default and skip/rebuild distinction | Overview and D1 | config-activation and design batches | chapter text matches the gate and skip exception | yes |
| 2 TC-55 gate constraints | `docs/arc42/02-architecture-constraints.md:72` | Yes | D3-D11 | enforcement batches | `require_design_gate`/`require_review_gate` implement the opt-in, targets, evidence, token, skip and fresh-context checks | yes (subject to F2) |
| 3 context and scope | `docs/arc42/03-context-and-scope.md:34,61-66` | Yes | Activation predicate and serving boundary | config-activation and instruction batches | project/lock guards and served sections exist | yes |
| 4 solution strategy | `docs/arc42/04-solution-strategy.md:46-56` | Yes | D3, D5, D10 | enforcement/evidence batches | gate reads the record and event log; skip confirmation | yes (subject to F1) |
| 5 building blocks | `docs/arc42/05-building-block-view.md:34,68` | Yes | Component interfaces table | implementation batches | `ise::enforcement` and the instructions renderer exist | yes |
| 6 runtime view 6.22 | `docs/arc42/06-runtime-view.md:405-442` | Yes: four surfaces, command plus targeted step entries | D5 evidence reader | enforcement-review-evidence | runtime branches exist, but the gate reads only `step` entries and does not enforce the command layer | **no — F1** |
| 7 deployment view | `docs/arc42/07-deployment-view.md` | No | no packaging change | no deployment task | same binary | yes |
| 8 crosscutting 8.29 | `docs/arc42/08-crosscutting-concepts.md:587-620` | Yes: enforced default, targeted entries, token, evidence limits | D5/D7/D10 | evidence batches | text and gate agree on step entries; chapter 06's command-layer claim is not implemented | **no — F1/F2** |
| 9 ADR-010 and ADR-028 | `docs/arc42/09-architecture-decisions.md:17-18`; `docs/arc42/adr/ADR-010...:153-173`; `ADR-028...:86-92` | Yes | Decisions D3-D11 | implementation and docs batches | ADR text is updated; the command-entry wording needs the same resolution as F1 | partial |
| 10 QC-16 | `docs/arc42/10-quality-requirements.md:49` | Yes | D3/D10 | enforcement batches | four gates name the missing decision/target/evidence; evidence selection is per target and latest clean | yes |
| 11 R-178 | `docs/arc42/11-risks-and-technical-debt.md:101` | Yes | D5/D11 | evidence batches | best-effort record and refusal behavior are present; command-entry layer remains open | partial |
| 12 glossary | `docs/arc42/12-glossary.md`; `docs/glossary.md`; `docs/internals-glossary.md` | Yes | D1/D2/D7 | docs batches | `Rebuild decision`, `Rebuild execution`, `Rebuild skip confirmed`, and the token are defined | yes |

ARC42 CONFORMANCE: FINDINGS

The chapter 06/08 and use-case claims about the command entry and the scoped
fresh-context record do not match the implementation. F1-F3 must be resolved by
changing the implementation or by correcting the design, use case, and arc42
texts and re-running design review.

## Ubiquitous language and structural model

The glossary terms `Rebuild decision`, `Rebuild skip confirmed`,
`Rebuild execution`, and `Ise rebuild decision` are used consistently in the
design, served text, and delta specs. The domain model records the Change ->
Development record relationship and the changed enforcement wording. The
remaining language mismatch is the evidence layer (F1) and the check-entry
target list (F3), not a new domain noun. `docs/domain-model.md` needs no
structural change beyond the already-recorded relationship.

## Coverage

No current measured coverage report exists for this change. `coverage/` is
gitignored and its files are dated 4 December, before this change; the
verification receipt contains no coverage result. The archive's coverage gate
will measure the committed candidate and update the README. Classification is
therefore from static inspection, as required when no measured evidence exists.

- **Dead code:** none found. The new `enforcement.rs` helpers, token I/O,
  history data builders, and instruction branches are called by the gates,
  recorders, or tests.
- **Missing test coverage:** F1, F2, and F3 are missing discriminating
  coverage for contract behavior. The existing accepting scenarios use
  step-only evidence and a name-only session fixture, so they do not fail on
  the missing command entry, the cross-scope session, or the check targets.
  These are bucket 2 (missing test coverage / behavior), not a hard-to-test
  exception.
- **Legitimately hard to test:** none identified. The event log is a fakeable
  boundary, and the existing fixture builder can express the missing cases.

## README impact decision

README-IMPACT: none

The README's Quick Start, Configuration, and Ise addon blurb state no
instruction id, `default_rebuild` behavior, refusal text, or gate rule that
this change falsifies. The durable detail is in `docs/reference.md` and
`docs/ise.md`, which were updated. The archive's coverage gate may refresh the
generated Coverage section, but that is not a content change to the public
README prose.

## Overlap dispositions and split-or-keep

`givn lint --change ise-default-rebuild-enforcement` reports 9 files checked,
clean, with [SUBST] advisories only against the permanent visual-review
scenarios. Those are identical generic Given/Then shapes with unrelated
assertions; no scenario pair has a duplicate or competing observable result.
No shape-match finding requires a `duplicate`, `variant`, or `boundary` row.
The `givn check review` overlap gate reports `✓ overlap dispositions passed`.

No delta scenario exceeds the long-scenario threshold; no split-or-keep
decision applies.

## Sign-off checklist

- [ ] Implementation evidence check clean: F1-F3 remain; 0 new empty step
  bodies, commit revision evidence, component existence, and strict-mode proof
  pass.
- [x] Scenario evidence is recorded per scope in the verification receipt;
  review does not re-run the suite. Both test levels have zero failed/skipped.
- [ ] Every coverage gap is classified under the three buckets: the missing
  command/session/target checks are bucket 2 and remain open.
- [x] No `@wip` tags remain; the delta spec contains no implementation-layer
  detail.
- [x] Canonical E2E policy read; every normalized action has one `@e2e`
  scenario; the four E2E scenarios have real-interface assertions and the
  configured `./run-tests.sh --e2e` driver.
- [x] The exact `verify.e2e_command` file was read and the tree searched for a
  parallel `@e2e` implementation.
- [ ] Design match: F1-F3 are substantive deviations not recorded in
  `design.md`; design review has not been re-run for them.
- [x] Interaction coverage maps every inventory entry to a matrix row, an
  existing `@e2e` scenario, and the promised CLI mechanism.
- [x] The local run command starts the CLI without a server, database,
  container, or digital twin.
- [x] No finding is excused outside the three buckets.

## Result

The revision and receipt are consistent: `documentation-only reuse` covers
only receipt and transcript commits after the tested revision, and the
mechanical review gate reuses the receipt at HEAD and passes scenario-commit
validation. The four E2E transcripts are real CLI evidence.

The review does not pass because the implemented evidence contract is weaker
than the design, use case, and arc42 text in three concrete places: the missing
command-entry layer, the unscoped/name-only fresh-context proof, and the missing
check-entry target list. These are not coverage polish; they change what the
gate can accept. Resolve them by implementing the missing checks and tests, or
by correcting the design, use case, arc42 text, and design review, then repeat
the verification and final review.

REVIEW: FAIL
