# Tasks: visual-approval

Owning use cases: `verify-change`, `archive-change`, `rebuild-in-working-tree`. The delta use-case documents live under `givn/changes/visual-approval/specs/<id>/usecase.md` and archive to `givn/specs/<id>/usecase.md`; each task names the durable path.

This change adds 50 delta scenarios: 46 non-`@e2e` and 4 `@e2e` (three added approval actions and one modified visual diff report scenario). The one `@givn.removed` scenario withdraws the old frozen-forever archive behavior. All boxes start unchecked; record the actual batch commit on each scenario line when the batch passes. Non-`@e2e` batches run first, then the `@e2e` setup and batches.

## Setup

- [x] **Task: re-prove runner strict mode and create the per-capability step skeletons**

  **Design constraints**

  - Runner `./run-tests.sh --non-e2e`; strict mode `.fail_on_skipped()` in `tests/features_runner.rs`; not-implemented stub `unimplemented!("TODO")`; no empty step bodies.

  - Single-scenario command: `GIVN_FEATURES=givn/changes/visual-approval/specs cargo test --locked --test features_runner -- --exact '<usecase>/<capability>.feature::<scenario title>'`.

  - Create the regular and E2E step files named in `design.md` per capability and register them in `tests/steps/mod.rs` and `e2e/tests/steps/mod.rs`; extend `tests/steps/visual_contract_support.rs` and `e2e/tests/steps/visual_contract_support.rs` with policy, request, receipt, pending-candidate, and adopted/discarded rebuild fixture builders.

  - `verify.command` is `./run-tests.sh --non-e2e` and `verify.e2e_command` is `./run-tests.sh --e2e`; both stay configured.

  **Strict-mode proof:** run one undefined-step probe through `tests/features_runner.rs` (feature outside the repository) and confirm a non-zero exit with `Step doesn't match any function`; paste the command and output, remove the probe, and re-run the baseline at exit 0. Do the same for `e2e/tests/e2e_runner.rs` if the E2E setup task is not yet run.

  **Strict-mode proof (recorded).** Regular probe `/tmp/givn-visual-strict-regular.bl5ME1/probe.feature` held `Given a phrase that no step definition binds`. Command: `GIVN_FEATURES=<probe>/probe.feature cargo test --locked --test features_runner -- --exact 'probe.feature::Strict mode probe'`. Output: `1 scenario (1 failed)` / `1 step (1 failed)` / `Step doesn't match any function`, exit 101. E2E probe `/tmp/givn-visual-strict-e2e.RLFFka/probe.feature` was tagged `@e2e` and held `Given a phrase that no e2e step definition binds`. Command: `GIVN_FEATURES=<probe>/probe.feature ./run-tests.sh --e2e`. Output: `1 scenario (1 failed)` / `1 step (1 failed)` / `Step doesn't match any function`, exit 1. Both probe directories were removed. Baseline re-runs at exit 0: `GIVN_FEATURES=givn/specs/initialize-project cargo test --locked --test features_runner -- --exact 'initialize-a-project.feature::Interactive init installs only the agents the user selects'` (1 passed) and `GIVN_FEATURES=givn/specs/verify-change/check-specification-health.feature ./run-tests.sh --e2e` (1 passed). Created `tests/steps/visual_approval_steps.rs` and `e2e/tests/steps/visual_approval_e2e_steps.rs`, registered both modules, and added the visual approval policy, request-path, and receipt-path fixture helpers to both `visual_contract_support.rs` files.

## Batch: approval-policy-and-lock
Owning use cases: `givn/specs/verify-change/usecase.md`.
**Design constraints (shared by the batch)**
- - `src/config/visual_approval.rs` implements `VisualApprovalPolicy::{Required, Optional}` with scalar config parsing (`required`, `optional`, absent `Optional`), named refusal, read-only load, and lock-aware `effective_for_change` where a missing field resolves `Optional`.
- - `src/config/overlay.rs` adds `visual-approval` to `POLICY_KEYS`, validates the raw config document through `VisualApprovalPolicy`, and refuses it in `givn/commands.yaml`; the strict Ise loader refuses it in `givn/ise.yaml`.
- - `src/config/lock.rs` adds optional `visual-approval` to `AddonLock`; `src/cli/new.rs` loads the policy before creating the change and `write_for_change` always writes the resolved value; `config::lock::check` does not treat policy drift as addon drift.
- - Component interface: `VisualApprovalPolicy`. No new external adapter.

