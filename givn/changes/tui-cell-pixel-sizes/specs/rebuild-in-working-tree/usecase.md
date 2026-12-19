<!-- givn:base-sha256:80e634b88cb73923657797dbde3bb68d917b2644c99ea6ec901bc2111a58bd89 -->
# Use case: rebuild-in-working-tree

## Level

!

## Actors

- Developer (the consumer-project owner; the Givn maintainer when Givn rebuilds itself)
- Supporting: Agent (writes the replacement from the Specification)
- Supporting: Independent verifier (confirms the frozen Specification after the rebuild)

## Goal

Rebuild replaceable source in the project working tree from the Specification, and confirm that the Specification and the End-to-end tests stayed unchanged while the source was replaced.

The delta: the legacy project exemption is removed from the visual approval gate;
archived history stays read-only accessible.

## Trigger

The developer starts a working-tree rebuild.

## Preconditions

- `ise` is effective in the project.
- `givn/ise.yaml` names the retained `keep:` entries, the `e2e:` package, and the replaceable `source:` roots.
- The working tree is clean: no tracked modification, no untracked non-ignored file.
- One version-control backend owns the project: Git or Fossil.
- The project records at least one revision.
- A change-owned rebuild records an `Ise rebuild decision` with all three axes: `Rebuild scope`, `Rebuild access`, and `Rebuild outcome`. A change-free `Rebuild outcome: discard` rebuild records no decision.
- For a declared `web` or `tui` rebuild whose frozen `visual-approval` policy is `required`, an adopted rebuild requires a current approved `Visual approval receipt`; a discarded rebuild may proceed with the visual diff report.

## Main flow

1. The developer finalizes the Specification (`keep:` + `e2e:` + `givn/ise.yaml`) or its delta and commits it. That revision is the base revision.
2. The developer runs `givn ise clean` to rebuild the whole System, or `givn ise clean <path>...` to rebuild one Component. Each path names a tracked file or a tracked directory.
3. The system checks the `ise` addon, the clean working tree, the Ise configuration at the base revision, the disjointness of the `e2e:` and `source:` entries, and the recorded content of every deletion candidate before it deletes anything.
4. The system resolves the removal set: every tracked file under a `source:` root that no `keep:` or `e2e:` entry covers and that is not `givn/ise.yaml`. Without a path that is the whole replaceable source; with paths, only the named files and the tracked files beneath the named directories.
5. The system refuses, naming the path and its reason, when a named path lies outside every `source:` root or is itself covered by a `keep:` or `e2e:` entry. A refusal deletes nothing.
6. The system deletes the removal set from the working tree and removes parent directories it leaves empty, up to the project root. It prints `Backend`, `Base revision`, `Removed`, `Kept specification`, and a `Next` line naming the base revision for `givn ise check`.
7. With `--dry-run` the system prints the same report with `Would remove` in place of `Removed` and deletes nothing.
8. The agent writes the replacement from the Specification. It reads the Specification files, the component tests, and the project's normal test workflow, and it does not consult version-control history for the removed source.
9. The developer runs the component tests and the End-to-end tests declared in `givn/commands.yaml`.
10. The developer runs `givn ise check --since <base-revision>`, with the rebuilt component paths for a single-component rebuild. The system reads the Ise configuration and the tracked files at the base revision and compares each Specification file with the working tree: a file that no longer exists is `missing`, one whose bytes, executable bit, or symlink target differ is `changed`, and a working-tree file that a current `keep:` or `e2e:` entry matches and the base revision did not record is `added`.
11. The system prints `Specification: match` or the combined non-zero counts across both sets, then `Retained files (keep): match` or the same form for the `keep:` entries plus `givn/ise.yaml`, then `End-to-end tests (e2e): match` or the same form for the `e2e:` entries alone, then `Changed outside scope: <n>` with one path line per changed, missing, or added path outside the rebuild scope. It exits 0 when both frozen sets say `match`, even when outside-scope changes exist.
12. When the frozen `visual-approval` policy is `required`, the agent requests approval with `givn visual request --change <id>`, shows the rebuild `visual-diff.md` with embedded before and after screenshots to the human in the harness or ACP client in use, and records the answer with `givn visual approve --change <id>` or `givn visual reject --change <id>`. The receipt stores the approved or rejected decision over the versioned visual approval digest; an adopted rebuild blocks without an approved receipt, while a discarded rebuild may proceed with the diff report.
13. For `Rebuild outcome: adopt` the developer commits the result and archives the change normally; the archive promotes the approved rebuild evidence to the new canonical Screen references. For `discard`, the developer restores the previous state with `git restore` or `fossil revert` and records the finding as a `Rebuild finding`; canonical references stay unchanged.

