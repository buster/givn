# Review: visual-approval
Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Implementation Evidence Check

### 0. `@e2e` tag integrity

The delta contains 62 scenario definitions: 57 active non-`@e2e` scenarios, 4 `@e2e` scenarios, and one `@givn.removed` record (`Archive keeps canonical references frozen for an ISE rebuild`). The three added approval actions and the modified visual diff report scenario keep their `@e2e` tags; no delta changes an `@e2e` scenario to exclude the tag. `givn check review` reports `net delta: 60 added, 1 modified, 1 removed`, `givn lint --change visual-approval` exits 0, and no `@wip` tag remains in the delta.

### 1. Empty or trivial step bodies

0 empty step bodies found across 13 changed step files. Scanned all 13 changed step files (805 function bodies) under `tests/steps/` and `e2e/tests/steps/` for `{}`, whitespace-only, bare `pass`/`return`, `unimplemented!`, and `todo!`. The only empty bodies are three pre-existing, unchanged narrative placeholders in `tests/steps/workflow_enforcement_steps.rs` (`human_review_confirms`, `no_separate_revision`, `no_semantic_classifier`); they are not new or modified by this change.

### 2. Scenario commit evidence

Every checked scenario in `tasks.md` names a reachable commit containing implementation or regression content; shared revisions carry a `Batch:` label. The 11 review-closure scenarios share `02473d18df` under `Batch: review-closure-tests`; the extended invalid-policy outline remains on `9aa15c24` and its added shape examples are covered by `02473d18df`.

| Revision | Batch | Scenarios | Production or regression content | Verdict |
|---|---|---|---|---|
| `9aa15c248f` | approval-policy-and-lock | 6 | `src/config/visual_approval.rs`, `src/config/lock.rs`, `src/config/overlay.rs`, `src/cli/new.rs` (+2 more) | yes |
| `96ca431c98` | visual-diff-report-embeds | 2 | `src/visual/diff.rs`, `tests/steps/visual_diff_report_steps.rs` | yes |
| `7994837b90` | approval-request-and-receipt | 9 | `src/visual/approval.rs`, `src/cli/visual.rs`, `src/main.rs` (+5 more) | yes |
| `aea3542964` | approval-guidance | 3 | `assets/instructions/review.md`, `assets/instructions/design.md`, `assets/templates/review.md`, `assets/config.yaml.tmpl` | yes |
| `273680b098` | review-approval-gate | 12 | `src/visual/review.rs`, `src/visual/approval.rs`, `src/ise/adopt.rs`, `src/visual/rebuild.rs` (+3 more) | yes |
| `bb975a7814` | archive-approval-gate | 6 | `src/cli/archive.rs`, `tests/steps/archive_proof_steps.rs` | yes |
| `4af08b58b5` | rebuild-approval-and-promotion | 8 | `src/visual/archive.rs`, `tests/steps/screen_reference_promotion_steps.rs`, `tests/steps/verify_rebuild_visuals_steps.rs`, `tests/steps/visual_contract_support.rs` | yes |
| `7635b601c1` | e2e-visual-diff-report-embeds | 1 | `e2e/tests/steps/visual_diff_report_e2e_steps.rs` | yes |
| `62dc03b536` | e2e-visual-approval-flow | 3 | `e2e/tests/steps/visual_approval_e2e_steps.rs` | yes |
| `02473d18df` | review-closure-tests | 11 | `src/visual/approval.rs`, `src/visual/review.rs`, `src/config/visual_approval.rs`, `src/visual/diff.rs`, `tests/steps/visual_approval_steps.rs`, delta features (+docs) | yes |

### 3. Declared Components exist and consumers use their interfaces

| Component interface | Implementing Component | Present | Consumers use only the interface |
|---|---|---|---|
| `VisualApprovalPolicy` | `src/config/visual_approval.rs` | yes | `givn new` lock write, `config::overlay` ownership validation, `config::lock` serialization, `VisualReviewGate`; `givn check review` and `givn archive` through the gate |
| `VisualApproval` | `src/visual/approval.rs` | yes | `src/cli/visual.rs`, `VisualReviewGate`; `VisualDiffReport` via `VisualApproval::request` |
| `VisualDiffReport` | `src/visual/diff.rs` | yes | `givn check review` (`write_for_change`), `VisualApproval::request` (`refresh_for_change`) |
| `VisualReviewGate` | `src/visual/review.rs` | yes | `integrity_hook.rs` (`check review`), `src/cli/archive.rs` fresh and resume (`for_archive`) |
| `RebuildVisuals` | `src/visual/rebuild.rs` | yes | `VisualReviewGate`, `ScreenReferencePromotion` |
| `ScreenReferencePromotion` | `src/visual/archive.rs` | yes | `src/cli/archive.rs` fresh and resume |

`src/cli/visual.rs` is a thin CLI adapter; `src/visual/approval.rs` private helpers (digest stream, JSON writes, request id) are internal. No consumer imports an implementation type instead of a declared Component interface. Review closure removed dead `ApprovalChannel::as_str` and the unreachable interface guard in `approval_applies`; no new boundary remains.

### 4. Strict-mode proof

Present in `tasks.md` setup and e2e setup tasks: an undefined regular step and an undefined `@e2e` step each produced `Step doesn't match any function` and a non-zero exit; the probes were removed and the baseline passed. `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs` call `.fail_on_skipped()`.

### 5. `@e2e` Then-step assertions

| @e2e Scenario | Real-interface assertion present? | Driven via real interface | Downgraded? |
|---|---|---|---|
| Consumer requests visual approval and receives a pending request | yes: exit 0, request JSON digest/request id and `pending` status, generated `visual-diff.md` embeds both screenshots | compiled `givn` binary via `GIVN_BIN` / CLI harness | no |
| Consumer approves a pending visual approval and receives a receipt | yes: exit 0, receipt decision `approved`, channel `agent-mediated`, request id and digest match the pending request, timestamp | compiled `givn` binary via `GIVN_BIN` / CLI harness | no |
| Consumer rejects a pending visual approval and receives a rejection receipt | yes: exit 0, receipt decision `rejected`, channel `agent-mediated`, note `layout regressed` | compiled `givn` binary via `GIVN_BIN` / CLI harness | no |
| Consumer reads the generated visual diff report for an affected screen state | yes: exit 0, generated `visual-diff.md` contains canonical and evidence paths and both relative embeds | compiled `givn` binary via `GIVN_BIN` / CLI harness | no |

The delta `@e2e` step definitions in `e2e/tests/steps/visual_approval_e2e_steps.rs` and `e2e/tests/steps/visual_diff_report_e2e_steps.rs` invoke the compiled CLI and assert its output/files; no HTTP client or in-page fetch is used.

### 6. Browser-UI classification

The change's own interface is the CLI and project files; the design declares `Interface: none`. The opposite classification (a rendered page is a Web UI) does not hold because no HTML, CSS, or JavaScript surface is introduced or changed. A browser driver does not apply; the `@e2e` package drives the compiled CLI in temporary project roots.

### 7. E2E test-level check

Canonical E2E policy read from `givn instructions specs --change visual-approval`. The delta inventory has one `@e2e` scenario per normalized distinct action; the `visual-approval` action `request`/`approve`/`reject` are separate actions and the `visual-diff-report` scenario is the modified existing action. Variants and error cases are regular scenarios.

| Capability | Added `@e2e` scenarios | Distinct actions? | Over-produced? |
|---|---|---|---|
| `verify-change` / `visual-approval` | 3 | yes: request, approve, reject | no |
| `verify-change` / `visual-diff-report` | 0 added (1 modified) | existing action keeps one smoke scenario | no |
| `archive-change` / `archive-proof` | 0 added | existing actions only | no |
| `archive-change` / `screen-reference-promotion` | 0 added | existing action only | no |
| `rebuild-in-working-tree` / `verify-rebuild-visuals` | 0 added | existing action only | no |

`verify.command` is `./run-tests.sh --non-e2e` (selects `not @e2e and not @givn.removed`) and `verify.e2e_command` is `./run-tests.sh --e2e` (the standalone `e2e` package selects `@e2e`), read from `givn/commands.yaml`; both receive the same `GIVN_FEATURES` path from `givn check tasks`.

| `verify.command` value | `verify.e2e_command` value | `non_e2e` test-level evidence | `e2e` test-level evidence | Zero failed or skipped? |
|---|---|---|---|---|
| `./run-tests.sh --non-e2e` | `./run-tests.sh --e2e` | receipt at `a1ecf222`: 81 total, 81 passed, 0 failed, 0 skipped | receipt at `a1ecf222`: 4 total, 4 passed, 0 failed, 0 skipped | yes |

### 8. Duplicate-implementation check

`verify.e2e_command` invokes `./run-tests.sh --e2e`, which builds the product and runs `e2e/Cargo.toml` target `e2e_runner` (`e2e/tests/e2e_runner.rs`) loading `e2e/tests/steps/` and the shared feature corpus via `GIVN_FEATURES`; preflight rejects any product-crate edge in `e2e/Cargo.lock`.

| Capability | File(s) `verify.e2e_command` invokes | Other implementation found? (incl. untracked) | Stronger one used instead? |
|---|---|---|---|
| all added and modified CLI `@e2e` actions | `e2e/tests/e2e_runner.rs` and `e2e/tests/steps/visual_approval_e2e_steps.rs`, `e2e/tests/steps/visual_diff_report_e2e_steps.rs`, `e2e/tests/steps/visual_contract_support.rs` | No second `@e2e` implementation; `tests/steps/` is the component-level driver for the same CLI binary; untracked files are only change verification results | no |

### 9. Interaction coverage verification

The owning use-case documents (`verify-change`, `archive-change`, `rebuild-in-working-tree`) contain 33 inventory entries; `design.md` has one matrix row per entry with no extras, and each row's title resolves to an `@e2e` scenario. The actual driving mechanism in the e2e step definitions is the compiled CLI through the `e2e` harness/`GIVN_BIN`; every row matches.

| Inventory entry | Matrix row exists? | @e2e scenario exists? | Promised driving mechanism | Actual driving mechanism | Match? |
|---|---|---|---|---|---|
| verify-change / visual-approval: request visual approval for a visual change | yes | Consumer requests visual approval and receives a pending request | Run `givn visual request --change visual-change` in a declared web fixture; assert exit 0, request JSON fields, and `visual-diff.md` embeds. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / visual-approval: approve a pending visual approval request | yes | Consumer approves a pending visual approval and receives a receipt | Run `givn visual approve --change visual-change` against a pending request; assert exit 0 and receipt fields. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / visual-approval: reject a pending visual approval request | yes | Consumer rejects a pending visual approval and receives a rejection receipt | Run `givn visual reject --change visual-change --note ...`; assert exit 0 and rejected receipt fields. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / visual-diff-report: read the generated visual diff report for an affected screen state | yes | Consumer reads the generated visual diff report for an affected screen state | Run `givn check review --change diff-change`; read `visual-diff.md` and assert status, paths, and relative embeds. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / validate-artifact-ids: check an unknown artifact | yes | Consumer invokes givn check with an unknown artifact and gets a helpful error | Run `givn check <unknown>` and read stderr. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / visual-review-gate: run the review check on a visual change | yes | A visual change with complete evidence passes review | Run `givn check review --change <id>` against a fixture with valid evidence and assert exit status and stderr. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / visual-review-gate: read the visual review guidance | yes | Review guidance requires the visual verdict and persona lenses | Run `givn instructions review --change visual-ui-review` and read stdout. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / spec-overlap-gates: detect a duplicate title | yes | A duplicate title across two permanent spec files is a hard error | Run `givn lint` in a fixture with duplicate titles and assert exit 3. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / spec-overlap-gates: inspect duplicate JSON | yes | The json output reports duplicate-title findings machine-readably | Run `givn lint --json` and parse stdout. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / resolve-change-directories: run integrity in a change | yes | Consumer runs the integrity check on a change inside givn/changes and the correct directory is detected | Run `givn check review --change <id>` inside `givn/changes/`. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / resolve-change-directories: reject placeholder commit evidence | yes | Integrity check detects a placeholder COMMIT hash in tasks.md and fails | Run `givn check review --change <id>` with a placeholder and assert failure. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / check-specification-health: lint the specification corpus | yes | All clean .feature files report a clean summary on stdout | Run `givn lint` and read stdout and stderr. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / givn-workflow-enforcement: run the change-scoped checks | yes | Consumer runs check tasks and receives a change verification receipt | Run `givn check tasks --change <id>` and read the receipt. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / givn-workflow-enforcement: run the design check on an enforced change | yes | Consumer runs check design on an enforced change and is blocked without a decision | Run `givn check design --change <id>` and read exit status and stderr. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / givn-workflow-enforcement: run the review check on an enforced rebuild | yes | Consumer runs check review on an enforced rebuild and receives the evidence failure | Run `givn check review --change <id>` and read exit status and stderr. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / givn-workflow-enforcement: request bare-check guidance without execution | yes | Consumer invokes bare check and receives explicit non-executing guidance | Run `givn check` and read stdout. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / givn-workflow-enforcement: write a runner result | yes | The result helper writes four counts without a scope | Run `givn test-result` and read the result file. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| verify-change / givn-workflow-enforcement: run the review check on a change with use-case schema errors | yes | Consumer runs review and receives every use-case schema problem in one pass | Run `givn check review --change <id>` and read stderr. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| archive-change / archive-proof: archive a completed change | yes | Consumer archives a completed change and receives a proven archive | Run `givn archive --change <id>` and read stdout/stderr. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| archive-change / archive-proof: repair a blocked archive | yes | Consumer repairs a blocked archive and the rerun proves it | Repair the fixture and rerun `givn archive`. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| archive-change / archive-proof: inspect an unproven archive candidate | yes | Consumer inspects an unproven archive candidate | Run `givn status --change <id>` and read archive state. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| archive-change / archive-proof: archive a change after documentation-only review edits | yes | Consumer archives a change after documentation-only review edits and the proof is reused | Run `givn archive` after a doc-only edit and read the receipt. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| archive-change / grouped-merge-for-new-capabilities: archive a new capability | yes | Consumer archives a new capability and the merged spec lands in its declared use case | Run `givn archive` and read the permanent spec. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| archive-change / preserve-scenario-docstrings: archive a modified scenario | yes | Consumer archives a modified scenario and the permanent spec keeps the docstring | Run `givn archive` and read the permanent feature. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| archive-change / extract-coverage-gate: archive with coverage | yes | Consumer archives a change with coverage enabled and the coverage summary appears in README | Run `givn archive` and read README. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| archive-change / enforce-post-merge-e2e-gate: archive an E2E delta | yes | Consumer archives a delta that adds e2e scenarios and is blocked without a configured runner | Run `givn archive` without a configured e2e runner and read stderr. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| archive-change / require-merged-step-definitions: archive a change whose delta step definitions are already in the permanent test tree | yes | Consumer archives a change whose delta step definitions are already in the permanent test tree | Run `givn archive` and read exit status. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| archive-change / require-durable-retained-paths: archive a change whose declared retained paths survive the move | yes | Consumer archives a change whose declared retained paths survive the move | Run `givn archive` and read exit status. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| archive-change / screen-reference-promotion: archive a visual change and promote the approved references | yes | Consumer archives a visual change and the approved references are promoted | Run `givn archive --change visual-ready`; assert exit 0, canonical bytes equal evidence, archived evidence retained. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| rebuild-in-working-tree / clean-replaceable-source: remove the replaceable source | yes | Developer cleans the whole replaceable source from the working tree | Run `givn ise clean` and read the working tree and report. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| rebuild-in-working-tree / check-frozen-specification: confirm that the Specification and the End-to-end tests stayed unchanged | yes | Verifier confirms the Specification stayed frozen during the rebuild | Run `givn ise check --since HEAD~1` and read the report. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| rebuild-in-working-tree / check-frozen-specification: report a sibling source change as outside a component's rebuild scope | yes | A component check reports a sibling source change as outside scope | Run `givn ise check --since <base> src/component` and read the report. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |
| rebuild-in-working-tree / verify-rebuild-visuals: rebuild a declared screen and re-record every canonical reference | yes | Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared | Run `givn check review --change visual-rebuild`; assert exit 0 and `visual-diff.md` lists every canonical reference. | CLI: compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; assertions on exit status, stderr/stdout, generated files, or JSON | yes |

### 10. Design.md conformance check

| Decision or area | design.md says | Actually built | Matches? | Adjustment recorded? |
|---|---|---|---|---|
| Policy and lock | top-level scalar `visual-approval` (`required`/`optional`, absent `optional`), invalid refused by name, `ise.yaml` refuses the key, lock freeze with missing field `optional`, no drift check | `src/config/visual_approval.rs`, `src/config/overlay.rs`, `src/config/lock.rs`, `src/cli/new.rs`; policy scenarios | yes | n/a |
| Request, receipt, digest | version 1 SHA-256 over `visual-diff.md`, `design-system.md`, sorted `screens/**/*.md`; JSON schemas; request id; atomic writes; request/receipt staleness; `givn visual request/approve/reject` | `src/visual/approval.rs`, `src/cli/visual.rs`, `src/main.rs`; request/receipt/digest scenarios | yes | review-closure validation scenarios added |
| Gate dispatch | declared web/tui contract, frozen required policy, discarded ISE rebuild exemption only under effective `ise`, review fresh/resume/archive same gate | `src/visual/review.rs`, `src/integrity_hook.rs`, `src/cli/archive.rs`; gate and archive scenarios | yes | n/a |
| Diff report embeds | four-column `Status / Canonical / Before / After`, relative links, deterministic order, new/removed one-sided embeds | `src/visual/diff.rs`; report scenarios and unit test | yes | n/a |
| Rebuild promotion | comparison keeps canonical frozen and requires `Rebuild finding`; archive promotes adopted rebuild evidence; discarded leaves canonical unchanged | `src/visual/archive.rs`, `src/visual/rebuild.rs`, `src/ise/adopt.rs`; archive/rebuild scenarios | yes | n/a |
| Guidance and documentation | review/design instructions, template, config template, reference, glossary, arc42 chapters and ADR amendments | `assets/**`, `docs/reference.md`, `docs/glossary.md`, `docs/internals-glossary.md`, `docs/domain-model.md`, `docs/arc42/**` | yes | README Configuration updated for user-visible command and policy |
| Framework and layout | existing Rust crates, cucumber/nextest, standalone `e2e` package, `src/**`/`tests/**`/`e2e/**` roots | `Cargo.toml` unchanged; new modules under existing roots | yes | `design.md` Step Phrase Bindings moved out of `Step Definitions` and closure phrases recorded |

Review closure changed no command, file layout, framework choice, or Component interface; `design-review.md` remains the signed plan. The only design-document adjustment is the step-binding table placement and accurate locations recorded in `design.md`.

### Findings found and fixed during review closure

- Fixed the preflight integrity failure in `design.md`: moved the phrase-binding table from `## Step Definitions` to `## Step Phrase Bindings` so promised-files parsing reads only the capability file table; corrected phrase locations and added review-closure step phrases.
- Deleted dead code and an unreachable guard: `ApprovalChannel::as_str`, the unreachable `interfaces.has_visual_interface()` guard in `approval_applies`, and unreachable scalar render arms replaced with explicit YAML `Value` arms.
- Added 11 delta scenarios (plus extended invalid-policy outline examples) covering request/receipt field validation, malformed and unreadable request/receipt files, missing digest inputs, no-diff and non-visual request refusals, absent configuration freezing `optional`, refused policy leaving no scaffold, and the non-visual contract interface gate exemption.
- Added unit tests for policy parser missing-configuration, duplicate-key fallback, non-mapping, tagged/shape refusals and missing-evidence diff rendering.
- Updated `README.md` Configuration for the `visual-approval` policy key and `givn visual request|approve|reject --change <id>` command.
- Recorded the `review-closure-tests` batch commit in `tasks.md` and refreshed the change verification receipt at `a1ecf222`.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | `verify-change`, `archive-change`, and `rebuild-in-working-tree` delta use-case documents preserve their goals, triggers, rules, guarantees, and interaction inventories; the 62 delta scenario definitions exercise the approval policy, request/receipt, review/archive gates, rebuild promotion, and preserved legacy/none/cli paths | yes |
| Capability ownership and typed relationships preserved | `visual-approval` is NEW in `verify-change`; `visual-review-gate` and `visual-diff-report` remain owned there; `archive-proof` and `screen-reference-promotion` remain in `archive-change`; `verify-rebuild-visuals` remains in `rebuild-in-working-tree`; no typed edge changed | yes |
| Confirmed Persona-relevant outcomes preserved | `developer--primary-user`, `agent--technical-role`, and `givn-maintainer--owner` remain review lenses; no Persona invented or promoted | yes |
| Actors remain distinct from Persona biographies | Gherkin names Developer/Agent roles; Persona files remain stakeholder context | yes |
| Use-case scope rejection criteria | No goal conjunction, missing primary actor, placement failure, observing-goal mutation, unreferenced extension, inconsistent precondition, mechanism vocabulary, channel-shaped capability, oversized leaf, or relationship misuse is present in the three delta use-case documents | yes |
| Migration ledger and coverage evidence, if applicable | This is not an adopted rebuild or migration; no rebuild axes or migration ledger apply. Coverage evidence and gap classifications are recorded below | n/a |

`Interface: none` exempts this change from the `PERSONAS:` gate; no artificial `PERSONAS:` line is recorded. Persona review for the three confirmed Personas:

| Confirmed Persona | Goal | Finding | Persona review |
|---|---|---|---|
| `developer--primary-user` | Set the approval policy, see the embedded visual diff, record or receive the human decision, and archive a visual change or adopted rebuild | No unresolved finding; commands, policy refusal text, embedded report, and receipt fields support the goal | Reviewed; satisfied |
| `agent--technical-role` | Follow served guidance, show `visual-diff.md` and ask the human in the harness or ACP client, and record the answer without self-approving | No unresolved finding; guidance serves the harness-neutral commands, digest/staleness rules, and no-receipt optional rule; ISE rebuild guidance is conditional | Reviewed; satisfied |
| `givn-maintainer--owner` | Maintain the policy reader, lock field, versioned digest, core/ISE separation, and adopted-rebuild promotion | No unresolved finding; dead code removed, validation branches covered, and core/ISE separation is explicit | Reviewed; satisfied |

## Deferred mandatory checks

None. No mandatory check was deferred and no operator decision is required.

## Visual Review

N/A: the change's design declares `Interface: none`, introduces no browser-rendered or terminal-rendered screen, and changes CLI output, files, and served guidance. The opposite classification (a rendered page is a Web UI) does not hold because no HTML, CSS, or JavaScript surface changes. No screenshot or transcript evidence applies.

VISUAL-REVIEW: NOT APPLICABLE

## Retirements

N/A: this change records one `@givn.removed` scenario behavior and retires no capability.

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| Visual interface contract capability row | `docs/arc42/01-introduction-and-goals.md` | Yes: capability row extended | Decisions D1-D5, Overview | all approval batches | chapter row; `src/visual/approval.rs`, `src/config/visual_approval.rs` | yes |
| TC-57 rebuild promotion and TC-58 approval policy | `docs/arc42/02-architecture-constraints.md` | Yes: TC-57 updated and TC-58 added | Decisions D1-D5, Data Model | policy/request/review/archive/rebuild batches | policy, gate, diff, promotion implementation | yes |
| Approval in scope, migration still out | `docs/arc42/03-context-and-scope.md` | Yes: scope bullet updated and approval removed from out-of-scope | Decisions D1-D5 | all approval batches | scope text; feature/task coverage | yes |
| Strategy: harness-neutral digest-bound approval and adopted-rebuild promotion | `docs/arc42/04-solution-strategy.md` | Yes: row and paragraph updated | Decisions D1-D5, Overview | all approval batches | shared Components behind CLI and gates | yes |
| Building blocks `config::visual_approval`, `cli::visual`, `visual::approval` | `docs/arc42/05-building-block-view.md` | Yes: diagram and module table updated | Architecture Impact, Component table | policy/request/review batches | module files and `src/visual/mod.rs` | yes |
| Runtime flow 6.23, command table, rebuild paragraph | `docs/arc42/06-runtime-view.md` | Yes: 6.23 flow, command table, rebuild paragraph updated | Command behavior, Gate dispatch, Rebuild promotion | request/review/archive/rebuild batches | CLI and gate code; scenarios | yes |
| Deployment footprint config writer and approval files | `docs/arc42/07-deployment-view.md` | Yes: config writer row and approval file row updated | Data Model Changes, Command behavior | policy/request batches | `src/cli/new.rs`, `verification/visual-approval-*.json` paths | yes |
| Crosscutting 8.2, 8.11a, 8.17 | `docs/arc42/08-crosscutting-concepts.md` | Yes: all three sections updated | Data Model, Command Ownership, Gate dispatch | all approval batches | policy/lock/digest/gate/promotion code and specs | yes |
| ADR-010 and ADR-028 amendments | `docs/arc42/09-architecture-decisions.md`; ADR files | Yes: current-amendment rows and both ADR amendments present | Decisions D1-D5 | policy/docs batches | `ADR-010-manifest-overlay.md`, `ADR-028-hooks-and-mandatory-checks.md` | yes |
| QC-18 approval gate and digest | `docs/arc42/10-quality-requirements.md` | Yes: QC-18 added | Decisions D2, D5 | review/archive batches | gate/CLI refusal scenarios and commands | yes |
| R-179, R-180, R-181 limits | `docs/arc42/11-risks-and-technical-debt.md` | Yes: risk rows added | Risks and Limits | request/review/archive batches | stated agent-mediated, digest-v1, interrupted-promotion limits | yes |
| Chapter 12 links updated glossary | `docs/arc42/12-glossary.md`; `docs/glossary.md` | Yes: glossary terms updated and chapter 12 remains the link | Ubiquitous language, Data Model | documentation batch | glossary entries; chapter 12 link | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no missing row and no unreasoned No.
- [x] Every chapter marked affected was opened once and checked for current, decision-specific content rather than placeholders or stale text.
- [x] Every Arc42 fact or architecture decision relevant to this change is represented in `design.md` and mapped to one or more tasks in `tasks.md`.
- [x] The completed implementation follows those facts and decisions; evidence names the built file, command, test, or observable result.
- [x] Every qualified ADR candidate has its recorded route in `arc42.md`; ADR-010 and ADR-028 amendments are present in chapter 09 and the ADR files; no non-qualifying new ADR was created.
- [x] Actionable unresolved downsides are reflected in chapter 11 (R-179, R-180, R-181).
- [x] The repository already establishes all twelve chapters; this change verifies its affected chapters.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` is the authority and holds `Visual approval policy`, `Visual approval request`, `Visual approval receipt`, `Visual diff report`, and `Config lock`; `docs/internals-glossary.md` holds the technical digest, request, receipt, and approval-channel terms. Specs, design, code symbols, instructions, and documentation use those exact terms consistently. The anti-term `approval hash` is not used, and standalone `capture` remains absent from the changed guidance and specs. The stale historical ideation records remain historical inputs; the operative vocabulary is the glossary.

Structural impact: `docs/domain-model.md` updates the Change aggregate (visual approval request and receipt), the Project configuration aggregate (Visual approval policy), and the Change -> Project configuration relationship row; the existing Mermaid diagram already carries the `change -->|freezes declaration in| configuration` edge, so the rendered structure and relationship table remain aligned. No new aggregate or bounded context was invented.

## Coverage

**Coverage result:** `./measure-coverage.sh` could not execute in this environment because `cargo-llvm-cov` is not installed; this is a measurement gap, not absent coverage. Static inspection plus an ad-hoc `rustc -Cinstrument-coverage` delta run showed the added CLI-reachable validation branches covered by the review-closure scenarios; the remaining uncovered regions in new code are defensive filesystem I/O (atomic write/rename errors, unreadable screen markdown and directory scans, absent design fallback), duplicate-key parser fallback (unit-tested; the manifest reader refuses duplicate config earlier), absent-lock legacy fallback (unit-tested), and a defensive missing-evidence render fallback (unit-tested). Branch instrumentation is unavailable under the pinned stable Rust 1.97.1 (`-Z coverage-options=branch` is rejected), so no branch report exists; no instrumentation was removed. The archive coverage gate re-measures the committed candidate and its Cobertura report is authoritative.

## Coverage gap classification

| Location | Lines or region | Classification | Action taken |
|---|---|---|---|
| `src/visual/approval.rs` `ApprovalChannel::as_str` | dead method | Dead code (bucket 1) | Deleted |
| `src/visual/review.rs` `approval_applies` interface guard | unreachable guard after declared dispatch | Dead code (bucket 1) | Deleted |
| `src/config/visual_approval.rs` `render_scalar` dead arms | unreachable YAML variants | Dead code (bucket 1) | Replaced with explicit `Value` match arms |
| `src/visual/approval.rs` request/receipt field validation, malformed/unreadable files, missing digest inputs, no-diff request | previously uncovered external-input branches | Missing test coverage (bucket 2) | Added delta scenarios covering each field, malformed/unreadable request and receipt, missing `visual-diff.md` and `design-system.md`, no-diff request, and non-visual request refusals |
| `src/visual/review.rs` non-visual contract interface branch | gate dispatch condition | Missing test coverage (bucket 2) | Added scenario refusing a declared web change with `Interface: none` without a Visual approval receipt finding |
| `src/config/visual_approval.rs` invalid policy shapes | mapping, boolean, numeric, tagged refusals | Missing test coverage (bucket 2) | Extended Scenario Outline and unit tests covering all shape refusals and the missing-config/non-mapping/duplicate paths |
| `src/visual/diff.rs` missing-evidence render fallback | defensive `(none)` branch | Missing test coverage (bucket 2) | Added unit case rendering a changed entry with no evidence |
| `src/visual/approval.rs` atomic write/rename failures, screen markdown and directory read errors, absent design fallback | I/O error propagation and absent-file fallback | Legitimately hard to test (bucket 3) | Concrete justification: requires an injected filesystem/permission failure or a race with no available fake filesystem boundary; observable validation paths are covered by scenarios and the no-diff refusal is pinned |
| `src/config/visual_approval.rs` duplicate-key fallback, non-mapping document, absent-lock fallback | defensive parser/lock fallbacks | Legitimately hard to test (bucket 3) | Concrete justification: the strict manifest reader refuses duplicate/non-mapping config before the policy reader on normal CLI paths, and pre-lock changes predate the lock; unit tests cover these component paths |
| Pre-existing unchanged regions in modified `review.rs`, `archive.rs`, `rebuild.rs`, `overlay.rs`, `lock.rs`, `new.rs`, `main.rs`, and CLI archive | baseline branches outside this change's added lines | Legitimately hard to test (bucket 3) | Concrete justification: not introduced by this change; covered by the permanent corpus or the prior archived review's classification; no new behavior is left uncovered |

No dead code or missing test coverage remains in the changed behavior.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "visual-approval",
  "status": "passed",
  "head": "a1ecf222cbfa3ab1a15d7f922988225bc6145be2",
  "features_path": "givn/changes/visual-approval/specs",
  "features_digest": "b02ea411c94055a08b86f1500d849766e15119c89249f64f605a2a04b0217c40",
  "command_digest": "917f6703608df37a10c1669eed1e777a674fb366751a173bb0e097edf9583767",
  "command": "./run-tests.sh --non-e2e",
  "tested_content_digest": "58c9612de7f57679d49e96ecde12f91bd86c4bc3a186960ed5ca864cb719e06c",
  "content_scope": "change-proof/v1",
  "runner_exit": 0,
  "result": {
    "total": 81,
    "passed": 81,
    "failed": 0,
    "skipped": 0
  },
  "test_levels": {
    "e2e": {
      "status": "passed",
      "total": 4,
      "passed": 4,
      "failed": 0,
      "skipped": 0,
      "seconds": 16.90184748
    },
    "non_e2e": {
      "status": "passed",
      "total": 81,
      "passed": 81,
      "failed": 0,
      "skipped": 0,
      "seconds": 97.280223841
    }
  },
  "test_level_evidence": {
    "e2e": {
      "inputs": {
        "revision": "a1ecf222cbfa3ab1a15d7f922988225bc6145be2",
        "features_digest": "b02ea411c94055a08b86f1500d849766e15119c89249f64f605a2a04b0217c40",
        "command_digest": "d81a6a674480a9b649087ff98e5e170dd9d92d8506b870fbb17fc5eff5999398",
        "content_digest": "58c9612de7f57679d49e96ecde12f91bd86c4bc3a186960ed5ca864cb719e06c",
        "test_level": "e2e"
      },
      "result_digest": "9212191dd5ad63e9ed61d015008351810aff2769dfa829f655201eb606e679d0"
    },
    "non_e2e": {
      "inputs": {
        "revision": "a1ecf222cbfa3ab1a15d7f922988225bc6145be2",
        "features_digest": "b02ea411c94055a08b86f1500d849766e15119c89249f64f605a2a04b0217c40",
        "command_digest": "917f6703608df37a10c1669eed1e777a674fb366751a173bb0e097edf9583767",
        "content_digest": "58c9612de7f57679d49e96ecde12f91bd86c4bc3a186960ed5ca864cb719e06c",
        "test_level": "non_e2e"
      },
      "result_digest": "27e9077f788b50c934b4963e91ad1d5ce32d76846ebbf5ce9eafa8ef09c969ef"
    }
  },
  "finished_at_unix": 1797586846
}
```