- [x] **Scenario: An invalid visual approval policy is refused without rewriting configuration**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Scenario Outline covers `always`, empty, list, mapping, boolean, numeric, and tagged shapes; each is refused naming `visual-approval`, exits non-zero, and leaves `givn/config.yaml` bytes identical. Component `VisualApprovalPolicy`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 9aa15c248f85d0b0c388dd89500016068c8357c3 -- Batch: approval-policy-and-lock

- [x] **Scenario: The change lock records the visual approval policy from change start**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `givn new` writes `visual-approval: required` into `config-lock.yaml`. Component `VisualApprovalPolicy` + `config::lock`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 9aa15c248f85d0b0c388dd89500016068c8357c3 -- Batch: approval-policy-and-lock

- [x] **Scenario: A mid-change edit cannot disable a required approval policy**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A lock recording `required` wins over a later config edit to `optional`; `givn check review` still refuses the missing receipt naming `Visual approval receipt`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 9aa15c248f85d0b0c388dd89500016068c8357c3 -- Batch: approval-policy-and-lock

- [x] **Scenario: A mid-change edit cannot enable a required policy for an existing change**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A change whose lock records `optional` passes `givn check review` without a receipt after the project config changes to `required`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 9aa15c248f85d0b0c388dd89500016068c8357c3 -- Batch: approval-policy-and-lock

- [x] **Scenario: The approval policy is core configuration and works without the ISE addon**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: With `ise` disabled, a required policy still refuses `givn check review` without a receipt naming `Visual approval receipt`; the policy reader does not read `givn/ise.yaml`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 9aa15c248f85d0b0c388dd89500016068c8357c3 -- Batch: approval-policy-and-lock

- [x] **Scenario: The visual approval policy is refused in givn/ise.yaml**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Adding `visual-approval: required` to `givn/ise.yaml` makes `givn lint` refuse the strict Ise configuration naming `visual-approval`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 9aa15c248f85d0b0c388dd89500016068c8357c3 -- Batch: approval-policy-and-lock

## Batch: visual-diff-report-embeds
Owning use case: `givn/specs/verify-change/usecase.md`.
**Design constraints (shared by the batch)**
- - `src/visual/diff.rs` renders a deterministic four-column table `Status | Canonical screen reference | Before | After`; status and canonical stay in the first two columns.
- - Before links use `![before](../../../<canonical>)`; after links use `![after](evidence/visual/screens/<screen>/<size>--<state>.<ext>)`; new rows show only after, removed rows show only before.
- - Both `givn check review` and `givn visual request` write the same rendered bytes. Component `VisualDiffReport`.

- [x] **Scenario: A new visual reference embeds only its after screenshot**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A new canonical target renders `![after]` and no `![before]`; the canonical column remains the plain project-relative path. Component `VisualDiffReport`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-diff-report.feature`.

  - [x] COMMIT: 96ca431c9801650ef24d2503c147090e68901d3c -- Batch: visual-diff-report-embeds

- [x] **Scenario: A removed visual reference embeds only its before screenshot**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A removed target renders `![before]` with the `../../../` canonical link and no `![after]`; the status column stays `removed`. Component `VisualDiffReport`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-diff-report.feature`.

  - [x] COMMIT: 96ca431c9801650ef24d2503c147090e68901d3c -- Batch: visual-diff-report-embeds

