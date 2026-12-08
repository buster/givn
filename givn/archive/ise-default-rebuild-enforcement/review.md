# Review: ise-default-rebuild-enforcement

Review kind: independent
Author: orchestrator
Reviewer context: deepseek/deepseek-flash (native review, thinking max)

Rebuild skip confirmed: The existing CLI components are not rebuilt for this change; it adds the gate check and proves the rebuild and skip paths in isolated test projects.

## Revision and verification receipt

- HEAD: `ef1d2566cc5559fa6247b5efeeed973c96d082ca`.
- Correction commit reviewed: `fb9749259ab3f47073ff1adeecba6950aaf2730c`.
- Tested revision in the receipt: `40fdc0d8c2f998c3518677977151a3a81030b312`.
- Working tree before this review artifact: clean.
- Receipt: `non_e2e` 127/127 passed; `e2e` 4/4 passed; zero failed or skipped.
- Tasks: 187/187; 93 checked scenarios.
- `features_digest`: `7497ad04a4c3a29fd37406675a623c6b92d0378d9f08a2cac624dbdbd849eb73`.
- `tested_content_digest`: `15d05e6b6fa481412d3d7b39e159af2a1814df781399225fb8d80b5e258b6ad5`.

Correction content checked at HEAD:

```text
bab2049a64f7f8dc190feffc19a959848b777c9494f9be099cfbd6de90f5a8b1  givn/changes/ise-default-rebuild-enforcement/design.md
c0d85a267c823e038004e973e4661725f85cca4a1fb3ff3e069d1f6e2cf4ef35  src/ise/enforcement.rs
faae21fa3ad2718874419bbe832a1115c9548817ce8fe0ef780910a3ecfa0539  src/history.rs
08461eb856681b6f378814d57c2449ac6f8c723124790f53080ab36bc4502fae  src/cli/ise.rs
82413d53b235214e3a12870b844cbdc73bb83a466ff0dbec534abe4b1a140f61  givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature
a72dd9c04e382d51210310fbd80ae1593274725e9e6b104eff2b8622dc39bbbc  givn/changes/ise-default-rebuild-enforcement/specs/rebuild-in-working-tree/clean-replaceable-source.feature
```

`givn check review` reuses the receipt across the documentation-only
revisions after `40fdc0d8`:

```text
change verification receipt reused across documentation-only revision
ef1d2566cc5559fa6247b5efeeed973c96d082ca
(tested at 40fdc0d8c2f998c3518677977151a3a81030b312, 131 scenario(s))
scenario commits passed (93 scenario(s))
```

`git diff 40fdc0d8..HEAD` changes only the verification receipt, the two
result files, and the four terminal transcripts. No source, test, spec,
design, or configuration content changed after the tested revision.
`documentation-only reuse` is legitimate; it does not hide stale evidence.
The receipt's 127 regular scenarios include the six new correlation/scope/
target scenarios added by the correction.

## Implementation evidence check

**Step definition scan.** 0 new empty or no-op step bodies were introduced
across the changed regular and E2E step/support files. The three empty
functions in `tests/steps/workflow_enforcement_steps.rs`
(`human_review_confirms`, `no_separate_revision`,
`no_semantic_classifier`) are pre-existing narrative no-ops; the diff does not
change them. The `unimplemented!()`/`todo!()` matches in
`tests/steps/serve_extended_rules_steps.rs` are test-mirror strings, not step
bodies.

**Commit cross-check.** All 93 checked scenarios resolve to a revision with
production or regression-test content:

| Batch | Commit | Evidence |
|---|---|---|
| enforcement-design-and-lock; enforcement-gates; config-activation | `110c5df0874a09bfc34ed495084119384943edfe` | enforcement module, check/ISE call sites, history recording, regular steps |
| evidence-recording | `5584d35e5e87e9957b7805d778c3636af8af9dc9` | check base-revision error and evidence scenarios |
| archive-gate | `68dcc5d3a3dd5a0f91cf09bbdd8a92920a0ad610` | archive review gate and use-case rule |
| enforcement-review-evidence | `8bc7f722f9a5e22f642000b1e4b17029c20e660e` | review gate, evidence reader, token, evidence scenarios |
| instruction-serving; design-guidance; instruction-integrity | `9bfdd667b05ac7b60574bac58f2c44fde55b3750` | instruction renderer, E2E implement steps, documentation, served-guidance scenarios |
| design-guidance (E2E binding) | `d475c1b3ce1dc01fe089d58f575910b475ee589f` | E2E design step bindings and create-change inventory |
| correction: command correlation, session scope, check targets | `fb9749259ab3f47073ff1adeecba6950aaf2730c` | `src/ise/enforcement.rs`, `src/history.rs`, `src/cli/ise.rs`, specs, steps, design, docs |

**Promised components.** Both Component interfaces exist and consumers use
their declared surfaces:

| Component (design.md) | Exists? | Path |
|---|---|---|
| `IseRebuildEnforcement` | yes | `src/ise/enforcement.rs` (`opt_in`, `require_design_gate`, `require_review_gate`, evidence reader, token, skip confirmation, fresh-context proof, invocation correlation, latest-clean targets) |
| `ConfiguredIseGuidance` | yes | `src/cli/instructions.rs` (`with_configured_guidance`, `configured_guidance_section`, `GUIDANCE_INSTRUCTION_IDS`) |

**Strict-mode proof.** Present in `tasks.md` Setup: the undefined-step probe
exited 100 with `Step doesn't match any function`; the probe was outside the
repository, and the baseline remained green.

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
| `./run-tests.sh --non-e2e` | `./run-tests.sh --e2e` | 127/127 passed | 4/4 passed | yes |

`./run-tests.sh --non-e2e` uses `not @e2e and not @givn.removed`;
`./run-tests.sh --e2e` runs the standalone `e2e/` package, which filters
`@e2e` and `not @givn.removed` through `e2e/tests/e2e_runner.rs`. Both receive
the same `GIVN_FEATURES` path from the caller. The receipt records both
test-level inputs with the same `features_digest` and `content_digest`.

**Duplicate implementation check.** `./run-tests.sh --e2e` invokes
`e2e/tests/e2e_runner.rs` and `e2e/tests/steps/`. No parallel `@e2e`
implementation of these capabilities was found; the working tree was clean
before this review artifact. The E2E package links no product crate and drives
the built binary.

**Local environment.** This is a CLI product. The instruction and check
commands run from the repository without a server, database, container, or
digital twin.

## Design conformance and F1–F3 closure

The correction was reviewed in this same independent context against the
actual code, specifications, and real CLI runs.

### F1 — command and targeted step correlation

`src/history.rs` now mints a process-local `invocation` on the first targeted
`record_evidence` write and writes the same value into the command entry at
process finish. `src/ise/enforcement.rs:has_command` requires a Givn-source,
change-scoped, successful `command` entry with:

- the same `invocation`;
- an id greater than the targeted step id;
- a label beginning `ise clean` or `ise check --since`;
- no `--dry-run` label for a clean.

The design (`D5`, `Evidence reader`) and the durable use-case text state the
same contract. The real-interface scenario
`Clean and check runs are recorded as change evidence` passed 9/9 steps,
including `the change event log pairs each targeted entry with its command
entry`. The negative scenario
`Check review refuses targeted evidence without a matching command` passed
7/7 steps and failed with a command-evidence refusal. The command label is
checked for its real prefix only; structured target matching still comes from
the step data, not the label.

### F2 — change-scoped intake session or subagent

`src/ise/enforcement.rs:require_fresh_context` now filters every candidate by
`Scope::Change { id }`. A session matches `entry.session` or `data.title`; a
subagent matches its name or `data.subagent`. The intake mapping records
`data.title` for a real session and the subagent identity in its entry.
The design (`Rebuild execution proof`), `docs/ise.md`, the use cases, and
arc42 06/08 were clarified to say that a name-only session or a same-named
entry from another change does not match.

