# Tasks: ise-default-rebuild-enforcement

Owning use cases: `givn/specs/create-change/usecase.md`, `givn/specs/obtain-effective-guidance/usecase.md`, `givn/specs/verify-change/usecase.md`, `givn/specs/archive-change/usecase.md`, `givn/specs/configure-ise/usecase.md`, `givn/specs/rebuild-in-working-tree/usecase.md`, and `givn/specs/fragments/fragment.md` (included by `create-change`).

The bootstrap change records `Rebuild decision: skip`; it does not rebuild. All implementation deletes nothing.

## Setup

- [x] **Task: re-prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode `fail_on_skipped` in `tests/features_runner.rs`.
  - Single-scenario command: `GIVN_FEATURES=givn/changes/ise-default-rebuild-enforcement/specs cargo test --locked --test features_runner -- --exact '<usecase>/<capability>.feature::<title>'`.
  - `verify.command` and `verify.e2e_command` unchanged.

  **Strict-mode proof.** `GIVN_FEATURES=/tmp/opencode/strict-probe.feature cargo nextest run --locked --test features_runner -- 'strict-probe.feature::The undefined step fails the run'` exited 100: 1 scenario failed, 1 step failed with `Step doesn't match any function`. The probe feature lives outside the repository and was removed; no baseline file changed.


## Batch: enforcement-design-and-lock

Owning use cases: `givn/specs/verify-change/usecase.md`

**Design constraints (shared by the batch)**
- `src/ise/enforcement.rs` opt-in guards, decision parser, target validation; `src/cli/check.rs` design branch; `src/cli/instructions.rs` implement alias; lock/project baseline. No `givn/ise.yaml` read when project off or lock false.
- Use the approved `design.md` sections and the existing fixture vocabulary in `tests/steps/default_rebuild_support.rs`; add generic steps to the per-capability step file named in the design.

- [x] **Scenario: Check design refuses an enforced change without a rebuild decision**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design refuses a rebuild target outside source**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design refuses a rebuild target that is part of the Specification**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design refuses a rebuild without a rebuild execution value**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design accepts a rebuild with valid targets and execution**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design accepts a skip with a non-empty reason**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design refuses a skip with an empty reason**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Consumer runs check design on an enforced change and is blocked without a decision**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design accepts an exact-line enforced record**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design ignores fenced and commented decision examples**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design refuses a repeated decision line**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design refuses an unknown decision value**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design refuses a target outside the project**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design leaves an absent target to the evidence phase**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design refuses a rebuild without targets**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design refuses repeated target and execution lines**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design refuses an unknown execution value**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: Check design refuses repeated skip reason lines**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

- [x] **Scenario: The new gate follows the additional opt-in while old locked functions keep their baseline**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-design-and-lock`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock

  Batch commit: `COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-design-and-lock`
## Batch: enforcement-gates

Owning use cases: `givn/specs/verify-change/usecase.md`

**Design constraints (shared by the batch)**
- `src/cli/check.rs` tasks/review gates; `src/cli/archive.rs` gate; per-target removed paths; latest clean; instance token; recording mode; existing errors unchanged.
- Use the approved `design.md` sections and the existing fixture vocabulary in `tests/steps/default_rebuild_support.rs`; add generic steps to the per-capability step file named in the design.

- [x] **Scenario: Check tasks applies the rebuild decision preflight before verification**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-gates`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-gates