## Batch: approval-request-and-receipt
Owning use case: `givn/specs/verify-change/usecase.md`.
**Design constraints (shared by the batch)**
- - `src/visual/approval.rs` implements `VisualApproval`: version 1 SHA-256 streaming over `visual-diff.md`, `docs/design/design-system.md`, and sorted `docs/design/screens/**/*.md` with length-delimited records; request and receipt JSON schemas at `verification/visual-approval-request.json` and `verification/visual-approval-receipt.json`; atomic temp-file rename; request id `va-` plus first 16 hex of SHA-256 over change, digest version, digest, and timestamp.
- - `src/cli/visual.rs` with `src/main.rs` adds `givn visual request|approve|reject --change <id> [--channel agent-mediated|tty] [--note <text>]`; `tty` refuses without `std::io::stdin().is_terminal()` naming `interactive terminal`; CLI output states the request id and digest or the recorded decision and request id.
- - Request refuses legacy, `none`, `cli`, and `Visual change: none` changes; request refreshes `visual-diff.md` first; approve/reject require a pending request and refuse stale digests naming `stale` without writing a receipt.
- - Digests and staleness follow design.md; the version 1 exclusions and in-place screenshot limitation are pinned by tests. Component interface: `VisualApproval`.

- [x] **Scenario: An approval without a pending request is refused**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `givn visual approve` without a request exits non-zero, stderr contains `Visual approval request`, and no receipt file exists. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 7994837b9086d84c2c59c128ec1e20ac103599d1 -- Batch: approval-request-and-receipt

- [x] **Scenario: A stale visual approval request refuses a decision after the visual diff report changes**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: After `visual-diff.md` changes, `givn visual approve` refuses with `stale` and writes no receipt because the recomputed digest differs. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 7994837b9086d84c2c59c128ec1e20ac103599d1 -- Batch: approval-request-and-receipt

- [x] **Scenario: An unsupported approval channel is refused**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `--channel homing-pigeon` is refused by clap with the supplied value in stderr and writes no receipt. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 7994837b9086d84c2c59c128ec1e20ac103599d1 -- Batch: approval-request-and-receipt

- [x] **Scenario: A tty approval channel requires an interactive terminal**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A non-TTY `givn visual approve --channel tty` exits non-zero naming `interactive terminal` and writes no receipt. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 7994837b9086d84c2c59c128ec1e20ac103599d1 -- Batch: approval-request-and-receipt

- [x] **Scenario: A human running the approve command in a terminal records a tty receipt**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: The existing `run_command_in_terminal` helper runs `givn visual approve --change visual-change --channel tty` under `script`; exit 0 and receipt channel `tty`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 7994837b9086d84c2c59c128ec1e20ac103599d1 -- Batch: approval-request-and-receipt

- [x] **Scenario: A backend-only declared change cannot request visual approval**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A declared web change recording `Visual change: none` refuses `givn visual request` naming `visual diff`; no request file is written. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 7994837b9086d84c2c59c128ec1e20ac103599d1 -- Batch: approval-request-and-receipt

- [x] **Scenario: A legacy project cannot request visual approval**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A legacy project refuses `givn visual request` naming `declared`; no request file is written. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 7994837b9086d84c2c59c128ec1e20ac103599d1 -- Batch: approval-request-and-receipt

- [x] **Scenario: Rerunning a change with the same screenshot paths keeps the approval receipt valid**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Rewriting evidence PNG bytes at the same paths leaves the version 1 digest unchanged; `givn check review` exits 0 with the approved receipt. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 7994837b9086d84c2c59c128ec1e20ac103599d1 -- Batch: approval-request-and-receipt

- [x] **Scenario: Non-approved inputs do not invalidate the approval receipt**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Scenario Outline changes `docs/design/tokens.json`, `review.md`, or `design.md` after approval; the digest excludes them and `givn check review` exits 0. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 7994837b9086d84c2c59c128ec1e20ac103599d1 -- Batch: approval-request-and-receipt