**Receipt status:** passed

## Overlap dispositions

For every non-contradiction shape-match finding involving this change's delta, one row. Same-capability shape pairs are variants; cross-capability pairs are boundaries. Contradiction-flagged shape findings are excluded from dispositions by ADR-037 (their extracted facts contradict); they are recorded as boundaries in the following subsection.

| Scenario A | Scenario B | Decision |
|---|---|---|
| A TUI visual reference step names the canonical SVG path | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A TUI visual reference step names the canonical SVG path | A declared cli change passes review under a required approval policy | boundary |
| A TUI visual reference step names the canonical SVG path | A declared none project passes review under a required approval policy | boundary |
| A TUI visual reference step names the canonical SVG path | A declared visual change with an approved receipt passes review when required | boundary |
| A TUI visual reference step names the canonical SVG path | A legacy project passes review under a required approval policy | boundary |
| A TUI visual reference step names the canonical SVG path | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A TUI visual reference step names the canonical SVG path | A project without the visual approval policy key requires no approval receipt | boundary |
| A TUI visual reference step names the canonical SVG path | An approved adopted rebuild passes review when approval is required | boundary |
| A TUI visual reference step names the canonical SVG path | An explicit optional approval policy requires no approval receipt | boundary |
| A TUI visual reference step names the canonical SVG path | Archive accepts a declared visual change with a required approved receipt | boundary |
| A TUI visual reference step names the canonical SVG path | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A TUI visual reference step names the canonical SVG path | Non-approved inputs do not invalidate the approval receipt | boundary |
| A TUI visual reference step names the canonical SVG path | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A backend-only declared change cannot request visual approval | A declared non-visual project cannot request visual approval | variant |
| A backend-only declared change cannot request visual approval | A legacy project cannot request visual approval | variant |
| A backend-only declared change cannot request visual approval | A malformed approval receipt refuses review | boundary |
| A backend-only declared change cannot request visual approval | A rejected approval receipt refuses review | boundary |
| A backend-only declared change cannot request visual approval | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A backend-only declared change cannot request visual approval | An approval receipt with an unsupported digest version is refused | boundary |
| A backend-only declared change cannot request visual approval | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A backend-only declared change cannot request visual approval | An unreadable approval receipt refuses review | boundary |
| A backend-only declared change passes review without visual evidence | A backend-only declared change requires no approval receipt under a required policy | variant |
| A backend-only declared change passes review without visual evidence | A declared cli change passes review under a required approval policy | variant |
| A backend-only declared change passes review without visual evidence | A declared none project passes review under a required approval policy | variant |
| A backend-only declared change passes review without visual evidence | A declared visual change with an approved receipt passes review when required | variant |
| A backend-only declared change passes review without visual evidence | A legacy project passes review under a required approval policy | variant |
| A backend-only declared change passes review without visual evidence | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A backend-only declared change passes review without visual evidence | A project without the visual approval policy key requires no approval receipt | variant |
| A backend-only declared change passes review without visual evidence | An approved adopted rebuild passes review when approval is required | boundary |
| A backend-only declared change passes review without visual evidence | An explicit optional approval policy requires no approval receipt | variant |
| A backend-only declared change passes review without visual evidence | Archive accepts a declared visual change with a required approved receipt | boundary |
| A backend-only declared change passes review without visual evidence | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A backend-only declared change passes review without visual evidence | Non-approved inputs do not invalidate the approval receipt | boundary |
| A backend-only declared change passes review without visual evidence | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A backend-only declared change records Visual change none with a reason | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A backend-only declared change records Visual change none with a reason | A declared cli change passes review under a required approval policy | boundary |
| A backend-only declared change records Visual change none with a reason | A declared none project passes review under a required approval policy | boundary |
| A backend-only declared change records Visual change none with a reason | A declared visual change with an approved receipt passes review when required | boundary |
| A backend-only declared change records Visual change none with a reason | A legacy project passes review under a required approval policy | boundary |
| A backend-only declared change records Visual change none with a reason | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A backend-only declared change records Visual change none with a reason | A project without the visual approval policy key requires no approval receipt | boundary |
| A backend-only declared change records Visual change none with a reason | An approved adopted rebuild passes review when approval is required | boundary |
| A backend-only declared change records Visual change none with a reason | An explicit optional approval policy requires no approval receipt | boundary |
| A backend-only declared change records Visual change none with a reason | Archive accepts a declared visual change with a required approved receipt | boundary |
| A backend-only declared change records Visual change none with a reason | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A backend-only declared change records Visual change none with a reason | Non-approved inputs do not invalidate the approval receipt | boundary |
| A backend-only declared change records Visual change none with a reason | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A backend-only declared change requires no approval receipt under a required policy | A declared cli change passes review under a required approval policy | variant |
| A backend-only declared change requires no approval receipt under a required policy | A declared none project passes review under a required approval policy | variant |
| A backend-only declared change requires no approval receipt under a required policy | A legacy project passes review under a required approval policy | variant |
| A change that declares no visual interface is exempt | A backend-only declared change requires no approval receipt under a required policy | variant |
| A change that declares no visual interface is exempt | A declared cli change passes review under a required approval policy | variant |
| A change that declares no visual interface is exempt | A declared none project passes review under a required approval policy | variant |
| A change that declares no visual interface is exempt | A declared visual change with an approved receipt passes review when required | variant |
| A change that declares no visual interface is exempt | A legacy project passes review under a required approval policy | variant |
| A change that declares no visual interface is exempt | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A change that declares no visual interface is exempt | A project without the visual approval policy key requires no approval receipt | variant |
| A change that declares no visual interface is exempt | An approved adopted rebuild passes review when approval is required | boundary |
| A change that declares no visual interface is exempt | An explicit optional approval policy requires no approval receipt | variant |
| A change that declares no visual interface is exempt | Archive accepts a declared visual change with a required approved receipt | boundary |
| A change that declares no visual interface is exempt | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A change that declares no visual interface is exempt | Non-approved inputs do not invalidate the approval receipt | boundary |
| A change that declares no visual interface is exempt | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A change that declares the interface none passes with a reasoned none | A backend-only declared change requires no approval receipt under a required policy | variant |
| A change that declares the interface none passes with a reasoned none | A declared cli change passes review under a required approval policy | variant |
| A change that declares the interface none passes with a reasoned none | A declared none project passes review under a required approval policy | variant |
| A change that declares the interface none passes with a reasoned none | A declared visual change with an approved receipt passes review when required | variant |
| A change that declares the interface none passes with a reasoned none | A legacy project passes review under a required approval policy | variant |
| A change that declares the interface none passes with a reasoned none | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A change that declares the interface none passes with a reasoned none | A project without the visual approval policy key requires no approval receipt | variant |
| A change that declares the interface none passes with a reasoned none | An approved adopted rebuild passes review when approval is required | boundary |
| A change that declares the interface none passes with a reasoned none | An explicit optional approval policy requires no approval receipt | variant |
| A change that declares the interface none passes with a reasoned none | Archive accepts a declared visual change with a required approved receipt | boundary |
| A change that declares the interface none passes with a reasoned none | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A change that declares the interface none passes with a reasoned none | Non-approved inputs do not invalidate the approval receipt | boundary |
| A change that declares the interface none passes with a reasoned none | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A change without a visual contract is exempt from the visual gate | A backend-only declared change requires no approval receipt under a required policy | variant |
| A change without a visual contract is exempt from the visual gate | A declared cli change passes review under a required approval policy | variant |
| A change without a visual contract is exempt from the visual gate | A declared none project passes review under a required approval policy | variant |
| A change without a visual contract is exempt from the visual gate | A declared visual change with an approved receipt passes review when required | variant |
| A change without a visual contract is exempt from the visual gate | A legacy project passes review under a required approval policy | variant |
| A change without a visual contract is exempt from the visual gate | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A change without a visual contract is exempt from the visual gate | A project without the visual approval policy key requires no approval receipt | variant |
| A change without a visual contract is exempt from the visual gate | An approved adopted rebuild passes review when approval is required | boundary |
| A change without a visual contract is exempt from the visual gate | An explicit optional approval policy requires no approval receipt | variant |
| A change without a visual contract is exempt from the visual gate | Archive accepts a declared visual change with a required approved receipt | boundary |
| A change without a visual contract is exempt from the visual gate | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A change without a visual contract is exempt from the visual gate | Non-approved inputs do not invalidate the approval receipt | boundary |
| A change without a visual contract is exempt from the visual gate | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A change without a visual interface passes review with a reasoned none | A backend-only declared change requires no approval receipt under a required policy | variant |
| A change without a visual interface passes review with a reasoned none | A declared cli change passes review under a required approval policy | variant |
| A change without a visual interface passes review with a reasoned none | A declared none project passes review under a required approval policy | variant |
| A change without a visual interface passes review with a reasoned none | A declared visual change with an approved receipt passes review when required | variant |
| A change without a visual interface passes review with a reasoned none | A legacy project passes review under a required approval policy | variant |
| A change without a visual interface passes review with a reasoned none | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A change without a visual interface passes review with a reasoned none | A project without the visual approval policy key requires no approval receipt | variant |
| A change without a visual interface passes review with a reasoned none | An approved adopted rebuild passes review when approval is required | boundary |
| A change without a visual interface passes review with a reasoned none | An explicit optional approval policy requires no approval receipt | variant |
| A change without a visual interface passes review with a reasoned none | Archive accepts a declared visual change with a required approved receipt | boundary |
| A change without a visual interface passes review with a reasoned none | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A change without a visual interface passes review with a reasoned none | Non-approved inputs do not invalidate the approval receipt | boundary |
| A change without a visual interface passes review with a reasoned none | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A cli change recording Visual change none passes review | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A cli change recording Visual change none passes review | A declared cli change passes review under a required approval policy | boundary |
| A cli change recording Visual change none passes review | A declared none project passes review under a required approval policy | boundary |
| A cli change recording Visual change none passes review | A declared visual change with an approved receipt passes review when required | boundary |
| A cli change recording Visual change none passes review | A legacy project passes review under a required approval policy | boundary |
| A cli change recording Visual change none passes review | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A cli change recording Visual change none passes review | A project without the visual approval policy key requires no approval receipt | boundary |
| A cli change recording Visual change none passes review | An approved adopted rebuild passes review when approval is required | boundary |
| A cli change recording Visual change none passes review | An explicit optional approval policy requires no approval receipt | boundary |
| A cli change recording Visual change none passes review | Archive accepts a declared visual change with a required approved receipt | boundary |
| A cli change recording Visual change none passes review | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A cli change recording Visual change none passes review | Non-approved inputs do not invalidate the approval receipt | boundary |
| A cli change recording Visual change none passes review | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A cli change requires a confirmed Persona | A backend-only declared change cannot request visual approval | boundary |
| A cli change requires a confirmed Persona | A declared non-visual project cannot request visual approval | boundary |
| A cli change requires a confirmed Persona | A legacy project cannot request visual approval | boundary |
| A cli change requires a confirmed Persona | A malformed approval receipt refuses review | boundary |
| A cli change requires a confirmed Persona | A mid-change edit cannot disable a required approval policy | boundary |
| A cli change requires a confirmed Persona | A rejected approval receipt refuses review | boundary |
| A cli change requires a confirmed Persona | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A cli change requires a confirmed Persona | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A cli change requires a confirmed Persona | An approval receipt with an unsupported digest version is refused | boundary |
| A cli change requires a confirmed Persona | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A cli change requires a confirmed Persona | An unreadable approval receipt refuses review | boundary |
| A cli change requires a confirmed Persona | The approval policy is core configuration and works without the ISE addon | boundary |
| A cli change requires a confirmed Persona | The visual approval policy is refused in givn/ise.yaml | boundary |
| A cli change still requires the visual verdict | A backend-only declared change cannot request visual approval | boundary |
| A cli change still requires the visual verdict | A declared non-visual project cannot request visual approval | boundary |
| A cli change still requires the visual verdict | A legacy project cannot request visual approval | boundary |
| A cli change still requires the visual verdict | A malformed approval receipt refuses review | boundary |
| A cli change still requires the visual verdict | A mid-change edit cannot disable a required approval policy | boundary |
| A cli change still requires the visual verdict | A rejected approval receipt refuses review | boundary |
| A cli change still requires the visual verdict | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A cli change still requires the visual verdict | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A cli change still requires the visual verdict | An approval receipt with an unsupported digest version is refused | boundary |
| A cli change still requires the visual verdict | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A cli change still requires the visual verdict | An unreadable approval receipt refuses review | boundary |
| A cli change still requires the visual verdict | The approval policy is core configuration and works without the ISE addon | boundary |
| A cli change still requires the visual verdict | The visual approval policy is refused in givn/ise.yaml | boundary |
| A cli change with an invalid contract is refused | A backend-only declared change cannot request visual approval | boundary |
| A cli change with an invalid contract is refused | A declared non-visual project cannot request visual approval | boundary |
| A cli change with an invalid contract is refused | A legacy project cannot request visual approval | boundary |
| A cli change with an invalid contract is refused | A malformed approval receipt refuses review | boundary |
| A cli change with an invalid contract is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A cli change with an invalid contract is refused | A rejected approval receipt refuses review | boundary |
| A cli change with an invalid contract is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A cli change with an invalid contract is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A cli change with an invalid contract is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A cli change with an invalid contract is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A cli change with an invalid contract is refused | An unreadable approval receipt refuses review | boundary |
| A cli change with an invalid contract is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A cli change with an invalid contract is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A cli change without its transcript is refused | A backend-only declared change cannot request visual approval | boundary |
| A cli change without its transcript is refused | A declared non-visual project cannot request visual approval | boundary |
| A cli change without its transcript is refused | A legacy project cannot request visual approval | boundary |
| A cli change without its transcript is refused | A malformed approval receipt refuses review | boundary |
| A cli change without its transcript is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A cli change without its transcript is refused | A rejected approval receipt refuses review | boundary |
| A cli change without its transcript is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A cli change without its transcript is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A cli change without its transcript is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A cli change without its transcript is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A cli change without its transcript is refused | An unreadable approval receipt refuses review | boundary |
| A cli change without its transcript is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A cli change without its transcript is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A cli declaration passes check design with a cli contract | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A cli declaration passes check design with a cli contract | A declared cli change passes review under a required approval policy | boundary |
| A cli declaration passes check design with a cli contract | A declared none project passes review under a required approval policy | boundary |
| A cli declaration passes check design with a cli contract | A declared visual change with an approved receipt passes review when required | boundary |
| A cli declaration passes check design with a cli contract | A legacy project passes review under a required approval policy | boundary |
| A cli declaration passes check design with a cli contract | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A cli declaration passes check design with a cli contract | A project without the visual approval policy key requires no approval receipt | boundary |
| A cli declaration passes check design with a cli contract | An approved adopted rebuild passes review when approval is required | boundary |
| A cli declaration passes check design with a cli contract | An explicit optional approval policy requires no approval receipt | boundary |
| A cli declaration passes check design with a cli contract | Archive accepts a declared visual change with a required approved receipt | boundary |
| A cli declaration passes check design with a cli contract | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A cli declaration passes check design with a cli contract | Non-approved inputs do not invalidate the approval receipt | boundary |
| A cli declaration passes check design with a cli contract | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A cli declaration without a visual contract passes review | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A cli declaration without a visual contract passes review | A declared cli change passes review under a required approval policy | boundary |
| A cli declaration without a visual contract passes review | A declared none project passes review under a required approval policy | boundary |
| A cli declaration without a visual contract passes review | A declared visual change with an approved receipt passes review when required | boundary |
| A cli declaration without a visual contract passes review | A legacy project passes review under a required approval policy | boundary |
| A cli declaration without a visual contract passes review | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A cli declaration without a visual contract passes review | A project without the visual approval policy key requires no approval receipt | boundary |
| A cli declaration without a visual contract passes review | An approved adopted rebuild passes review when approval is required | boundary |
| A cli declaration without a visual contract passes review | An explicit optional approval policy requires no approval receipt | boundary |
| A cli declaration without a visual contract passes review | Archive accepts a declared visual change with a required approved receipt | boundary |
| A cli declaration without a visual contract passes review | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A cli declaration without a visual contract passes review | Non-approved inputs do not invalidate the approval receipt | boundary |
| A cli declaration without a visual contract passes review | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A dead link in a screen description is refused | A backend-only declared change cannot request visual approval | boundary |
| A dead link in a screen description is refused | A declared non-visual project cannot request visual approval | boundary |
| A dead link in a screen description is refused | A legacy project cannot request visual approval | boundary |
| A dead link in a screen description is refused | A malformed approval receipt refuses review | boundary |
| A dead link in a screen description is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A dead link in a screen description is refused | A rejected approval receipt refuses review | boundary |
| A dead link in a screen description is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A dead link in a screen description is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A dead link in a screen description is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A dead link in a screen description is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A dead link in a screen description is refused | An unreadable approval receipt refuses review | boundary |
| A dead link in a screen description is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A dead link in a screen description is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared cli change passes review under a required approval policy | A legacy project passes review under a required approval policy | variant |
| A declared non-visual project cannot request visual approval | A malformed approval receipt refuses review | boundary |
| A declared non-visual project cannot request visual approval | A rejected approval receipt refuses review | boundary |
| A declared non-visual project cannot request visual approval | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared non-visual project cannot request visual approval | An approval receipt with an unsupported digest version is refused | boundary |
| A declared non-visual project cannot request visual approval | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared non-visual project cannot request visual approval | An unreadable approval receipt refuses review | boundary |
| A declared none project passes review under a required approval policy | A declared cli change passes review under a required approval policy | variant |
| A declared none project passes review under a required approval policy | A legacy project passes review under a required approval policy | variant |
| A declared project change still requires the visual verdict | A backend-only declared change cannot request visual approval | boundary |
| A declared project change still requires the visual verdict | A declared non-visual project cannot request visual approval | boundary |
| A declared project change still requires the visual verdict | A legacy project cannot request visual approval | boundary |
| A declared project change still requires the visual verdict | A malformed approval receipt refuses review | variant |
| A declared project change still requires the visual verdict | A mid-change edit cannot disable a required approval policy | boundary |
| A declared project change still requires the visual verdict | A rejected approval receipt refuses review | variant |
| A declared project change still requires the visual verdict | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared project change still requires the visual verdict | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A declared project change still requires the visual verdict | An approval receipt with an unsupported digest version is refused | variant |
| A declared project change still requires the visual verdict | An approval receipt with an unsupported or mismatched field is refused | variant |
| A declared project change still requires the visual verdict | An unreadable approval receipt refuses review | variant |
| A declared project change still requires the visual verdict | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared project change still requires the visual verdict | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared project refuses a legacy Visual Design Contract field | A required approval policy refuses review with only an agent PASS | boundary |
| A declared project refuses the legacy Interface terminal form | A required approval policy refuses review with only an agent PASS | boundary |
| A declared tui change naming a mismatched interface is refused | A required approval policy refuses review with only an agent PASS | boundary |
| A declared visual change omitting the Visual Design Contract fails review | A backend-only declared change cannot request visual approval | boundary |
| A declared visual change omitting the Visual Design Contract fails review | A declared non-visual project cannot request visual approval | boundary |
| A declared visual change omitting the Visual Design Contract fails review | A legacy project cannot request visual approval | boundary |
| A declared visual change omitting the Visual Design Contract fails review | A malformed approval receipt refuses review | variant |
| A declared visual change omitting the Visual Design Contract fails review | A mid-change edit cannot disable a required approval policy | boundary |
| A declared visual change omitting the Visual Design Contract fails review | A rejected approval receipt refuses review | variant |
| A declared visual change omitting the Visual Design Contract fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared visual change omitting the Visual Design Contract fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A declared visual change omitting the Visual Design Contract fails review | An approval receipt with an unsupported digest version is refused | variant |
| A declared visual change omitting the Visual Design Contract fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A declared visual change omitting the Visual Design Contract fails review | An unreadable approval receipt refuses review | variant |
| A declared visual change omitting the Visual Design Contract fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared visual change omitting the Visual Design Contract fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared visual change requires a confirmed Persona | A backend-only declared change cannot request visual approval | boundary |
| A declared visual change requires a confirmed Persona | A declared non-visual project cannot request visual approval | boundary |
| A declared visual change requires a confirmed Persona | A legacy project cannot request visual approval | boundary |
| A declared visual change requires a confirmed Persona | A malformed approval receipt refuses review | variant |
| A declared visual change requires a confirmed Persona | A mid-change edit cannot disable a required approval policy | boundary |
| A declared visual change requires a confirmed Persona | A rejected approval receipt refuses review | variant |
| A declared visual change requires a confirmed Persona | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared visual change requires a confirmed Persona | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A declared visual change requires a confirmed Persona | An approval receipt with an unsupported digest version is refused | variant |
| A declared visual change requires a confirmed Persona | An approval receipt with an unsupported or mismatched field is refused | variant |
| A declared visual change requires a confirmed Persona | An unreadable approval receipt refuses review | variant |
| A declared visual change requires a confirmed Persona | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared visual change requires a confirmed Persona | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared visual change with an approved receipt passes review when required | A backend-only declared change requires no approval receipt under a required policy | variant |
| A declared visual change with an approved receipt passes review when required | A declared cli change passes review under a required approval policy | variant |
| A declared visual change with an approved receipt passes review when required | A declared none project passes review under a required approval policy | variant |
| A declared visual change with an approved receipt passes review when required | A legacy project passes review under a required approval policy | variant |
| A declared visual change with an approved receipt passes review when required | A project without the visual approval policy key requires no approval receipt | variant |
| A declared visual change with an approved receipt passes review when required | An explicit optional approval policy requires no approval receipt | variant |
| A declared visual change with complete screen references passes review | A backend-only declared change requires no approval receipt under a required policy | variant |
| A declared visual change with complete screen references passes review | A declared cli change passes review under a required approval policy | variant |
| A declared visual change with complete screen references passes review | A declared none project passes review under a required approval policy | variant |
| A declared visual change with complete screen references passes review | A declared visual change with an approved receipt passes review when required | variant |
| A declared visual change with complete screen references passes review | A legacy project passes review under a required approval policy | variant |
| A declared visual change with complete screen references passes review | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A declared visual change with complete screen references passes review | A project without the visual approval policy key requires no approval receipt | variant |
| A declared visual change with complete screen references passes review | An approved adopted rebuild passes review when approval is required | boundary |
| A declared visual change with complete screen references passes review | An explicit optional approval policy requires no approval receipt | variant |
| A declared visual change with complete screen references passes review | Archive accepts a declared visual change with a required approved receipt | boundary |
| A declared visual change with complete screen references passes review | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A declared visual change with complete screen references passes review | Non-approved inputs do not invalidate the approval receipt | boundary |
| A declared visual change with complete screen references passes review | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A declared visual change with missing screen reference evidence is refused | A required approval policy refuses review with only an agent PASS | variant |
| A declared visual change without a Screens line is refused | A backend-only declared change cannot request visual approval | boundary |
| A declared visual change without a Screens line is refused | A declared non-visual project cannot request visual approval | boundary |
| A declared visual change without a Screens line is refused | A legacy project cannot request visual approval | boundary |
| A declared visual change without a Screens line is refused | A malformed approval receipt refuses review | boundary |
| A declared visual change without a Screens line is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A declared visual change without a Screens line is refused | A rejected approval receipt refuses review | boundary |
| A declared visual change without a Screens line is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared visual change without a Screens line is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared visual change without a Screens line is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A declared visual change without a Screens line is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared visual change without a Screens line is refused | An unreadable approval receipt refuses review | boundary |
| A declared visual change without a Screens line is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared visual change without a Screens line is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared visual change without a design document fails review | A backend-only declared change cannot request visual approval | boundary |
| A declared visual change without a design document fails review | A declared non-visual project cannot request visual approval | boundary |
| A declared visual change without a design document fails review | A legacy project cannot request visual approval | boundary |
| A declared visual change without a design document fails review | A malformed approval receipt refuses review | variant |
| A declared visual change without a design document fails review | A mid-change edit cannot disable a required approval policy | boundary |
| A declared visual change without a design document fails review | A rejected approval receipt refuses review | variant |
| A declared visual change without a design document fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared visual change without a design document fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A declared visual change without a design document fails review | An approval receipt with an unsupported digest version is refused | variant |
| A declared visual change without a design document fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A declared visual change without a design document fails review | An unreadable approval receipt refuses review | variant |
| A declared visual change without a design document fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared visual change without a design document fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared visual change without an Interface line fails review | A backend-only declared change cannot request visual approval | boundary |
| A declared visual change without an Interface line fails review | A declared non-visual project cannot request visual approval | boundary |
| A declared visual change without an Interface line fails review | A legacy project cannot request visual approval | boundary |
| A declared visual change without an Interface line fails review | A malformed approval receipt refuses review | variant |
| A declared visual change without an Interface line fails review | A mid-change edit cannot disable a required approval policy | boundary |
| A declared visual change without an Interface line fails review | A rejected approval receipt refuses review | variant |
| A declared visual change without an Interface line fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared visual change without an Interface line fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A declared visual change without an Interface line fails review | An approval receipt with an unsupported digest version is refused | variant |
| A declared visual change without an Interface line fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A declared visual change without an Interface line fails review | An unreadable approval receipt refuses review | variant |
| A declared visual change without an Interface line fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared visual change without an Interface line fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared web change declaring Interface none is refused | A backend-only declared change cannot request visual approval | boundary |
| A declared web change declaring Interface none is refused | A declared non-visual project cannot request visual approval | boundary |
| A declared web change declaring Interface none is refused | A legacy project cannot request visual approval | boundary |
| A declared web change declaring Interface none is refused | A malformed approval receipt refuses review | boundary |
| A declared web change declaring Interface none is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A declared web change declaring Interface none is refused | A rejected approval receipt refuses review | boundary |
| A declared web change declaring Interface none is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared web change declaring Interface none is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared web change declaring Interface none is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A declared web change declaring Interface none is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared web change declaring Interface none is refused | An unreadable approval receipt refuses review | boundary |
| A declared web change declaring Interface none is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared web change declaring Interface none is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared web change is accepted while docs/design is retained in keep | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A declared web change is accepted while docs/design is retained in keep | A declared cli change passes review under a required approval policy | boundary |
| A declared web change is accepted while docs/design is retained in keep | A declared none project passes review under a required approval policy | boundary |
| A declared web change is accepted while docs/design is retained in keep | A declared visual change with an approved receipt passes review when required | boundary |
| A declared web change is accepted while docs/design is retained in keep | A legacy project passes review under a required approval policy | boundary |
| A declared web change is accepted while docs/design is retained in keep | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A declared web change is accepted while docs/design is retained in keep | A project without the visual approval policy key requires no approval receipt | boundary |
| A declared web change is accepted while docs/design is retained in keep | An approved adopted rebuild passes review when approval is required | boundary |
| A declared web change is accepted while docs/design is retained in keep | An explicit optional approval policy requires no approval receipt | boundary |
| A declared web change is accepted while docs/design is retained in keep | Archive accepts a declared visual change with a required approved receipt | boundary |
| A declared web change is accepted while docs/design is retained in keep | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A declared web change is accepted while docs/design is retained in keep | Non-approved inputs do not invalidate the approval receipt | boundary |
| A declared web change is accepted while docs/design is retained in keep | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A declared web change is refused while docs/design is not retained in keep | A backend-only declared change cannot request visual approval | boundary |
| A declared web change is refused while docs/design is not retained in keep | A declared non-visual project cannot request visual approval | boundary |
| A declared web change is refused while docs/design is not retained in keep | A legacy project cannot request visual approval | boundary |
| A declared web change is refused while docs/design is not retained in keep | A malformed approval receipt refuses review | boundary |
| A declared web change is refused while docs/design is not retained in keep | A mid-change edit cannot disable a required approval policy | boundary |
| A declared web change is refused while docs/design is not retained in keep | A rejected approval receipt refuses review | boundary |
| A declared web change is refused while docs/design is not retained in keep | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared web change is refused while docs/design is not retained in keep | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared web change is refused while docs/design is not retained in keep | An approval receipt with an unsupported digest version is refused | boundary |
| A declared web change is refused while docs/design is not retained in keep | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared web change is refused while docs/design is not retained in keep | An unreadable approval receipt refuses review | boundary |
| A declared web change is refused while docs/design is not retained in keep | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared web change is refused while docs/design is not retained in keep | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared web change is refused while givn/ise.yaml is absent | A backend-only declared change cannot request visual approval | boundary |
| A declared web change is refused while givn/ise.yaml is absent | A declared non-visual project cannot request visual approval | boundary |
| A declared web change is refused while givn/ise.yaml is absent | A legacy project cannot request visual approval | boundary |
| A declared web change is refused while givn/ise.yaml is absent | A malformed approval receipt refuses review | boundary |
| A declared web change is refused while givn/ise.yaml is absent | A mid-change edit cannot disable a required approval policy | boundary |
| A declared web change is refused while givn/ise.yaml is absent | A rejected approval receipt refuses review | boundary |
| A declared web change is refused while givn/ise.yaml is absent | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared web change is refused while givn/ise.yaml is absent | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared web change is refused while givn/ise.yaml is absent | An approval receipt with an unsupported digest version is refused | boundary |
| A declared web change is refused while givn/ise.yaml is absent | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared web change is refused while givn/ise.yaml is absent | An unreadable approval receipt refuses review | boundary |
| A declared web change is refused while givn/ise.yaml is absent | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared web change is refused while givn/ise.yaml is absent | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | A backend-only declared change cannot request visual approval | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | A declared non-visual project cannot request visual approval | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | A legacy project cannot request visual approval | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | A malformed approval receipt refuses review | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | A mid-change edit cannot disable a required approval policy | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | A rejected approval receipt refuses review | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | An approval receipt with an unsupported digest version is refused | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | An unreadable approval receipt refuses review | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared web change omitting the Visual Design Contract is refused | A backend-only declared change cannot request visual approval | boundary |
| A declared web change omitting the Visual Design Contract is refused | A declared non-visual project cannot request visual approval | boundary |
| A declared web change omitting the Visual Design Contract is refused | A legacy project cannot request visual approval | boundary |
| A declared web change omitting the Visual Design Contract is refused | A malformed approval receipt refuses review | boundary |
| A declared web change omitting the Visual Design Contract is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A declared web change omitting the Visual Design Contract is refused | A rejected approval receipt refuses review | boundary |
| A declared web change omitting the Visual Design Contract is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared web change omitting the Visual Design Contract is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared web change omitting the Visual Design Contract is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A declared web change omitting the Visual Design Contract is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared web change omitting the Visual Design Contract is refused | An unreadable approval receipt refuses review | boundary |
| A declared web change omitting the Visual Design Contract is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared web change omitting the Visual Design Contract is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared web change with an unknown Interface value is refused | A backend-only declared change cannot request visual approval | boundary |
| A declared web change with an unknown Interface value is refused | A declared non-visual project cannot request visual approval | boundary |
| A declared web change with an unknown Interface value is refused | A legacy project cannot request visual approval | boundary |
| A declared web change with an unknown Interface value is refused | A malformed approval receipt refuses review | boundary |
| A declared web change with an unknown Interface value is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A declared web change with an unknown Interface value is refused | A rejected approval receipt refuses review | boundary |
| A declared web change with an unknown Interface value is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared web change with an unknown Interface value is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared web change with an unknown Interface value is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A declared web change with an unknown Interface value is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared web change with an unknown Interface value is refused | An unreadable approval receipt refuses review | boundary |
| A declared web change with an unknown Interface value is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared web change with an unknown Interface value is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared web change without an Interface line is refused | A backend-only declared change cannot request visual approval | boundary |
| A declared web change without an Interface line is refused | A declared non-visual project cannot request visual approval | boundary |
| A declared web change without an Interface line is refused | A legacy project cannot request visual approval | boundary |
| A declared web change without an Interface line is refused | A malformed approval receipt refuses review | boundary |
| A declared web change without an Interface line is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A declared web change without an Interface line is refused | A rejected approval receipt refuses review | boundary |
| A declared web change without an Interface line is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared web change without an Interface line is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared web change without an Interface line is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A declared web change without an Interface line is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared web change without an Interface line is refused | An unreadable approval receipt refuses review | boundary |
| A declared web change without an Interface line is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared web change without an Interface line is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared web or tui project requires a design system document | A backend-only declared change cannot request visual approval | boundary |
| A declared web or tui project requires a design system document | A declared non-visual project cannot request visual approval | boundary |
| A declared web or tui project requires a design system document | A legacy project cannot request visual approval | boundary |
| A declared web or tui project requires a design system document | A malformed approval receipt refuses review | boundary |
| A declared web or tui project requires a design system document | A mid-change edit cannot disable a required approval policy | boundary |
| A declared web or tui project requires a design system document | A rejected approval receipt refuses review | boundary |
| A declared web or tui project requires a design system document | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared web or tui project requires a design system document | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared web or tui project requires a design system document | An approval receipt with an unsupported digest version is refused | boundary |
| A declared web or tui project requires a design system document | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared web or tui project requires a design system document | An unreadable approval receipt refuses review | boundary |
| A declared web or tui project requires a design system document | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared web or tui project requires a design system document | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared web or tui project requires a token file | A backend-only declared change cannot request visual approval | boundary |
| A declared web or tui project requires a token file | A declared non-visual project cannot request visual approval | boundary |
| A declared web or tui project requires a token file | A legacy project cannot request visual approval | boundary |
| A declared web or tui project requires a token file | A malformed approval receipt refuses review | boundary |
| A declared web or tui project requires a token file | A mid-change edit cannot disable a required approval policy | boundary |
| A declared web or tui project requires a token file | A rejected approval receipt refuses review | boundary |
| A declared web or tui project requires a token file | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared web or tui project requires a token file | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared web or tui project requires a token file | An approval receipt with an unsupported digest version is refused | boundary |
| A declared web or tui project requires a token file | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared web or tui project requires a token file | An unreadable approval receipt refuses review | boundary |
| A declared web or tui project requires a token file | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared web or tui project requires a token file | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared web or tui project requires at least one screen description | A backend-only declared change cannot request visual approval | boundary |
| A declared web or tui project requires at least one screen description | A declared non-visual project cannot request visual approval | boundary |
| A declared web or tui project requires at least one screen description | A legacy project cannot request visual approval | boundary |
| A declared web or tui project requires at least one screen description | A malformed approval receipt refuses review | boundary |
| A declared web or tui project requires at least one screen description | A mid-change edit cannot disable a required approval policy | boundary |
| A declared web or tui project requires at least one screen description | A rejected approval receipt refuses review | boundary |
| A declared web or tui project requires at least one screen description | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared web or tui project requires at least one screen description | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared web or tui project requires at least one screen description | An approval receipt with an unsupported digest version is refused | boundary |
| A declared web or tui project requires at least one screen description | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared web or tui project requires at least one screen description | An unreadable approval receipt refuses review | boundary |
| A declared web or tui project requires at least one screen description | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared web or tui project requires at least one screen description | The visual approval policy is refused in givn/ise.yaml | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | A backend-only declared change cannot request visual approval | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | A declared non-visual project cannot request visual approval | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | A legacy project cannot request visual approval | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | A malformed approval receipt refuses review | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | A mid-change edit cannot disable a required approval policy | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | A rejected approval receipt refuses review | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | An approval receipt with an unsupported digest version is refused | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | An unreadable approval receipt refuses review | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | The approval policy is core configuration and works without the ISE addon | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | The visual approval policy is refused in givn/ise.yaml | boundary |
| A deferral with an operator decision passes review | A backend-only declared change requires no approval receipt under a required policy | variant |
| A deferral with an operator decision passes review | A declared cli change passes review under a required approval policy | variant |
| A deferral with an operator decision passes review | A declared none project passes review under a required approval policy | variant |
| A deferral with an operator decision passes review | A declared visual change with an approved receipt passes review when required | variant |
| A deferral with an operator decision passes review | A legacy project passes review under a required approval policy | variant |
| A deferral with an operator decision passes review | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A deferral with an operator decision passes review | A project without the visual approval policy key requires no approval receipt | variant |
| A deferral with an operator decision passes review | An approved adopted rebuild passes review when approval is required | boundary |
| A deferral with an operator decision passes review | An explicit optional approval policy requires no approval receipt | variant |
| A deferral with an operator decision passes review | Archive accepts a declared visual change with a required approved receipt | boundary |
| A deferral with an operator decision passes review | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A deferral with an operator decision passes review | Non-approved inputs do not invalidate the approval receipt | boundary |
| A deferral with an operator decision passes review | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A deferral without an operator decision fails review | A backend-only declared change cannot request visual approval | boundary |
| A deferral without an operator decision fails review | A declared non-visual project cannot request visual approval | boundary |
| A deferral without an operator decision fails review | A legacy project cannot request visual approval | boundary |
| A deferral without an operator decision fails review | A malformed approval receipt refuses review | variant |
| A deferral without an operator decision fails review | A mid-change edit cannot disable a required approval policy | boundary |
| A deferral without an operator decision fails review | A rejected approval receipt refuses review | variant |
| A deferral without an operator decision fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A deferral without an operator decision fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A deferral without an operator decision fails review | An approval receipt with an unsupported digest version is refused | variant |
| A deferral without an operator decision fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A deferral without an operator decision fails review | An unreadable approval receipt refuses review | variant |
| A deferral without an operator decision fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| A deferral without an operator decision fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A design review recording independent while the final review records self-review is refused | A backend-only declared change cannot request visual approval | boundary |
| A design review recording independent while the final review records self-review is refused | A declared non-visual project cannot request visual approval | boundary |
| A design review recording independent while the final review records self-review is refused | A legacy project cannot request visual approval | boundary |
| A design review recording independent while the final review records self-review is refused | A malformed approval receipt refuses review | boundary |
| A design review recording independent while the final review records self-review is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A design review recording independent while the final review records self-review is refused | A rejected approval receipt refuses review | boundary |
| A design review recording independent while the final review records self-review is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A design review recording independent while the final review records self-review is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A design review recording independent while the final review records self-review is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A design review recording independent while the final review records self-review is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A design review recording independent while the final review records self-review is refused | An unreadable approval receipt refuses review | boundary |
| A design review recording independent while the final review records self-review is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A design review recording independent while the final review records self-review is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A design review recording self-review while the final review records independent is refused | A backend-only declared change cannot request visual approval | boundary |
| A design review recording self-review while the final review records independent is refused | A declared non-visual project cannot request visual approval | boundary |
| A design review recording self-review while the final review records independent is refused | A legacy project cannot request visual approval | boundary |
| A design review recording self-review while the final review records independent is refused | A malformed approval receipt refuses review | boundary |
| A design review recording self-review while the final review records independent is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A design review recording self-review while the final review records independent is refused | A rejected approval receipt refuses review | boundary |
| A design review recording self-review while the final review records independent is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A design review recording self-review while the final review records independent is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A design review recording self-review while the final review records independent is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A design review recording self-review while the final review records independent is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A design review recording self-review while the final review records independent is refused | An unreadable approval receipt refuses review | boundary |
| A design review recording self-review while the final review records independent is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A design review recording self-review while the final review records independent is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | A backend-only declared change cannot request visual approval | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | A declared non-visual project cannot request visual approval | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | A legacy project cannot request visual approval | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | A malformed approval receipt refuses review | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | A mid-change edit cannot disable a required approval policy | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | A rejected approval receipt refuses review | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | A required approval policy refuses an adopted rebuild review without a receipt | variant |
| A differing rebuild reference requires a Rebuild finding outcome | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | An approval receipt with an unsupported digest version is refused | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | An unreadable approval receipt refuses review | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | The approval policy is core configuration and works without the ISE addon | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | The visual approval policy is refused in givn/ise.yaml | boundary |
| A disabled addon needs no impact decision | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A disabled addon needs no impact decision | A declared cli change passes review under a required approval policy | boundary |
| A disabled addon needs no impact decision | A declared none project passes review under a required approval policy | boundary |
| A disabled addon needs no impact decision | A declared visual change with an approved receipt passes review when required | boundary |
| A disabled addon needs no impact decision | A legacy project passes review under a required approval policy | boundary |
| A disabled addon needs no impact decision | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A disabled addon needs no impact decision | A project without the visual approval policy key requires no approval receipt | boundary |
| A disabled addon needs no impact decision | An approved adopted rebuild passes review when approval is required | boundary |
| A disabled addon needs no impact decision | An explicit optional approval policy requires no approval receipt | boundary |
| A disabled addon needs no impact decision | Archive accepts a declared visual change with a required approved receipt | boundary |
| A disabled addon needs no impact decision | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A disabled addon needs no impact decision | Non-approved inputs do not invalidate the approval receipt | boundary |
| A disabled addon needs no impact decision | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A duplicate reference step is refused at review | A backend-only declared change cannot request visual approval | boundary |
| A duplicate reference step is refused at review | A declared non-visual project cannot request visual approval | boundary |
| A duplicate reference step is refused at review | A legacy project cannot request visual approval | boundary |
| A duplicate reference step is refused at review | A malformed approval receipt refuses review | variant |
| A duplicate reference step is refused at review | A mid-change edit cannot disable a required approval policy | boundary |
| A duplicate reference step is refused at review | A rejected approval receipt refuses review | variant |
| A duplicate reference step is refused at review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A duplicate reference step is refused at review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A duplicate reference step is refused at review | An approval receipt with an unsupported digest version is refused | variant |
| A duplicate reference step is refused at review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A duplicate reference step is refused at review | An unreadable approval receipt refuses review | variant |
| A duplicate reference step is refused at review | The approval policy is core configuration and works without the ISE addon | boundary |
| A duplicate reference step is refused at review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A fresh declared UI change without a visual reference step is refused | A backend-only declared change cannot request visual approval | boundary |
| A fresh declared UI change without a visual reference step is refused | A declared non-visual project cannot request visual approval | boundary |
| A fresh declared UI change without a visual reference step is refused | A legacy project cannot request visual approval | boundary |
| A fresh declared UI change without a visual reference step is refused | A malformed approval receipt refuses review | boundary |
| A fresh declared UI change without a visual reference step is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A fresh declared UI change without a visual reference step is refused | A rejected approval receipt refuses review | boundary |
| A fresh declared UI change without a visual reference step is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A fresh declared UI change without a visual reference step is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A fresh declared UI change without a visual reference step is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A fresh declared UI change without a visual reference step is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A fresh declared UI change without a visual reference step is refused | An unreadable approval receipt refuses review | boundary |
| A fresh declared UI change without a visual reference step is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A fresh declared UI change without a visual reference step is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A fresh declared web change establishes the visual contract structure | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A fresh declared web change establishes the visual contract structure | A declared cli change passes review under a required approval policy | boundary |
| A fresh declared web change establishes the visual contract structure | A declared none project passes review under a required approval policy | boundary |
| A fresh declared web change establishes the visual contract structure | A declared visual change with an approved receipt passes review when required | boundary |
| A fresh declared web change establishes the visual contract structure | A legacy project passes review under a required approval policy | boundary |
| A fresh declared web change establishes the visual contract structure | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A fresh declared web change establishes the visual contract structure | A project without the visual approval policy key requires no approval receipt | boundary |
| A fresh declared web change establishes the visual contract structure | An approved adopted rebuild passes review when approval is required | boundary |
| A fresh declared web change establishes the visual contract structure | An explicit optional approval policy requires no approval receipt | boundary |
| A fresh declared web change establishes the visual contract structure | Archive accepts a declared visual change with a required approved receipt | boundary |
| A fresh declared web change establishes the visual contract structure | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A fresh declared web change establishes the visual contract structure | Non-approved inputs do not invalidate the approval receipt | boundary |
| A fresh declared web change establishes the visual contract structure | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A fresh rebuild reference with invalid dimensions is refused | A backend-only declared change cannot request visual approval | boundary |
| A fresh rebuild reference with invalid dimensions is refused | A declared non-visual project cannot request visual approval | boundary |
| A fresh rebuild reference with invalid dimensions is refused | A legacy project cannot request visual approval | boundary |
| A fresh rebuild reference with invalid dimensions is refused | A malformed approval receipt refuses review | boundary |
| A fresh rebuild reference with invalid dimensions is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A fresh rebuild reference with invalid dimensions is refused | A rejected approval receipt refuses review | boundary |
| A fresh rebuild reference with invalid dimensions is refused | A required approval policy refuses an adopted rebuild review without a receipt | variant |
| A fresh rebuild reference with invalid dimensions is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A fresh rebuild reference with invalid dimensions is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A fresh rebuild reference with invalid dimensions is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A fresh rebuild reference with invalid dimensions is refused | An unreadable approval receipt refuses review | boundary |
| A fresh rebuild reference with invalid dimensions is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A fresh rebuild reference with invalid dimensions is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A declared cli change passes review under a required approval policy | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A declared none project passes review under a required approval policy | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A declared visual change with an approved receipt passes review when required | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A legacy project passes review under a required approval policy | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A project without the visual approval policy key requires no approval receipt | boundary |
| A hybrid cli change passes check design with the cli transcript contract | An approved adopted rebuild passes review when approval is required | boundary |
| A hybrid cli change passes check design with the cli transcript contract | An explicit optional approval policy requires no approval receipt | boundary |
| A hybrid cli change passes check design with the cli transcript contract | Archive accepts a declared visual change with a required approved receipt | boundary |
| A hybrid cli change passes check design with the cli transcript contract | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A hybrid cli change passes check design with the cli transcript contract | Non-approved inputs do not invalidate the approval receipt | boundary |
| A hybrid cli change passes check design with the cli transcript contract | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A hybrid cli change uses the transcript contract | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A hybrid cli change uses the transcript contract | A declared cli change passes review under a required approval policy | boundary |
| A hybrid cli change uses the transcript contract | A declared none project passes review under a required approval policy | boundary |
| A hybrid cli change uses the transcript contract | A declared visual change with an approved receipt passes review when required | boundary |
| A hybrid cli change uses the transcript contract | A legacy project passes review under a required approval policy | boundary |
| A hybrid cli change uses the transcript contract | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A hybrid cli change uses the transcript contract | A project without the visual approval policy key requires no approval receipt | boundary |
| A hybrid cli change uses the transcript contract | An approved adopted rebuild passes review when approval is required | boundary |
| A hybrid cli change uses the transcript contract | An explicit optional approval policy requires no approval receipt | boundary |
| A hybrid cli change uses the transcript contract | Archive accepts a declared visual change with a required approved receipt | boundary |
| A hybrid cli change uses the transcript contract | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A hybrid cli change uses the transcript contract | Non-approved inputs do not invalidate the approval receipt | boundary |
| A hybrid cli change uses the transcript contract | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A hybrid interface list activates both contracts | A backend-only declared change cannot request visual approval | boundary |
| A hybrid interface list activates both contracts | A declared non-visual project cannot request visual approval | boundary |
| A hybrid interface list activates both contracts | A legacy project cannot request visual approval | boundary |
| A hybrid interface list activates both contracts | A malformed approval receipt refuses review | boundary |
| A hybrid interface list activates both contracts | A mid-change edit cannot disable a required approval policy | boundary |
| A hybrid interface list activates both contracts | A rejected approval receipt refuses review | boundary |
| A hybrid interface list activates both contracts | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A hybrid interface list activates both contracts | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A hybrid interface list activates both contracts | An approval receipt with an unsupported digest version is refused | boundary |
| A hybrid interface list activates both contracts | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A hybrid interface list activates both contracts | An unreadable approval receipt refuses review | boundary |
| A hybrid interface list activates both contracts | The approval policy is core configuration and works without the ISE addon | boundary |
| A hybrid interface list activates both contracts | The visual approval policy is refused in givn/ise.yaml | boundary |
| A legacy project cannot request visual approval | A declared non-visual project cannot request visual approval | variant |
| A legacy project cannot request visual approval | A malformed approval receipt refuses review | boundary |
| A legacy project cannot request visual approval | A rejected approval receipt refuses review | boundary |
| A legacy project cannot request visual approval | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A legacy project cannot request visual approval | An approval receipt with an unsupported digest version is refused | boundary |
| A legacy project cannot request visual approval | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A legacy project cannot request visual approval | An unreadable approval receipt refuses review | boundary |
| A legacy project without a declaration keeps the existing contract behavior | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A legacy project without a declaration keeps the existing contract behavior | A declared cli change passes review under a required approval policy | boundary |
| A legacy project without a declaration keeps the existing contract behavior | A declared none project passes review under a required approval policy | boundary |
| A legacy project without a declaration keeps the existing contract behavior | A declared visual change with an approved receipt passes review when required | boundary |
| A legacy project without a declaration keeps the existing contract behavior | A legacy project passes review under a required approval policy | boundary |
| A legacy project without a declaration keeps the existing contract behavior | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A legacy project without a declaration keeps the existing contract behavior | A project without the visual approval policy key requires no approval receipt | boundary |
| A legacy project without a declaration keeps the existing contract behavior | An approved adopted rebuild passes review when approval is required | boundary |
| A legacy project without a declaration keeps the existing contract behavior | An explicit optional approval policy requires no approval receipt | boundary |
| A legacy project without a declaration keeps the existing contract behavior | Archive accepts a declared visual change with a required approved receipt | boundary |
| A legacy project without a declaration keeps the existing contract behavior | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A legacy project without a declaration keeps the existing contract behavior | Non-approved inputs do not invalidate the approval receipt | boundary |
| A legacy project without a declaration keeps the existing contract behavior | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | A backend-only declared change cannot request visual approval | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | A declared non-visual project cannot request visual approval | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | A legacy project cannot request visual approval | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | A malformed approval receipt refuses review | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | A mid-change edit cannot disable a required approval policy | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | A rejected approval receipt refuses review | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | An approval receipt with an unsupported digest version is refused | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | An unreadable approval receipt refuses review | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | The approval policy is core configuration and works without the ISE addon | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A machine-only CLI records not applicable and passes review | A backend-only declared change requires no approval receipt under a required policy | variant |
| A machine-only CLI records not applicable and passes review | A declared cli change passes review under a required approval policy | variant |
| A machine-only CLI records not applicable and passes review | A declared none project passes review under a required approval policy | variant |
| A machine-only CLI records not applicable and passes review | A declared visual change with an approved receipt passes review when required | variant |
| A machine-only CLI records not applicable and passes review | A legacy project passes review under a required approval policy | variant |
| A machine-only CLI records not applicable and passes review | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A machine-only CLI records not applicable and passes review | A project without the visual approval policy key requires no approval receipt | variant |
| A machine-only CLI records not applicable and passes review | An approved adopted rebuild passes review when approval is required | boundary |
| A machine-only CLI records not applicable and passes review | An explicit optional approval policy requires no approval receipt | variant |
| A machine-only CLI records not applicable and passes review | Archive accepts a declared visual change with a required approved receipt | boundary |
| A machine-only CLI records not applicable and passes review | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A machine-only CLI records not applicable and passes review | Non-approved inputs do not invalidate the approval receipt | boundary |
| A machine-only CLI records not applicable and passes review | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A malformed Screens line is refused | A backend-only declared change cannot request visual approval | boundary |
| A malformed Screens line is refused | A declared non-visual project cannot request visual approval | boundary |
| A malformed Screens line is refused | A legacy project cannot request visual approval | boundary |
| A malformed Screens line is refused | A malformed approval receipt refuses review | boundary |
| A malformed Screens line is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A malformed Screens line is refused | A rejected approval receipt refuses review | boundary |
| A malformed Screens line is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A malformed Screens line is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A malformed Screens line is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A malformed Screens line is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A malformed Screens line is refused | An unreadable approval receipt refuses review | boundary |
| A malformed Screens line is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A malformed Screens line is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A malformed approval receipt refuses review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A malformed approval receipt refuses review | An unreadable approval receipt refuses review | variant |
| A malformed or mismatched visual approval request refuses a decision | A decision with a missing visual approval digest input is refused | variant |
| A malformed or mismatched visual approval request refuses a decision | A malformed visual approval request refuses a decision | variant |
| A malformed or mismatched visual approval request refuses a decision | An unreadable visual approval request refuses a decision | variant |
| A malformed permanent feature reports its path and fails the audit | A backend-only declared change cannot request visual approval | boundary |
| A malformed permanent feature reports its path and fails the audit | A declared non-visual project cannot request visual approval | boundary |
| A malformed permanent feature reports its path and fails the audit | A legacy project cannot request visual approval | boundary |
| A malformed permanent feature reports its path and fails the audit | A malformed approval receipt refuses review | boundary |
| A malformed permanent feature reports its path and fails the audit | A mid-change edit cannot disable a required approval policy | boundary |
| A malformed permanent feature reports its path and fails the audit | A rejected approval receipt refuses review | boundary |
| A malformed permanent feature reports its path and fails the audit | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A malformed permanent feature reports its path and fails the audit | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A malformed permanent feature reports its path and fails the audit | An approval receipt with an unsupported digest version is refused | boundary |
| A malformed permanent feature reports its path and fails the audit | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A malformed permanent feature reports its path and fails the audit | An unreadable approval receipt refuses review | boundary |
| A malformed permanent feature reports its path and fails the audit | The approval policy is core configuration and works without the ISE addon | boundary |
| A malformed permanent feature reports its path and fails the audit | The visual approval policy is refused in givn/ise.yaml | boundary |
| A malformed visual approval request refuses a decision | A decision with a missing visual approval digest input is refused | variant |
| A malformed visual approval request refuses a decision | An unreadable visual approval request refuses a decision | variant |
| A mid-change edit cannot disable a required approval policy | A backend-only declared change cannot request visual approval | variant |
| A mid-change edit cannot disable a required approval policy | A declared non-visual project cannot request visual approval | variant |
| A mid-change edit cannot disable a required approval policy | A legacy project cannot request visual approval | variant |
| A mid-change edit cannot disable a required approval policy | A malformed approval receipt refuses review | boundary |
| A mid-change edit cannot disable a required approval policy | A rejected approval receipt refuses review | boundary |
| A mid-change edit cannot disable a required approval policy | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A mid-change edit cannot disable a required approval policy | An approval receipt with an unsupported digest version is refused | boundary |
| A mid-change edit cannot disable a required approval policy | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A mid-change edit cannot disable a required approval policy | An unreadable approval receipt refuses review | boundary |
| A mid-change edit cannot disable a required approval policy | The approval policy is core configuration and works without the ISE addon | variant |
| A mid-change edit cannot disable a required approval policy | The visual approval policy is refused in givn/ise.yaml | variant |
| A mid-change edit cannot enable a required policy for an existing change | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A mid-change edit cannot enable a required policy for an existing change | A declared cli change passes review under a required approval policy | boundary |
| A mid-change edit cannot enable a required policy for an existing change | A declared none project passes review under a required approval policy | boundary |
| A mid-change edit cannot enable a required policy for an existing change | A declared visual change with an approved receipt passes review when required | boundary |
| A mid-change edit cannot enable a required policy for an existing change | A legacy project passes review under a required approval policy | boundary |
| A mid-change edit cannot enable a required policy for an existing change | A project without the visual approval policy key requires no approval receipt | boundary |
| A mid-change edit cannot enable a required policy for an existing change | An explicit optional approval policy requires no approval receipt | boundary |
| A mid-change edit cannot enable a required policy for an existing change | Non-approved inputs do not invalidate the approval receipt | variant |
| A mid-change edit cannot enable a required policy for an existing change | Rerunning a change with the same screenshot paths keeps the approval receipt valid | variant |
| A modified delta matching its merge target in the same capability is allowed | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A modified delta matching its merge target in the same capability is allowed | A declared cli change passes review under a required approval policy | boundary |
| A modified delta matching its merge target in the same capability is allowed | A declared none project passes review under a required approval policy | boundary |
| A modified delta matching its merge target in the same capability is allowed | A declared visual change with an approved receipt passes review when required | boundary |
| A modified delta matching its merge target in the same capability is allowed | A legacy project passes review under a required approval policy | boundary |
| A modified delta matching its merge target in the same capability is allowed | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A modified delta matching its merge target in the same capability is allowed | A project without the visual approval policy key requires no approval receipt | boundary |
| A modified delta matching its merge target in the same capability is allowed | An approved adopted rebuild passes review when approval is required | boundary |
| A modified delta matching its merge target in the same capability is allowed | An explicit optional approval policy requires no approval receipt | boundary |
| A modified delta matching its merge target in the same capability is allowed | Archive accepts a declared visual change with a required approved receipt | boundary |
| A modified delta matching its merge target in the same capability is allowed | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A modified delta matching its merge target in the same capability is allowed | Non-approved inputs do not invalidate the approval receipt | boundary |
| A modified delta matching its merge target in the same capability is allowed | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A project without the visual approval policy key requires no approval receipt | A backend-only declared change requires no approval receipt under a required policy | variant |
| A project without the visual approval policy key requires no approval receipt | A declared cli change passes review under a required approval policy | variant |
| A project without the visual approval policy key requires no approval receipt | A declared none project passes review under a required approval policy | variant |
| A project without the visual approval policy key requires no approval receipt | A legacy project passes review under a required approval policy | variant |
| A project without the visual approval policy key requires no approval receipt | An explicit optional approval policy requires no approval receipt | variant |
| A pure rebuild with Behavior change none still requires every canonical reference | A backend-only declared change cannot request visual approval | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | A declared non-visual project cannot request visual approval | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | A legacy project cannot request visual approval | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | A malformed approval receipt refuses review | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | A mid-change edit cannot disable a required approval policy | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | A rejected approval receipt refuses review | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | A required approval policy refuses an adopted rebuild review without a receipt | variant |
| A pure rebuild with Behavior change none still requires every canonical reference | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | An approval receipt with an unsupported digest version is refused | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | An unreadable approval receipt refuses review | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | The approval policy is core configuration and works without the ISE addon | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | The visual approval policy is refused in givn/ise.yaml | boundary |
| A rebuild with a malformed extra evidence file is refused | A backend-only declared change cannot request visual approval | boundary |
| A rebuild with a malformed extra evidence file is refused | A declared non-visual project cannot request visual approval | boundary |
| A rebuild with a malformed extra evidence file is refused | A legacy project cannot request visual approval | boundary |
| A rebuild with a malformed extra evidence file is refused | A malformed approval receipt refuses review | boundary |
| A rebuild with a malformed extra evidence file is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A rebuild with a malformed extra evidence file is refused | A rejected approval receipt refuses review | boundary |
| A rebuild with a malformed extra evidence file is refused | A required approval policy refuses an adopted rebuild review without a receipt | variant |
| A rebuild with a malformed extra evidence file is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A rebuild with a malformed extra evidence file is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A rebuild with a malformed extra evidence file is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A rebuild with a malformed extra evidence file is refused | An unreadable approval receipt refuses review | boundary |
| A rebuild with a malformed extra evidence file is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A rebuild with a malformed extra evidence file is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A rebuild with an empty fresh evidence file is refused | A backend-only declared change cannot request visual approval | boundary |
| A rebuild with an empty fresh evidence file is refused | A declared non-visual project cannot request visual approval | boundary |
| A rebuild with an empty fresh evidence file is refused | A legacy project cannot request visual approval | boundary |
| A rebuild with an empty fresh evidence file is refused | A malformed approval receipt refuses review | boundary |
| A rebuild with an empty fresh evidence file is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A rebuild with an empty fresh evidence file is refused | A rejected approval receipt refuses review | boundary |
| A rebuild with an empty fresh evidence file is refused | A required approval policy refuses an adopted rebuild review without a receipt | variant |
| A rebuild with an empty fresh evidence file is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A rebuild with an empty fresh evidence file is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A rebuild with an empty fresh evidence file is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A rebuild with an empty fresh evidence file is refused | An unreadable approval receipt refuses review | boundary |
| A rebuild with an empty fresh evidence file is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A rebuild with an empty fresh evidence file is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A rebuild with invalid image evidence is refused | A backend-only declared change cannot request visual approval | boundary |
| A rebuild with invalid image evidence is refused | A declared non-visual project cannot request visual approval | boundary |
| A rebuild with invalid image evidence is refused | A legacy project cannot request visual approval | boundary |
| A rebuild with invalid image evidence is refused | A malformed approval receipt refuses review | boundary |
| A rebuild with invalid image evidence is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A rebuild with invalid image evidence is refused | A rejected approval receipt refuses review | boundary |
| A rebuild with invalid image evidence is refused | A required approval policy refuses an adopted rebuild review without a receipt | variant |
| A rebuild with invalid image evidence is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A rebuild with invalid image evidence is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A rebuild with invalid image evidence is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A rebuild with invalid image evidence is refused | An unreadable approval receipt refuses review | boundary |
| A rebuild with invalid image evidence is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A rebuild with invalid image evidence is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A rebuild with no fresh evidence is refused | A backend-only declared change cannot request visual approval | boundary |
| A rebuild with no fresh evidence is refused | A declared non-visual project cannot request visual approval | boundary |
| A rebuild with no fresh evidence is refused | A legacy project cannot request visual approval | boundary |
| A rebuild with no fresh evidence is refused | A malformed approval receipt refuses review | boundary |
| A rebuild with no fresh evidence is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A rebuild with no fresh evidence is refused | A rejected approval receipt refuses review | boundary |
| A rebuild with no fresh evidence is refused | A required approval policy refuses an adopted rebuild review without a receipt | variant |
| A rebuild with no fresh evidence is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A rebuild with no fresh evidence is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A rebuild with no fresh evidence is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A rebuild with no fresh evidence is refused | An unreadable approval receipt refuses review | boundary |
| A rebuild with no fresh evidence is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A rebuild with no fresh evidence is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A declared cli change passes review under a required approval policy | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A declared none project passes review under a required approval policy | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A declared visual change with an approved receipt passes review when required | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A legacy project passes review under a required approval policy | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A project without the visual approval policy key requires no approval receipt | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | An approved adopted rebuild passes review when approval is required | variant |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | An explicit optional approval policy requires no approval receipt | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | Archive accepts a declared visual change with a required approved receipt | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | Non-approved inputs do not invalidate the approval receipt | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A recorded impact decision passes the review | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A recorded impact decision passes the review | A declared cli change passes review under a required approval policy | boundary |
| A recorded impact decision passes the review | A declared none project passes review under a required approval policy | boundary |
| A recorded impact decision passes the review | A declared visual change with an approved receipt passes review when required | boundary |
| A recorded impact decision passes the review | A legacy project passes review under a required approval policy | boundary |
| A recorded impact decision passes the review | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A recorded impact decision passes the review | A project without the visual approval policy key requires no approval receipt | boundary |
| A recorded impact decision passes the review | An approved adopted rebuild passes review when approval is required | boundary |
| A recorded impact decision passes the review | An explicit optional approval policy requires no approval receipt | boundary |
| A recorded impact decision passes the review | Archive accepts a declared visual change with a required approved receipt | boundary |
| A recorded impact decision passes the review | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A recorded impact decision passes the review | Non-approved inputs do not invalidate the approval receipt | boundary |
| A recorded impact decision passes the review | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A recorded self-review is accepted | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A recorded self-review is accepted | A declared cli change passes review under a required approval policy | boundary |
| A recorded self-review is accepted | A declared none project passes review under a required approval policy | boundary |
| A recorded self-review is accepted | A declared visual change with an approved receipt passes review when required | boundary |
| A recorded self-review is accepted | A legacy project passes review under a required approval policy | boundary |
| A recorded self-review is accepted | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A recorded self-review is accepted | A project without the visual approval policy key requires no approval receipt | boundary |
| A recorded self-review is accepted | An approved adopted rebuild passes review when approval is required | boundary |
| A recorded self-review is accepted | An explicit optional approval policy requires no approval receipt | boundary |
| A recorded self-review is accepted | Archive accepts a declared visual change with a required approved receipt | boundary |
| A recorded self-review is accepted | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A recorded self-review is accepted | Non-approved inputs do not invalidate the approval receipt | boundary |
| A recorded self-review is accepted | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A rejected approval receipt refuses review | A malformed approval receipt refuses review | variant |
| A rejected approval receipt refuses review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A rejected approval receipt refuses review | An approval receipt with an unsupported digest version is refused | variant |
| A rejected approval receipt refuses review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A rejected approval receipt refuses review | An unreadable approval receipt refuses review | variant |
| A removed delta referencing its target by title is allowed | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A removed delta referencing its target by title is allowed | A declared cli change passes review under a required approval policy | boundary |
| A removed delta referencing its target by title is allowed | A declared none project passes review under a required approval policy | boundary |
| A removed delta referencing its target by title is allowed | A declared visual change with an approved receipt passes review when required | boundary |
| A removed delta referencing its target by title is allowed | A legacy project passes review under a required approval policy | boundary |
| A removed delta referencing its target by title is allowed | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A removed delta referencing its target by title is allowed | A project without the visual approval policy key requires no approval receipt | boundary |
| A removed delta referencing its target by title is allowed | An approved adopted rebuild passes review when approval is required | boundary |
| A removed delta referencing its target by title is allowed | An explicit optional approval policy requires no approval receipt | boundary |
| A removed delta referencing its target by title is allowed | Archive accepts a declared visual change with a required approved receipt | boundary |
| A removed delta referencing its target by title is allowed | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A removed delta referencing its target by title is allowed | Non-approved inputs do not invalidate the approval receipt | boundary |
| A removed delta referencing its target by title is allowed | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A removed reference listed in the change must be a canonical existing reference | A backend-only declared change cannot request visual approval | boundary |
| A removed reference listed in the change must be a canonical existing reference | A declared non-visual project cannot request visual approval | boundary |
| A removed reference listed in the change must be a canonical existing reference | A legacy project cannot request visual approval | boundary |
| A removed reference listed in the change must be a canonical existing reference | A malformed approval receipt refuses review | boundary |
| A removed reference listed in the change must be a canonical existing reference | A mid-change edit cannot disable a required approval policy | boundary |
| A removed reference listed in the change must be a canonical existing reference | A rejected approval receipt refuses review | boundary |
| A removed reference listed in the change must be a canonical existing reference | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A removed reference listed in the change must be a canonical existing reference | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A removed reference listed in the change must be a canonical existing reference | An approval receipt with an unsupported digest version is refused | boundary |
| A removed reference listed in the change must be a canonical existing reference | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A removed reference listed in the change must be a canonical existing reference | An unreadable approval receipt refuses review | boundary |
| A removed reference listed in the change must be a canonical existing reference | The approval policy is core configuration and works without the ISE addon | boundary |
| A removed reference listed in the change must be a canonical existing reference | The visual approval policy is refused in givn/ise.yaml | boundary |
| A removed reference that is still embedded is refused | A backend-only declared change cannot request visual approval | boundary |
| A removed reference that is still embedded is refused | A declared non-visual project cannot request visual approval | boundary |
| A removed reference that is still embedded is refused | A legacy project cannot request visual approval | boundary |
| A removed reference that is still embedded is refused | A malformed approval receipt refuses review | variant |
| A removed reference that is still embedded is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A removed reference that is still embedded is refused | A rejected approval receipt refuses review | variant |
| A removed reference that is still embedded is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A removed reference that is still embedded is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A removed reference that is still embedded is refused | An approval receipt with an unsupported digest version is refused | variant |
| A removed reference that is still embedded is refused | An approval receipt with an unsupported or mismatched field is refused | variant |
| A removed reference that is still embedded is refused | An unreadable approval receipt refuses review | variant |
| A removed reference that is still embedded is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A removed reference that is still embedded is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | A backend-only declared change cannot request visual approval | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | A declared non-visual project cannot request visual approval | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | A legacy project cannot request visual approval | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | A malformed approval receipt refuses review | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | A mid-change edit cannot disable a required approval policy | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | A rejected approval receipt refuses review | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | An approval receipt with an unsupported digest version is refused | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | An unreadable approval receipt refuses review | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | The approval policy is core configuration and works without the ISE addon | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | The visual approval policy is refused in givn/ise.yaml | boundary |
| A retained canonical screen reference missing during the rebuild is reported | A backend-only declared change cannot request visual approval | boundary |
| A retained canonical screen reference missing during the rebuild is reported | A declared non-visual project cannot request visual approval | boundary |
| A retained canonical screen reference missing during the rebuild is reported | A legacy project cannot request visual approval | boundary |
| A retained canonical screen reference missing during the rebuild is reported | A malformed approval receipt refuses review | boundary |
| A retained canonical screen reference missing during the rebuild is reported | A mid-change edit cannot disable a required approval policy | boundary |
| A retained canonical screen reference missing during the rebuild is reported | A rejected approval receipt refuses review | boundary |
| A retained canonical screen reference missing during the rebuild is reported | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A retained canonical screen reference missing during the rebuild is reported | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A retained canonical screen reference missing during the rebuild is reported | An approval receipt with an unsupported digest version is refused | boundary |
| A retained canonical screen reference missing during the rebuild is reported | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A retained canonical screen reference missing during the rebuild is reported | An unreadable approval receipt refuses review | boundary |
| A retained canonical screen reference missing during the rebuild is reported | The approval policy is core configuration and works without the ISE addon | boundary |
| A retained canonical screen reference missing during the rebuild is reported | The visual approval policy is refused in givn/ise.yaml | boundary |
| A retained screen description changed during the rebuild is reported | A backend-only declared change cannot request visual approval | boundary |
| A retained screen description changed during the rebuild is reported | A declared non-visual project cannot request visual approval | boundary |
| A retained screen description changed during the rebuild is reported | A legacy project cannot request visual approval | boundary |
| A retained screen description changed during the rebuild is reported | A malformed approval receipt refuses review | boundary |
| A retained screen description changed during the rebuild is reported | A mid-change edit cannot disable a required approval policy | boundary |
| A retained screen description changed during the rebuild is reported | A rejected approval receipt refuses review | boundary |
| A retained screen description changed during the rebuild is reported | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A retained screen description changed during the rebuild is reported | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A retained screen description changed during the rebuild is reported | An approval receipt with an unsupported digest version is refused | boundary |
| A retained screen description changed during the rebuild is reported | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A retained screen description changed during the rebuild is reported | An unreadable approval receipt refuses review | boundary |
| A retained screen description changed during the rebuild is reported | The approval policy is core configuration and works without the ISE addon | boundary |
| A retained screen description changed during the rebuild is reported | The visual approval policy is refused in givn/ise.yaml | boundary |
| A review carrying both visual verdicts is refused | A backend-only declared change cannot request visual approval | boundary |
| A review carrying both visual verdicts is refused | A declared non-visual project cannot request visual approval | boundary |
| A review carrying both visual verdicts is refused | A legacy project cannot request visual approval | boundary |
| A review carrying both visual verdicts is refused | A malformed approval receipt refuses review | variant |
| A review carrying both visual verdicts is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A review carrying both visual verdicts is refused | A rejected approval receipt refuses review | variant |
| A review carrying both visual verdicts is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A review carrying both visual verdicts is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A review carrying both visual verdicts is refused | An approval receipt with an unsupported digest version is refused | variant |
| A review carrying both visual verdicts is refused | An approval receipt with an unsupported or mismatched field is refused | variant |
| A review carrying both visual verdicts is refused | An unreadable approval receipt refuses review | variant |
| A review carrying both visual verdicts is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A review carrying both visual verdicts is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A screen description may not embed another screen's reference | A backend-only declared change cannot request visual approval | boundary |
| A screen description may not embed another screen's reference | A declared non-visual project cannot request visual approval | boundary |
| A screen description may not embed another screen's reference | A legacy project cannot request visual approval | boundary |
| A screen description may not embed another screen's reference | A malformed approval receipt refuses review | boundary |
| A screen description may not embed another screen's reference | A mid-change edit cannot disable a required approval policy | boundary |
| A screen description may not embed another screen's reference | A rejected approval receipt refuses review | boundary |
| A screen description may not embed another screen's reference | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A screen description may not embed another screen's reference | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A screen description may not embed another screen's reference | An approval receipt with an unsupported digest version is refused | boundary |
| A screen description may not embed another screen's reference | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A screen description may not embed another screen's reference | An unreadable approval receipt refuses review | boundary |
| A screen description may not embed another screen's reference | The approval policy is core configuration and works without the ISE addon | boundary |
| A screen description may not embed another screen's reference | The visual approval policy is refused in givn/ise.yaml | boundary |
| A screen description missing a required section is refused | A required approval policy refuses review with only an agent PASS | boundary |
| A screen description with an unterminated reference link is refused | A backend-only declared change cannot request visual approval | boundary |
| A screen description with an unterminated reference link is refused | A declared non-visual project cannot request visual approval | boundary |
| A screen description with an unterminated reference link is refused | A legacy project cannot request visual approval | boundary |
| A screen description with an unterminated reference link is refused | A malformed approval receipt refuses review | boundary |
| A screen description with an unterminated reference link is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A screen description with an unterminated reference link is refused | A rejected approval receipt refuses review | boundary |
| A screen description with an unterminated reference link is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A screen description with an unterminated reference link is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A screen description with an unterminated reference link is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A screen description with an unterminated reference link is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A screen description with an unterminated reference link is refused | An unreadable approval receipt refuses review | boundary |
| A screen description with an unterminated reference link is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A screen description with an unterminated reference link is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A screen description with no embedded reference is refused | A backend-only declared change cannot request visual approval | boundary |
| A screen description with no embedded reference is refused | A declared non-visual project cannot request visual approval | boundary |
| A screen description with no embedded reference is refused | A legacy project cannot request visual approval | boundary |
| A screen description with no embedded reference is refused | A malformed approval receipt refuses review | boundary |
| A screen description with no embedded reference is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A screen description with no embedded reference is refused | A rejected approval receipt refuses review | boundary |
| A screen description with no embedded reference is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A screen description with no embedded reference is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A screen description with no embedded reference is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A screen description with no embedded reference is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A screen description with no embedded reference is refused | An unreadable approval receipt refuses review | boundary |
| A screen description with no embedded reference is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A screen description with no embedded reference is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A screen reference image with invalid PNG content is refused | A backend-only declared change cannot request visual approval | boundary |
| A screen reference image with invalid PNG content is refused | A declared non-visual project cannot request visual approval | boundary |
| A screen reference image with invalid PNG content is refused | A legacy project cannot request visual approval | boundary |
| A screen reference image with invalid PNG content is refused | A malformed approval receipt refuses review | variant |
| A screen reference image with invalid PNG content is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A screen reference image with invalid PNG content is refused | A rejected approval receipt refuses review | variant |
| A screen reference image with invalid PNG content is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A screen reference image with invalid PNG content is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A screen reference image with invalid PNG content is refused | An approval receipt with an unsupported digest version is refused | variant |
| A screen reference image with invalid PNG content is refused | An approval receipt with an unsupported or mismatched field is refused | variant |
| A screen reference image with invalid PNG content is refused | An unreadable approval receipt refuses review | variant |
| A screen reference image with invalid PNG content is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A screen reference image with invalid PNG content is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A screen reference using an undeclared screen capture size is refused | A backend-only declared change cannot request visual approval | boundary |
| A screen reference using an undeclared screen capture size is refused | A declared non-visual project cannot request visual approval | boundary |
| A screen reference using an undeclared screen capture size is refused | A legacy project cannot request visual approval | boundary |
| A screen reference using an undeclared screen capture size is refused | A malformed approval receipt refuses review | boundary |
| A screen reference using an undeclared screen capture size is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A screen reference using an undeclared screen capture size is refused | A rejected approval receipt refuses review | boundary |
| A screen reference using an undeclared screen capture size is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A screen reference using an undeclared screen capture size is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A screen reference using an undeclared screen capture size is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A screen reference using an undeclared screen capture size is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A screen reference using an undeclared screen capture size is refused | An unreadable approval receipt refuses review | boundary |
| A screen reference using an undeclared screen capture size is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A screen reference using an undeclared screen capture size is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A screen reference with a malformed file name is refused | A backend-only declared change cannot request visual approval | boundary |
| A screen reference with a malformed file name is refused | A declared non-visual project cannot request visual approval | boundary |
| A screen reference with a malformed file name is refused | A legacy project cannot request visual approval | boundary |
| A screen reference with a malformed file name is refused | A malformed approval receipt refuses review | boundary |
| A screen reference with a malformed file name is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A screen reference with a malformed file name is refused | A rejected approval receipt refuses review | boundary |
| A screen reference with a malformed file name is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A screen reference with a malformed file name is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A screen reference with a malformed file name is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A screen reference with a malformed file name is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A screen reference with a malformed file name is refused | An unreadable approval receipt refuses review | boundary |
| A screen reference with a malformed file name is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A screen reference with a malformed file name is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A self-review cannot satisfy a recorded independent request | A required approval policy refuses review with only an agent PASS | boundary |
| A self-review proposal refuses an independent final review | A backend-only declared change cannot request visual approval | boundary |
| A self-review proposal refuses an independent final review | A declared non-visual project cannot request visual approval | boundary |
| A self-review proposal refuses an independent final review | A legacy project cannot request visual approval | boundary |
| A self-review proposal refuses an independent final review | A malformed approval receipt refuses review | boundary |
| A self-review proposal refuses an independent final review | A mid-change edit cannot disable a required approval policy | boundary |
| A self-review proposal refuses an independent final review | A rejected approval receipt refuses review | boundary |
| A self-review proposal refuses an independent final review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A self-review proposal refuses an independent final review | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A self-review proposal refuses an independent final review | An approval receipt with an unsupported digest version is refused | boundary |
| A self-review proposal refuses an independent final review | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A self-review proposal refuses an independent final review | An unreadable approval receipt refuses review | boundary |
| A self-review proposal refuses an independent final review | The approval policy is core configuration and works without the ISE addon | boundary |
| A self-review proposal refuses an independent final review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A spaced and mixed-case self-review spelling is accepted | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A spaced and mixed-case self-review spelling is accepted | A declared cli change passes review under a required approval policy | boundary |
| A spaced and mixed-case self-review spelling is accepted | A declared none project passes review under a required approval policy | boundary |
| A spaced and mixed-case self-review spelling is accepted | A declared visual change with an approved receipt passes review when required | boundary |
| A spaced and mixed-case self-review spelling is accepted | A legacy project passes review under a required approval policy | boundary |
| A spaced and mixed-case self-review spelling is accepted | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A spaced and mixed-case self-review spelling is accepted | A project without the visual approval policy key requires no approval receipt | boundary |
| A spaced and mixed-case self-review spelling is accepted | An approved adopted rebuild passes review when approval is required | boundary |
| A spaced and mixed-case self-review spelling is accepted | An explicit optional approval policy requires no approval receipt | boundary |
| A spaced and mixed-case self-review spelling is accepted | Archive accepts a declared visual change with a required approved receipt | boundary |
| A spaced and mixed-case self-review spelling is accepted | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A spaced and mixed-case self-review spelling is accepted | Non-approved inputs do not invalidate the approval receipt | boundary |
| A spaced and mixed-case self-review spelling is accepted | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A stale approval receipt refuses review after a visual contract Markdown file changes | A malformed approval receipt refuses review | variant |
| A stale approval receipt refuses review after a visual contract Markdown file changes | An approval receipt with an unsupported digest version is refused | variant |
| A stale approval receipt refuses review after a visual contract Markdown file changes | An approval receipt with an unsupported or mismatched field is refused | variant |
| A stale approval receipt refuses review after a visual contract Markdown file changes | An unreadable approval receipt refuses review | variant |
| A stale visual approval request refuses a decision after the visual diff report changes | A decision with a missing visual approval digest input is refused | variant |
| A stale visual approval request refuses a decision after the visual diff report changes | A malformed or mismatched visual approval request refuses a decision | variant |
| A stale visual approval request refuses a decision after the visual diff report changes | A malformed visual approval request refuses a decision | variant |
| A stale visual approval request refuses a decision after the visual diff report changes | A tty approval channel requires an interactive terminal | variant |
| A stale visual approval request refuses a decision after the visual diff report changes | An unreadable visual approval request refuses a decision | variant |
| A stale visual approval request refuses a decision after the visual diff report changes | An unsupported approval channel is refused | variant |
| A terminal change passes review with a transcript | A backend-only declared change requires no approval receipt under a required policy | variant |
| A terminal change passes review with a transcript | A declared cli change passes review under a required approval policy | variant |
| A terminal change passes review with a transcript | A declared none project passes review under a required approval policy | variant |
| A terminal change passes review with a transcript | A declared visual change with an approved receipt passes review when required | variant |
| A terminal change passes review with a transcript | A legacy project passes review under a required approval policy | variant |
| A terminal change passes review with a transcript | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A terminal change passes review with a transcript | A project without the visual approval policy key requires no approval receipt | variant |
| A terminal change passes review with a transcript | An approved adopted rebuild passes review when approval is required | boundary |
| A terminal change passes review with a transcript | An explicit optional approval policy requires no approval receipt | variant |
| A terminal change passes review with a transcript | Archive accepts a declared visual change with a required approved receipt | boundary |
| A terminal change passes review with a transcript | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A terminal change passes review with a transcript | Non-approved inputs do not invalidate the approval receipt | boundary |
| A terminal change passes review with a transcript | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A terminal screen reference SVG must match the terminal size | A backend-only declared change cannot request visual approval | boundary |
| A terminal screen reference SVG must match the terminal size | A declared non-visual project cannot request visual approval | boundary |
| A terminal screen reference SVG must match the terminal size | A legacy project cannot request visual approval | boundary |
| A terminal screen reference SVG must match the terminal size | A malformed approval receipt refuses review | variant |
| A terminal screen reference SVG must match the terminal size | A mid-change edit cannot disable a required approval policy | boundary |
| A terminal screen reference SVG must match the terminal size | A rejected approval receipt refuses review | variant |
| A terminal screen reference SVG must match the terminal size | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A terminal screen reference SVG must match the terminal size | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A terminal screen reference SVG must match the terminal size | An approval receipt with an unsupported digest version is refused | variant |
| A terminal screen reference SVG must match the terminal size | An approval receipt with an unsupported or mismatched field is refused | variant |
| A terminal screen reference SVG must match the terminal size | An unreadable approval receipt refuses review | variant |
| A terminal screen reference SVG must match the terminal size | The approval policy is core configuration and works without the ISE addon | boundary |
| A terminal screen reference SVG must match the terminal size | The visual approval policy is refused in givn/ise.yaml | boundary |
| A terminal screen reference image with invalid SVG content is refused | A backend-only declared change cannot request visual approval | boundary |
| A terminal screen reference image with invalid SVG content is refused | A declared non-visual project cannot request visual approval | boundary |
| A terminal screen reference image with invalid SVG content is refused | A legacy project cannot request visual approval | boundary |
| A terminal screen reference image with invalid SVG content is refused | A malformed approval receipt refuses review | variant |
| A terminal screen reference image with invalid SVG content is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A terminal screen reference image with invalid SVG content is refused | A rejected approval receipt refuses review | variant |
| A terminal screen reference image with invalid SVG content is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A terminal screen reference image with invalid SVG content is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A terminal screen reference image with invalid SVG content is refused | An approval receipt with an unsupported digest version is refused | variant |
| A terminal screen reference image with invalid SVG content is refused | An approval receipt with an unsupported or mismatched field is refused | variant |
| A terminal screen reference image with invalid SVG content is refused | An unreadable approval receipt refuses review | variant |
| A terminal screen reference image with invalid SVG content is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A terminal screen reference image with invalid SVG content is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A trailing comma in a Screens line is accepted | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A trailing comma in a Screens line is accepted | A declared cli change passes review under a required approval policy | boundary |
| A trailing comma in a Screens line is accepted | A declared none project passes review under a required approval policy | boundary |
| A trailing comma in a Screens line is accepted | A declared visual change with an approved receipt passes review when required | boundary |
| A trailing comma in a Screens line is accepted | A legacy project passes review under a required approval policy | boundary |
| A trailing comma in a Screens line is accepted | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A trailing comma in a Screens line is accepted | A project without the visual approval policy key requires no approval receipt | boundary |
| A trailing comma in a Screens line is accepted | An approved adopted rebuild passes review when approval is required | boundary |
| A trailing comma in a Screens line is accepted | An explicit optional approval policy requires no approval receipt | boundary |
| A trailing comma in a Screens line is accepted | Archive accepts a declared visual change with a required approved receipt | boundary |
| A trailing comma in a Screens line is accepted | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A trailing comma in a Screens line is accepted | Non-approved inputs do not invalidate the approval receipt | boundary |
| A trailing comma in a Screens line is accepted | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A tty approval channel requires an interactive terminal | A decision with a missing visual approval digest input is refused | variant |
| A tty approval channel requires an interactive terminal | A malformed or mismatched visual approval request refuses a decision | variant |
| A tty approval channel requires an interactive terminal | A malformed visual approval request refuses a decision | variant |
| A tty approval channel requires an interactive terminal | An unreadable visual approval request refuses a decision | variant |
| A tui token set must declare the default terminal sizes | A backend-only declared change cannot request visual approval | boundary |
| A tui token set must declare the default terminal sizes | A declared non-visual project cannot request visual approval | boundary |
| A tui token set must declare the default terminal sizes | A legacy project cannot request visual approval | boundary |
| A tui token set must declare the default terminal sizes | A malformed approval receipt refuses review | boundary |
| A tui token set must declare the default terminal sizes | A mid-change edit cannot disable a required approval policy | boundary |
| A tui token set must declare the default terminal sizes | A rejected approval receipt refuses review | boundary |
| A tui token set must declare the default terminal sizes | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A tui token set must declare the default terminal sizes | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A tui token set must declare the default terminal sizes | An approval receipt with an unsupported digest version is refused | boundary |
| A tui token set must declare the default terminal sizes | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A tui token set must declare the default terminal sizes | An unreadable approval receipt refuses review | boundary |
| A tui token set must declare the default terminal sizes | The approval policy is core configuration and works without the ISE addon | boundary |
| A tui token set must declare the default terminal sizes | The visual approval policy is refused in givn/ise.yaml | boundary |
| A visual change with a confirmed persona disposition passes review | A backend-only declared change requires no approval receipt under a required policy | variant |
| A visual change with a confirmed persona disposition passes review | A declared cli change passes review under a required approval policy | variant |
| A visual change with a confirmed persona disposition passes review | A declared none project passes review under a required approval policy | variant |
| A visual change with a confirmed persona disposition passes review | A declared visual change with an approved receipt passes review when required | variant |
| A visual change with a confirmed persona disposition passes review | A legacy project passes review under a required approval policy | variant |
| A visual change with a confirmed persona disposition passes review | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A visual change with a confirmed persona disposition passes review | A project without the visual approval policy key requires no approval receipt | variant |
| A visual change with a confirmed persona disposition passes review | An approved adopted rebuild passes review when approval is required | boundary |
| A visual change with a confirmed persona disposition passes review | An explicit optional approval policy requires no approval receipt | variant |
| A visual change with a confirmed persona disposition passes review | Archive accepts a declared visual change with a required approved receipt | boundary |
| A visual change with a confirmed persona disposition passes review | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A visual change with a confirmed persona disposition passes review | Non-approved inputs do not invalidate the approval receipt | boundary |
| A visual change with a confirmed persona disposition passes review | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A visual change with a reasoned none fails review | A backend-only declared change cannot request visual approval | boundary |
| A visual change with a reasoned none fails review | A declared non-visual project cannot request visual approval | boundary |
| A visual change with a reasoned none fails review | A legacy project cannot request visual approval | boundary |
| A visual change with a reasoned none fails review | A malformed approval receipt refuses review | variant |
| A visual change with a reasoned none fails review | A mid-change edit cannot disable a required approval policy | boundary |
| A visual change with a reasoned none fails review | A rejected approval receipt refuses review | variant |
| A visual change with a reasoned none fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A visual change with a reasoned none fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A visual change with a reasoned none fails review | An approval receipt with an unsupported digest version is refused | variant |
| A visual change with a reasoned none fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A visual change with a reasoned none fails review | An unreadable approval receipt refuses review | variant |
| A visual change with a reasoned none fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| A visual change with a reasoned none fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A visual change with an unknown persona disposition fails review | A backend-only declared change cannot request visual approval | boundary |
| A visual change with an unknown persona disposition fails review | A declared non-visual project cannot request visual approval | boundary |
| A visual change with an unknown persona disposition fails review | A legacy project cannot request visual approval | boundary |
| A visual change with an unknown persona disposition fails review | A malformed approval receipt refuses review | variant |
| A visual change with an unknown persona disposition fails review | A mid-change edit cannot disable a required approval policy | boundary |
| A visual change with an unknown persona disposition fails review | A rejected approval receipt refuses review | variant |
| A visual change with an unknown persona disposition fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A visual change with an unknown persona disposition fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A visual change with an unknown persona disposition fails review | An approval receipt with an unsupported digest version is refused | variant |
| A visual change with an unknown persona disposition fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A visual change with an unknown persona disposition fails review | An unreadable approval receipt refuses review | variant |
| A visual change with an unknown persona disposition fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| A visual change with an unknown persona disposition fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A visual change with complete evidence passes review | A backend-only declared change requires no approval receipt under a required policy | variant |
| A visual change with complete evidence passes review | A declared cli change passes review under a required approval policy | variant |
| A visual change with complete evidence passes review | A declared none project passes review under a required approval policy | variant |
| A visual change with complete evidence passes review | A declared visual change with an approved receipt passes review when required | variant |
| A visual change with complete evidence passes review | A legacy project passes review under a required approval policy | variant |
| A visual change with complete evidence passes review | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A visual change with complete evidence passes review | A project without the visual approval policy key requires no approval receipt | variant |
| A visual change with complete evidence passes review | An approved adopted rebuild passes review when approval is required | boundary |
| A visual change with complete evidence passes review | An explicit optional approval policy requires no approval receipt | variant |
| A visual change with complete evidence passes review | Archive accepts a declared visual change with a required approved receipt | boundary |
| A visual change with complete evidence passes review | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A visual change with complete evidence passes review | Non-approved inputs do not invalidate the approval receipt | boundary |
| A visual change with complete evidence passes review | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A visual change with incomplete evidence fails review | A required approval policy refuses review with only an agent PASS | variant |
| A visual change without a persona disposition fails review | A backend-only declared change cannot request visual approval | boundary |
| A visual change without a persona disposition fails review | A declared non-visual project cannot request visual approval | boundary |
| A visual change without a persona disposition fails review | A legacy project cannot request visual approval | boundary |
| A visual change without a persona disposition fails review | A malformed approval receipt refuses review | variant |
| A visual change without a persona disposition fails review | A mid-change edit cannot disable a required approval policy | boundary |
| A visual change without a persona disposition fails review | A rejected approval receipt refuses review | variant |
| A visual change without a persona disposition fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A visual change without a persona disposition fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A visual change without a persona disposition fails review | An approval receipt with an unsupported digest version is refused | variant |
| A visual change without a persona disposition fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A visual change without a persona disposition fails review | An unreadable approval receipt refuses review | variant |
| A visual change without a persona disposition fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| A visual change without a persona disposition fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A visual change without a visual verdict fails review | A backend-only declared change cannot request visual approval | boundary |
| A visual change without a visual verdict fails review | A declared non-visual project cannot request visual approval | boundary |
| A visual change without a visual verdict fails review | A legacy project cannot request visual approval | boundary |
| A visual change without a visual verdict fails review | A malformed approval receipt refuses review | variant |
| A visual change without a visual verdict fails review | A mid-change edit cannot disable a required approval policy | boundary |
| A visual change without a visual verdict fails review | A rejected approval receipt refuses review | variant |
| A visual change without a visual verdict fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A visual change without a visual verdict fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A visual change without a visual verdict fails review | An approval receipt with an unsupported digest version is refused | variant |
| A visual change without a visual verdict fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A visual change without a visual verdict fails review | An unreadable approval receipt refuses review | variant |
| A visual change without a visual verdict fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| A visual change without a visual verdict fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A visual interface with an empty persona disposition fails review | A backend-only declared change cannot request visual approval | boundary |
| A visual interface with an empty persona disposition fails review | A declared non-visual project cannot request visual approval | boundary |
| A visual interface with an empty persona disposition fails review | A legacy project cannot request visual approval | boundary |
| A visual interface with an empty persona disposition fails review | A malformed approval receipt refuses review | variant |
| A visual interface with an empty persona disposition fails review | A mid-change edit cannot disable a required approval policy | boundary |
| A visual interface with an empty persona disposition fails review | A rejected approval receipt refuses review | variant |
| A visual interface with an empty persona disposition fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A visual interface with an empty persona disposition fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A visual interface with an empty persona disposition fails review | An approval receipt with an unsupported digest version is refused | variant |
| A visual interface with an empty persona disposition fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A visual interface with an empty persona disposition fails review | An unreadable approval receipt refuses review | variant |
| A visual interface with an empty persona disposition fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| A visual interface with an empty persona disposition fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A visual reference step naming a screen state absent from the design is refused | A required approval policy refuses review with only an agent PASS | boundary |
| A visual reference step outside an @e2e scenario is refused | A backend-only declared change cannot request visual approval | boundary |
| A visual reference step outside an @e2e scenario is refused | A declared non-visual project cannot request visual approval | boundary |
| A visual reference step outside an @e2e scenario is refused | A legacy project cannot request visual approval | boundary |
| A visual reference step outside an @e2e scenario is refused | A malformed approval receipt refuses review | boundary |
| A visual reference step outside an @e2e scenario is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A visual reference step outside an @e2e scenario is refused | A rejected approval receipt refuses review | boundary |
| A visual reference step outside an @e2e scenario is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A visual reference step outside an @e2e scenario is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| A visual reference step outside an @e2e scenario is refused | An approval receipt with an unsupported digest version is refused | boundary |
| A visual reference step outside an @e2e scenario is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| A visual reference step outside an @e2e scenario is refused | An unreadable approval receipt refuses review | boundary |
| A visual reference step outside an @e2e scenario is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A visual reference step outside an @e2e scenario is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A visual reference step with a malformed path is refused | A required approval policy refuses review with only an agent PASS | boundary |
| A web contract with complete state evidence passes review | A backend-only declared change requires no approval receipt under a required policy | variant |
| A web contract with complete state evidence passes review | A declared cli change passes review under a required approval policy | variant |
| A web contract with complete state evidence passes review | A declared none project passes review under a required approval policy | variant |
| A web contract with complete state evidence passes review | A declared visual change with an approved receipt passes review when required | variant |
| A web contract with complete state evidence passes review | A legacy project passes review under a required approval policy | variant |
| A web contract with complete state evidence passes review | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A web contract with complete state evidence passes review | A project without the visual approval policy key requires no approval receipt | variant |
| A web contract with complete state evidence passes review | An approved adopted rebuild passes review when approval is required | boundary |
| A web contract with complete state evidence passes review | An explicit optional approval policy requires no approval receipt | variant |
| A web contract with complete state evidence passes review | Archive accepts a declared visual change with a required approved receipt | boundary |
| A web contract with complete state evidence passes review | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A web contract with complete state evidence passes review | Non-approved inputs do not invalidate the approval receipt | boundary |
| A web contract with complete state evidence passes review | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| A web contract with missing state evidence fails review | A backend-only declared change cannot request visual approval | boundary |
| A web contract with missing state evidence fails review | A declared non-visual project cannot request visual approval | boundary |
| A web contract with missing state evidence fails review | A legacy project cannot request visual approval | boundary |
| A web contract with missing state evidence fails review | A malformed approval receipt refuses review | variant |
| A web contract with missing state evidence fails review | A mid-change edit cannot disable a required approval policy | boundary |
| A web contract with missing state evidence fails review | A rejected approval receipt refuses review | variant |
| A web contract with missing state evidence fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A web contract with missing state evidence fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A web contract with missing state evidence fails review | An approval receipt with an unsupported digest version is refused | variant |
| A web contract with missing state evidence fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A web contract with missing state evidence fails review | An unreadable approval receipt refuses review | variant |
| A web contract with missing state evidence fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| A web contract with missing state evidence fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A web contract without viewports fails review | A backend-only declared change cannot request visual approval | boundary |
| A web contract without viewports fails review | A declared non-visual project cannot request visual approval | boundary |
| A web contract without viewports fails review | A legacy project cannot request visual approval | boundary |
| A web contract without viewports fails review | A malformed approval receipt refuses review | variant |
| A web contract without viewports fails review | A mid-change edit cannot disable a required approval policy | boundary |
| A web contract without viewports fails review | A rejected approval receipt refuses review | variant |
| A web contract without viewports fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A web contract without viewports fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A web contract without viewports fails review | An approval receipt with an unsupported digest version is refused | variant |
| A web contract without viewports fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| A web contract without viewports fails review | An unreadable approval receipt refuses review | variant |
| A web contract without viewports fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| A web contract without viewports fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| A web reference using the SVG extension is refused | A backend-only declared change cannot request visual approval | boundary |
| A web reference using the SVG extension is refused | A declared non-visual project cannot request visual approval | boundary |
| A web reference using the SVG extension is refused | A legacy project cannot request visual approval | boundary |
| A web reference using the SVG extension is refused | A malformed approval receipt refuses review | variant |
| A web reference using the SVG extension is refused | A mid-change edit cannot disable a required approval policy | boundary |
| A web reference using the SVG extension is refused | A rejected approval receipt refuses review | variant |
| A web reference using the SVG extension is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| A web reference using the SVG extension is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| A web reference using the SVG extension is refused | An approval receipt with an unsupported digest version is refused | variant |
| A web reference using the SVG extension is refused | An approval receipt with an unsupported or mismatched field is refused | variant |
| A web reference using the SVG extension is refused | An unreadable approval receipt refuses review | variant |
| A web reference using the SVG extension is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| A web reference using the SVG extension is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| A web token set must declare the default browser viewports | A required approval policy refuses review with only an agent PASS | boundary |
| An ISE rebuild never records Visual change none | A backend-only declared change cannot request visual approval | boundary |
| An ISE rebuild never records Visual change none | A declared non-visual project cannot request visual approval | boundary |
| An ISE rebuild never records Visual change none | A legacy project cannot request visual approval | boundary |
| An ISE rebuild never records Visual change none | A malformed approval receipt refuses review | boundary |
| An ISE rebuild never records Visual change none | A mid-change edit cannot disable a required approval policy | boundary |
| An ISE rebuild never records Visual change none | A rejected approval receipt refuses review | boundary |
| An ISE rebuild never records Visual change none | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| An ISE rebuild never records Visual change none | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| An ISE rebuild never records Visual change none | An approval receipt with an unsupported digest version is refused | boundary |
| An ISE rebuild never records Visual change none | An approval receipt with an unsupported or mismatched field is refused | boundary |
| An ISE rebuild never records Visual change none | An unreadable approval receipt refuses review | boundary |
| An ISE rebuild never records Visual change none | The approval policy is core configuration and works without the ISE addon | boundary |
| An ISE rebuild never records Visual change none | The visual approval policy is refused in givn/ise.yaml | boundary |
| An affected screen state without a visual reference step is refused | A required approval policy refuses review with only an agent PASS | boundary |
| An affected screen without a screen description is refused | A backend-only declared change cannot request visual approval | boundary |
| An affected screen without a screen description is refused | A declared non-visual project cannot request visual approval | boundary |
| An affected screen without a screen description is refused | A legacy project cannot request visual approval | boundary |
| An affected screen without a screen description is refused | A malformed approval receipt refuses review | boundary |
| An affected screen without a screen description is refused | A mid-change edit cannot disable a required approval policy | boundary |
| An affected screen without a screen description is refused | A rejected approval receipt refuses review | boundary |
| An affected screen without a screen description is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| An affected screen without a screen description is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| An affected screen without a screen description is refused | An approval receipt with an unsupported digest version is refused | boundary |
| An affected screen without a screen description is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| An affected screen without a screen description is refused | An unreadable approval receipt refuses review | boundary |
| An affected screen without a screen description is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| An affected screen without a screen description is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| An approval receipt with an unsupported digest version is refused | A malformed approval receipt refuses review | variant |
| An approval receipt with an unsupported digest version is refused | An approval receipt with an unsupported or mismatched field is refused | variant |
| An approval receipt with an unsupported digest version is refused | An unreadable approval receipt refuses review | variant |
| An approval receipt with an unsupported or mismatched field is refused | An unreadable approval receipt refuses review | variant |
| An approval without a pending request is refused | A decision with a missing visual approval digest input is refused | variant |
| An approval without a pending request is refused | A malformed or mismatched visual approval request refuses a decision | variant |
| An approval without a pending request is refused | A malformed visual approval request refuses a decision | variant |
| An approval without a pending request is refused | A stale visual approval request refuses a decision after the visual diff report changes | variant |
| An approval without a pending request is refused | A tty approval channel requires an interactive terminal | variant |
| An approval without a pending request is refused | An unreadable visual approval request refuses a decision | variant |
| An approval without a pending request is refused | An unsupported approval channel is refused | variant |
| An approved adopted rebuild passes review when approval is required | A backend-only declared change requires no approval receipt under a required policy | boundary |
| An approved adopted rebuild passes review when approval is required | A declared cli change passes review under a required approval policy | boundary |
| An approved adopted rebuild passes review when approval is required | A declared none project passes review under a required approval policy | boundary |
| An approved adopted rebuild passes review when approval is required | A declared visual change with an approved receipt passes review when required | boundary |
| An approved adopted rebuild passes review when approval is required | A legacy project passes review under a required approval policy | boundary |
| An approved adopted rebuild passes review when approval is required | A mid-change edit cannot enable a required policy for an existing change | boundary |
| An approved adopted rebuild passes review when approval is required | A project without the visual approval policy key requires no approval receipt | boundary |
| An approved adopted rebuild passes review when approval is required | An explicit optional approval policy requires no approval receipt | boundary |
| An approved adopted rebuild passes review when approval is required | Non-approved inputs do not invalidate the approval receipt | boundary |
| An approved adopted rebuild passes review when approval is required | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| An empty evidence file fails review | A backend-only declared change cannot request visual approval | boundary |
| An empty evidence file fails review | A declared non-visual project cannot request visual approval | boundary |
| An empty evidence file fails review | A legacy project cannot request visual approval | boundary |
| An empty evidence file fails review | A malformed approval receipt refuses review | variant |
| An empty evidence file fails review | A mid-change edit cannot disable a required approval policy | boundary |
| An empty evidence file fails review | A rejected approval receipt refuses review | variant |
| An empty evidence file fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| An empty evidence file fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| An empty evidence file fails review | An approval receipt with an unsupported digest version is refused | variant |
| An empty evidence file fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| An empty evidence file fails review | An unreadable approval receipt refuses review | variant |
| An empty evidence file fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| An empty evidence file fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| An empty screen reference evidence file is refused | A backend-only declared change cannot request visual approval | boundary |
| An empty screen reference evidence file is refused | A declared non-visual project cannot request visual approval | boundary |
| An empty screen reference evidence file is refused | A legacy project cannot request visual approval | boundary |
| An empty screen reference evidence file is refused | A malformed approval receipt refuses review | variant |
| An empty screen reference evidence file is refused | A mid-change edit cannot disable a required approval policy | boundary |
| An empty screen reference evidence file is refused | A rejected approval receipt refuses review | variant |
| An empty screen reference evidence file is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| An empty screen reference evidence file is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| An empty screen reference evidence file is refused | An approval receipt with an unsupported digest version is refused | variant |
| An empty screen reference evidence file is refused | An approval receipt with an unsupported or mismatched field is refused | variant |
| An empty screen reference evidence file is refused | An unreadable approval receipt refuses review | variant |
| An empty screen reference evidence file is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| An empty screen reference evidence file is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| An empty state screenshot fails review | A backend-only declared change cannot request visual approval | boundary |
| An empty state screenshot fails review | A declared non-visual project cannot request visual approval | boundary |
| An empty state screenshot fails review | A legacy project cannot request visual approval | boundary |
| An empty state screenshot fails review | A malformed approval receipt refuses review | variant |
| An empty state screenshot fails review | A mid-change edit cannot disable a required approval policy | boundary |
| An empty state screenshot fails review | A rejected approval receipt refuses review | variant |
| An empty state screenshot fails review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| An empty state screenshot fails review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| An empty state screenshot fails review | An approval receipt with an unsupported digest version is refused | variant |
| An empty state screenshot fails review | An approval receipt with an unsupported or mismatched field is refused | variant |
| An empty state screenshot fails review | An unreadable approval receipt refuses review | variant |
| An empty state screenshot fails review | The approval policy is core configuration and works without the ISE addon | boundary |
| An empty state screenshot fails review | The visual approval policy is refused in givn/ise.yaml | boundary |
| An explicit optional approval policy requires no approval receipt | A backend-only declared change requires no approval receipt under a required policy | variant |
| An explicit optional approval policy requires no approval receipt | A declared cli change passes review under a required approval policy | variant |
| An explicit optional approval policy requires no approval receipt | A declared none project passes review under a required approval policy | variant |
| An explicit optional approval policy requires no approval receipt | A legacy project passes review under a required approval policy | variant |
| An extra file under docs/design is refused | A backend-only declared change cannot request visual approval | boundary |
| An extra file under docs/design is refused | A declared non-visual project cannot request visual approval | boundary |
| An extra file under docs/design is refused | A legacy project cannot request visual approval | boundary |
| An extra file under docs/design is refused | A malformed approval receipt refuses review | boundary |
| An extra file under docs/design is refused | A mid-change edit cannot disable a required approval policy | boundary |
| An extra file under docs/design is refused | A rejected approval receipt refuses review | boundary |
| An extra file under docs/design is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| An extra file under docs/design is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| An extra file under docs/design is refused | An approval receipt with an unsupported digest version is refused | boundary |
| An extra file under docs/design is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| An extra file under docs/design is refused | An unreadable approval receipt refuses review | boundary |
| An extra file under docs/design is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| An extra file under docs/design is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| An extra fresh rebuild reference with no canonical target is refused | A backend-only declared change cannot request visual approval | boundary |
| An extra fresh rebuild reference with no canonical target is refused | A declared non-visual project cannot request visual approval | boundary |
| An extra fresh rebuild reference with no canonical target is refused | A legacy project cannot request visual approval | boundary |
| An extra fresh rebuild reference with no canonical target is refused | A malformed approval receipt refuses review | boundary |
| An extra fresh rebuild reference with no canonical target is refused | A mid-change edit cannot disable a required approval policy | boundary |
| An extra fresh rebuild reference with no canonical target is refused | A rejected approval receipt refuses review | boundary |
| An extra fresh rebuild reference with no canonical target is refused | A required approval policy refuses an adopted rebuild review without a receipt | variant |
| An extra fresh rebuild reference with no canonical target is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| An extra fresh rebuild reference with no canonical target is refused | An approval receipt with an unsupported digest version is refused | boundary |
| An extra fresh rebuild reference with no canonical target is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| An extra fresh rebuild reference with no canonical target is refused | An unreadable approval receipt refuses review | boundary |
| An extra fresh rebuild reference with no canonical target is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| An extra fresh rebuild reference with no canonical target is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| An extra rebuild reference step with no canonical target is refused | A backend-only declared change cannot request visual approval | boundary |
| An extra rebuild reference step with no canonical target is refused | A declared non-visual project cannot request visual approval | boundary |
| An extra rebuild reference step with no canonical target is refused | A legacy project cannot request visual approval | boundary |
| An extra rebuild reference step with no canonical target is refused | A malformed approval receipt refuses review | boundary |
| An extra rebuild reference step with no canonical target is refused | A mid-change edit cannot disable a required approval policy | boundary |
| An extra rebuild reference step with no canonical target is refused | A rejected approval receipt refuses review | boundary |
| An extra rebuild reference step with no canonical target is refused | A required approval policy refuses an adopted rebuild review without a receipt | variant |
| An extra rebuild reference step with no canonical target is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| An extra rebuild reference step with no canonical target is refused | An approval receipt with an unsupported digest version is refused | boundary |
| An extra rebuild reference step with no canonical target is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| An extra rebuild reference step with no canonical target is refused | An unreadable approval receipt refuses review | boundary |
| An extra rebuild reference step with no canonical target is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| An extra rebuild reference step with no canonical target is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| An independent review by a different context is accepted | A backend-only declared change requires no approval receipt under a required policy | boundary |
| An independent review by a different context is accepted | A declared cli change passes review under a required approval policy | boundary |
| An independent review by a different context is accepted | A declared none project passes review under a required approval policy | boundary |
| An independent review by a different context is accepted | A declared visual change with an approved receipt passes review when required | boundary |
| An independent review by a different context is accepted | A legacy project passes review under a required approval policy | boundary |
| An independent review by a different context is accepted | A mid-change edit cannot enable a required policy for an existing change | boundary |
| An independent review by a different context is accepted | A project without the visual approval policy key requires no approval receipt | boundary |
| An independent review by a different context is accepted | An approved adopted rebuild passes review when approval is required | boundary |
| An independent review by a different context is accepted | An explicit optional approval policy requires no approval receipt | boundary |
| An independent review by a different context is accepted | Archive accepts a declared visual change with a required approved receipt | boundary |
| An independent review by a different context is accepted | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| An independent review by a different context is accepted | Non-approved inputs do not invalidate the approval receipt | boundary |
| An independent review by a different context is accepted | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| An invalid declaration is refused without rewriting configuration | An invalid visual approval policy is refused without rewriting configuration | boundary |
| An unembedded canonical reference file is refused as an orphan | A backend-only declared change cannot request visual approval | boundary |
| An unembedded canonical reference file is refused as an orphan | A declared non-visual project cannot request visual approval | boundary |
| An unembedded canonical reference file is refused as an orphan | A legacy project cannot request visual approval | boundary |
| An unembedded canonical reference file is refused as an orphan | A malformed approval receipt refuses review | boundary |
| An unembedded canonical reference file is refused as an orphan | A mid-change edit cannot disable a required approval policy | boundary |
| An unembedded canonical reference file is refused as an orphan | A rejected approval receipt refuses review | boundary |
| An unembedded canonical reference file is refused as an orphan | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| An unembedded canonical reference file is refused as an orphan | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| An unembedded canonical reference file is refused as an orphan | An approval receipt with an unsupported digest version is refused | boundary |
| An unembedded canonical reference file is refused as an orphan | An approval receipt with an unsupported or mismatched field is refused | boundary |
| An unembedded canonical reference file is refused as an orphan | An unreadable approval receipt refuses review | boundary |
| An unembedded canonical reference file is refused as an orphan | The approval policy is core configuration and works without the ISE addon | boundary |
| An unembedded canonical reference file is refused as an orphan | The visual approval policy is refused in givn/ise.yaml | boundary |
| An unknown persona disposition is refused | A backend-only declared change cannot request visual approval | boundary |
| An unknown persona disposition is refused | A declared non-visual project cannot request visual approval | boundary |
| An unknown persona disposition is refused | A legacy project cannot request visual approval | boundary |
| An unknown persona disposition is refused | A malformed approval receipt refuses review | variant |
| An unknown persona disposition is refused | A mid-change edit cannot disable a required approval policy | boundary |
| An unknown persona disposition is refused | A rejected approval receipt refuses review | variant |
| An unknown persona disposition is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| An unknown persona disposition is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| An unknown persona disposition is refused | An approval receipt with an unsupported digest version is refused | variant |
| An unknown persona disposition is refused | An approval receipt with an unsupported or mismatched field is refused | variant |
| An unknown persona disposition is refused | An unreadable approval receipt refuses review | variant |
| An unknown persona disposition is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| An unknown persona disposition is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| An unlisted removed canonical reference is refused as an orphan | A backend-only declared change cannot request visual approval | boundary |
| An unlisted removed canonical reference is refused as an orphan | A declared non-visual project cannot request visual approval | boundary |
| An unlisted removed canonical reference is refused as an orphan | A legacy project cannot request visual approval | boundary |
| An unlisted removed canonical reference is refused as an orphan | A malformed approval receipt refuses review | boundary |
| An unlisted removed canonical reference is refused as an orphan | A mid-change edit cannot disable a required approval policy | boundary |
| An unlisted removed canonical reference is refused as an orphan | A rejected approval receipt refuses review | boundary |
| An unlisted removed canonical reference is refused as an orphan | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| An unlisted removed canonical reference is refused as an orphan | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| An unlisted removed canonical reference is refused as an orphan | An approval receipt with an unsupported digest version is refused | boundary |
| An unlisted removed canonical reference is refused as an orphan | An approval receipt with an unsupported or mismatched field is refused | boundary |
| An unlisted removed canonical reference is refused as an orphan | An unreadable approval receipt refuses review | boundary |
| An unlisted removed canonical reference is refused as an orphan | The approval policy is core configuration and works without the ISE addon | boundary |
| An unlisted removed canonical reference is refused as an orphan | The visual approval policy is refused in givn/ise.yaml | boundary |
| An unreadable visual approval request refuses a decision | A decision with a missing visual approval digest input is refused | variant |
| An unrecognized Rebuild finding outcome is refused | A backend-only declared change cannot request visual approval | boundary |
| An unrecognized Rebuild finding outcome is refused | A declared non-visual project cannot request visual approval | boundary |
| An unrecognized Rebuild finding outcome is refused | A legacy project cannot request visual approval | boundary |
| An unrecognized Rebuild finding outcome is refused | A malformed approval receipt refuses review | boundary |
| An unrecognized Rebuild finding outcome is refused | A mid-change edit cannot disable a required approval policy | boundary |
| An unrecognized Rebuild finding outcome is refused | A rejected approval receipt refuses review | boundary |
| An unrecognized Rebuild finding outcome is refused | A required approval policy refuses an adopted rebuild review without a receipt | variant |
| An unrecognized Rebuild finding outcome is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| An unrecognized Rebuild finding outcome is refused | An approval receipt with an unsupported digest version is refused | boundary |
| An unrecognized Rebuild finding outcome is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| An unrecognized Rebuild finding outcome is refused | An unreadable approval receipt refuses review | boundary |
| An unrecognized Rebuild finding outcome is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| An unrecognized Rebuild finding outcome is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| An unsupported approval channel is refused | A decision with a missing visual approval digest input is refused | variant |
| An unsupported approval channel is refused | A malformed or mismatched visual approval request refuses a decision | variant |
| An unsupported approval channel is refused | A malformed visual approval request refuses a decision | variant |
| An unsupported approval channel is refused | A tty approval channel requires an interactive terminal | variant |
| An unsupported approval channel is refused | An unreadable visual approval request refuses a decision | variant |
| An unverified visual verdict cannot pass a declared visual change | A backend-only declared change cannot request visual approval | boundary |
| An unverified visual verdict cannot pass a declared visual change | A declared non-visual project cannot request visual approval | boundary |
| An unverified visual verdict cannot pass a declared visual change | A legacy project cannot request visual approval | boundary |
| An unverified visual verdict cannot pass a declared visual change | A malformed approval receipt refuses review | variant |
| An unverified visual verdict cannot pass a declared visual change | A mid-change edit cannot disable a required approval policy | boundary |
| An unverified visual verdict cannot pass a declared visual change | A rejected approval receipt refuses review | variant |
| An unverified visual verdict cannot pass a declared visual change | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| An unverified visual verdict cannot pass a declared visual change | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| An unverified visual verdict cannot pass a declared visual change | An approval receipt with an unsupported digest version is refused | variant |
| An unverified visual verdict cannot pass a declared visual change | An approval receipt with an unsupported or mismatched field is refused | variant |
| An unverified visual verdict cannot pass a declared visual change | An unreadable approval receipt refuses review | variant |
| An unverified visual verdict cannot pass a declared visual change | The approval policy is core configuration and works without the ISE addon | boundary |
| An unverified visual verdict cannot pass a declared visual change | The visual approval policy is refused in givn/ise.yaml | boundary |
| An unverified visual verdict cannot pass review | A backend-only declared change cannot request visual approval | boundary |
| An unverified visual verdict cannot pass review | A declared non-visual project cannot request visual approval | boundary |
| An unverified visual verdict cannot pass review | A legacy project cannot request visual approval | boundary |
| An unverified visual verdict cannot pass review | A malformed approval receipt refuses review | variant |
| An unverified visual verdict cannot pass review | A mid-change edit cannot disable a required approval policy | boundary |
| An unverified visual verdict cannot pass review | A rejected approval receipt refuses review | variant |
| An unverified visual verdict cannot pass review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| An unverified visual verdict cannot pass review | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| An unverified visual verdict cannot pass review | An approval receipt with an unsupported digest version is refused | variant |
| An unverified visual verdict cannot pass review | An approval receipt with an unsupported or mismatched field is refused | variant |
| An unverified visual verdict cannot pass review | An unreadable approval receipt refuses review | variant |
| An unverified visual verdict cannot pass review | The approval policy is core configuration and works without the ISE addon | boundary |
| An unverified visual verdict cannot pass review | The visual approval policy is refused in givn/ise.yaml | boundary |
| Archive accepts a backend-only declared change without promotion | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Archive accepts a backend-only declared change without promotion | A declared cli change passes review under a required approval policy | boundary |
| Archive accepts a backend-only declared change without promotion | A declared none project passes review under a required approval policy | boundary |
| Archive accepts a backend-only declared change without promotion | A declared visual change with an approved receipt passes review when required | boundary |
| Archive accepts a backend-only declared change without promotion | A legacy project passes review under a required approval policy | boundary |
| Archive accepts a backend-only declared change without promotion | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Archive accepts a backend-only declared change without promotion | A project without the visual approval policy key requires no approval receipt | boundary |
| Archive accepts a backend-only declared change without promotion | An approved adopted rebuild passes review when approval is required | boundary |
| Archive accepts a backend-only declared change without promotion | An explicit optional approval policy requires no approval receipt | boundary |
| Archive accepts a backend-only declared change without promotion | Archive accepts a declared visual change with a required approved receipt | boundary |
| Archive accepts a backend-only declared change without promotion | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Archive accepts a backend-only declared change without promotion | Non-approved inputs do not invalidate the approval receipt | boundary |
| Archive accepts a backend-only declared change without promotion | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A declared cli change passes review under a required approval policy | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A declared none project passes review under a required approval policy | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A declared visual change with an approved receipt passes review when required | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A legacy project passes review under a required approval policy | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A project without the visual approval policy key requires no approval receipt | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | An approved adopted rebuild passes review when approval is required | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | An explicit optional approval policy requires no approval receipt | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | Archive accepts a declared visual change with a required approved receipt | variant |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | Archive resume accepts a declared visual change with a required approved receipt | variant |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | Non-approved inputs do not invalidate the approval receipt | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Archive accepts a declared visual change with a required approved receipt | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Archive accepts a declared visual change with a required approved receipt | A declared cli change passes review under a required approval policy | boundary |
| Archive accepts a declared visual change with a required approved receipt | A declared none project passes review under a required approval policy | boundary |
| Archive accepts a declared visual change with a required approved receipt | A declared visual change with an approved receipt passes review when required | boundary |
| Archive accepts a declared visual change with a required approved receipt | A legacy project passes review under a required approval policy | boundary |
| Archive accepts a declared visual change with a required approved receipt | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Archive accepts a declared visual change with a required approved receipt | A project without the visual approval policy key requires no approval receipt | boundary |
| Archive accepts a declared visual change with a required approved receipt | An approved adopted rebuild passes review when approval is required | boundary |
| Archive accepts a declared visual change with a required approved receipt | An explicit optional approval policy requires no approval receipt | boundary |
| Archive accepts a declared visual change with a required approved receipt | Archive resume accepts a declared visual change with a required approved receipt | variant |
| Archive accepts a declared visual change with a required approved receipt | Non-approved inputs do not invalidate the approval receipt | boundary |
| Archive accepts a declared visual change with a required approved receipt | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | A backend-only declared change cannot request visual approval | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | A declared non-visual project cannot request visual approval | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | A legacy project cannot request visual approval | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | A malformed approval receipt refuses review | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | A mid-change edit cannot disable a required approval policy | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | A rejected approval receipt refuses review | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | An approval receipt with an unsupported digest version is refused | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | An unreadable approval receipt refuses review | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | The approval policy is core configuration and works without the ISE addon | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | The visual approval policy is refused in givn/ise.yaml | boundary |
| Archive keeps canonical references frozen for an ISE rebuild | Archive leaves canonical references unchanged for a discarded ISE rebuild | variant |
| Archive promotes an adopted ISE rebuild's fresh references | Archive promotes an approved adopted ISE rebuild behind a required approval receipt | variant |
| Archive refuses a change without a signed design-review | A required approval policy refuses review with only an agent PASS | boundary |
| Archive refuses a declared visual change whose approval receipt is stale | Archive refuses an adopted ISE rebuild without the required approval receipt | boundary |
| Archive refuses a declared visual change whose visual review gate fails | Archive refuses a declared visual change whose approval receipt is stale | variant |
| Archive refuses a declared visual change whose visual review gate fails | Archive refuses a declared visual change with a rejected approval receipt | variant |
| Archive refuses a declared visual change whose visual review gate fails | Archive refuses a declared visual change with a required approval policy and no receipt | variant |
| Archive refuses a declared visual change whose visual review gate fails | Archive refuses an adopted ISE rebuild without the required approval receipt | boundary |
| Archive refuses a declared visual change with a rejected approval receipt | Archive refuses a declared visual change whose approval receipt is stale | variant |
| Archive refuses a declared visual change with a rejected approval receipt | Archive refuses an adopted ISE rebuild without the required approval receipt | boundary |
| Archive refuses a declared visual change with a required approval policy and no receipt | Archive refuses a declared visual change whose approval receipt is stale | variant |
| Archive refuses a declared visual change with a required approval policy and no receipt | Archive refuses a declared visual change with a rejected approval receipt | variant |
| Archive refuses a declared visual change with a required approval policy and no receipt | Archive refuses an adopted ISE rebuild without the required approval receipt | boundary |
| Archive refuses a promoted screen reference with missing evidence | A backend-only declared change cannot request visual approval | boundary |
| Archive refuses a promoted screen reference with missing evidence | A declared non-visual project cannot request visual approval | boundary |
| Archive refuses a promoted screen reference with missing evidence | A legacy project cannot request visual approval | boundary |
| Archive refuses a promoted screen reference with missing evidence | A malformed approval receipt refuses review | boundary |
| Archive refuses a promoted screen reference with missing evidence | A mid-change edit cannot disable a required approval policy | boundary |
| Archive refuses a promoted screen reference with missing evidence | A rejected approval receipt refuses review | boundary |
| Archive refuses a promoted screen reference with missing evidence | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Archive refuses a promoted screen reference with missing evidence | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Archive refuses a promoted screen reference with missing evidence | An approval receipt with an unsupported digest version is refused | boundary |
| Archive refuses a promoted screen reference with missing evidence | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Archive refuses a promoted screen reference with missing evidence | An unreadable approval receipt refuses review | boundary |
| Archive refuses a promoted screen reference with missing evidence | The approval policy is core configuration and works without the ISE addon | boundary |
| Archive refuses a promoted screen reference with missing evidence | The visual approval policy is refused in givn/ise.yaml | boundary |
| Archive refuses a promotion whose reference is not embedded | A backend-only declared change cannot request visual approval | boundary |
| Archive refuses a promotion whose reference is not embedded | A declared non-visual project cannot request visual approval | boundary |
| Archive refuses a promotion whose reference is not embedded | A legacy project cannot request visual approval | boundary |
| Archive refuses a promotion whose reference is not embedded | A malformed approval receipt refuses review | boundary |
| Archive refuses a promotion whose reference is not embedded | A mid-change edit cannot disable a required approval policy | boundary |
| Archive refuses a promotion whose reference is not embedded | A rejected approval receipt refuses review | boundary |
| Archive refuses a promotion whose reference is not embedded | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Archive refuses a promotion whose reference is not embedded | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Archive refuses a promotion whose reference is not embedded | An approval receipt with an unsupported digest version is refused | boundary |
| Archive refuses a promotion whose reference is not embedded | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Archive refuses a promotion whose reference is not embedded | An unreadable approval receipt refuses review | boundary |
| Archive refuses a promotion whose reference is not embedded | The approval policy is core configuration and works without the ISE addon | boundary |
| Archive refuses a promotion whose reference is not embedded | The visual approval policy is refused in givn/ise.yaml | boundary |
| Archive refuses a removed reference that does not exist | A backend-only declared change cannot request visual approval | boundary |
| Archive refuses a removed reference that does not exist | A declared non-visual project cannot request visual approval | boundary |
| Archive refuses a removed reference that does not exist | A legacy project cannot request visual approval | boundary |
| Archive refuses a removed reference that does not exist | A malformed approval receipt refuses review | boundary |
| Archive refuses a removed reference that does not exist | A mid-change edit cannot disable a required approval policy | boundary |
| Archive refuses a removed reference that does not exist | A rejected approval receipt refuses review | boundary |
| Archive refuses a removed reference that does not exist | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Archive refuses a removed reference that does not exist | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Archive refuses a removed reference that does not exist | An approval receipt with an unsupported digest version is refused | boundary |
| Archive refuses a removed reference that does not exist | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Archive refuses a removed reference that does not exist | An unreadable approval receipt refuses review | boundary |
| Archive refuses a removed reference that does not exist | The approval policy is core configuration and works without the ISE addon | boundary |
| Archive refuses a removed reference that does not exist | The visual approval policy is refused in givn/ise.yaml | boundary |
| Archive refuses a removed reference that is not a canonical path | A backend-only declared change cannot request visual approval | boundary |
| Archive refuses a removed reference that is not a canonical path | A declared non-visual project cannot request visual approval | boundary |
| Archive refuses a removed reference that is not a canonical path | A legacy project cannot request visual approval | boundary |
| Archive refuses a removed reference that is not a canonical path | A malformed approval receipt refuses review | boundary |
| Archive refuses a removed reference that is not a canonical path | A mid-change edit cannot disable a required approval policy | boundary |
| Archive refuses a removed reference that is not a canonical path | A rejected approval receipt refuses review | boundary |
| Archive refuses a removed reference that is not a canonical path | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Archive refuses a removed reference that is not a canonical path | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Archive refuses a removed reference that is not a canonical path | An approval receipt with an unsupported digest version is refused | boundary |
| Archive refuses a removed reference that is not a canonical path | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Archive refuses a removed reference that is not a canonical path | An unreadable approval receipt refuses review | boundary |
| Archive refuses a removed reference that is not a canonical path | The approval policy is core configuration and works without the ISE addon | boundary |
| Archive refuses a removed reference that is not a canonical path | The visual approval policy is refused in givn/ise.yaml | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A declared cli change passes review under a required approval policy | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A declared none project passes review under a required approval policy | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A declared visual change with an approved receipt passes review when required | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A legacy project passes review under a required approval policy | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A project without the visual approval policy key requires no approval receipt | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | An approved adopted rebuild passes review when approval is required | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | An explicit optional approval policy requires no approval receipt | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | Non-approved inputs do not invalidate the approval receipt | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Canonical policy requires the visual baseline at every assertion | Review guidance serves the agent-mediated visual approval flow | boundary |
| Canonical policy uses transcripts for terminal interfaces | Review guidance serves ISE rebuild approval rules while ISE is effective | boundary |
| Change-scoped lint refuses a legacy field in a declared project | A required approval policy refuses review with only an agent PASS | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | A backend-only declared change cannot request visual approval | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | A declared non-visual project cannot request visual approval | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | A legacy project cannot request visual approval | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | A malformed approval receipt refuses review | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | A mid-change edit cannot disable a required approval policy | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | A rejected approval receipt refuses review | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | An approval receipt with an unsupported digest version is refused | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | An unreadable approval receipt refuses review | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | The approval policy is core configuration and works without the ISE addon | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | The visual approval policy is refused in givn/ise.yaml | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | A backend-only declared change cannot request visual approval | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | A declared non-visual project cannot request visual approval | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | A legacy project cannot request visual approval | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | A malformed approval receipt refuses review | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | A mid-change edit cannot disable a required approval policy | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | A rejected approval receipt refuses review | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | An approval receipt with an unsupported digest version is refused | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | An unreadable approval receipt refuses review | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | The approval policy is core configuration and works without the ISE addon | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check design refuses a rebuild without a rebuild execution value | A backend-only declared change cannot request visual approval | boundary |
| Check design refuses a rebuild without a rebuild execution value | A declared non-visual project cannot request visual approval | boundary |
| Check design refuses a rebuild without a rebuild execution value | A legacy project cannot request visual approval | boundary |
| Check design refuses a rebuild without a rebuild execution value | A malformed approval receipt refuses review | boundary |
| Check design refuses a rebuild without a rebuild execution value | A mid-change edit cannot disable a required approval policy | boundary |
| Check design refuses a rebuild without a rebuild execution value | A rejected approval receipt refuses review | boundary |
| Check design refuses a rebuild without a rebuild execution value | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check design refuses a rebuild without a rebuild execution value | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check design refuses a rebuild without a rebuild execution value | An approval receipt with an unsupported digest version is refused | boundary |
| Check design refuses a rebuild without a rebuild execution value | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check design refuses a rebuild without a rebuild execution value | An unreadable approval receipt refuses review | boundary |
| Check design refuses a rebuild without a rebuild execution value | The approval policy is core configuration and works without the ISE addon | boundary |
| Check design refuses a rebuild without a rebuild execution value | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check design refuses a rebuild without targets | A backend-only declared change cannot request visual approval | boundary |
| Check design refuses a rebuild without targets | A declared non-visual project cannot request visual approval | boundary |
| Check design refuses a rebuild without targets | A legacy project cannot request visual approval | boundary |
| Check design refuses a rebuild without targets | A malformed approval receipt refuses review | boundary |
| Check design refuses a rebuild without targets | A mid-change edit cannot disable a required approval policy | boundary |
| Check design refuses a rebuild without targets | A rejected approval receipt refuses review | boundary |
| Check design refuses a rebuild without targets | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check design refuses a rebuild without targets | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check design refuses a rebuild without targets | An approval receipt with an unsupported digest version is refused | boundary |
| Check design refuses a rebuild without targets | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check design refuses a rebuild without targets | An unreadable approval receipt refuses review | boundary |
| Check design refuses a rebuild without targets | The approval policy is core configuration and works without the ISE addon | boundary |
| Check design refuses a rebuild without targets | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check design refuses a repeated decision line | A backend-only declared change cannot request visual approval | boundary |
| Check design refuses a repeated decision line | A declared non-visual project cannot request visual approval | boundary |
| Check design refuses a repeated decision line | A legacy project cannot request visual approval | boundary |
| Check design refuses a repeated decision line | A malformed approval receipt refuses review | boundary |
| Check design refuses a repeated decision line | A mid-change edit cannot disable a required approval policy | boundary |
| Check design refuses a repeated decision line | A rejected approval receipt refuses review | boundary |
| Check design refuses a repeated decision line | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check design refuses a repeated decision line | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check design refuses a repeated decision line | An approval receipt with an unsupported digest version is refused | boundary |
| Check design refuses a repeated decision line | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check design refuses a repeated decision line | An unreadable approval receipt refuses review | boundary |
| Check design refuses a repeated decision line | The approval policy is core configuration and works without the ISE addon | boundary |
| Check design refuses a repeated decision line | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check design refuses a skip when the replaceable source is empty | A backend-only declared change cannot request visual approval | boundary |
| Check design refuses a skip when the replaceable source is empty | A declared non-visual project cannot request visual approval | boundary |
| Check design refuses a skip when the replaceable source is empty | A legacy project cannot request visual approval | boundary |
| Check design refuses a skip when the replaceable source is empty | A malformed approval receipt refuses review | boundary |
| Check design refuses a skip when the replaceable source is empty | A mid-change edit cannot disable a required approval policy | boundary |
| Check design refuses a skip when the replaceable source is empty | A rejected approval receipt refuses review | boundary |
| Check design refuses a skip when the replaceable source is empty | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check design refuses a skip when the replaceable source is empty | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check design refuses a skip when the replaceable source is empty | An approval receipt with an unsupported digest version is refused | boundary |
| Check design refuses a skip when the replaceable source is empty | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check design refuses a skip when the replaceable source is empty | An unreadable approval receipt refuses review | boundary |
| Check design refuses a skip when the replaceable source is empty | The approval policy is core configuration and works without the ISE addon | boundary |
| Check design refuses a skip when the replaceable source is empty | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check design refuses a skip with an empty reason | A backend-only declared change cannot request visual approval | boundary |
| Check design refuses a skip with an empty reason | A declared non-visual project cannot request visual approval | boundary |
| Check design refuses a skip with an empty reason | A legacy project cannot request visual approval | boundary |
| Check design refuses a skip with an empty reason | A malformed approval receipt refuses review | boundary |
| Check design refuses a skip with an empty reason | A mid-change edit cannot disable a required approval policy | boundary |
| Check design refuses a skip with an empty reason | A rejected approval receipt refuses review | boundary |
| Check design refuses a skip with an empty reason | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check design refuses a skip with an empty reason | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check design refuses a skip with an empty reason | An approval receipt with an unsupported digest version is refused | boundary |
| Check design refuses a skip with an empty reason | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check design refuses a skip with an empty reason | An unreadable approval receipt refuses review | boundary |
| Check design refuses a skip with an empty reason | The approval policy is core configuration and works without the ISE addon | boundary |
| Check design refuses a skip with an empty reason | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check design refuses a target outside the project | A required approval policy refuses review with only an agent PASS | boundary |
| Check design refuses an enforced change without a rebuild decision | A required approval policy refuses review with only an agent PASS | boundary |
| Check design refuses repeated skip reason lines | A backend-only declared change cannot request visual approval | boundary |
| Check design refuses repeated skip reason lines | A declared non-visual project cannot request visual approval | boundary |
| Check design refuses repeated skip reason lines | A legacy project cannot request visual approval | boundary |
| Check design refuses repeated skip reason lines | A malformed approval receipt refuses review | boundary |
| Check design refuses repeated skip reason lines | A mid-change edit cannot disable a required approval policy | boundary |
| Check design refuses repeated skip reason lines | A rejected approval receipt refuses review | boundary |
| Check design refuses repeated skip reason lines | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check design refuses repeated skip reason lines | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check design refuses repeated skip reason lines | An approval receipt with an unsupported digest version is refused | boundary |
| Check design refuses repeated skip reason lines | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check design refuses repeated skip reason lines | An unreadable approval receipt refuses review | boundary |
| Check design refuses repeated skip reason lines | The approval policy is core configuration and works without the ISE addon | boundary |
| Check design refuses repeated skip reason lines | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check design refuses repeated target and execution lines | A backend-only declared change cannot request visual approval | boundary |
| Check design refuses repeated target and execution lines | A declared non-visual project cannot request visual approval | boundary |
| Check design refuses repeated target and execution lines | A legacy project cannot request visual approval | boundary |
| Check design refuses repeated target and execution lines | A malformed approval receipt refuses review | boundary |
| Check design refuses repeated target and execution lines | A mid-change edit cannot disable a required approval policy | boundary |
| Check design refuses repeated target and execution lines | A rejected approval receipt refuses review | boundary |
| Check design refuses repeated target and execution lines | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check design refuses repeated target and execution lines | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check design refuses repeated target and execution lines | An approval receipt with an unsupported digest version is refused | boundary |
| Check design refuses repeated target and execution lines | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check design refuses repeated target and execution lines | An unreadable approval receipt refuses review | boundary |
| Check design refuses repeated target and execution lines | The approval policy is core configuration and works without the ISE addon | boundary |
| Check design refuses repeated target and execution lines | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A declared cli change passes review under a required approval policy | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A declared none project passes review under a required approval policy | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A declared visual change with an approved receipt passes review when required | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A legacy project passes review under a required approval policy | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A project without the visual approval policy key requires no approval receipt | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | An approved adopted rebuild passes review when approval is required | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | An explicit optional approval policy requires no approval receipt | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | Archive accepts a declared visual change with a required approved receipt | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | Non-approved inputs do not invalidate the approval receipt | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A declared cli change passes review under a required approval policy | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A declared none project passes review under a required approval policy | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A declared visual change with an approved receipt passes review when required | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A legacy project passes review under a required approval policy | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A project without the visual approval policy key requires no approval receipt | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | An approved adopted rebuild passes review when approval is required | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | An explicit optional approval policy requires no approval receipt | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | Archive accepts a declared visual change with a required approved receipt | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | Non-approved inputs do not invalidate the approval receipt | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Check review accepts a truncated command label with structured evidence | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Check review accepts a truncated command label with structured evidence | A declared cli change passes review under a required approval policy | boundary |
| Check review accepts a truncated command label with structured evidence | A declared none project passes review under a required approval policy | boundary |
| Check review accepts a truncated command label with structured evidence | A declared visual change with an approved receipt passes review when required | boundary |
| Check review accepts a truncated command label with structured evidence | A legacy project passes review under a required approval policy | boundary |
| Check review accepts a truncated command label with structured evidence | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Check review accepts a truncated command label with structured evidence | A project without the visual approval policy key requires no approval receipt | boundary |
| Check review accepts a truncated command label with structured evidence | An approved adopted rebuild passes review when approval is required | boundary |
| Check review accepts a truncated command label with structured evidence | An explicit optional approval policy requires no approval receipt | boundary |
| Check review accepts a truncated command label with structured evidence | Archive accepts a declared visual change with a required approved receipt | boundary |
| Check review accepts a truncated command label with structured evidence | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Check review accepts a truncated command label with structured evidence | Non-approved inputs do not invalidate the approval receipt | boundary |
| Check review accepts a truncated command label with structured evidence | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Check review accepts a whole-system clean for a component rebuild | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Check review accepts a whole-system clean for a component rebuild | A declared cli change passes review under a required approval policy | boundary |
| Check review accepts a whole-system clean for a component rebuild | A declared none project passes review under a required approval policy | boundary |
| Check review accepts a whole-system clean for a component rebuild | A declared visual change with an approved receipt passes review when required | boundary |
| Check review accepts a whole-system clean for a component rebuild | A legacy project passes review under a required approval policy | boundary |
| Check review accepts a whole-system clean for a component rebuild | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Check review accepts a whole-system clean for a component rebuild | A project without the visual approval policy key requires no approval receipt | boundary |
| Check review accepts a whole-system clean for a component rebuild | An approved adopted rebuild passes review when approval is required | boundary |
| Check review accepts a whole-system clean for a component rebuild | An explicit optional approval policy requires no approval receipt | boundary |
| Check review accepts a whole-system clean for a component rebuild | Archive accepts a declared visual change with a required approved receipt | boundary |
| Check review accepts a whole-system clean for a component rebuild | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Check review accepts a whole-system clean for a component rebuild | Non-approved inputs do not invalidate the approval receipt | boundary |
| Check review accepts a whole-system clean for a component rebuild | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Check review refuses a change without the enforced decision | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a change without the enforced decision | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a change without the enforced decision | A legacy project cannot request visual approval | boundary |
| Check review refuses a change without the enforced decision | A malformed approval receipt refuses review | boundary |
| Check review refuses a change without the enforced decision | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a change without the enforced decision | A rejected approval receipt refuses review | boundary |
| Check review refuses a change without the enforced decision | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a change without the enforced decision | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a change without the enforced decision | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a change without the enforced decision | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a change without the enforced decision | An unreadable approval receipt refuses review | boundary |
| Check review refuses a change without the enforced decision | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a change without the enforced decision | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a check before the clean | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a check before the clean | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a check before the clean | A legacy project cannot request visual approval | boundary |
| Check review refuses a check before the clean | A malformed approval receipt refuses review | boundary |
| Check review refuses a check before the clean | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a check before the clean | A rejected approval receipt refuses review | boundary |
| Check review refuses a check before the clean | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a check before the clean | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a check before the clean | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a check before the clean | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a check before the clean | An unreadable approval receipt refuses review | boundary |
| Check review refuses a check before the clean | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a check before the clean | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a clean with no removed files | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a clean with no removed files | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a clean with no removed files | A legacy project cannot request visual approval | boundary |
| Check review refuses a clean with no removed files | A malformed approval receipt refuses review | boundary |
| Check review refuses a clean with no removed files | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a clean with no removed files | A rejected approval receipt refuses review | boundary |
| Check review refuses a clean with no removed files | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a clean with no removed files | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a clean with no removed files | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a clean with no removed files | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a clean with no removed files | An unreadable approval receipt refuses review | boundary |
| Check review refuses a clean with no removed files | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a clean with no removed files | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a dry-run clean | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a dry-run clean | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a dry-run clean | A legacy project cannot request visual approval | boundary |
| Check review refuses a dry-run clean | A malformed approval receipt refuses review | boundary |
| Check review refuses a dry-run clean | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a dry-run clean | A rejected approval receipt refuses review | boundary |
| Check review refuses a dry-run clean | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a dry-run clean | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a dry-run clean | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a dry-run clean | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a dry-run clean | An unreadable approval receipt refuses review | boundary |
| Check review refuses a dry-run clean | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a dry-run clean | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a failed check command | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a failed check command | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a failed check command | A legacy project cannot request visual approval | boundary |
| Check review refuses a failed check command | A malformed approval receipt refuses review | boundary |
| Check review refuses a failed check command | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a failed check command | A rejected approval receipt refuses review | boundary |
| Check review refuses a failed check command | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a failed check command | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a failed check command | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a failed check command | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a failed check command | An unreadable approval receipt refuses review | boundary |
| Check review refuses a failed check command | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a failed check command | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a mismatched skip reason | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a mismatched skip reason | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a mismatched skip reason | A legacy project cannot request visual approval | boundary |
| Check review refuses a mismatched skip reason | A malformed approval receipt refuses review | boundary |
| Check review refuses a mismatched skip reason | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a mismatched skip reason | A rejected approval receipt refuses review | boundary |
| Check review refuses a mismatched skip reason | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a mismatched skip reason | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a mismatched skip reason | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a mismatched skip reason | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a mismatched skip reason | An unreadable approval receipt refuses review | boundary |
| Check review refuses a mismatched skip reason | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a mismatched skip reason | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a name-only session record | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a name-only session record | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a name-only session record | A legacy project cannot request visual approval | boundary |
| Check review refuses a name-only session record | A malformed approval receipt refuses review | boundary |
| Check review refuses a name-only session record | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a name-only session record | A rejected approval receipt refuses review | boundary |
| Check review refuses a name-only session record | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a name-only session record | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a name-only session record | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a name-only session record | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a name-only session record | An unreadable approval receipt refuses review | boundary |
| Check review refuses a name-only session record | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a name-only session record | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a rebuild without check evidence | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a rebuild without check evidence | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a rebuild without check evidence | A legacy project cannot request visual approval | boundary |
| Check review refuses a rebuild without check evidence | A malformed approval receipt refuses review | boundary |
| Check review refuses a rebuild without check evidence | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a rebuild without check evidence | A rejected approval receipt refuses review | boundary |
| Check review refuses a rebuild without check evidence | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a rebuild without check evidence | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a rebuild without check evidence | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a rebuild without check evidence | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a rebuild without check evidence | An unreadable approval receipt refuses review | boundary |
| Check review refuses a rebuild without check evidence | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a rebuild without check evidence | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a rebuild without clean evidence | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a rebuild without clean evidence | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a rebuild without clean evidence | A legacy project cannot request visual approval | boundary |
| Check review refuses a rebuild without clean evidence | A malformed approval receipt refuses review | boundary |
| Check review refuses a rebuild without clean evidence | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a rebuild without clean evidence | A rejected approval receipt refuses review | boundary |
| Check review refuses a rebuild without clean evidence | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a rebuild without clean evidence | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a rebuild without clean evidence | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a rebuild without clean evidence | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a rebuild without clean evidence | An unreadable approval receipt refuses review | boundary |
| Check review refuses a rebuild without clean evidence | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a rebuild without clean evidence | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a session record from another change | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a session record from another change | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a session record from another change | A legacy project cannot request visual approval | boundary |
| Check review refuses a session record from another change | A malformed approval receipt refuses review | boundary |
| Check review refuses a session record from another change | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a session record from another change | A rejected approval receipt refuses review | boundary |
| Check review refuses a session record from another change | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a session record from another change | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a session record from another change | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a session record from another change | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a session record from another change | An unreadable approval receipt refuses review | boundary |
| Check review refuses a session record from another change | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a session record from another change | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a skip confirmed only in design-review | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a skip confirmed only in design-review | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a skip confirmed only in design-review | A legacy project cannot request visual approval | boundary |
| Check review refuses a skip confirmed only in design-review | A malformed approval receipt refuses review | boundary |
| Check review refuses a skip confirmed only in design-review | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a skip confirmed only in design-review | A rejected approval receipt refuses review | boundary |
| Check review refuses a skip confirmed only in design-review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a skip confirmed only in design-review | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a skip confirmed only in design-review | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a skip confirmed only in design-review | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a skip confirmed only in design-review | An unreadable approval receipt refuses review | boundary |
| Check review refuses a skip confirmed only in design-review | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a skip confirmed only in design-review | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a skip confirmed only in review | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a skip confirmed only in review | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a skip confirmed only in review | A legacy project cannot request visual approval | boundary |
| Check review refuses a skip confirmed only in review | A malformed approval receipt refuses review | boundary |
| Check review refuses a skip confirmed only in review | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a skip confirmed only in review | A rejected approval receipt refuses review | boundary |
| Check review refuses a skip confirmed only in review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a skip confirmed only in review | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a skip confirmed only in review | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a skip confirmed only in review | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a skip confirmed only in review | An unreadable approval receipt refuses review | boundary |
| Check review refuses a skip confirmed only in review | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a skip confirmed only in review | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a skip without the reviewed confirmation | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a skip without the reviewed confirmation | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a skip without the reviewed confirmation | A legacy project cannot request visual approval | boundary |
| Check review refuses a skip without the reviewed confirmation | A malformed approval receipt refuses review | boundary |
| Check review refuses a skip without the reviewed confirmation | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a skip without the reviewed confirmation | A rejected approval receipt refuses review | boundary |
| Check review refuses a skip without the reviewed confirmation | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a skip without the reviewed confirmation | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a skip without the reviewed confirmation | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a skip without the reviewed confirmation | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a skip without the reviewed confirmation | An unreadable approval receipt refuses review | boundary |
| Check review refuses a skip without the reviewed confirmation | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a skip without the reviewed confirmation | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses a subagent record from another change | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses a subagent record from another change | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses a subagent record from another change | A legacy project cannot request visual approval | boundary |
| Check review refuses a subagent record from another change | A malformed approval receipt refuses review | boundary |
| Check review refuses a subagent record from another change | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses a subagent record from another change | A rejected approval receipt refuses review | boundary |
| Check review refuses a subagent record from another change | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses a subagent record from another change | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses a subagent record from another change | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses a subagent record from another change | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses a subagent record from another change | An unreadable approval receipt refuses review | boundary |
| Check review refuses a subagent record from another change | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses a subagent record from another change | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses check evidence with different declared targets | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses check evidence with different declared targets | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses check evidence with different declared targets | A legacy project cannot request visual approval | boundary |
| Check review refuses check evidence with different declared targets | A malformed approval receipt refuses review | boundary |
| Check review refuses check evidence with different declared targets | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses check evidence with different declared targets | A rejected approval receipt refuses review | boundary |
| Check review refuses check evidence with different declared targets | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses check evidence with different declared targets | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses check evidence with different declared targets | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses check evidence with different declared targets | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses check evidence with different declared targets | An unreadable approval receipt refuses review | boundary |
| Check review refuses check evidence with different declared targets | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses check evidence with different declared targets | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | A legacy project cannot request visual approval | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | A malformed approval receipt refuses review | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | A rejected approval receipt refuses review | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | An unreadable approval receipt refuses review | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review refuses targeted evidence without a matching command | A backend-only declared change cannot request visual approval | boundary |
| Check review refuses targeted evidence without a matching command | A declared non-visual project cannot request visual approval | boundary |
| Check review refuses targeted evidence without a matching command | A legacy project cannot request visual approval | boundary |
| Check review refuses targeted evidence without a matching command | A malformed approval receipt refuses review | boundary |
| Check review refuses targeted evidence without a matching command | A mid-change edit cannot disable a required approval policy | boundary |
| Check review refuses targeted evidence without a matching command | A rejected approval receipt refuses review | boundary |
| Check review refuses targeted evidence without a matching command | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review refuses targeted evidence without a matching command | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review refuses targeted evidence without a matching command | An approval receipt with an unsupported digest version is refused | boundary |
| Check review refuses targeted evidence without a matching command | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review refuses targeted evidence without a matching command | An unreadable approval receipt refuses review | boundary |
| Check review refuses targeted evidence without a matching command | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review refuses targeted evidence without a matching command | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | A backend-only declared change cannot request visual approval | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | A declared non-visual project cannot request visual approval | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | A legacy project cannot request visual approval | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | A malformed approval receipt refuses review | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | A mid-change edit cannot disable a required approval policy | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | A rejected approval receipt refuses review | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | An approval receipt with an unsupported digest version is refused | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | An unreadable approval receipt refuses review | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | The approval policy is core configuration and works without the ISE addon | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | The visual approval policy is refused in givn/ise.yaml | boundary |
| Check tasks blocked when delta spec has @wip | A backend-only declared change cannot request visual approval | boundary |
| Check tasks blocked when delta spec has @wip | A declared non-visual project cannot request visual approval | boundary |
| Check tasks blocked when delta spec has @wip | A legacy project cannot request visual approval | boundary |
| Check tasks blocked when delta spec has @wip | A malformed approval receipt refuses review | boundary |
| Check tasks blocked when delta spec has @wip | A mid-change edit cannot disable a required approval policy | boundary |
| Check tasks blocked when delta spec has @wip | A rejected approval receipt refuses review | boundary |
| Check tasks blocked when delta spec has @wip | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Check tasks blocked when delta spec has @wip | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Check tasks blocked when delta spec has @wip | An approval receipt with an unsupported digest version is refused | boundary |
| Check tasks blocked when delta spec has @wip | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Check tasks blocked when delta spec has @wip | An unreadable approval receipt refuses review | boundary |
| Check tasks blocked when delta spec has @wip | The approval policy is core configuration and works without the ISE addon | boundary |
| Check tasks blocked when delta spec has @wip | The visual approval policy is refused in givn/ise.yaml | boundary |
| Consumer declares user interfaces and the visual contract gates become active | A backend-only declared change cannot request visual approval | boundary |
| Consumer declares user interfaces and the visual contract gates become active | A declared non-visual project cannot request visual approval | boundary |
| Consumer declares user interfaces and the visual contract gates become active | A legacy project cannot request visual approval | boundary |
| Consumer declares user interfaces and the visual contract gates become active | A malformed approval receipt refuses review | boundary |
| Consumer declares user interfaces and the visual contract gates become active | A mid-change edit cannot disable a required approval policy | boundary |
| Consumer declares user interfaces and the visual contract gates become active | A rejected approval receipt refuses review | boundary |
| Consumer declares user interfaces and the visual contract gates become active | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Consumer declares user interfaces and the visual contract gates become active | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Consumer declares user interfaces and the visual contract gates become active | An approval receipt with an unsupported digest version is refused | boundary |
| Consumer declares user interfaces and the visual contract gates become active | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Consumer declares user interfaces and the visual contract gates become active | An unreadable approval receipt refuses review | boundary |
| Consumer declares user interfaces and the visual contract gates become active | The approval policy is core configuration and works without the ISE addon | boundary |
| Consumer declares user interfaces and the visual contract gates become active | The visual approval policy is refused in givn/ise.yaml | boundary |
| Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared | A discarded rebuild review proceeds without an approval receipt when policy is required | variant |
| Consumer records a visual reference step and validates its canonical path | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Consumer records a visual reference step and validates its canonical path | A declared cli change passes review under a required approval policy | boundary |
| Consumer records a visual reference step and validates its canonical path | A declared none project passes review under a required approval policy | boundary |
| Consumer records a visual reference step and validates its canonical path | A declared visual change with an approved receipt passes review when required | boundary |
| Consumer records a visual reference step and validates its canonical path | A legacy project passes review under a required approval policy | boundary |
| Consumer records a visual reference step and validates its canonical path | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Consumer records a visual reference step and validates its canonical path | A project without the visual approval policy key requires no approval receipt | boundary |
| Consumer records a visual reference step and validates its canonical path | An approved adopted rebuild passes review when approval is required | boundary |
| Consumer records a visual reference step and validates its canonical path | An explicit optional approval policy requires no approval receipt | boundary |
| Consumer records a visual reference step and validates its canonical path | Archive accepts a declared visual change with a required approved receipt | boundary |
| Consumer records a visual reference step and validates its canonical path | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Consumer records a visual reference step and validates its canonical path | Non-approved inputs do not invalidate the approval receipt | boundary |
| Consumer records a visual reference step and validates its canonical path | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Design guidance keeps improvements inside the style | Review guidance serves ISE rebuild approval rules while ISE is effective | boundary |
| Design guidance requires a driver for every Web UI matrix row | Review guidance serves ISE rebuild approval rules while ISE is effective | boundary |
| Design review and final review may record different reviewer contexts | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Design review and final review may record different reviewer contexts | A declared cli change passes review under a required approval policy | boundary |
| Design review and final review may record different reviewer contexts | A declared none project passes review under a required approval policy | boundary |
| Design review and final review may record different reviewer contexts | A declared visual change with an approved receipt passes review when required | boundary |
| Design review and final review may record different reviewer contexts | A legacy project passes review under a required approval policy | boundary |
| Design review and final review may record different reviewer contexts | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Design review and final review may record different reviewer contexts | A project without the visual approval policy key requires no approval receipt | boundary |
| Design review and final review may record different reviewer contexts | An approved adopted rebuild passes review when approval is required | boundary |
| Design review and final review may record different reviewer contexts | An explicit optional approval policy requires no approval receipt | boundary |
| Design review and final review may record different reviewer contexts | Archive accepts a declared visual change with a required approved receipt | boundary |
| Design review and final review may record different reviewer contexts | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Design review and final review may record different reviewer contexts | Non-approved inputs do not invalidate the approval receipt | boundary |
| Design review and final review may record different reviewer contexts | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Detail mode — unknown change errors | A backend-only declared change cannot request visual approval | boundary |
| Detail mode — unknown change errors | A declared non-visual project cannot request visual approval | boundary |
| Detail mode — unknown change errors | A legacy project cannot request visual approval | boundary |
| Detail mode — unknown change errors | A malformed approval receipt refuses review | boundary |
| Detail mode — unknown change errors | A mid-change edit cannot disable a required approval policy | boundary |
| Detail mode — unknown change errors | A rejected approval receipt refuses review | boundary |
| Detail mode — unknown change errors | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Detail mode — unknown change errors | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Detail mode — unknown change errors | An approval receipt with an unsupported digest version is refused | boundary |
| Detail mode — unknown change errors | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Detail mode — unknown change errors | An unreadable approval receipt refuses review | boundary |
| Detail mode — unknown change errors | The approval policy is core configuration and works without the ISE addon | boundary |
| Detail mode — unknown change errors | The visual approval policy is refused in givn/ise.yaml | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | A backend-only declared change cannot request visual approval | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | A declared non-visual project cannot request visual approval | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | A legacy project cannot request visual approval | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | A malformed approval receipt refuses review | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | A mid-change edit cannot disable a required approval policy | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | A rejected approval receipt refuses review | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | An approval receipt with an unsupported digest version is refused | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | An unreadable approval receipt refuses review | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | The approval policy is core configuration and works without the ISE addon | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | The visual approval policy is refused in givn/ise.yaml | boundary |
| Id ending with a hyphen is rejected | A backend-only declared change cannot request visual approval | boundary |
| Id ending with a hyphen is rejected | A declared non-visual project cannot request visual approval | boundary |
| Id ending with a hyphen is rejected | A legacy project cannot request visual approval | boundary |
| Id ending with a hyphen is rejected | A malformed approval receipt refuses review | boundary |
| Id ending with a hyphen is rejected | A mid-change edit cannot disable a required approval policy | boundary |
| Id ending with a hyphen is rejected | A rejected approval receipt refuses review | boundary |
| Id ending with a hyphen is rejected | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Id ending with a hyphen is rejected | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Id ending with a hyphen is rejected | An approval receipt with an unsupported digest version is refused | boundary |
| Id ending with a hyphen is rejected | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Id ending with a hyphen is rejected | An unreadable approval receipt refuses review | boundary |
| Id ending with a hyphen is rejected | The approval policy is core configuration and works without the ISE addon | boundary |
| Id ending with a hyphen is rejected | The visual approval policy is refused in givn/ise.yaml | boundary |
| Id with a dot is rejected | A backend-only declared change cannot request visual approval | boundary |
| Id with a dot is rejected | A declared non-visual project cannot request visual approval | boundary |
| Id with a dot is rejected | A legacy project cannot request visual approval | boundary |
| Id with a dot is rejected | A malformed approval receipt refuses review | boundary |
| Id with a dot is rejected | A mid-change edit cannot disable a required approval policy | boundary |
| Id with a dot is rejected | A rejected approval receipt refuses review | boundary |
| Id with a dot is rejected | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Id with a dot is rejected | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Id with a dot is rejected | An approval receipt with an unsupported digest version is refused | boundary |
| Id with a dot is rejected | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Id with a dot is rejected | An unreadable approval receipt refuses review | boundary |
| Id with a dot is rejected | The approval policy is core configuration and works without the ISE addon | boundary |
| Id with a dot is rejected | The visual approval policy is refused in givn/ise.yaml | boundary |
| Id with non-ASCII letters is rejected | A backend-only declared change cannot request visual approval | boundary |
| Id with non-ASCII letters is rejected | A declared non-visual project cannot request visual approval | boundary |
| Id with non-ASCII letters is rejected | A legacy project cannot request visual approval | boundary |
| Id with non-ASCII letters is rejected | A malformed approval receipt refuses review | boundary |
| Id with non-ASCII letters is rejected | A mid-change edit cannot disable a required approval policy | boundary |
| Id with non-ASCII letters is rejected | A rejected approval receipt refuses review | boundary |
| Id with non-ASCII letters is rejected | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Id with non-ASCII letters is rejected | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Id with non-ASCII letters is rejected | An approval receipt with an unsupported digest version is refused | boundary |
| Id with non-ASCII letters is rejected | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Id with non-ASCII letters is rejected | An unreadable approval receipt refuses review | boundary |
| Id with non-ASCII letters is rejected | The approval policy is core configuration and works without the ISE addon | boundary |
| Id with non-ASCII letters is rejected | The visual approval policy is refused in givn/ise.yaml | boundary |
| Id with spaces is rejected | A backend-only declared change cannot request visual approval | boundary |
| Id with spaces is rejected | A declared non-visual project cannot request visual approval | boundary |
| Id with spaces is rejected | A legacy project cannot request visual approval | boundary |
| Id with spaces is rejected | A malformed approval receipt refuses review | boundary |
| Id with spaces is rejected | A mid-change edit cannot disable a required approval policy | boundary |
| Id with spaces is rejected | A rejected approval receipt refuses review | boundary |
| Id with spaces is rejected | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Id with spaces is rejected | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Id with spaces is rejected | An approval receipt with an unsupported digest version is refused | boundary |
| Id with spaces is rejected | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Id with spaces is rejected | An unreadable approval receipt refuses review | boundary |
| Id with spaces is rejected | The approval policy is core configuration and works without the ISE addon | boundary |
| Id with spaces is rejected | The visual approval policy is refused in givn/ise.yaml | boundary |
| Independent review accepts a reviewer context matching the author | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Independent review accepts a reviewer context matching the author | A declared cli change passes review under a required approval policy | boundary |
| Independent review accepts a reviewer context matching the author | A declared none project passes review under a required approval policy | boundary |
| Independent review accepts a reviewer context matching the author | A declared visual change with an approved receipt passes review when required | boundary |
| Independent review accepts a reviewer context matching the author | A legacy project passes review under a required approval policy | boundary |
| Independent review accepts a reviewer context matching the author | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Independent review accepts a reviewer context matching the author | A project without the visual approval policy key requires no approval receipt | boundary |
| Independent review accepts a reviewer context matching the author | An approved adopted rebuild passes review when approval is required | boundary |
| Independent review accepts a reviewer context matching the author | An explicit optional approval policy requires no approval receipt | boundary |
| Independent review accepts a reviewer context matching the author | Archive accepts a declared visual change with a required approved receipt | boundary |
| Independent review accepts a reviewer context matching the author | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Independent review accepts a reviewer context matching the author | Non-approved inputs do not invalidate the approval receipt | boundary |
| Independent review accepts a reviewer context matching the author | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Integrity hook fails on Step Definitions section that is not a table | A backend-only declared change cannot request visual approval | boundary |
| Integrity hook fails on Step Definitions section that is not a table | A declared non-visual project cannot request visual approval | boundary |
| Integrity hook fails on Step Definitions section that is not a table | A legacy project cannot request visual approval | boundary |
| Integrity hook fails on Step Definitions section that is not a table | A malformed approval receipt refuses review | boundary |
| Integrity hook fails on Step Definitions section that is not a table | A mid-change edit cannot disable a required approval policy | boundary |
| Integrity hook fails on Step Definitions section that is not a table | A rejected approval receipt refuses review | boundary |
| Integrity hook fails on Step Definitions section that is not a table | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Integrity hook fails on Step Definitions section that is not a table | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Integrity hook fails on Step Definitions section that is not a table | An approval receipt with an unsupported digest version is refused | boundary |
| Integrity hook fails on Step Definitions section that is not a table | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Integrity hook fails on Step Definitions section that is not a table | An unreadable approval receipt refuses review | boundary |
| Integrity hook fails on Step Definitions section that is not a table | The approval policy is core configuration and works without the ISE addon | boundary |
| Integrity hook fails on Step Definitions section that is not a table | The visual approval policy is refused in givn/ise.yaml | boundary |
| Integrity hook fails on empty step-definition file | A required approval policy refuses review with only an agent PASS | boundary |
| Integrity hook fails on missing step-definition file | A required approval policy refuses review with only an agent PASS | boundary |
| Integrity hook fails on placeholder commit hash | A required approval policy refuses review with only an agent PASS | boundary |
| Integrity hook fails on unedited arc42 chapter | A required approval policy refuses review with only an agent PASS | boundary |
| Integrity hook passes on edited arc42 chapter | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Integrity hook passes on edited arc42 chapter | A declared cli change passes review under a required approval policy | boundary |
| Integrity hook passes on edited arc42 chapter | A declared none project passes review under a required approval policy | boundary |
| Integrity hook passes on edited arc42 chapter | A declared visual change with an approved receipt passes review when required | boundary |
| Integrity hook passes on edited arc42 chapter | A legacy project passes review under a required approval policy | boundary |
| Integrity hook passes on edited arc42 chapter | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Integrity hook passes on edited arc42 chapter | A project without the visual approval policy key requires no approval receipt | boundary |
| Integrity hook passes on edited arc42 chapter | An approved adopted rebuild passes review when approval is required | boundary |
| Integrity hook passes on edited arc42 chapter | An explicit optional approval policy requires no approval receipt | boundary |
| Integrity hook passes on edited arc42 chapter | Archive accepts a declared visual change with a required approved receipt | boundary |
| Integrity hook passes on edited arc42 chapter | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Integrity hook passes on edited arc42 chapter | Non-approved inputs do not invalidate the approval receipt | boundary |
| Integrity hook passes on edited arc42 chapter | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Integrity hook passes when arc42 is disabled | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Integrity hook passes when arc42 is disabled | A declared cli change passes review under a required approval policy | boundary |
| Integrity hook passes when arc42 is disabled | A declared none project passes review under a required approval policy | boundary |
| Integrity hook passes when arc42 is disabled | A declared visual change with an approved receipt passes review when required | boundary |
| Integrity hook passes when arc42 is disabled | A legacy project passes review under a required approval policy | boundary |
| Integrity hook passes when arc42 is disabled | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Integrity hook passes when arc42 is disabled | A project without the visual approval policy key requires no approval receipt | boundary |
| Integrity hook passes when arc42 is disabled | An approved adopted rebuild passes review when approval is required | boundary |
| Integrity hook passes when arc42 is disabled | An explicit optional approval policy requires no approval receipt | boundary |
| Integrity hook passes when arc42 is disabled | Archive accepts a declared visual change with a required approved receipt | boundary |
| Integrity hook passes when arc42 is disabled | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Integrity hook passes when arc42 is disabled | Non-approved inputs do not invalidate the approval receipt | boundary |
| Integrity hook passes when arc42 is disabled | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Missing impact decision refuses the review | A backend-only declared change cannot request visual approval | boundary |
| Missing impact decision refuses the review | A declared non-visual project cannot request visual approval | boundary |
| Missing impact decision refuses the review | A legacy project cannot request visual approval | boundary |
| Missing impact decision refuses the review | A malformed approval receipt refuses review | boundary |
| Missing impact decision refuses the review | A mid-change edit cannot disable a required approval policy | boundary |
| Missing impact decision refuses the review | A rejected approval receipt refuses review | boundary |
| Missing impact decision refuses the review | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Missing impact decision refuses the review | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Missing impact decision refuses the review | An approval receipt with an unsupported digest version is refused | boundary |
| Missing impact decision refuses the review | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Missing impact decision refuses the review | An unreadable approval receipt refuses review | boundary |
| Missing impact decision refuses the review | The approval policy is core configuration and works without the ISE addon | boundary |
| Missing impact decision refuses the review | The visual approval policy is refused in givn/ise.yaml | boundary |
| Non-approved inputs do not invalidate the approval receipt | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Non-approved inputs do not invalidate the approval receipt | A declared cli change passes review under a required approval policy | boundary |
| Non-approved inputs do not invalidate the approval receipt | A declared none project passes review under a required approval policy | boundary |
| Non-approved inputs do not invalidate the approval receipt | A declared visual change with an approved receipt passes review when required | boundary |
| Non-approved inputs do not invalidate the approval receipt | A legacy project passes review under a required approval policy | boundary |
| Non-approved inputs do not invalidate the approval receipt | A project without the visual approval policy key requires no approval receipt | boundary |
| Non-approved inputs do not invalidate the approval receipt | An explicit optional approval policy requires no approval receipt | boundary |
| Path traversal id is rejected by archive | A backend-only declared change cannot request visual approval | boundary |
| Path traversal id is rejected by archive | A declared non-visual project cannot request visual approval | boundary |
| Path traversal id is rejected by archive | A legacy project cannot request visual approval | boundary |
| Path traversal id is rejected by archive | A malformed approval receipt refuses review | boundary |
| Path traversal id is rejected by archive | A mid-change edit cannot disable a required approval policy | boundary |
| Path traversal id is rejected by archive | A rejected approval receipt refuses review | boundary |
| Path traversal id is rejected by archive | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Path traversal id is rejected by archive | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Path traversal id is rejected by archive | An approval receipt with an unsupported digest version is refused | boundary |
| Path traversal id is rejected by archive | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Path traversal id is rejected by archive | An unreadable approval receipt refuses review | boundary |
| Path traversal id is rejected by archive | The approval policy is core configuration and works without the ISE addon | boundary |
| Path traversal id is rejected by archive | The visual approval policy is refused in givn/ise.yaml | boundary |
| Path traversal id is rejected by check | A backend-only declared change cannot request visual approval | boundary |
| Path traversal id is rejected by check | A declared non-visual project cannot request visual approval | boundary |
| Path traversal id is rejected by check | A legacy project cannot request visual approval | boundary |
| Path traversal id is rejected by check | A malformed approval receipt refuses review | boundary |
| Path traversal id is rejected by check | A mid-change edit cannot disable a required approval policy | boundary |
| Path traversal id is rejected by check | A rejected approval receipt refuses review | boundary |
| Path traversal id is rejected by check | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Path traversal id is rejected by check | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Path traversal id is rejected by check | An approval receipt with an unsupported digest version is refused | boundary |
| Path traversal id is rejected by check | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Path traversal id is rejected by check | An unreadable approval receipt refuses review | boundary |
| Path traversal id is rejected by check | The approval policy is core configuration and works without the ISE addon | boundary |
| Path traversal id is rejected by check | The visual approval policy is refused in givn/ise.yaml | boundary |
| Path traversal id is rejected by instructions | A backend-only declared change cannot request visual approval | boundary |
| Path traversal id is rejected by instructions | A declared non-visual project cannot request visual approval | boundary |
| Path traversal id is rejected by instructions | A legacy project cannot request visual approval | boundary |
| Path traversal id is rejected by instructions | A malformed approval receipt refuses review | boundary |
| Path traversal id is rejected by instructions | A mid-change edit cannot disable a required approval policy | boundary |
| Path traversal id is rejected by instructions | A rejected approval receipt refuses review | boundary |
| Path traversal id is rejected by instructions | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Path traversal id is rejected by instructions | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Path traversal id is rejected by instructions | An approval receipt with an unsupported digest version is refused | boundary |
| Path traversal id is rejected by instructions | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Path traversal id is rejected by instructions | An unreadable approval receipt refuses review | boundary |
| Path traversal id is rejected by instructions | The approval policy is core configuration and works without the ISE addon | boundary |
| Path traversal id is rejected by instructions | The visual approval policy is refused in givn/ise.yaml | boundary |
| Path traversal id is rejected by lint | A backend-only declared change cannot request visual approval | boundary |
| Path traversal id is rejected by lint | A declared non-visual project cannot request visual approval | boundary |
| Path traversal id is rejected by lint | A legacy project cannot request visual approval | boundary |
| Path traversal id is rejected by lint | A malformed approval receipt refuses review | boundary |
| Path traversal id is rejected by lint | A mid-change edit cannot disable a required approval policy | boundary |
| Path traversal id is rejected by lint | A rejected approval receipt refuses review | boundary |
| Path traversal id is rejected by lint | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Path traversal id is rejected by lint | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Path traversal id is rejected by lint | An approval receipt with an unsupported digest version is refused | boundary |
| Path traversal id is rejected by lint | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Path traversal id is rejected by lint | An unreadable approval receipt refuses review | boundary |
| Path traversal id is rejected by lint | The approval policy is core configuration and works without the ISE addon | boundary |
| Path traversal id is rejected by lint | The visual approval policy is refused in givn/ise.yaml | boundary |
| Path traversal id is rejected by status | A backend-only declared change cannot request visual approval | boundary |
| Path traversal id is rejected by status | A declared non-visual project cannot request visual approval | boundary |
| Path traversal id is rejected by status | A legacy project cannot request visual approval | boundary |
| Path traversal id is rejected by status | A malformed approval receipt refuses review | boundary |
| Path traversal id is rejected by status | A mid-change edit cannot disable a required approval policy | boundary |
| Path traversal id is rejected by status | A rejected approval receipt refuses review | boundary |
| Path traversal id is rejected by status | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Path traversal id is rejected by status | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Path traversal id is rejected by status | An approval receipt with an unsupported digest version is refused | boundary |
| Path traversal id is rejected by status | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Path traversal id is rejected by status | An unreadable approval receipt refuses review | boundary |
| Path traversal id is rejected by status | The approval policy is core configuration and works without the ISE addon | boundary |
| Path traversal id is rejected by status | The visual approval policy is refused in givn/ise.yaml | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A declared cli change passes review under a required approval policy | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A declared none project passes review under a required approval policy | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A declared visual change with an approved receipt passes review when required | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A legacy project passes review under a required approval policy | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A project without the visual approval policy key requires no approval receipt | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | An approved adopted rebuild passes review when approval is required | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | An explicit optional approval policy requires no approval receipt | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | Archive accepts a declared visual change with a required approved receipt | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | Non-approved inputs do not invalidate the approval receipt | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | A declared cli change passes review under a required approval policy | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | A declared none project passes review under a required approval policy | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | A declared visual change with an approved receipt passes review when required | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | A legacy project passes review under a required approval policy | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | A project without the visual approval policy key requires no approval receipt | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | An explicit optional approval policy requires no approval receipt | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | Non-approved inputs do not invalidate the approval receipt | variant |
| Review accepts a delta whose projected interaction inventory is consistent | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | A declared cli change passes review under a required approval policy | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | A declared none project passes review under a required approval policy | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | A declared visual change with an approved receipt passes review when required | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | A legacy project passes review under a required approval policy | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | A project without the visual approval policy key requires no approval receipt | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | An approved adopted rebuild passes review when approval is required | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | An explicit optional approval policy requires no approval receipt | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | Archive accepts a declared visual change with a required approved receipt | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | Non-approved inputs do not invalidate the approval receipt | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | A required approval policy refuses review with only an agent PASS | boundary |
| Review guidance classifies a rebuild visual difference as a Rebuild finding | Review guidance serves the agent-mediated visual approval flow | boundary |
| Review guidance exempts Interface none from the persona gate | Review guidance serves ISE rebuild approval rules while ISE is effective | boundary |
| Review guidance names the state screenshots the vision review saw | Review guidance serves ISE rebuild approval rules while ISE is effective | boundary |
| Review guidance records an unverified verdict without vision | Review guidance serves ISE rebuild approval rules while ISE is effective | boundary |
| Review guidance requires interaction assertions and keeps video optional | Review guidance serves the agent-mediated visual approval flow | boundary |
| Review keeps another addon's drift while Ise is off | A declared web change with a non-visual contract interface is refused without an approval finding | boundary |
| Review passes when a shape match exists only between permanent scenarios | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Review passes when a shape match exists only between permanent scenarios | A declared cli change passes review under a required approval policy | boundary |
| Review passes when a shape match exists only between permanent scenarios | A declared none project passes review under a required approval policy | boundary |
| Review passes when a shape match exists only between permanent scenarios | A declared visual change with an approved receipt passes review when required | boundary |
| Review passes when a shape match exists only between permanent scenarios | A legacy project passes review under a required approval policy | boundary |
| Review passes when a shape match exists only between permanent scenarios | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Review passes when a shape match exists only between permanent scenarios | A project without the visual approval policy key requires no approval receipt | boundary |
| Review passes when a shape match exists only between permanent scenarios | An approved adopted rebuild passes review when approval is required | boundary |
| Review passes when a shape match exists only between permanent scenarios | An explicit optional approval policy requires no approval receipt | boundary |
| Review passes when a shape match exists only between permanent scenarios | Archive accepts a declared visual change with a required approved receipt | boundary |
| Review passes when a shape match exists only between permanent scenarios | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Review passes when a shape match exists only between permanent scenarios | Non-approved inputs do not invalidate the approval receipt | boundary |
| Review passes when a shape match exists only between permanent scenarios | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Review refuses a change whose delta fails the lint gate | A backend-only declared change cannot request visual approval | boundary |
| Review refuses a change whose delta fails the lint gate | A declared non-visual project cannot request visual approval | boundary |
| Review refuses a change whose delta fails the lint gate | A legacy project cannot request visual approval | boundary |
| Review refuses a change whose delta fails the lint gate | A malformed approval receipt refuses review | boundary |
| Review refuses a change whose delta fails the lint gate | A mid-change edit cannot disable a required approval policy | boundary |
| Review refuses a change whose delta fails the lint gate | A rejected approval receipt refuses review | boundary |
| Review refuses a change whose delta fails the lint gate | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Review refuses a change whose delta fails the lint gate | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Review refuses a change whose delta fails the lint gate | An approval receipt with an unsupported digest version is refused | boundary |
| Review refuses a change whose delta fails the lint gate | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Review refuses a change whose delta fails the lint gate | An unreadable approval receipt refuses review | boundary |
| Review refuses a change whose delta fails the lint gate | The approval policy is core configuration and works without the ISE addon | boundary |
| Review refuses a change whose delta fails the lint gate | The visual approval policy is refused in givn/ise.yaml | boundary |
| Review rejects add-on configuration drift | A required approval policy refuses review with only an agent PASS | boundary |
| Routing requires exactly one input | A backend-only declared change cannot request visual approval | boundary |
| Routing requires exactly one input | A declared non-visual project cannot request visual approval | boundary |
| Routing requires exactly one input | A legacy project cannot request visual approval | boundary |
| Routing requires exactly one input | A malformed approval receipt refuses review | boundary |
| Routing requires exactly one input | A mid-change edit cannot disable a required approval policy | boundary |
| Routing requires exactly one input | A rejected approval receipt refuses review | boundary |
| Routing requires exactly one input | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Routing requires exactly one input | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Routing requires exactly one input | An approval receipt with an unsupported digest version is refused | boundary |
| Routing requires exactly one input | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Routing requires exactly one input | An unreadable approval receipt refuses review | boundary |
| Routing requires exactly one input | The approval policy is core configuration and works without the ISE addon | boundary |
| Routing requires exactly one input | The visual approval policy is refused in givn/ise.yaml | boundary |
| Screen reference evidence with an invalid image header is refused | A backend-only declared change cannot request visual approval | boundary |
| Screen reference evidence with an invalid image header is refused | A declared non-visual project cannot request visual approval | boundary |
| Screen reference evidence with an invalid image header is refused | A legacy project cannot request visual approval | boundary |
| Screen reference evidence with an invalid image header is refused | A malformed approval receipt refuses review | variant |
| Screen reference evidence with an invalid image header is refused | A mid-change edit cannot disable a required approval policy | boundary |
| Screen reference evidence with an invalid image header is refused | A rejected approval receipt refuses review | variant |
| Screen reference evidence with an invalid image header is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Screen reference evidence with an invalid image header is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| Screen reference evidence with an invalid image header is refused | An approval receipt with an unsupported digest version is refused | variant |
| Screen reference evidence with an invalid image header is refused | An approval receipt with an unsupported or mismatched field is refused | variant |
| Screen reference evidence with an invalid image header is refused | An unreadable approval receipt refuses review | variant |
| Screen reference evidence with an invalid image header is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| Screen reference evidence with an invalid image header is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| Screen reference evidence with mismatched dimensions is refused | A backend-only declared change cannot request visual approval | boundary |
| Screen reference evidence with mismatched dimensions is refused | A declared non-visual project cannot request visual approval | boundary |
| Screen reference evidence with mismatched dimensions is refused | A legacy project cannot request visual approval | boundary |
| Screen reference evidence with mismatched dimensions is refused | A malformed approval receipt refuses review | variant |
| Screen reference evidence with mismatched dimensions is refused | A mid-change edit cannot disable a required approval policy | boundary |
| Screen reference evidence with mismatched dimensions is refused | A rejected approval receipt refuses review | variant |
| Screen reference evidence with mismatched dimensions is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Screen reference evidence with mismatched dimensions is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | variant |
| Screen reference evidence with mismatched dimensions is refused | An approval receipt with an unsupported digest version is refused | variant |
| Screen reference evidence with mismatched dimensions is refused | An approval receipt with an unsupported or mismatched field is refused | variant |
| Screen reference evidence with mismatched dimensions is refused | An unreadable approval receipt refuses review | variant |
| Screen reference evidence with mismatched dimensions is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| Screen reference evidence with mismatched dimensions is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| The approval policy is core configuration and works without the ISE addon | A backend-only declared change cannot request visual approval | variant |
| The approval policy is core configuration and works without the ISE addon | A declared non-visual project cannot request visual approval | variant |
| The approval policy is core configuration and works without the ISE addon | A legacy project cannot request visual approval | variant |
| The approval policy is core configuration and works without the ISE addon | A malformed approval receipt refuses review | boundary |
| The approval policy is core configuration and works without the ISE addon | A rejected approval receipt refuses review | boundary |
| The approval policy is core configuration and works without the ISE addon | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| The approval policy is core configuration and works without the ISE addon | An approval receipt with an unsupported digest version is refused | boundary |
| The approval policy is core configuration and works without the ISE addon | An approval receipt with an unsupported or mismatched field is refused | boundary |
| The approval policy is core configuration and works without the ISE addon | An unreadable approval receipt refuses review | boundary |
| The approval policy is core configuration and works without the ISE addon | The visual approval policy is refused in givn/ise.yaml | variant |
| The check passes on a complete README | A backend-only declared change requires no approval receipt under a required policy | boundary |
| The check passes on a complete README | A declared cli change passes review under a required approval policy | boundary |
| The check passes on a complete README | A declared none project passes review under a required approval policy | boundary |
| The check passes on a complete README | A declared visual change with an approved receipt passes review when required | boundary |
| The check passes on a complete README | A legacy project passes review under a required approval policy | boundary |
| The check passes on a complete README | A mid-change edit cannot enable a required policy for an existing change | boundary |
| The check passes on a complete README | A project without the visual approval policy key requires no approval receipt | boundary |
| The check passes on a complete README | An approved adopted rebuild passes review when approval is required | boundary |
| The check passes on a complete README | An explicit optional approval policy requires no approval receipt | boundary |
| The check passes on a complete README | Archive accepts a declared visual change with a required approved receipt | boundary |
| The check passes on a complete README | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| The check passes on a complete README | Non-approved inputs do not invalidate the approval receipt | boundary |
| The check passes on a complete README | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| The cli declaration keeps the transcript contract | A backend-only declared change requires no approval receipt under a required policy | boundary |
| The cli declaration keeps the transcript contract | A declared cli change passes review under a required approval policy | boundary |
| The cli declaration keeps the transcript contract | A declared none project passes review under a required approval policy | boundary |
| The cli declaration keeps the transcript contract | A declared visual change with an approved receipt passes review when required | boundary |
| The cli declaration keeps the transcript contract | A legacy project passes review under a required approval policy | boundary |
| The cli declaration keeps the transcript contract | A mid-change edit cannot enable a required policy for an existing change | boundary |
| The cli declaration keeps the transcript contract | A project without the visual approval policy key requires no approval receipt | boundary |
| The cli declaration keeps the transcript contract | An approved adopted rebuild passes review when approval is required | boundary |
| The cli declaration keeps the transcript contract | An explicit optional approval policy requires no approval receipt | boundary |
| The cli declaration keeps the transcript contract | Archive accepts a declared visual change with a required approved receipt | boundary |
| The cli declaration keeps the transcript contract | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| The cli declaration keeps the transcript contract | Non-approved inputs do not invalidate the approval receipt | boundary |
| The cli declaration keeps the transcript contract | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| The command help omits Ise while the project disables the addon | A backend-only declared change cannot request visual approval | boundary |
| The command help omits Ise while the project disables the addon | A declared non-visual project cannot request visual approval | boundary |
| The command help omits Ise while the project disables the addon | A legacy project cannot request visual approval | boundary |
| The command help omits Ise while the project disables the addon | A malformed approval receipt refuses review | boundary |
| The command help omits Ise while the project disables the addon | A mid-change edit cannot disable a required approval policy | boundary |
| The command help omits Ise while the project disables the addon | A rejected approval receipt refuses review | boundary |
| The command help omits Ise while the project disables the addon | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| The command help omits Ise while the project disables the addon | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| The command help omits Ise while the project disables the addon | An approval receipt with an unsupported digest version is refused | boundary |
| The command help omits Ise while the project disables the addon | An approval receipt with an unsupported or mismatched field is refused | boundary |
| The command help omits Ise while the project disables the addon | An unreadable approval receipt refuses review | boundary |
| The command help omits Ise while the project disables the addon | The approval policy is core configuration and works without the ISE addon | boundary |
| The command help omits Ise while the project disables the addon | The visual approval policy is refused in givn/ise.yaml | boundary |
| The default rebuild setting activates enforcement while ise is effective | A backend-only declared change cannot request visual approval | boundary |
| The default rebuild setting activates enforcement while ise is effective | A declared non-visual project cannot request visual approval | boundary |
| The default rebuild setting activates enforcement while ise is effective | A legacy project cannot request visual approval | boundary |
| The default rebuild setting activates enforcement while ise is effective | A malformed approval receipt refuses review | boundary |
| The default rebuild setting activates enforcement while ise is effective | A mid-change edit cannot disable a required approval policy | boundary |
| The default rebuild setting activates enforcement while ise is effective | A rejected approval receipt refuses review | boundary |
| The default rebuild setting activates enforcement while ise is effective | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| The default rebuild setting activates enforcement while ise is effective | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| The default rebuild setting activates enforcement while ise is effective | An approval receipt with an unsupported digest version is refused | boundary |
| The default rebuild setting activates enforcement while ise is effective | An approval receipt with an unsupported or mismatched field is refused | boundary |
| The default rebuild setting activates enforcement while ise is effective | An unreadable approval receipt refuses review | boundary |
| The default rebuild setting activates enforcement while ise is effective | The approval policy is core configuration and works without the ISE addon | boundary |
| The default rebuild setting activates enforcement while ise is effective | The visual approval policy is refused in givn/ise.yaml | boundary |
| The default scope excludes the archive tree | A backend-only declared change requires no approval receipt under a required policy | boundary |
| The default scope excludes the archive tree | A declared cli change passes review under a required approval policy | boundary |
| The default scope excludes the archive tree | A declared none project passes review under a required approval policy | boundary |
| The default scope excludes the archive tree | A declared visual change with an approved receipt passes review when required | boundary |
| The default scope excludes the archive tree | A legacy project passes review under a required approval policy | boundary |
| The default scope excludes the archive tree | A mid-change edit cannot enable a required policy for an existing change | boundary |
| The default scope excludes the archive tree | A project without the visual approval policy key requires no approval receipt | boundary |
| The default scope excludes the archive tree | An approved adopted rebuild passes review when approval is required | boundary |
| The default scope excludes the archive tree | An explicit optional approval policy requires no approval receipt | boundary |
| The default scope excludes the archive tree | Archive accepts a declared visual change with a required approved receipt | boundary |
| The default scope excludes the archive tree | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| The default scope excludes the archive tree | Non-approved inputs do not invalidate the approval receipt | boundary |
| The default scope excludes the archive tree | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| The none declaration keeps the project exempt | A backend-only declared change requires no approval receipt under a required policy | boundary |
| The none declaration keeps the project exempt | A declared cli change passes review under a required approval policy | boundary |
| The none declaration keeps the project exempt | A declared none project passes review under a required approval policy | boundary |
| The none declaration keeps the project exempt | A declared visual change with an approved receipt passes review when required | boundary |
| The none declaration keeps the project exempt | A legacy project passes review under a required approval policy | boundary |
| The none declaration keeps the project exempt | A mid-change edit cannot enable a required policy for an existing change | boundary |
| The none declaration keeps the project exempt | A project without the visual approval policy key requires no approval receipt | boundary |
| The none declaration keeps the project exempt | An approved adopted rebuild passes review when approval is required | boundary |
| The none declaration keeps the project exempt | An explicit optional approval policy requires no approval receipt | boundary |
| The none declaration keeps the project exempt | Archive accepts a declared visual change with a required approved receipt | boundary |
| The none declaration keeps the project exempt | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| The none declaration keeps the project exempt | Non-approved inputs do not invalidate the approval receipt | boundary |
| The none declaration keeps the project exempt | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| The outline report is unavailable when the experiment is disabled | A backend-only declared change cannot request visual approval | boundary |
| The outline report is unavailable when the experiment is disabled | A declared non-visual project cannot request visual approval | boundary |
| The outline report is unavailable when the experiment is disabled | A legacy project cannot request visual approval | boundary |
| The outline report is unavailable when the experiment is disabled | A malformed approval receipt refuses review | boundary |
| The outline report is unavailable when the experiment is disabled | A mid-change edit cannot disable a required approval policy | boundary |
| The outline report is unavailable when the experiment is disabled | A rejected approval receipt refuses review | boundary |
| The outline report is unavailable when the experiment is disabled | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| The outline report is unavailable when the experiment is disabled | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| The outline report is unavailable when the experiment is disabled | An approval receipt with an unsupported digest version is refused | boundary |
| The outline report is unavailable when the experiment is disabled | An approval receipt with an unsupported or mismatched field is refused | boundary |
| The outline report is unavailable when the experiment is disabled | An unreadable approval receipt refuses review | boundary |
| The outline report is unavailable when the experiment is disabled | The approval policy is core configuration and works without the ISE addon | boundary |
| The outline report is unavailable when the experiment is disabled | The visual approval policy is refused in givn/ise.yaml | boundary |
| The visual approval policy is refused in givn/ise.yaml | A backend-only declared change cannot request visual approval | variant |
| The visual approval policy is refused in givn/ise.yaml | A declared non-visual project cannot request visual approval | variant |
| The visual approval policy is refused in givn/ise.yaml | A legacy project cannot request visual approval | variant |
| The visual approval policy is refused in givn/ise.yaml | A malformed approval receipt refuses review | boundary |
| The visual approval policy is refused in givn/ise.yaml | A rejected approval receipt refuses review | boundary |
| The visual approval policy is refused in givn/ise.yaml | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| The visual approval policy is refused in givn/ise.yaml | An approval receipt with an unsupported digest version is refused | boundary |
| The visual approval policy is refused in givn/ise.yaml | An approval receipt with an unsupported or mismatched field is refused | boundary |
| The visual approval policy is refused in givn/ise.yaml | An unreadable approval receipt refuses review | boundary |
| Two scenarios recording the same canonical path are refused | A backend-only declared change cannot request visual approval | boundary |
| Two scenarios recording the same canonical path are refused | A declared non-visual project cannot request visual approval | boundary |
| Two scenarios recording the same canonical path are refused | A legacy project cannot request visual approval | boundary |
| Two scenarios recording the same canonical path are refused | A malformed approval receipt refuses review | boundary |
| Two scenarios recording the same canonical path are refused | A mid-change edit cannot disable a required approval policy | boundary |
| Two scenarios recording the same canonical path are refused | A rejected approval receipt refuses review | boundary |
| Two scenarios recording the same canonical path are refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Two scenarios recording the same canonical path are refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Two scenarios recording the same canonical path are refused | An approval receipt with an unsupported digest version is refused | boundary |
| Two scenarios recording the same canonical path are refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Two scenarios recording the same canonical path are refused | An unreadable approval receipt refuses review | boundary |
| Two scenarios recording the same canonical path are refused | The approval policy is core configuration and works without the ISE addon | boundary |
| Two scenarios recording the same canonical path are refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| Uninitialized project errors | A backend-only declared change cannot request visual approval | boundary |
| Uninitialized project errors | A declared non-visual project cannot request visual approval | boundary |
| Uninitialized project errors | A legacy project cannot request visual approval | boundary |
| Uninitialized project errors | A malformed approval receipt refuses review | boundary |
| Uninitialized project errors | A mid-change edit cannot disable a required approval policy | boundary |
| Uninitialized project errors | A rejected approval receipt refuses review | boundary |
| Uninitialized project errors | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Uninitialized project errors | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Uninitialized project errors | An approval receipt with an unsupported digest version is refused | boundary |
| Uninitialized project errors | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Uninitialized project errors | An unreadable approval receipt refuses review | boundary |
| Uninitialized project errors | The approval policy is core configuration and works without the ISE addon | boundary |
| Uninitialized project errors | The visual approval policy is refused in givn/ise.yaml | boundary |
| Updated impact decision passes the review | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Updated impact decision passes the review | A declared cli change passes review under a required approval policy | boundary |
| Updated impact decision passes the review | A declared none project passes review under a required approval policy | boundary |
| Updated impact decision passes the review | A declared visual change with an approved receipt passes review when required | boundary |
| Updated impact decision passes the review | A legacy project passes review under a required approval policy | boundary |
| Updated impact decision passes the review | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Updated impact decision passes the review | A project without the visual approval policy key requires no approval receipt | boundary |
| Updated impact decision passes the review | An approved adopted rebuild passes review when approval is required | boundary |
| Updated impact decision passes the review | An explicit optional approval policy requires no approval receipt | boundary |
| Updated impact decision passes the review | Archive accepts a declared visual change with a required approved receipt | boundary |
| Updated impact decision passes the review | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Updated impact decision passes the review | Non-approved inputs do not invalidate the approval receipt | boundary |
| Updated impact decision passes the review | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A declared cli change passes review under a required approval policy | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A declared none project passes review under a required approval policy | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A declared visual change with an approved receipt passes review when required | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A legacy project passes review under a required approval policy | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A project without the visual approval policy key requires no approval receipt | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | An approved adopted rebuild passes review when approval is required | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | An explicit optional approval policy requires no approval receipt | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | Archive accepts a declared visual change with a required approved receipt | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | Non-approved inputs do not invalidate the approval receipt | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A backend-only declared change requires no approval receipt under a required policy | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A declared cli change passes review under a required approval policy | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A declared none project passes review under a required approval policy | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A declared visual change with an approved receipt passes review when required | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A legacy project passes review under a required approval policy | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A mid-change edit cannot enable a required policy for an existing change | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A project without the visual approval policy key requires no approval receipt | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | An approved adopted rebuild passes review when approval is required | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | An explicit optional approval policy requires no approval receipt | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | Archive accepts a declared visual change with a required approved receipt | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | Non-approved inputs do not invalidate the approval receipt | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| Visual change none requires a visual reference step in the durable structure | A backend-only declared change cannot request visual approval | boundary |
| Visual change none requires a visual reference step in the durable structure | A declared non-visual project cannot request visual approval | boundary |
| Visual change none requires a visual reference step in the durable structure | A legacy project cannot request visual approval | boundary |
| Visual change none requires a visual reference step in the durable structure | A malformed approval receipt refuses review | boundary |
| Visual change none requires a visual reference step in the durable structure | A mid-change edit cannot disable a required approval policy | boundary |
| Visual change none requires a visual reference step in the durable structure | A rejected approval receipt refuses review | boundary |
| Visual change none requires a visual reference step in the durable structure | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Visual change none requires a visual reference step in the durable structure | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Visual change none requires a visual reference step in the durable structure | An approval receipt with an unsupported digest version is refused | boundary |
| Visual change none requires a visual reference step in the durable structure | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Visual change none requires a visual reference step in the durable structure | An unreadable approval receipt refuses review | boundary |
| Visual change none requires a visual reference step in the durable structure | The approval policy is core configuration and works without the ISE addon | boundary |
| Visual change none requires a visual reference step in the durable structure | The visual approval policy is refused in givn/ise.yaml | boundary |
| Visual change none without a reason is refused | A backend-only declared change cannot request visual approval | boundary |
| Visual change none without a reason is refused | A declared non-visual project cannot request visual approval | boundary |
| Visual change none without a reason is refused | A legacy project cannot request visual approval | boundary |
| Visual change none without a reason is refused | A malformed approval receipt refuses review | boundary |
| Visual change none without a reason is refused | A mid-change edit cannot disable a required approval policy | boundary |
| Visual change none without a reason is refused | A rejected approval receipt refuses review | boundary |
| Visual change none without a reason is refused | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| Visual change none without a reason is refused | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| Visual change none without a reason is refused | An approval receipt with an unsupported digest version is refused | boundary |
| Visual change none without a reason is refused | An approval receipt with an unsupported or mismatched field is refused | boundary |
| Visual change none without a reason is refused | An unreadable approval receipt refuses review | boundary |
| Visual change none without a reason is refused | The approval policy is core configuration and works without the ISE addon | boundary |
| Visual change none without a reason is refused | The visual approval policy is refused in givn/ise.yaml | boundary |
| givn addons disable errors when givn/ is not initialised | A backend-only declared change cannot request visual approval | boundary |
| givn addons disable errors when givn/ is not initialised | A declared non-visual project cannot request visual approval | boundary |
| givn addons disable errors when givn/ is not initialised | A legacy project cannot request visual approval | boundary |
| givn addons disable errors when givn/ is not initialised | A malformed approval receipt refuses review | boundary |
| givn addons disable errors when givn/ is not initialised | A mid-change edit cannot disable a required approval policy | boundary |
| givn addons disable errors when givn/ is not initialised | A rejected approval receipt refuses review | boundary |
| givn addons disable errors when givn/ is not initialised | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| givn addons disable errors when givn/ is not initialised | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| givn addons disable errors when givn/ is not initialised | An approval receipt with an unsupported digest version is refused | boundary |
| givn addons disable errors when givn/ is not initialised | An approval receipt with an unsupported or mismatched field is refused | boundary |
| givn addons disable errors when givn/ is not initialised | An unreadable approval receipt refuses review | boundary |
| givn addons disable errors when givn/ is not initialised | The approval policy is core configuration and works without the ISE addon | boundary |
| givn addons disable errors when givn/ is not initialised | The visual approval policy is refused in givn/ise.yaml | boundary |
| givn addons disable when already disabled is idempotent | A backend-only declared change requires no approval receipt under a required policy | boundary |
| givn addons disable when already disabled is idempotent | A declared cli change passes review under a required approval policy | boundary |
| givn addons disable when already disabled is idempotent | A declared none project passes review under a required approval policy | boundary |
| givn addons disable when already disabled is idempotent | A declared visual change with an approved receipt passes review when required | boundary |
| givn addons disable when already disabled is idempotent | A legacy project passes review under a required approval policy | boundary |
| givn addons disable when already disabled is idempotent | A mid-change edit cannot enable a required policy for an existing change | boundary |
| givn addons disable when already disabled is idempotent | A project without the visual approval policy key requires no approval receipt | boundary |
| givn addons disable when already disabled is idempotent | An approved adopted rebuild passes review when approval is required | boundary |
| givn addons disable when already disabled is idempotent | An explicit optional approval policy requires no approval receipt | boundary |
| givn addons disable when already disabled is idempotent | Archive accepts a declared visual change with a required approved receipt | boundary |
| givn addons disable when already disabled is idempotent | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| givn addons disable when already disabled is idempotent | Non-approved inputs do not invalidate the approval receipt | boundary |
| givn addons disable when already disabled is idempotent | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |
| givn addons enable errors when givn/ is not initialised | A backend-only declared change cannot request visual approval | boundary |
| givn addons enable errors when givn/ is not initialised | A declared non-visual project cannot request visual approval | boundary |
| givn addons enable errors when givn/ is not initialised | A legacy project cannot request visual approval | boundary |
| givn addons enable errors when givn/ is not initialised | A malformed approval receipt refuses review | boundary |
| givn addons enable errors when givn/ is not initialised | A mid-change edit cannot disable a required approval policy | boundary |
| givn addons enable errors when givn/ is not initialised | A rejected approval receipt refuses review | boundary |
| givn addons enable errors when givn/ is not initialised | A required approval policy refuses an adopted rebuild review without a receipt | boundary |
| givn addons enable errors when givn/ is not initialised | A stale approval receipt refuses review after a visual contract Markdown file changes | boundary |
| givn addons enable errors when givn/ is not initialised | An approval receipt with an unsupported digest version is refused | boundary |
| givn addons enable errors when givn/ is not initialised | An approval receipt with an unsupported or mismatched field is refused | boundary |
| givn addons enable errors when givn/ is not initialised | An unreadable approval receipt refuses review | boundary |
| givn addons enable errors when givn/ is not initialised | The approval policy is core configuration and works without the ISE addon | boundary |
| givn addons enable errors when givn/ is not initialised | The visual approval policy is refused in givn/ise.yaml | boundary |
| givn check with known artifact proceeds to run hooks | A backend-only declared change requires no approval receipt under a required policy | boundary |
| givn check with known artifact proceeds to run hooks | A declared cli change passes review under a required approval policy | boundary |
| givn check with known artifact proceeds to run hooks | A declared none project passes review under a required approval policy | boundary |
| givn check with known artifact proceeds to run hooks | A declared visual change with an approved receipt passes review when required | boundary |
| givn check with known artifact proceeds to run hooks | A legacy project passes review under a required approval policy | boundary |
| givn check with known artifact proceeds to run hooks | A mid-change edit cannot enable a required policy for an existing change | boundary |
| givn check with known artifact proceeds to run hooks | A project without the visual approval policy key requires no approval receipt | boundary |
| givn check with known artifact proceeds to run hooks | An approved adopted rebuild passes review when approval is required | boundary |
| givn check with known artifact proceeds to run hooks | An explicit optional approval policy requires no approval receipt | boundary |
| givn check with known artifact proceeds to run hooks | Archive accepts a declared visual change with a required approved receipt | boundary |
| givn check with known artifact proceeds to run hooks | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| givn check with known artifact proceeds to run hooks | Non-approved inputs do not invalidate the approval receipt | boundary |
| givn check with known artifact proceeds to run hooks | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |

### Contradiction-flagged shape advisories

The 13 contradiction-flagged shape findings pair unrelated permanent and delta scenarios whose extracted facts contradict. Each is a boundary, not a merge candidate; ADR-037 exempts them from the required disposition table.

| Scenario A | Scenario B | Decision |
|---|---|---|
| A CLI product forwards the product's exit code | A backend-only declared change requires no approval receipt under a required policy | boundary |
| A CLI product forwards the product's exit code | A declared cli change passes review under a required approval policy | boundary |
| A CLI product forwards the product's exit code | A declared none project passes review under a required approval policy | boundary |
| A CLI product forwards the product's exit code | A declared visual change with an approved receipt passes review when required | boundary |
| A CLI product forwards the product's exit code | A legacy project passes review under a required approval policy | boundary |
| A CLI product forwards the product's exit code | A mid-change edit cannot enable a required policy for an existing change | boundary |
| A CLI product forwards the product's exit code | A project without the visual approval policy key requires no approval receipt | boundary |
| A CLI product forwards the product's exit code | An approved adopted rebuild passes review when approval is required | boundary |
| A CLI product forwards the product's exit code | An explicit optional approval policy requires no approval receipt | boundary |
| A CLI product forwards the product's exit code | Archive accepts a declared visual change with a required approved receipt | boundary |
| A CLI product forwards the product's exit code | Archive resume accepts a declared visual change with a required approved receipt | boundary |
| A CLI product forwards the product's exit code | Non-approved inputs do not invalidate the approval receipt | boundary |
| A CLI product forwards the product's exit code | Rerunning a change with the same screenshot paths keeps the approval receipt valid | boundary |