- [x] **Scenario: Check tasks keeps the existing missing configuration error**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-gates`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-gates

  Batch commit: `COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: enforcement-gates`

## Batch: enforcement-review-evidence

Owning use cases: `givn/specs/verify-change/usecase.md`

**Design constraints (shared by the batch)**
- `src/ise/enforcement.rs` latest-clean selection, per-target `removed_paths`, token, skip confirmation, fresh-context proof; `src/cli/check.rs` review gate.
- Use the approved `design.md` sections and the existing fixture vocabulary in `tests/steps/default_rebuild_support.rs`; add generic steps to the per-capability step file named in the design.

- [x] **Scenario: Check review refuses a rebuild without clean evidence**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a rebuild without check evidence**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a skip without the reviewed confirmation**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review accepts a rebuild with clean and check evidence**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review requires fresh-context proof when fresh_subagent is true**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review accepts a fresh-context rebuild with a matching subagent record**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Consumer runs check review on an enforced rebuild and receives the evidence failure**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a change without the enforced decision**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a skip confirmed only in review**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a skip confirmed only in design-review**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a mismatched skip reason**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review accepts a reviewed skip**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review requires the same execution value in design and review**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review accepts a fresh-context rebuild with a matching session record**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses an agent-reported evidence entry**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a dry-run clean**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review accepts a whole-system clean for a component rebuild**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a check before the clean**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a check with a different revision**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a clean that did not remove the declared target**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review accepts a truncated command label with structured evidence**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a clean with no removed files**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a failed check command**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review keeps the existing invalid configuration error**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Old evidence for the same change id after archive does not count**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a two-target rebuild where only one target was removed**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a later clean without its check**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses targeted evidence without a matching command**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: fb9749259ab3f47073ff1adeecba6950aaf2730c -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a session record from another change**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: fb9749259ab3f47073ff1adeecba6950aaf2730c -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a subagent record from another change**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: fb9749259ab3f47073ff1adeecba6950aaf2730c -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses a name-only session record**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: fb9749259ab3f47073ff1adeecba6950aaf2730c -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses check evidence with different declared targets**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: fb9749259ab3f47073ff1adeecba6950aaf2730c -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses check evidence with empty declared targets against a non-empty clean**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: fb9749259ab3f47073ff1adeecba6950aaf2730c -- Batch: enforcement-review-evidence

- [x] **Scenario: Check review refuses missing evidence when recording is off**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: see batch `enforcement-review-evidence`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature`.

  - [x] COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence

  Batch commit: `COMMIT: 8bc7f722f9a5e22f642000b1e4b17029c20e660e -- Batch: enforcement-review-evidence`
## Batch: instruction-serving

Owning use cases: `givn/specs/obtain-effective-guidance/usecase.md`

**Design constraints (shared by the batch)**
- `src/cli/instructions.rs` conditional enforcement section for design/design-review/tasks/implement/review/ise; keep `steps` and old axes branch; `implement` change-first lock guards.
- Use the approved `design.md` sections and the existing fixture vocabulary in `tests/steps/default_rebuild_support.rs`; add generic steps to the per-capability step file named in the design.

- [x] **Scenario: The ise instruction reflects configured rebuild guidance and fresh subagent setting**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  Design constraints: see batch `instruction-serving`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/obtain-effective-guidance/serve-extended-rules.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-serving

- [x] **Scenario: The enforced rebuild section is served for the design and downstream guidance**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  Design constraints: see batch `instruction-serving`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/obtain-effective-guidance/serve-extended-rules.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-serving

- [x] **Scenario: The implement instruction is served as its own id**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  Design constraints: see batch `instruction-serving`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/obtain-effective-guidance/serve-extended-rules.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-serving

- [x] **Scenario: The enforced rebuild section is omitted for an inactive setting**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  Design constraints: see batch `instruction-serving`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/obtain-effective-guidance/serve-extended-rules.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-serving

- [x] **Scenario: The active design guidance rewrites the execution placement claim**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  Design constraints: see batch `instruction-serving`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/obtain-effective-guidance/serve-extended-rules.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-serving

- [x] **Scenario: The inactive design guidance keeps the advisory-only sentence**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  Design constraints: see batch `instruction-serving`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/obtain-effective-guidance/serve-extended-rules.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-serving

- [x] **Scenario: The inactive ise guidance keeps the advisory-only sentence**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  Design constraints: see batch `instruction-serving`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/obtain-effective-guidance/serve-extended-rules.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-serving

- [x] **Scenario: The ise instruction documents the default-rebuild enforcement**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  Design constraints: see batch `instruction-serving`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/obtain-effective-guidance/serve-extended-rules.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-serving

- [x] **Scenario: The implement instruction is unavailable when opt-in is inactive**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  Design constraints: see batch `instruction-serving`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/obtain-effective-guidance/serve-extended-rules.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-serving

- [x] **Scenario: The implement id follows the additional lock-aware opt-in**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  Design constraints: see batch `instruction-serving`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/obtain-effective-guidance/serve-extended-rules.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-serving

  Batch commit: `COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-serving`
## Batch: design-guidance

Owning use cases: `givn/specs/create-change/usecase.md`

**Design constraints (shared by the batch)**
- `assets/instructions/design.md`, `design-review.md`, `review.md`, `tasks.md` distinguish the three-axis `Ise rebuild decision` from the enforced `Rebuild decision`; no new gate bypass.
- Use the approved `design.md` sections and the existing fixture vocabulary in `tests/steps/default_rebuild_support.rs`; add generic steps to the per-capability step file named in the design.