Fresh evidence:

- `Check review accepts a fresh-context rebuild with a matching session
  record` (real `givn history ingest`) passed 9/9.
- `Check review accepts a fresh-context rebuild with a matching subagent
  record` (real `givn history ingest`) passed 9/9.
- `Check review refuses a session record from another change` passed 10/10.
- `Check review refuses a subagent record from another change` passed 10/10.
- `Check review refuses a name-only session record` passed 10/10.

### F3 — check targets match the latest clean

`src/cli/ise.rs:record_check_evidence` reads the latest successful clean for
the same instance and base revision through `latest_clean_targets` and stores
those declared targets in the check entry. `require_evidence` requires the
check targets to equal the latest clean's targets. No CLI option was added.

Fresh evidence:

- `Clean and check runs are recorded as change evidence` includes
  `the change event log binds the check evidence to the clean declared
  targets` and passed 9/9.
- `Check review refuses check evidence with different declared targets`
  passed 7/7.
- `Check review refuses check evidence with empty declared targets against a
  non-empty clean` passed 7/7.
- `Check review accepts a whole-system clean for a component rebuild` passed
  7/7; the whole-system clean is accepted because the removed paths cover
  every declared design path.

### Remaining design match

| Design decision | design.md says | Actually built | Matches? |
|---|---|---|---|
| D1/D2/D7 skip and instance token | Exact reviewed confirmation; token binds entries | Yes | yes |
| D3/D8 additional opt-in | Project off/lock false returns before Ise read; false/absent/missing/invalid inactive; old lock behavior unchanged | Yes | yes |
| D4 `implement` id | Change-first, lock-aware, inactive unknown-id path | Yes | yes |
| D5/D9/D10/F1/F3 evidence | Command plus targeted step, same invocation, latest clean, per-target removed paths, check targets equal clean | Yes | yes |
| D11 recording off | No command, targeted step, or token; gate refuses | Yes | yes |
| D12 active-only prose | Static assets unchanged; active replacements only | Yes | yes |
| Fresh-context proof | Change-scoped session title or subagent name; name-only/other-change refused | Yes | yes |

**Opt-in baseline.** The new invocation/target fields are written only through
the active opt-in targeted path. The targeted baseline runs passed:

| Scenario group | Result |
|---|---|
| `An ise-off project ignores a leftover configuration` | 4/4 |
| `An inactive default rebuild setting leaves check design unchanged` | 9/9 |
| `The new gate follows the additional opt-in while old locked functions keep their baseline` | 2/2 |
| `The implement instruction is unavailable when opt-in is inactive` | 6/6 |
| `An active-addon inactive-opt-in clean records only the command entry` | 3/3 |
| `An ise-off clean refuses without recording evidence` | 4/4 |

The project-off/lock-true, project-on/lock-false, default false/absent, invalid
and missing configurations keep their previous output, IDs, exit codes, and
history. No new runtime behavior appears without the additional opt-in.

## Use-case and Persona conformance

The correction preserves the goals, primary actors, capabilities, and typed
relationships of the owning use cases. The new rules remain inside
`create-change`, `obtain-effective-guidance`, `verify-change`,
`archive-change`, `configure-ise`, and `rebuild-in-working-tree`. The durable
use-case texts now state the command correlation, change-scoped session
reference, and check-target equality. The three confirmed Personas remain
review lenses: `developer--primary-user`, `agent--technical-role`, and
`givn-maintainer--owner`; none is invented or promoted.

PERSONAS: developer--primary-user

## Interaction coverage

The design's matrix has one row per inventory entry and no extra rows. The
correction adds regular variants of the existing review action; it does not add
a normalized E2E action. The changed actions map as follows:

| Inventory entry | @e2e scenario | Driving mechanism | Match |
|---|---|---|---|
| create-change / read the design guidance for a rebuilding change | The design guidance requires one Ise rebuild decision for a rebuilding change | compiled `givn`; `givn instructions design --change <id>` | yes |
| create-change / request canonical E2E guidance | Canonical E2E policy is emitted by specs instructions | compiled `givn`; `givn instructions specs --change <id>` | yes |
| create-change / synchronize and inspect generated E2E guidance | Generated guidance points to the canonical E2E policy | compiled `givn`; `givn skills sync` and file read | yes |
| obtain-effective-guidance / request effective instructions by id | An agent receives the extended instruction through the Givn CLI | compiled `givn`; `givn instructions <id>` | yes |
| obtain-effective-guidance / request the implementation-step guidance by its own id | The implement instruction is served as its own id | compiled `givn`; `givn instructions implement --change <id>` | yes |
| verify-change / run the change-scoped checks | Consumer runs check tasks and receives a change verification receipt | compiled `givn`; `givn check tasks --change <id>` | yes |
| verify-change / request bare-check guidance | Consumer invokes bare check and receives explicit non-executing guidance | compiled `givn`; `givn check` | yes |
| verify-change / write a runner result | The result helper writes four counts without a scope | compiled `givn`; `givn test-result` | yes |
| verify-change / run review with use-case schema errors | Consumer runs review and receives every use-case schema problem in one pass | compiled `givn`; `givn check review --change <id>` | yes |
| verify-change / run the design check on an enforced change | Consumer runs check design on an enforced change and is blocked without a decision | compiled `givn`; `givn check design --change <id>` | yes |
| verify-change / run the review check on an enforced rebuild | Consumer runs check review on an enforced rebuild and receives the evidence failure | compiled `givn`; `givn check review --change <id>` | yes |
| archive-change / archive a completed change | Consumer archives a completed change and receives a proven archive | compiled `givn`; `givn archive` | yes |
| archive-change / repair a blocked archive | Consumer repairs a blocked archive and the rerun proves it | compiled `givn`; `givn archive` | yes |
| archive-change / inspect an unproven archive candidate | Consumer inspects an unproven archive candidate | compiled `givn`; `givn status` | yes |
| archive-change / archive after documentation-only review edits | Consumer archives a change after documentation-only review edits and the proof is reused | compiled `givn`; receipt reuse and `givn archive` | yes |
| configure-ise / declare `keep:`, `e2e:`, and `source:` | The declared entries are read by the project-health pass | compiled `givn`; `givn lint`/`givn check` | yes |
| rebuild-in-working-tree / remove the replaceable source | Developer cleans the whole replaceable source from the working tree | compiled `givn`; `givn ise clean` | yes |
| rebuild-in-working-tree / confirm the Specification stayed frozen | Verifier confirms the Specification stayed frozen during the rebuild | compiled `givn`; `givn ise check --since` | yes |
| rebuild-in-working-tree / report a sibling change as outside scope | A component check reports a sibling source change as outside scope | compiled `givn`; `givn ise check --since` | yes |
| inspect-development-history / run a lifecycle command | Consumer runs a lifecycle step and reads its recorded actions | compiled `givn`; command plus history read | yes |
| inspect-development-history / read the development record | Consumer reads the development record as machine-readable output | compiled `givn`; history/JSON read | yes |
| fragments / resolve an instruction and expose the machine contract | An agent requests machine-readable artifact guidance | compiled `givn`; `givn instructions <id> --json` | yes |
| fragments / request normal session-start instructions | Author starts a session with the universal dialog obligation | compiled `givn`; `givn instructions` | yes |

## Visual review

The design declares `Interface: terminal`, with four delta `@e2e` transcripts
under `evidence/visual/`. All four files are present and non-empty:

| @e2e scenario | Evidence file | Present? |
|---|---|---|
| The design guidance requires one Ise rebuild decision for a rebuilding change | `the-design-guidance-requires-one-ise-rebuild-decision-for-a-rebuilding-change/transcript.txt` | yes |
| The implement instruction is served as its own id | `the-implement-instruction-is-served-as-its-own-id/transcript.txt` | yes |
| Consumer runs check design on an enforced change and is blocked without a decision | `consumer-runs-check-design-on-an-enforced-change-and-is-blocked-without-a-decision/transcript.txt` | yes |
| Consumer runs check review on an enforced rebuild and receives the evidence failure | `consumer-runs-check-review-on-an-enforced-rebuild-and-receives-the-evidence-failure/transcript.txt` | yes |

The transcripts show real stdout/stderr and exit codes. The active design and
implement outputs contain the enforced sections; the check outputs name the
missing decision or clean evidence. The developer can act on the refusal, the
agent sees the evidence command, and the maintainer sees the gate's named
refusal. The `argv:` line is abbreviated by the shared transcript step, but
the scenarios drive the full commands; the product output meets the terminal
baseline.

VISUAL-REVIEW: PASS

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| 1 working-tree capability | `docs/arc42/01-introduction-and-goals.md:26` | Yes | Overview, D1 | config/design batches | enforced default and skip/rebuild distinction present | yes |
| 2 TC-55 gate constraints | `docs/arc42/02-architecture-constraints.md:72` | Yes | D3-D11 | enforcement batches | opt-in, targets, evidence, token, command correlation, scoped fresh proof, skip checks | yes |
| 3 context and scope | `docs/arc42/03-context-and-scope.md:34,61-66` | Yes | activation/serving boundary | config/instruction batches | project/lock guards and served sections | yes |
| 4 solution strategy | `docs/arc42/04-solution-strategy.md:46-56` | Yes | D3/D5/D10 | enforcement/evidence batches | gate reads record/evidence; skip confirmation | yes |
| 5 building blocks | `docs/arc42/05-building-block-view.md:34,68` | Yes | Component interfaces | implementation batches | enforcement module and renderer | yes |
| 6 runtime view 6.22 | `docs/arc42/06-runtime-view.md:405-442` | Yes | D5 evidence reader | enforcement-review-evidence | four surfaces; command plus targeted step; same invocation; check targets equal clean; scoped fresh proof | yes |
| 7 deployment view | `docs/arc42/07-deployment-view.md` | No | no packaging change | no deployment task | same binary | yes |
| 8 crosscutting 8.29 | `docs/arc42/08-crosscutting-concepts.md:587-620` | Yes | D5/D7/D10 | evidence batches | targeted entries, invocation, check targets, token, scoped session/subagent, evidence limits | yes |
| 9 ADR-010/ADR-028 | `docs/arc42/09-architecture-decisions.md:17-18`; ADRs | Yes | D3-D11 | implementation/docs batches | current amendments name the enforced member and evidence | yes |
| 10 QC-16 | `docs/arc42/10-quality-requirements.md:49` | Yes | D3/D10 | enforcement batches | four gates name missing decision/target/evidence; latest clean and per-target removal | yes |
| 11 R-178 | `docs/arc42/11-risks-and-technical-debt.md:101` | Yes | D5/D11 | evidence batches | best-effort record, named refusals, correlation and scope limits | yes |
| 12 glossary | `docs/arc42/12-glossary.md`; `docs/glossary.md` | Yes | D1/D2/D7 | docs batches | rebuild decision, execution, skip confirmation, token | yes |

ARC42 CONFORMANCE: CLEAN

The durable chapters, use cases, and served text now describe the same
command/invocation correlation, check-target equality, and change-scoped
session/subagent proof as the implementation. No material architecture
mismatch remains.

## Coverage

Available measured evidence:

- `coverage/non-e2e-cobertura.xml` and `coverage/e2e-cobertura.xml` were
  regenerated on 8 December after the correction (09:51 and 09:52). Both name
  the changed source files and show line coverage; the non-e2e report covers
  `src/ise/enforcement.rs` at 92.9% and `src/cli/ise.rs` at 91.1%.