## Batch: approval-guidance
Owning use case: `givn/specs/verify-change/usecase.md`.
**Design constraints (shared by the batch)**
- - `assets/instructions/review.md` declared branch serves the core flow with `givn visual request --change`, `givn visual approve --change`, `givn visual reject --change`, `agent-mediated`, `approval_channel`, digest scope/staleness, the version 1 limitation, the exact phrase `no Visual approval receipt` in the optional/absent sentence, and no cryptographic claim.
- - The ISE rebuild approval paragraph sits only inside the existing `{{#if addons.ise}}` block and uses `adopted rebuild` and `discarded rebuild`; `assets/instructions/design.md` gets the matching policy note and ISE-only update.
- - `assets/templates/review.md` and `assets/config.yaml.tmpl` carry the policy-aware wording and documented key.

- [x] **Scenario: Review guidance serves the agent-mediated visual approval flow**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `givn instructions review --change visual-ui-review` on a declared web project contains the request/approve/reject commands, `agent-mediated`, `approval_channel`, and `no Visual approval receipt`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: aea354296487a1e3aa5a5287b0d66750f83e919f -- Batch: approval-guidance

- [x] **Scenario: Review guidance omits ISE rebuild approval rules while ISE is ineffective**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: With `ise` disabled, review guidance still contains `givn visual request --change` and omits `adopted rebuild` and `discarded rebuild`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: aea354296487a1e3aa5a5287b0d66750f83e919f -- Batch: approval-guidance

- [x] **Scenario: Review guidance serves ISE rebuild approval rules while ISE is effective**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: On a declared web project with effective `ise`, review guidance contains `adopted rebuild` and `discarded rebuild`; existing `no Visual approval receipt` guidance assertion stays satisfied. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: aea354296487a1e3aa5a5287b0d66750f83e919f -- Batch: approval-guidance

## Batch: review-approval-gate
Owning use case: `givn/specs/verify-change/usecase.md`.
**Design constraints (shared by the batch)**
- - `src/visual/review.rs` evaluates approval applicability after the declared visual change is recognized: declared `web`/`tui`, not `Visual change: none`, contract interface `web`/`tui`, frozen policy `required`, and not an effective-ISE rebuild with outcome `discard`.
- - When applicable, `VisualApproval::gate_findings` reports missing, rejected, malformed, unsupported-version, or stale receipts with the required message substrings; `src/integrity_hook.rs` surfaces them through the existing declared visual review path. An agent `VISUAL-REVIEW: PASS` never clears the finding.
- - Optional/absent policy, backend-only `Visual change: none`, legacy, `none`, and `cli` return no approval finding. Components: `VisualReviewGate`, `VisualApproval`, `VisualApprovalPolicy`.

- [x] **Scenario: A required approval policy refuses review with only an agent PASS**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Required policy, complete visual fixture, `VISUAL-REVIEW: PASS`, Persona, and no receipt: `givn check review` exits non-zero with `Visual approval receipt` and `missing` in stderr. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

- [x] **Scenario: A declared visual change with an approved receipt passes review when required**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: The fixture request/approve flow writes an approved receipt; `givn check review` exits 0 with the required policy. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

- [x] **Scenario: A rejected approval receipt refuses review**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A rejected receipt refuses `givn check review` with `rejected` in stderr even with `VISUAL-REVIEW: PASS`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

- [x] **Scenario: A stale approval receipt refuses review after a visual contract Markdown file changes**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Scenario Outline mutates `docs/design/design-system.md` or `docs/design/screens/reader.md` after approval; `givn check review` refuses with `stale`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

- [x] **Scenario: An approval receipt with an unsupported digest version is refused**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Setting `digest_version` to 2 refuses `givn check review` with `digest version` in stderr. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

- [x] **Scenario: A malformed approval receipt refuses review**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Malformed receipt JSON refuses `givn check review` naming `Visual approval receipt`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

- [x] **Scenario: A project without the visual approval policy key requires no approval receipt**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Absent `visual-approval` resolves `optional`; `givn check review` exits 0 without a receipt. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

- [x] **Scenario: An explicit optional approval policy requires no approval receipt**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `visual-approval: optional` frozen in the lock; `givn check review` exits 0 without a receipt. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

- [x] **Scenario: A backend-only declared change requires no approval receipt under a required policy**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `Visual change: none` with a reason under a required policy; `givn check review` exits 0 without a receipt. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