## Split-or-keep

No delta scenario exceeds the long-scenario threshold; no split-or-keep decision applies.

## README impact decision

README-IMPACT: updated - Configuration

The README Configuration table now documents the `visual-approval` policy key and the `givn visual request|approve|reject --change <id>` command; the detailed contract remains in `docs/reference.md`.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 empty step bodies in changed step files, all scenario commits verified with production/regression content, all promised Components exist and consumers use their declared interfaces, strict-mode proof present, no downgraded `@e2e` scenarios).
- [x] Scenario execution evidence recorded per scope in the change verification receipt; review does not re-run the suite. Both test levels recorded (`non_e2e` 81/81, `e2e` 4/4, zero failed and skipped).
- [x] Every coverage gap is classified under the three buckets; dead code deleted, missing validation/refusal tests added, remaining I/O/defensive/legacy branches justified, redundant unit tests not added.
- [x] No `@wip` tags remain; no implementation detail in the delta specs.
- [x] Canonical E2E policy read; every normalized action has one `@e2e` scenario; variants are regular scenarios; every E2E scenario has a real-interface CLI assertion; browser UI is never replaced by HTTP/fetch.
- [x] The exact file(s) `verify.e2e_command` invokes were read and the tree, including untracked files, was searched for a parallel `@e2e` implementation.
- [x] Design match: commands, file layout, and framework/driver match `design.md`; small documentation adjustments are recorded and no substantive deviation remains.
- [x] Interaction coverage maps every inventory entry to a matrix row, an existing `@e2e` scenario, and the promised driving mechanism.
- [x] The local run command starts the CLI cleanly; no server, database, container, or digital twin exists.
- [x] No finding is excused outside the three buckets.
- [x] `arc42.md` slugs all map to real files; the glossary anti-term sweep is complete.

REVIEW: PASS
