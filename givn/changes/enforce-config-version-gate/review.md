Review kind: self-review
Author: maki (deepseek/deepseek-flash)
Reviewer context: maki (deepseek/deepseek-flash)

# Review: enforce-config-version-gate

README-IMPACT: updated - Configuration

## Implementation Evidence Check

**Step definition scan.** `tests/steps/config_version_gate_steps.rs` and
`e2e/tests/steps/config_version_gate_e2e_steps.rs` contain 0 empty, not-implemented,
or no-op bodies. The `{}` matches are `format!` placeholders, not empty bodies.

**Commit cross-check.**

| Scenario | Commit hash | Touches production code? |
|---|---|---|
| All seven non-e2e scenarios | `23d4ab54d11f6e5e0a3ea19f6457d2839599bb56` (Batch `version-gate-core`) | yes: `src/config/version.rs`, `src/main.rs`, `src/cli/upgrade.rs`, `src/visual/migration.rs`, `tests/steps/config_version_gate_steps.rs` |
| `A project command refuses an older configuration and directs to upgrade` | `02a72f2c6b0f34bf7505a0c1ee82a77287d0313a` (Batch `version-gate-e2e`) | yes: `e2e/tests/steps/config_version_gate_e2e_steps.rs` |

The formatting follow-up `93e6fc29`, documentation/release alignment `284cf594`
and `1678303e`, and verification commit `50a4622d` are bookkeeping, not scenario
evidence. The release-alignment commit makes the existing upgrade package-version
assertions track the installed package version so the same permanent tests pass
at the workflow's pre-release `1.1.0` and after its `1.2.0` bump.

**Promised-architecture cross-check.**

| Component (from design.md) | Exists in tree? | Path |
|---|---|---|
| Single-file version rule | yes | `src/config/version.rs` |
| Dispatch gate and command-scope classification | yes | `src/main.rs` |
| Shared marker reader and release parser | yes | `src/config/version.rs`, `src/cli/upgrade.rs`, `src/visual/migration.rs` |
| Non-e2e and e2e step modules | yes | `tests/steps/config_version_gate_steps.rs`, `e2e/tests/steps/config_version_gate_e2e_steps.rs` |

KISS precedence applies: one external dependency, no external service, no complex
business rules, so no Component interface or adapter is declared.

**Strict-mode proof.** `tasks.md` records the setup probe, `GIVN_FEATURES=<probe>
GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact
"probe.feature::Undefined step probe"`, with `Step doesn't match any function`,
`1 scenario (1 failed)`, `1 step (1 failed)`, and exit status 101.

**Downgraded e2e scenario scan.**

| @e2e Scenario | Real-interface assertion present? | Driven via real browser (if UI)? | Downgraded? |
|---|---|---|---|
| A project command refuses an older configuration and directs to upgrade | yes: CLI exit status, stderr versions and `givn upgrade`, and snapshot-changed check | not a browser UI; CLI invocation through `GIVN_BIN` | no |

**E2E test-level check.** `givn/commands.yaml` reads `verify.command:
./run-tests.sh --non-e2e` and `verify.e2e_command: ./run-tests.sh --e2e`; the
regular runner excludes `@e2e` and the e2e runner selects only `@e2e`, both from
the same `GIVN_FEATURES` path. `verification/tasks-verification.json` records
`non_e2e`: 11 total, 11 passed, 0 failed, 0 skipped; `e2e`: 1 total, 1 passed,
0 failed, 0 skipped at `1678303e`.

| Capability | @e2e scenario count | Distinct actions? | Over-produced? |
|---|---|---|---|
| `apply-a-managed-upgrade` | 1 new scenario; existing upgrade and retired-command scenarios unchanged | yes: one project-command mismatch action | no |

**Duplicate-implementation check.** `verify.e2e_command` invokes
`e2e/tests/e2e_runner.rs`; the only implementation for this capability is
`e2e/tests/steps/config_version_gate_e2e_steps.rs`. No parallel or stronger
implementation exists (including untracked files).

**Local environment check.** `cargo run -- instructions` starts the CLI with no
service, database, port, or digital twin.

**Design match.**

| Decision (from design.md) | design.md says | Actually built | Matches? | Recorded adjustment? |
|---|---|---|---|---|
| D1-D5 | Hard refusal, explicit upgrade, newer refusal, unreadable-marker refusal, command scopes | Implemented in `config::version::enforce`, main dispatch, and tests | yes | n/a |
| Shared version parsing | Move marker reader and release parser into `src/config/version.rs` | Done; `upgrade` and visual migration use shared functions | yes | n/a |
| Release workflow alignment | Keep development version at 1.1.0, keep changelog Unreleased, curate release-notes/v1.2.0.md, use dynamic package-version assertions | Done in `1678303e` and recorded in design.md | yes | yes |