- [x] **Scenario: The design guidance requires one Ise rebuild decision for a rebuilding change**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: see batch `design-guidance`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/create-change/ise-rebuild-decision.feature`.

  - [x] COMMIT: d475c1b3ce1dc01fe089d58f575910b475ee589f -- Batch: design-guidance

- [x] **Scenario: The design guidance reflects the configured Ise rebuild guidance**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: see batch `design-guidance`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/create-change/ise-rebuild-decision.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: design-guidance

- [x] **Scenario: The design guidance requires rebuild targets under source**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: see batch `design-guidance`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/create-change/ise-rebuild-decision.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: design-guidance

- [x] **Scenario: The design guidance requires the rebuild execution value**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: see batch `design-guidance`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/create-change/ise-rebuild-decision.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: design-guidance

- [x] **Scenario: The design guidance requires a non-empty rebuild skip reason**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: see batch `design-guidance`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/create-change/ise-rebuild-decision.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: design-guidance

- [x] **Scenario: The design-review guidance requires the reviewed skip confirmation**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: see batch `design-guidance`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/create-change/ise-rebuild-decision.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: design-guidance

- [x] **Scenario: The review guidance requires fresh-context proof for an enforced fresh rebuild**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: see batch `design-guidance`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/create-change/ise-rebuild-decision.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: design-guidance

- [x] **Scenario: The served ise sequence states the default-rebuild enforcement**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: see batch `design-guidance`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/create-change/prose-consolidation.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: design-guidance

  Batch commit: `COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: design-guidance`

## Batch: instruction-integrity

Owning use cases: `givn/specs/fragments/usecase.md`

**Design constraints (shared by the batch)**
- `assets/instructions/ise.md` and `docs/ise.md` state the enforcement fields, refusal names, and H6 evidence limits; `tests/steps/instruction_integrity_steps.rs` assertions.
- Use the approved `design.md` sections and the existing fixture vocabulary in `tests/steps/default_rebuild_support.rs`; add generic steps to the per-capability step file named in the design.

- [x] **Scenario: The ise instruction carries the rebuild execution obligation**

  Owning use case: `givn/specs/fragments/usecase.md`.

  Design constraints: see batch `instruction-integrity`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/fragments/instruction-integrity.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-integrity

- [x] **Scenario: The ise instruction states the clean and check evidence limits**

  Owning use case: `givn/specs/fragments/usecase.md`.

  Design constraints: see batch `instruction-integrity`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/fragments/instruction-integrity.feature`.

  - [x] COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-integrity

  Batch commit: `COMMIT: 9bfdd667b05ac7b60574bac58f2c44fde55b3750 -- Batch: instruction-integrity`

## Batch: evidence-recording

Owning use cases: `givn/specs/rebuild-in-working-tree/usecase.md`

**Design constraints (shared by the batch)**
- `src/ise/clean.rs`/`check.rs` carry actual removed paths and base revision; `src/cli/ise.rs`/`history.rs` record targeted step only after project/lock/opt-in and record-mode guards; token after append; no recording-off bypass.
- Use the approved `design.md` sections and the existing fixture vocabulary in `tests/steps/default_rebuild_support.rs`; add generic steps to the per-capability step file named in the design.

- [x] **Scenario: An invalid base configuration keeps the existing check error**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: see batch `evidence-recording`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/rebuild-in-working-tree/check-frozen-specification.feature`.

  - [x] COMMIT: 5584d35e5e87e9957b7805d778c3636af8af9dc9 -- Batch: evidence-recording

- [x] **Scenario: Clean and check runs are recorded as change evidence**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: see batch `evidence-recording`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/rebuild-in-working-tree/clean-replaceable-source.feature`.

  - [x] COMMIT: fb9749259ab3f47073ff1adeecba6950aaf2730c -- Batch: evidence-recording

- [x] **Scenario: A dry-run clean records no evidence entry**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: see batch `evidence-recording`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/rebuild-in-working-tree/clean-replaceable-source.feature`.

  - [x] COMMIT: 5584d35e5e87e9957b7805d778c3636af8af9dc9 -- Batch: evidence-recording

- [x] **Scenario: A clean for an absent target records no removed path**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: see batch `evidence-recording`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/rebuild-in-working-tree/clean-replaceable-source.feature`.

  - [x] COMMIT: 5584d35e5e87e9957b7805d778c3636af8af9dc9 -- Batch: evidence-recording

- [x] **Scenario: An ise-off clean refuses without recording evidence**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: see batch `evidence-recording`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/rebuild-in-working-tree/clean-replaceable-source.feature`.

  - [x] COMMIT: 5584d35e5e87e9957b7805d778c3636af8af9dc9 -- Batch: evidence-recording

- [x] **Scenario: An active-addon inactive-opt-in clean records only the command entry**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: see batch `evidence-recording`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/rebuild-in-working-tree/clean-replaceable-source.feature`.

  - [x] COMMIT: 5584d35e5e87e9957b7805d778c3636af8af9dc9 -- Batch: evidence-recording