- [x] **Scenario: A declared none project passes review under a required approval policy**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Declared `user-interfaces: [none]` with required policy; no visual contract, no receipt, `givn check review` exits 0. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

- [x] **Scenario: A declared cli change passes review under a required approval policy**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Declared `user-interfaces: [cli]` with required policy, transcript, verdict, and Persona; no receipt required and `givn check review` exits 0. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

- [x] **Scenario: A legacy project passes review under a required approval policy**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: New fixture builds a legacy project with required policy, legacy visual contract, viewport screenshots, verdict, and complete run declaration; `givn check review` exits 0. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 273680b0981672ad0eae880fbd3ca3ed838c268d -- Batch: review-approval-gate

## Batch: archive-approval-gate
Owning use case: `givn/specs/archive-change/usecase.md`.
**Design constraints (shared by the batch)**
- - `src/cli/archive.rs` runs `ensure_visual_review_gate` on the fresh path before mutation and on the resume branch against the archived candidate before applying the resume plan or rerunning tests.
- - Required policy refuses missing, rejected, malformed, unsupported-version, or stale receipts; optional/absent policy, `Visual change: none`, legacy, `none`, and `cli` need no receipt.
- - `tests/steps/archive_proof_steps.rs` gains the fixture that builds a completed declared visual change with a required policy and approved receipt, runs archive against a failing suite to create a pending candidate, then removes, rejects, or stales the receipt for the resume cases.

- [x] **Scenario: Archive refuses a declared visual change with a required approval policy and no receipt**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: Required policy and approved visual fixture without a receipt: `givn archive` exits non-zero with `Visual approval receipt` in stderr and leaves the change under `givn/changes/`. Scenario file: `givn/changes/visual-approval/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: bb975a7814544addef0a8cdb374bbc2f5176d918 -- Batch: archive-approval-gate

- [x] **Scenario: Archive refuses a declared visual change with a rejected approval receipt**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: Required policy and rejected receipt: archive refuses with `rejected` before mutation and keeps the change active. Scenario file: `givn/changes/visual-approval/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: bb975a7814544addef0a8cdb374bbc2f5176d918 -- Batch: archive-approval-gate

- [x] **Scenario: Archive refuses a declared visual change whose approval receipt is stale**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: Scenario Outline mutates `docs/design/screens/reader.md` or `visual-diff.md` after approval; archive refuses with `stale` before mutation. Scenario file: `givn/changes/visual-approval/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: bb975a7814544addef0a8cdb374bbc2f5176d918 -- Batch: archive-approval-gate

- [x] **Scenario: Archive accepts a declared visual change with a required approved receipt**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: Required policy and approved receipt: archive exits 0 and promotes the visual change. Scenario file: `givn/changes/visual-approval/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: bb975a7814544addef0a8cdb374bbc2f5176d918 -- Batch: archive-approval-gate

- [x] **Scenario: Archive resume refuses a declared visual change whose required approval receipt does not hold**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: Scenario Outline creates an unproven declared visual candidate with receipt state missing/stale/rejected; resume archive exits non-zero with the named substring and keeps the candidate unproven. Scenario file: `givn/changes/visual-approval/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: bb975a7814544addef0a8cdb374bbc2f5176d918 -- Batch: archive-approval-gate

- [x] **Scenario: Archive resume accepts a declared visual change with a required approved receipt**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: An unproven declared visual candidate with an approved receipt resumes and exits 0. Scenario file: `givn/changes/visual-approval/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: bb975a7814544addef0a8cdb374bbc2f5176d918 -- Batch: archive-approval-gate