**Interaction coverage verification.**

| Inventory entry | Matrix row exists? | @e2e scenario exists? (title) | Promised driving mechanism | Actual driving mechanism (from step defs) | Match? |
|---|---|---|---|---|---|
| `apply-a-managed-upgrade`: run a managed upgrade | yes | A clean project without migration requirements receives one managed upgrade commit | CLI | existing e2e runner spawns `givn upgrade` | yes |
| `apply-a-managed-upgrade`: request project-state instructions with an unfinished 1.0 transition | yes | Instructions surface an unfinished 1.0 transition | CLI | existing e2e outline spawns `givn instructions` | yes |
| `apply-a-managed-upgrade`: invoke the retired engine command | yes | A consumer invoking a retired engine command is told it does not exist | CLI | existing e2e runner spawns `givn spec index` | yes |
| `apply-a-managed-upgrade`: invoke the retired history rewrite command | yes | A consumer invoking the retired history rewrite command is told it does not exist | CLI | existing e2e runner spawns `givn rewrite-history` | yes |
| `apply-a-managed-upgrade`: archive a maintenance migration | yes | A completed maintenance migration can be archived without a product specification | CLI | existing e2e runner spawns `givn archive` | yes |
| `apply-a-managed-upgrade`: run a project command while configuration version differs | yes | A project command refuses an older configuration and directs to upgrade | CLI | e2e runner spawns `GIVN_BIN` with `givn status` in a committed older-config fixture and reads stderr/exit/snapshot | yes |

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Goal, primary actor, and trigger preserved | `upgrade-a-project` goal, maintainer actor, and upgrade trigger preserved | yes |
| Capabilities and typed relationships preserved | `apply-a-managed-upgrade` remains the owning capability; no new capability or relationship | yes |
| Guarantees and rules preserved or extended as proposed | Delta adds the version-gate precondition, refusals, read-only guarantee, and upgrade-only path | yes |
| Capability placement | Delta files are under `specs/upgrade-a-project/` | yes |
| Confirmed Persona-relevant outcomes preserved | Developer and maintainer outcomes covered by refusal, newer-config, and upgrade scenarios | yes |
| Migration ledger | No migration is involved | n/a |

Confirmed Persona review: `developer--primary-user` and `givn-maintainer--owner`
are the relevant lenses. The CLI refusal and upgrade path serve both. No
rendered screen exists, so no `PERSONAS:` review entry is required for this
`Visual change: none` change.

## Visual Review

`Visual change: none`; the change alters CLI text and exit behavior only. The
opposite classification (Web UI) does not hold because no browser-rendered
surface is introduced or changed. `visual-approval` is frozen as `optional` and
no Visual approval receipt is required.

VISUAL-REVIEW: NOT APPLICABLE

## Retirements

N/A: this change retires no capability.

## Ise rebuild decision

No rebuild: `givn/ise.yaml` keeps `guidance.default_rebuild: false`, and the
change records no rebuild decision, no rebuild axes, and no clean/check
evidence. The new production file is under the existing `source: src/**` entry;
the new non-e2e step module is under `source: tests/**`; the e2e step module is
under `e2e/`.

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` treatment | `tasks.md` treatment | Completed implementation evidence | Match? |
|---|---|---|---|---|---|---|
| TC-59 version gate and scope exemptions | `docs/arc42/02-architecture-constraints.md` | Yes | D1-D5, Gate behavior | Batch constraints | `src/config/version.rs`, `src/main.rs`, delta scenarios | yes |
| Project configuration interface version gate | `docs/arc42/03-context-and-scope.md` | Yes | Gate behavior | Batch constraints | `src/main.rs`, `src/config/version.rs` | yes |
| `config::version` module and dispatch responsibility | `docs/arc42/05-building-block-view.md` | Yes | Architecture Impact | Batch constraints | `src/config/version.rs`, `src/main.rs` | yes |
| Runtime version gate flow | `docs/arc42/06-runtime-view.md` §6.25 | Yes | Gate behavior | Batch constraints | `src/config/version.rs`, `src/main.rs` | yes |
| Configuration versioning and refusal outcomes | `docs/arc42/08-crosscutting-concepts.md` §8.10 | Yes | Gate behavior | Batch constraints | `src/config/version.rs` | yes |
| ADR-023 amendment and R-185 risk | `docs/arc42/09-architecture-decisions.md`, `docs/arc42/adr/ADR-023-versioned-config-upgrade.md`, `docs/arc42/11-risks-and-technical-debt.md` | Yes | Decisions, Gate behavior | Batch constraints | ADR-023 amendment, risk row, `src/config/version.rs` | yes |
| QC-21 version-gate quality scenario | `docs/arc42/10-quality-requirements.md` | Yes | Gate behavior | Batch constraints | delta scenarios | yes |
| Configuration version and version gate vocabulary | `docs/glossary.md`, `docs/internals-glossary.md` | Yes | Overview, Gate behavior | Batch constraints | term additions, consistent code/spec usage | yes |
| Project configuration compatibility responsibility | `docs/domain-model.md` | Yes | Data Model Changes | Batch constraints | configuration version wording in domain model | yes |
| Deployment version behavior | `docs/arc42/07-deployment-view.md` | Yes | Release workflow alignment | Batch constraints | `upgrade writes the current package version` in chapter 7; `Cargo.toml`/`Cargo.lock` at 1.1.0 | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content; no ASCII diagrams were introduced.
- [x] Every Arc42 fact or architecture decision relevant to this change is represented in `design.md` and mapped to tasks.
- [x] The completed implementation follows those facts and decisions; evidence names the files, commands, and receipt.
- [x] Architecture changes discovered during implementation are recorded in the durable chapter and `arc42.md`, including the release-workflow version alignment.
- [x] No mismatch remains.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` defines **Configuration version**; `docs/internals-glossary.md`
defines **Configuration version marker** and **Version gate**. Specs, design,
documents, and code use those terms and avoid competing synonyms. The structural
model's Project configuration responsibility names the version gate; no new
aggregate or relationship was introduced.