- [x] **Scenario: An active opt-in with recording off writes no evidence**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: see batch `evidence-recording`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/rebuild-in-working-tree/clean-replaceable-source.feature`.

  - [x] COMMIT: 5584d35e5e87e9957b7805d778c3636af8af9dc9 -- Batch: evidence-recording

- [x] **Scenario: An invalid configuration keeps the existing clean error**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: see batch `evidence-recording`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/rebuild-in-working-tree/clean-replaceable-source.feature`.

  - [x] COMMIT: 5584d35e5e87e9957b7805d778c3636af8af9dc9 -- Batch: evidence-recording

  Batch commit: `COMMIT: 5584d35e5e87e9957b7805d778c3636af8af9dc9 -- Batch: evidence-recording`
## Batch: archive-gate

Owning use cases: `givn/specs/archive-change/usecase.md`

**Design constraints (shared by the batch)**
- `src/cli/archive.rs` invokes the same review gate before mutation; token moves with the change; positive archive token path; no archive of missing evidence.
- Use the approved `design.md` sections and the existing fixture vocabulary in `tests/steps/default_rebuild_support.rs`; add generic steps to the per-capability step file named in the design.

- [x] **Scenario: Archive refuses an enforced change without the enforced rebuild decision before moving**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: see batch `archive-gate`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: 68dcc5d3a3dd5a0f91cf09bbdd8a92920a0ad610 -- Batch: archive-gate

- [x] **Scenario: Archive refuses an enforced rebuild without clean evidence before moving**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: see batch `archive-gate`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: 68dcc5d3a3dd5a0f91cf09bbdd8a92920a0ad610 -- Batch: archive-gate

- [x] **Scenario: Archive refuses an enforced rebuild without check evidence before moving**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: see batch `archive-gate`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: 68dcc5d3a3dd5a0f91cf09bbdd8a92920a0ad610 -- Batch: archive-gate

- [x] **Scenario: Archive refuses an enforced skip without the reviewed confirmation**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: see batch `archive-gate`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: 68dcc5d3a3dd5a0f91cf09bbdd8a92920a0ad610 -- Batch: archive-gate

- [x] **Scenario: Archive refuses a skip confirmed only in review**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: see batch `archive-gate`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: 68dcc5d3a3dd5a0f91cf09bbdd8a92920a0ad610 -- Batch: archive-gate

- [x] **Scenario: Archive accepts a reviewed skip before moving**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: see batch `archive-gate`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: 68dcc5d3a3dd5a0f91cf09bbdd8a92920a0ad610 -- Batch: archive-gate

- [x] **Scenario: Archive preserves the instance token for an enforced rebuild**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: see batch `archive-gate`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: 68dcc5d3a3dd5a0f91cf09bbdd8a92920a0ad610 -- Batch: archive-gate

  Batch commit: `COMMIT: 68dcc5d3a3dd5a0f91cf09bbdd8a92920a0ad610 -- Batch: archive-gate`

## Batch: config-activation

Owning use cases: `givn/specs/configure-ise/usecase.md`

**Design constraints (shared by the batch)**
- `src/ise/enforcement.rs` project/lock/lenient-default guards; `check design` inactive baseline; old locked functions unchanged; no new instruction id or history when inactive.
- Use the approved `design.md` sections and the existing fixture vocabulary in `tests/steps/default_rebuild_support.rs`; add generic steps to the per-capability step file named in the design.

- [x] **Scenario: The default rebuild setting activates enforcement while ise is effective**

  Owning use case: `givn/specs/configure-ise/usecase.md`.

  Design constraints: see batch `config-activation`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/configure-ise/ise-config.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: config-activation

- [x] **Scenario: An inactive default rebuild setting leaves check design unchanged**

  Owning use case: `givn/specs/configure-ise/usecase.md`.

  Design constraints: see batch `config-activation`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/configure-ise/ise-config.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: config-activation

- [x] **Scenario: An ise-off project ignores a leftover configuration**

  Owning use case: `givn/specs/configure-ise/usecase.md`.

  Design constraints: see batch `config-activation`; scenario file `givn/changes/ise-default-rebuild-enforcement/specs/configure-ise/ise-config.feature`.

  - [x] COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: config-activation

  Batch commit: `COMMIT: 110c5df0874a09bfc34ed495084119384943edfe -- Batch: config-activation`