## Extensions

- 3: `ise` is not effective → the system refuses by name, reads no Ise configuration, and deletes nothing; protects the minimal guarantee.
- 3: the working tree is dirty → the system refuses, names every dirty path, and deletes nothing; protects the minimal guarantee.
- 3: `givn/ise.yaml` is absent → the system refuses, names the path, and deletes nothing; protects the minimal guarantee.
- 3: `givn/ise.yaml` is absent from the base revision or differs from the working-tree copy → the system refuses, names the path and the revision, and deletes nothing; protects the minimal guarantee.
- 3: `givn/ise.yaml` does not load → the system refuses, names the path and the loader's reason, and deletes nothing; protects the minimal guarantee.
- 3: the Ise configuration matches no tracked file in an explicit `keep:` or `e2e:` entry while the removal set is non-empty → the system refuses and deletes nothing; protects against a typo-glob that would retain nothing.
- 3: the project root is not owned by one backend, or both a Git and a Fossil marker sit at the root → the system refuses with the backend selector's message and deletes nothing; protects the minimal guarantee.
- 3: the committed `e2e:` entries and `source:` roots overlap → the system refuses, names the overlapping entries, and deletes nothing; protects the minimal guarantee.
- 5: a named path lies outside every `source:` root → the system refuses, names the path and the `source:` entries, and deletes nothing; protects the minimal guarantee.
- 5: a named path, or a tracked file under a named directory, is matched by a `keep:` or `e2e:` entry or is `givn/ise.yaml` → the system refuses, names the path and the entry key, and deletes nothing; protects the minimal guarantee.
- 5: a named path names nothing the revision tracks → the system removes nothing for it and reports the count it did remove; protects the success guarantee.
- 10: the base revision does not exist → the system refuses, names the revision, and prints no compared input set lines; protects the minimal guarantee.
- 10: the base revision does not record `givn/ise.yaml` → the system refuses and names the path and the revision; protects the minimal guarantee.
- 10: a Specification file was deleted from disk but the backend still lists it → the system reports the path as `missing`; protects the success guarantee.
- 10: a working-tree file newly matches a current `keep:` or `e2e:` entry → the system reports the path as `added`; protects the success guarantee.
- 12: the frozen `visual-approval` policy is `required` and the receipt is missing, rejected, or stale → an adopted rebuild and its archive promotion refuse naming `Visual approval receipt`, while a discarded rebuild may proceed with the visual diff report; protects the minimal guarantee.
- 12: the policy is `optional`, absent, or the change declares `none` or `cli` → no receipt is required; an undeclared legacy project is refused by the visual review gate and archive instead of receiving an exemption; protects the success guarantee.
- 13: archive of an adopted rebuild promotes the approved fresh rebuild evidence to the new canonical Screen references; a discarded rebuild leaves canonical references unchanged; protects the success guarantee.

## Rules