## Batch: rebuild-approval-and-promotion
Owning use cases: `givn/specs/rebuild-in-working-tree/usecase.md`, `givn/specs/archive-change/usecase.md`.
**Design constraints (shared by the batch)**
- - `src/visual/rebuild.rs` exposes the recorded rebuild outcome to `ScreenReferencePromotion`; comparison, completeness, and `Rebuild finding` rules are unchanged and canonical references stay frozen during comparison.
- - `src/visual/archive.rs` returns an empty promotion plan for a rebuild whose outcome is not `adopt` and uses the normal promotion target plan for `Rebuild outcome: adopt`; discarded rebuilds leave canonical references unchanged and may proceed without a receipt under a required policy.
- - Approval applicability exempts a discarded rebuild only while `ise` is effective; adopted rebuilds require the receipt when the frozen policy is `required`.
- - `tests/steps/verify_rebuild_visuals_steps.rs` adds the adopted-rebuild fixture and canonical bytes recording; `tests/steps/screen_reference_promotion_steps.rs` adds the discarded-rebuild fixture.

- [x] **Scenario: An adopted rebuild comparison keeps canonical references frozen before archive**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: Adopted rebuild fixture with matching evidence records canonical bytes; `givn check review` exits 0 and the canonical file is unchanged. Scenario file: `givn/changes/visual-approval/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: 4af08b58b58d61a8681f0e8c507867d3aba8cff9 -- Batch: rebuild-approval-and-promotion

- [x] **Scenario: A required approval policy refuses an adopted rebuild review without a receipt**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: Adopted rebuild with required policy and no receipt: `givn check review` exits non-zero naming `Visual approval receipt`. Scenario file: `givn/changes/visual-approval/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: 4af08b58b58d61a8681f0e8c507867d3aba8cff9 -- Batch: rebuild-approval-and-promotion

- [x] **Scenario: An approved adopted rebuild passes review when approval is required**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: Adopted rebuild with required policy and approved receipt: `givn check review` exits 0. Scenario file: `givn/changes/visual-approval/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: 4af08b58b58d61a8681f0e8c507867d3aba8cff9 -- Batch: rebuild-approval-and-promotion

- [x] **Scenario: A discarded rebuild review proceeds without an approval receipt when policy is required**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: Discarded rebuild with differing evidence and a recorded `Rebuild finding` under a required policy: `givn check review` exits 0 and `visual-diff.md` lists every canonical reference. Scenario file: `givn/changes/visual-approval/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: 4af08b58b58d61a8681f0e8c507867d3aba8cff9 -- Batch: rebuild-approval-and-promotion

- [x] **Scenario: Archive promotes an adopted ISE rebuild's fresh references**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: Adopted rebuild with fresh differing evidence and a recorded `Rebuild finding` under optional/absent policy: archive exits 0, canonical file equals rebuild evidence, archived change keeps evidence. Scenario file: `givn/changes/visual-approval/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 4af08b58b58d61a8681f0e8c507867d3aba8cff9 -- Batch: rebuild-approval-and-promotion

- [x] **Scenario: Archive promotes an approved adopted ISE rebuild behind a required approval receipt**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: Adopted rebuild with required policy and approved receipt: archive exits 0 and promotes the rebuild evidence. Scenario file: `givn/changes/visual-approval/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 4af08b58b58d61a8681f0e8c507867d3aba8cff9 -- Batch: rebuild-approval-and-promotion

- [x] **Scenario: Archive refuses an adopted ISE rebuild without the required approval receipt**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: Adopted rebuild with required policy and no receipt: archive refuses naming `Visual approval receipt` and leaves the change active. Scenario file: `givn/changes/visual-approval/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 4af08b58b58d61a8681f0e8c507867d3aba8cff9 -- Batch: rebuild-approval-and-promotion