## Coverage

The archive coverage gate measures the merged candidate and publishes the
authoritative coverage evidence in the archive receipt. Before archive, the
change-scoped receipt records `non_e2e` 11/11 and `e2e` 1/1 passed at
`1678303e`, and static inspection found no uncovered changed behavior:

| Location | Change | Classification | Evidence |
|---|---|---|---|
| `src/config/version.rs` | changed/new | covered | Unit tests for matching, older, newer, missing/unreadable marker, missing configuration, and unreadable path; delta scenarios exercise the CLI branch |
| `src/main.rs` dispatch gate | changed | covered | Delta refusal, matching, newer, upgrade, and global scenarios; e2e CLI scenario |
| `src/cli/upgrade.rs`, `src/visual/migration.rs` shared reader/parser | changed | covered | Existing upgrade and visual-migration regression scenarios plus unit tests |
| `tests/steps/config_version_gate_steps.rs`, `e2e/tests/steps/config_version_gate_e2e_steps.rs` | new | covered | All delta scenarios executed |
| Permanent fixture/spec alignment | changed | covered | Targeted upgrade and visual-migration scenarios passed at package version 1.1.0 |
| Docs, README, glossary, Arc42, changelog, release notes | changed | not executable | Reviewed by the Arc42 table and documentation diffs |

No dead code remains and no missing-test gap is open.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "enforce-config-version-gate",
  "status": "passed",
  "head": "1678303edcf908212904d839bb65041770fe0540",
  "command": "./run-tests.sh --non-e2e",
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 11, "passed": 11, "failed": 0, "skipped": 0 },
    "e2e": { "status": "passed", "total": 1, "passed": 1, "failed": 0, "skipped": 0 }
  }
}
```

**Receipt status:** passed

## Overlap dispositions

`givn lint --change enforce-config-version-gate` exits 0. The remaining notices
are `[SUBST]` and `[SHAPE]` structural advisories, not duplicate or shape-match
blocking findings; no overlap disposition is required.

## Split-or-keep

No delta scenario exceeds the 14-step threshold; no split decision applies.

## Sign-off

- [x] Implementation evidence check: clean (0 empty bodies, commits verified, promised module exists, strict proof recorded, no downgraded e2e).
- [x] Scenario execution evidence recorded per scope in the change verification receipt.
- [x] Every coverage gap is classified and resolved or documented; archive measures the merged candidate.
- [x] No `@wip` tags remain in the delta spec.
- [x] The delta spec contains no implementation-layer detail.
- [x] Local run command starts the full stack (single CLI binary, no external service or digital twin).
- [x] Exact e2e files were identified and the tree searched for a parallel implementation.
- [x] `non_e2e` excludes `@e2e`, `e2e` selects only `@e2e`, both receive the same `GIVN_FEATURES`; zero failures and skips.
- [x] Implementation matches design.md as reviewed, with the release-workflow alignment recorded.
- [x] Interaction coverage verified for every inventory entry.
- [x] No finding is excused outside the three coverage buckets.

REVIEW: PASS