- The removal set is set arithmetic over the tracked files at the current revision: a file under a `source:` root is replaceable unless a `keep:` or `e2e:` entry or `givn/ise.yaml` covers it. `givn/ise.yaml` is an implicit Specification entry and is never removed.
- A named path is never expanded as a glob. A named directory expands to the tracked files beneath it; a named file is one candidate; a path the revision does not track resolves to no candidate.
- All named paths are resolved and checked before the first deletion. One refusal leaves the working tree byte-for-byte unchanged.
- A tracked file that matches both a `keep:` or `e2e:` entry and a `source:` root is a Specification file: it stays.
- The End-to-end tests are part of the Specification. The committed `e2e:` entries must not overlap `source:`; an overlap makes the removal set ambiguous and refuses the whole command. The blocking check reads the backend's content paths and their parent directories, not the advisory project walk.
- A deletion candidate must match the base revision: regular-file bytes and executable bit, or a symlink's target. A changed file is refused even when the backend's dirty check hides it (for example Git `assume-unchanged`). A symlinked parent directory is refused, and a failed unlink names the paths already removed and the paths still present.
- A successful `givn ise clean` and `givn ise check --since` are recorded as command entries in the project's development record, scoped to the active change when one resolves, with their arguments in the bounded label. Only when the active change is opt-in (project `ise` enabled, change lock not `ise:false`, `default_rebuild: true`), the command runs in a change scope, and the existing recording mode permits writing, each successful command also records one targeted `step` entry with source `givn`, the declared command targets, the actual removed paths, the base revision, the match states, and the change-instance token; the first targeted write also records a process-local `invocation` correlation in both the targeted entry and the command entry the same process writes, and a check entry copies its declared targets from the latest clean for the same instance and base revision. The first clean creates the token file only after the first clean entry is appended. With the project off or the lock false the command semantics stay unchanged and no targeted evidence is written; with the guards passed and inactive `default_rebuild`, only the existing command entry is recorded and no token file is created. With recording off, no command or targeted entry and no token is written. The enforcement gate reads the command and targeted entries as evidence and requires a successful command entry with the same `invocation` for each targeted entry; the commands' own output, exit codes, and deletion behavior are unchanged.
- The report prints `Backend: <git|fossil>`, `Base revision: <revision>`, `Removed: <n>` or `Would remove: <n>`, `Kept specification: <n>`, and a `Next:` line that names the base revision for `givn ise check --since`, in that order. `Kept specification` counts the tracked Specification files, `givn/ise.yaml` included.
- A successful clean exits 0, a refusal exits 1, and a usage error exits 2.
- The clean-state check is read-only on the version-control backend: it reports dirty paths without rewriting the index or taking an optional lock, so a checkout whose index cannot be written still reaches the report.
- Empty parent directories left by the deletion are removed up to, but never including, the project root. A directory that still holds files stays.
- `givn ise check --since <revision> [<path>...]` reads the Ise configuration and the tracked paths at the base revision, never the working-tree Ise configuration, so an Ise configuration edited during the rebuild cannot redefine the frozen set.
- Without paths the rebuild scope is every declared `source:` entry; with paths it is each named path and its descendants, normalized relative to the project root.
- An outside-scope path is a changed, missing, or added path outside `keep:`, `e2e:`, and the rebuild scope. & and untracked non-ignored files. The `Changed outside scope` line is advisory: it never changes the exit code. Specification or End-to-end drift still exits 1.
- The Specification is `keep:` + `e2e:` + `givn/ise.yaml`. Its two compared sets are `Retained files (keep)` (the `keep:` entries plus `givn/ise.yaml`) and `End-to-end tests (e2e)` (the `e2e:` entries), and the `Specification:` line combines both. A path belongs to exactly one set, and `e2e` wins when both match.
- A base Specification path is compared with the working tree through its filesystem entry: a regular file by bytes and executable bit, a symlink by its target text, and a repository link by its recorded gitlink object id. A recorded gitlink whose working-tree identity cannot be read is refused rather than treated as a match. A symlinked parent directory makes the path `changed`. The index alone is not evidence: a file deleted only on disk stays listed by Git and must report as `missing`.
- An `added` path is a working-tree content path that the base revision does not list, that physically exists on disk, and that the current Ise configuration matches. It is classified into `End-to-end tests (e2e)` when an `e2e:` entry matches it and into `Retained files (keep)` otherwise.
- A changed or missing path prints one `- <path>` line; an added path prints one `+ <path>` line. The count line lists only non-zero counts in the order `changed`, `missing`, `added`, comma-separated, and prints `match` alone when the set holds no drift.
- A successful check exits 0, including when `Changed outside scope` is non-zero; Specification or End-to-end drift or a refusal exits 1, and a usage error exits 2.
- Both commands operate on project-relative paths and the selected backend. No language-specific discovery, no package manifest, and no import analysis participates.
- `givn ise check` is read-only. It never edits the working tree and never runs a test command.
- The gate on `Rebuild outcome: adopt` and the archive gates are unchanged: an adopted rebuild still executes the retained component corpus, and the archive still enforces the non_e2e, e2e, and coverage results.