- Branch instrumentation is absent: both fresh reports carry `0/0` branches
  and `branch-rate 0.0`. That is an unavailable branch measurement, not a 0%
  measurement; the README's generated block correctly says `n/a (0/0)`.
- The merged `coverage/cobertura-coverage.xml` and the README's 85% summary
  are still dated 4 December and predate this change. They are not a current
  merged result and are not used as the review's measurement. The archive
  coverage gate will run the configured measurement and merge against the
  committed candidate and update the README.

Classification from the fresh activity and static inspection:

- **Dead code:** none found. The invocation helper, command correlation,
  latest-clean targets, and evidence branches are exercised by the real CLI
  scenario, the new negatives, and the unit tests.
- **Missing test coverage:** none for the corrected contract. F1, F2, and F3
  each have a real CLI acceptance and a discriminating negative; the
  whole-system and baseline cases are covered.
- **Legitimately hard to test:** none identified. The event log is a fakeable
  boundary, and the fixtures exercise both the real recorder and the real
  intake.

## README impact decision

README-IMPACT: none

The README's Quick Start, Configuration, and Ise addon blurb state no
instruction id, `default_rebuild` rule, refusal text, or evidence-layer detail
that this change falsifies. The durable detail is in `docs/ise.md` and
`docs/reference.md`, which were updated. The archive's coverage gate may
refresh the generated Coverage section; that is generated evidence, not a
public-prose change.

## Overlap dispositions and split-or-keep

`givn lint --change ise-default-rebuild-enforcement` reports 9 files checked,
clean, with [SUBST] advisories only against unrelated permanent visual-review
scenarios. No scenario pair has a competing observable result. The
`givn check review` overlap gate reports `✓ overlap dispositions passed`; no
shape-match row is required. No delta scenario exceeds the long-scenario
threshold; no split-or-keep decision applies.

## Sign-off checklist

- [x] Implementation evidence check clean: 0 new empty step bodies, all 93
  scenario revisions carry production/regression content, both Component
  interfaces exist, and the strict-mode proof is present.
- [x] Scenario execution evidence is recorded per scope in the verification
  receipt; review does not re-run the suite. `non_e2e` 127/127 and `e2e` 4/4,
  zero failed/skipped.
- [x] Every coverage gap is classified under the three buckets; no dead code,
  no missing coverage for the corrected contract, no hard-to-test exception.
- [x] No `@wip` tags remain; the delta spec contains no implementation-layer
  detail.
- [x] Canonical E2E policy read; every normalized action has one `@e2e`
  scenario; the four E2E scenarios have real-interface assertions and the
  configured `./run-tests.sh --e2e` driver.
- [x] The exact `verify.e2e_command` file was read and the tree searched for a
  parallel `@e2e` implementation.
- [x] Design match: the F1–F3 corrections are recorded in `design.md`,
  `docs/ise.md`, the use cases, and arc42 06/08, and the implementation
  matches them.
- [x] Interaction coverage maps every inventory entry to a matrix row, an
  existing `@e2e` scenario, and the promised CLI mechanism.
- [x] The local run command starts the CLI without a server, database,
  container, or digital twin.
- [x] No finding is excused outside the three buckets.

## Result

F1, F2, and F3 are closed with fresh evidence:

- Real `givn ise clean` and `givn ise check --since` runs produce a targeted
  step and a successful command entry with the same process-local invocation,
  a greater command id, the correct label prefix, and the check target set
  copied from the latest clean.
- Real `givn history ingest` sessions and subagents match only when they are
  scoped to the change; name-only and same-named entries from another change
  are refused.
- The check evidence is bound to the latest clean's targets; different and
  empty target sets are refused, and the whole-system clean remains valid when
  every design path has an actual removed path.

The receipt is current for the tested revision, the post-test commits are
documentation/evidence only, the opt-in baseline is unchanged, and the
available coverage evidence is reported without turning the absent branch
instrumentation into a 0% measurement. The review gate passes with this
artifact.

REVIEW: PASS