- [x] **Scenario: Archive leaves canonical references unchanged for a discarded ISE rebuild**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: Discarded rebuild with fresh differing evidence under a required policy: archive exits 0 without a receipt, canonical file stays unchanged, archived change keeps evidence. Scenario file: `givn/changes/visual-approval/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 4af08b58b58d61a8681f0e8c507867d3aba8cff9 -- Batch: rebuild-approval-and-promotion

---

## E2E Smoke Tests

- [x] **Task: set up E2E step infrastructure and prove strict mode**

  **Design constraints**

  - Bring up the CLI fixture environment from design.md's Local Runnability section: compiled `givn` binary via `GIVN_BIN`, temporary project roots, no server, database, network, or digital twin.
  - Create `e2e/tests/steps/visual_approval_e2e_steps.rs`, extend `e2e/tests/steps/visual_diff_report_e2e_steps.rs` and `e2e/tests/steps/visual_contract_support.rs`, and register the module in `e2e/tests/steps/mod.rs`.
  - `verify.e2e_command` remains `./run-tests.sh --e2e`; strict mode remains `.fail_on_skipped()` in `e2e/tests/e2e_runner.rs`; the not-implemented stub is `unimplemented!("TODO")`.
  - Probe proof: run one undefined `@e2e` step through `./run-tests.sh --e2e`, paste the non-zero output, remove the probe, and confirm the baseline passes.

  **Strict-mode proof (recorded).** Probe `/tmp/givn-visual-e2e-setup.DZVO93/probe.feature` held a `@e2e` scenario `E2E strict mode probe` with `Given a phrase that no e2e step definition binds`. Command: `GIVN_FEATURES=<probe>/probe.feature ./run-tests.sh --e2e`. Output: `1 scenario (1 failed)` / `1 step (1 failed)` / `Step doesn't match any function`, exit 1. Probe directory removed; baseline `GIVN_FEATURES=givn/specs/verify-change/check-specification-health.feature ./run-tests.sh --e2e` exits 0 with `1 scenario (1 passed)`. Local environment: compiled `givn` binary via `GIVN_BIN` in temporary project roots; no server, database, network, or digital twin. `e2e/tests/steps/visual_approval_e2e_steps.rs` exists and is registered in `e2e/tests/steps/mod.rs`; `e2e/tests/steps/visual_contract_support.rs` carries the policy, approval path, and approval JSON helpers.

## Batch: e2e-visual-diff-report-embeds
Owning use case: `givn/specs/verify-change/usecase.md`.
**Design constraints (shared by the batch)**
- - `e2e/tests/steps/visual_diff_report_e2e_steps.rs` gains the embed assertions; the modified `@e2e` scenario keeps its title and existing table assertions while asserting both relative embeds for the changed canonical reference.
- - `e2e/tests/steps/visual_contract_support.rs` reuses the declared-project fixture and `visual-diff.md` reader.