- For a declared `web` or `tui` rebuild, the retained `@e2e` suite re-records every canonical screen reference under `docs/design/screens/` as fresh evidence even when `Behavior change: none`; missing or extra references refuse, and PNG dimensions must match the declared pixel size (viewport pixels for `web`, mapped `pixels` for `tui` cells).
- The `visual-approval` policy is the top-level scalar key in `givn/config.yaml` with accepted values `required` and `optional`; an absent key resolves `optional` and never requires a receipt, and an invalid value is refused by name without rewriting the file. `givn/ise.yaml` never carries the key; the strict Ise configuration refuses it as an unknown key. The resolved policy is frozen in the change `config-lock.yaml` when the change starts, so a mid-change edit cannot disable or enable it for that change; a lock without the field resolves `optional`. Declared projects without the key remain not required; an undeclared legacy project is refused by the visual review gate and archive, with historical archived changes remaining readable. The policy and generic approval mechanism are core visual contract; the ISE rebuild approval rules, gates, and guidance appear only while `ise` is effective.
- When the frozen policy is `required`, `adopt` and archive promotion require a fresh approved `Visual approval receipt` over the versioned visual approval digest, recording decision, digest, request id, timestamp, `approval_channel` (`agent-mediated` by default; optionally `tty` only from an interactive terminal command), and an optional note. A discarded rebuild may proceed with the visual diff report and no receipt. Instructions and skills require the agent to show `visual-diff.md` with embedded before and after screenshots to the human in the harness or ACP client and record the answer; no harness-specific plugin or cryptographic unforgeability is claimed.
- The visual approval digest is version 1 SHA-256 over a canonical length-delimited byte stream covering the deterministic `visual-diff.md` content, `docs/design/design-system.md`, and sorted `docs/design/screens/**/*.md` path-and-content records. It excludes binary screenshot files, `tokens.json` in version 1, production source, tests, `review.md`, `design.md`, verification request and receipt files, and commit hashes. Rerunning tests with the same screenshot paths and unchanged visual Markdown keeps the receipt valid; changes to `visual-diff.md`, `docs/design/design-system.md`, or `docs/design/screens/**/*.md` invalidate it. Version 1 accepts that an in-place screenshot pixel change with unchanged visual Markdown does not invalidate the receipt.
- During rebuild comparison canonical Screen references stay frozen in `keep:` and the rebuild visual diff compares every frozen canonical reference with its fresh reference; for a `tui` canonical reference the cell grid resolves the expected PNG pixels from the token declaration; a visual difference is classified as one of the four `Rebuild finding` outcomes before any fix, and comparison never overwrites canonical references. After a successful archive of an adopted rebuild, the approved rebuild evidence is promoted to the new canonical Screen references like a normal change; a discarded rebuild leaves canonical references unchanged.

## Examples

- A Python project declares `keep: ["givn/specs/**", "docs/glossary.md"]`, `e2e: ["tests/e2e"]`, and `source: ["src/**"]`, and commits `src/keys/parser.py`, `src/keys/mod.py`, and `docs/glossary.md`. `givn ise clean` prints `Removed: 2` and `Kept specification: 3`, leaves `docs/glossary.md` and `givn/specs/**`, and removes `src/keys/parser.py` and `src/keys/mod.py`; the empty `src/` directory leaves with them.
- The same project runs `givn ise clean src/keys`; only `src/keys/parser.py` and `src/keys/mod.py` are removed, and `src/tui.py` stays.
- The developer runs `givn ise clean --dry-run`; the report says `Would remove: 2`, and both files remain.
- A read-only checkout runs `givn ise clean --dry-run`; the report names the removal count and the version-control index is unchanged.
- The developer leaves an edit in `src/keys/parser.py` and adds `notes.md`; `givn ise clean` refuses and names both paths.
- The developer runs `givn ise clean docs/glossary.md`; the refusal names the path and `keep`.
- The developer runs `givn ise clean docs/reference.md` when `docs/reference.md` is outside `src/**`; the refusal names the path and `src/**`.
- An Ise configuration declares `e2e: ["tests/e2e"]` and `source: ["tests/**"]`; the committed `tests/e2e/case.py` matches both, and `givn ise clean` refuses.
- A Fossil checkout commits `service/api/handler.py` and `service/app/model.py` under `source: ["service/**"]`; `givn ise clean` prints `Backend: fossil` and removes both.
- The developer deletes `src/one.py` and writes `src/rebuilt.py`, then runs `givn ise check --since <base>`; both sets say `match` and the command exits 0.
- The developer edits `docs/glossary.md` after the base revision; the check prints `Specification: 1 changed` and `Retained files (keep): 1 changed` and `- docs/glossary.md`, and exits 1.
- The developer deletes `docs/glossary.md` from disk but the base revision still lists it; the check prints `Specification: 1 missing` and `Retained files (keep): 1 missing` and `- docs/glossary.md`, and exits 1.
- The developer adds `givn/specs/extra.feature` after the base revision; the check prints `Specification: 1 added` and `Retained files (keep): 1 added` and `+ givn/specs/extra.feature`, and exits 1.
- The developer edits `tests/e2e/run.py`; the check prints `Specification: 1 changed`, `Retained files (keep): match`, and `End-to-end tests (e2e): 1 changed` with `- tests/e2e/run.py`, and exits 1.
- The developer runs `givn ise check --since 0000000`; the refusal names the revision as unknown.
- A whole-system rebuild changes only files under `source:`; the Specification, retained-files, and End-to-end lines say `match`, `Changed outside scope: 0` follows, and the change commits normally.
- A single-component rebuild runs `givn ise check --since <base> src/keys`; `src/keys/parser.py` changed inside the scope, so `Changed outside scope: 0` and the command exits 0.
- The same component rebuild also edits `src/tui.py`; the check reports `Changed outside scope: 1` with `- src/tui.py` and still exits 0, including after both edits are committed.
- The component rebuild edits `docs/glossary.md`; `Specification: 1 changed` and `Retained files (keep): 1 changed` exit 1 even though outside-scope changes are advisory.
- A required `visual-approval` policy blocks an adopted rebuild until the human approves the rebuild visual diff; the receipt records the digest and channel, and archive promotes the fresh rebuild evidence to the canonical Screen references.
- A discarded rebuild under a required policy proceeds with the visual diff report and a recorded `Rebuild finding`; no receipt is required and canonical Screen references stay unchanged.

## Minimal guarantee

A refused command leaves the working tree byte-for-byte unchanged and prints no success line.

## Success guarantee

**Working-tree rebuild outcome.** The replaceable source is absent from the working tree (or reported by a dry run) while every Specification file and the End-to-end tests remain; a rebuild that wrote under the declared rebuild scope leaves `givn ise check --since <base-revision> [<path>...]` reporting `Specification: match`, `Retained files (keep): match`, and `End-to-end tests (e2e): match`, and any drift is named path by path. `Changed outside scope` names every changed, missing, or added path outside the scope and never changes an otherwise clean exit code. A required visual approval receipt holds for an adopted rebuild, and archive promotes an adopted rebuild's approved evidence to the canonical Screen references while a discarded rebuild leaves them unchanged.

## Personas

- developer--primary-user
- agent--technical-role
- givn-maintainer--owner

## Capabilities

- verify-rebuild-visuals
- clean-replaceable-source
- check-frozen-specification

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| clean-replaceable-source | remove the replaceable source, wholly without a path or for named component paths (both backends, the dry run, and every refusal are variants of this action) | Developer cleans the whole replaceable source from the working tree |
| check-frozen-specification | confirm that the Specification and the End-to-end tests stayed unchanged since the base revision (changed, missing, and added paths and an unknown revision are variants of this action) | Verifier confirms the Specification stayed frozen during the rebuild |
| check-frozen-specification | report a sibling source change as outside a component's rebuild scope | A component check reports a sibling source change as outside scope |

| verify-rebuild-visuals | rebuild a declared screen and re-record every canonical reference | Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared |
## Includes

- none

## Extends

- none

## Out of scope

- Declaring the `keep:`, `e2e:`, and `source:` entries: `configure-ise`.
- Writing the replacement: the rebuilding agent, in the working tree.
- Running the component and End-to-end tests: the project's declared commands.
- Restoring a discarded rebuild: the version-control backend's own restore command.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> COMMIT["Commit the Specification or its delta"]
  COMMIT --> BASE["Record the base revision"]
  BASE --> SELECT["Select the whole System or named Components"]
  SELECT --> ADMIT["Check ise, clean tree, Ise configuration, disjoint e2e and source"]
  ADMIT -->|refused| REFUSE["Name the condition; delete nothing"]
  ADMIT -->|accepted| REMOVE["Delete tracked files under source: that the Specification does not cover"]
  REMOVE --> REPORT["Print Backend, Base revision, Removed, Kept specification, Next"]
  REPORT --> REBUILD["Agent writes the replacement from the Specification"]
  REBUILD --> TEST["Run the component and End-to-end tests"]
  TEST --> CHECK["givn ise check --since base"]
  CHECK -->|match| SHIP["Commit and archive, or discard and restore"]
  SHIP --> PROMOTE["Archive promotes adopted rebuild evidence; discard leaves canonical unchanged"]
  CHECK -->|drift| GAP["Name each drifting path; record a Rebuild finding"]
```