- [x] **Scenario: Consumer reads the generated visual diff report for an affected screen state**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Modified scenario: the compiled binary runs `givn check review --change diff-change`; the report contains the status table, canonical and evidence paths, and the before/after embeds. Component `VisualDiffReport`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-diff-report.feature`.

  - [x] COMMIT: 7635b601c1e48ceaa45379994303cce3f34f2b63 -- Batch: e2e-visual-diff-report-embeds

## Batch: e2e-visual-approval-flow
Owning use case: `givn/specs/verify-change/usecase.md`.
**Design constraints (shared by the batch)**
- - `e2e/tests/steps/visual_approval_e2e_steps.rs` drives the compiled binary through `GIVN_BIN` and reuses the approval JSON readers from `e2e/tests/steps/visual_contract_support.rs`.
- - The three `@e2e` scenarios are the distinct real CLI actions: request, approve, and reject; each asserts exit status, receipt or request JSON fields, and the request-time `visual-diff.md` embed.

- [x] **Scenario: Consumer requests visual approval and receives a pending request**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `givn visual request --change visual-change` exits 0; request JSON carries a digest, request id, and `pending` status; `visual-diff.md` embeds the before and after screenshots. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 62dc03b53642ddf2b862732518b939d12277e6e8 -- Batch: e2e-visual-approval-flow

- [x] **Scenario: Consumer approves a pending visual approval and receives a receipt**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `givn visual approve --change visual-change` exits 0; receipt records `approved`, `agent-mediated`, request id and digest matching the pending request, and a timestamp. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 62dc03b53642ddf2b862732518b939d12277e6e8 -- Batch: e2e-visual-approval-flow

- [x] **Scenario: Consumer rejects a pending visual approval and receives a rejection receipt**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `givn visual reject --change visual-change --note "layout regressed"` exits 0; receipt records `rejected`, `agent-mediated`, and the note. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 62dc03b53642ddf2b862732518b939d12277e6e8 -- Batch: e2e-visual-approval-flow

---

## Batch: review-closure-tests
Owning use case: `givn/specs/verify-change/usecase.md`.

- [x] **Scenario: A project without a configuration file freezes the optional policy**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A project with a `givn` directory and no `givn/config.yaml` starts a change through `givn new` and resolves the absent policy as `optional` in the lock. Component `VisualApprovalPolicy`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 02473d18df506719f946e96a506be0efd8a747c9 -- Batch: review-closure-tests

- [x] **Scenario: A refused visual approval policy leaves no change directory**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: An invalid `visual-approval: always` declaration refuses `givn new` naming `visual-approval`, leaves `givn/config.yaml` bytes unchanged, and creates no change directory. Component `VisualApprovalPolicy`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 02473d18df506719f946e96a506be0efd8a747c9 -- Batch: review-closure-tests

- [x] **Scenario: A declared non-visual project cannot request visual approval**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Projects declaring `user-interfaces: [none]` or `user-interfaces: [cli]` refuse `givn visual request` naming `declared`. Component `VisualApproval`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 02473d18df506719f946e96a506be0efd8a747c9 -- Batch: review-closure-tests

- [x] **Scenario: A declared visual change without a visual diff cannot request visual approval**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A declared web change whose design records the contract but has no reference steps refuses `givn visual request` naming `visual diff` and writes no request. Component `VisualApproval` and `VisualDiffReport`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 02473d18df506719f946e96a506be0efd8a747c9 -- Batch: review-closure-tests

- [x] **Scenario: A malformed or mismatched visual approval request refuses a decision**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Scenario Outline mutates request `schema`, `change`, `status`, `digest_version`, `digest_algorithm`, `request_id`, or `digest`; `givn visual approve` refuses with the matching message and writes no receipt. Component `VisualApproval`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 02473d18df506719f946e96a506be0efd8a747c9 -- Batch: review-closure-tests

- [x] **Scenario: A malformed visual approval request refuses a decision**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Malformed request JSON refuses `givn visual approve` naming `Visual approval request` and writes no receipt. Component `VisualApproval`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 02473d18df506719f946e96a506be0efd8a747c9 -- Batch: review-closure-tests

- [x] **Scenario: An unreadable visual approval request refuses a decision**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: An invalid UTF-8 request file refuses `givn visual approve` naming `Visual approval request` and writes no receipt. Component `VisualApproval`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 02473d18df506719f946e96a506be0efd8a747c9 -- Batch: review-closure-tests

- [x] **Scenario: A decision with a missing visual approval digest input is refused**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Scenario Outline removes `visual-diff.md` or `docs/design/design-system.md` after a pending request; `givn visual approve` refuses naming the missing path and writes no receipt. Component `VisualApproval`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 02473d18df506719f946e96a506be0efd8a747c9 -- Batch: review-closure-tests

- [x] **Scenario: An approval receipt with an unsupported or mismatched field is refused**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Scenario Outline mutates receipt `schema`, `change`, `digest_algorithm`, `request_id`, or `timestamp`; `givn check review` refuses with the matching message. Component `VisualReviewGate` and `VisualApproval`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 02473d18df506719f946e96a506be0efd8a747c9 -- Batch: review-closure-tests

- [x] **Scenario: An unreadable approval receipt refuses review**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: An invalid UTF-8 receipt file refuses `givn check review` naming `Visual approval receipt`. Component `VisualReviewGate` and `VisualApproval`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 02473d18df506719f946e96a506be0efd8a747c9 -- Batch: review-closure-tests

- [x] **Scenario: A declared web change with a non-visual contract interface is refused without an approval finding**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A declared web project with a required policy and a change contract declaring `Interface: none` is refused for the contract without a `Visual approval receipt` finding. Component `VisualReviewGate`. Scenario file: `givn/changes/visual-approval/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 02473d18df506719f946e96a506be0efd8a747c9 -- Batch: review-closure-tests

---

**Done when:** every box checked with a batch commit, both `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` exit 0 on the full suite, and the merged step definitions cover every delta phrase.
