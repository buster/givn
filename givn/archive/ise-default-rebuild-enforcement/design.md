# Design: ise-default-rebuild-enforcement

## Overview

The change makes `guidance.default_rebuild: true` an enforced project stance instead of an advisory sentence. When the project has `ise` enabled, the change lock does not record `ise:false`, and the resolved `default_rebuild` is true, five instruction surfaces carry a short mandatory section, and four command surfaces refuse a change that lacks a recorded rebuild decision, valid targets, or the required per-target evidence. With the project off, the lock false, or `default_rebuild` inactive, every surface keeps its current behavior.

Three boundaries define the work:

1. **Record boundary.** The existing `Ise rebuild decision` remains the three-axis record for a rebuilding change. The enforcement adds a distinct `Rebuild decision: rebuild|skip` record. A rebuild records both the three-axis `Ise rebuild decision` and the enforced `Rebuild decision`; a skip records only the enforced record and no rebuild axis. A rebuild names `Rebuild targets` under `source:` and `Rebuild execution`; a skip names a non-empty `Rebuild skip reason`.
2. **Serving boundary.** `givn instructions design`, `design-review`, `tasks`, `implement`, and `review` append the short section with the effective `scope`, `fresh_subagent`, and `default_rebuild` values and the record names. The `ise` instruction documents the enforcement and its refusal names. The section is runtime-only and appears only while the additional opt-in is active. Static instruction assets stay byte-identical in the inactive path; active requests replace the whole baseline `Rebuild execution` placement sentence and the `ise` "no gate reads them" clause.
3. **Gate boundary.** `givn check design`, `givn check tasks`, `givn check review`, and `givn archive` read the decision, the review records, and the change event log. Missing or invalid decisions and missing evidence are refusals, not warnings.

This change records the enforced `Rebuild decision: skip` for the reasons in `Decides D1`. It records no `Ise rebuild decision` and no rebuild axis because it does not rebuild.

## Activation predicate

The new enforcement has its own additional opt-in. It does not reuse `ise_effective_for_change` for activation, and it does not change the lock, the old instruction content, the existing gates, or the ISE CLI. Those continue to use the current lock-authoritative behavior.

The new function is active only when all three conditions hold:

1. the project's effective manifest has `addons.ise: true`; if it is false, the new function is inactive before any change context or `givn/ise.yaml` read, even when the change lock says `ise: true`;
2. the change context resolves and its lock does not say `ise: false`; if the lock says false, the new function is inactive before any `givn/ise.yaml` read, even when the project says true. A change without a lock follows the project setting;
3. the present `givn/ise.yaml` resolves `guidance.default_rebuild: true`. A missing, invalid, false, or absent value leaves the new function inactive.

The order is: project guard, change-context and lock guard, lenient file read, strict preflight only when active. With the project off no Ise file is read. With the project on and the lock false no Ise file is read.

`givn instructions implement` additionally resolves the change context before the lock guard; see `### implement activation`. The new gate, the five served sections, `implement`, and targeted history all use this additional opt-in. The existing `check tasks` and `check review` ISE boundary preflight, the `ise` instruction, and the `ise` clean/check command behavior keep `ise_effective_for_change`.

Baseline behavior for the two lock mismatches:

- project off, lock `ise: true`: the old locked functions stay active, but the new function stays inactive, reads no Ise file, and writes no new evidence.
- project on, lock `ise: false`: the old locked functions stay off, and the new function also stays inactive, reads no Ise file, and writes no new evidence.

The lenient `default_rebuild` read is used only after the project and lock guards pass. It calls `IseConfig::load`, maps `Ok(Some(config))` to `config.guidance().default_rebuild()`, and maps `Ok(None)` or `Err` to `false` without printing the strict loader error. It does not replace or weaken the existing strict errors in `check tasks`, `check review`, or the `ise` commands.

## Decisions

- **Decides D1 (proposal D1): the enforced rebuild record is `skip` for this bootstrap change.**

Rebuild decision: skip
Rebuild skip reason: The existing CLI components are not rebuilt for this change; it adds the gate check and proves the rebuild and skip paths in isolated test projects.

  The existing CLI components are not rebuilt for this change. Rejected: a `Rebuild decision: rebuild` with targets under `src/**` and `tests/**`; that would delete the implementation and regression tests under test before this change adds the gate, and it exceeds the requested bootstrap scope. The three-axis `Ise rebuild decision` is not recorded because this change does not rebuild. The skip is confirmed in `design-review.md` and `review.md` with the same reason.
- **Decides D2 (proposal D2): the confirmation marker is `Rebuild skip confirmed: <reason>`.** Rejected: reusing `Rebuild finding: skipped (<reason>)`; the four existing `Rebuild finding` outcomes are a corrective-change classification, and adding a fifth word would overload that record. Realized in the design-review and review instructions and in the gate parser.
- **Decides D3: one additional opt-in predicate and one gate component.** The new predicate is `new_rebuild_enforcement_opt_in(change_dir, manifest, project_root)`: project `addons.ise` true, change lock not `ise:false` (or no lock), and a lenient `default_rebuild:true` read. `src/ise/enforcement.rs` owns `opt_in`, the strict active preflight, the decision parser, target validation, per-target evidence, latest-clean selection, and refusal text. `check design`, `check tasks`, `check review`, `archive`, `implement`, and the targeted recorder call it; no surface duplicates the text. The existing `ise_effective_for_change` remains for old functions and is not changed. With project off or lock false no Ise file is read; with a missing, invalid, false, or absent setting the new function stays inactive. Realized in the new module and the call sites.
- **Decides D4: `givn instructions implement` is an opt-in-only alias of the implementation-step guidance, resolved in change-first order.** It is not in the static policy list. The order is: project `addons.ise` guard; resolve the change context (`--change` or the single active change); change-lock guard; lenient `default_rebuild` read. Only then does it resolve the `tasks` artifact definition, require the already-resolved change context, and keep `implement` as the requested id in output. If no change context resolves, the project is off, the lock is false, or the setting is false/absent/missing/invalid, the id follows the pre-change unknown-artifact path, the known-id list does not contain `implement`, and the output is unchanged. The existing generated `givn-implement` skill keeps its `givn instructions tasks` reference, and the `steps` guidance keeps its fresh-subagent branch unchanged. Rejected: serving the implementation step only through `givn instructions tasks` (drops the explicitly requested call), rewriting the generated skill or `steps` guidance without need, and a static `implement` id that appears while inactive. Realized in `src/cli/instructions.rs` and the `serve-extended-rules` scenarios.
- **Decides D5: the event log is the evidence source, only for the additional opt-in, with one targeted evidence entry per ISE command.** The existing command entry alone proves only that `givn ise` ran; it does not prove which declared targets were removed. While the new predicate is active, the command runs inside a change scope, and the existing recording mode permits writing, a successful real `givn ise clean` records one `step` entry with `source = givn`, name `ise clean`, outcome `ok`, and structured data for the base revision, declared command targets, the actual `removed_paths`, removed count, and change-instance token. A successful `givn ise check --since` records one `step` entry with `source = givn`, name `ise check`, outcome `ok`, and structured data for the revision, the declared targets copied from the latest clean for the same instance and base revision, both match states, and the same token. The first targeted write also mints a process-local `invocation` correlation and records it in both the targeted entry and the command entry that the same process writes at exit; inactive commands carry no such field. With project off, lock false, or an inactive setting, no targeted step entry is recorded; the existing command entry remains only when the command runs, not when an `ise`-off command is refused. With the existing recording mode off, neither the targeted entry nor the token is written. The gate selects the latest clean step for the instance and requires a later check against that clean's base; an earlier pair cannot cover a later clean. It requires a successful Givn-source command entry for each targeted entry, correlated by the same `invocation`, the matching instance token, and per-target removed evidence. A dry run records no evidence entry. This is a targeted record, not a blanket recording expansion or a schema change. Realized in `src/cli/ise.rs`, `src/history.rs`, `src/ise/enforcement.rs`, and the `clean-replaceable-source` evidence scenarios.
- **Decides D6 (proposal D3 / reviewer Q1): an absent rebuild target is refused in the evidence phase, not at `check design`.** `check design` validates the declaration and the target scope; `check review` and archive refuse when the clean evidence did not remove a matching path for every declared target. Resolution: evidence-phase refusal. Rejected: an immediate existence check in `check design`; it couples the design check to a mutable working-tree state and adds a second target-existence rule. Realized in `src/ise/enforcement.rs` and the `Check design leaves an absent target to the evidence phase` and `Check review refuses a clean that did not remove the declared target` scenarios.
- **Decides D7: evidence is bound to the change instance, not only the change id.** The existing format has no reliable instance boundary: `Scope::Change` carries only the id, the `givn new` command is recorded outside the change scope, `config-lock.yaml` has no instance token, and an archived id can be reused. The change therefore gets one minimal token file, `givn/changes/<id>/.ise-rebuild-instance`, created on the first successful opt-in clean evidence and recorded in both targeted entries. The gate requires the token file and both entries to match; an archived change's old entries carry the old token and cannot certify a new active change with the same id. The token is a random value, not a deterministic hash of the design record. It is a change artifact: the implementation commits it with the change, and archive moves it with the change directory; it is not project-level configuration or a general history file. It is created only for active enforcement; `givn new`, the general history schema, and inactive projects are unchanged. Realized in `src/ise/enforcement.rs`, `src/cli/ise.rs`, and the same-id-after-archive regression scenario.

- **Decides D8: the new function uses an additional lock-aware opt-in, not the existing lock predicate.** Activation requires project `addons.ise: true` and a change lock that does not say `ise: false`. The existing `ise_effective_for_change` remains the authority for the old ISE functions and is unchanged. Project off with lock true keeps the old functions active but the new function off; project on with lock false keeps the old functions off and the new function off. Rejected: reusing the lock-authoritative predicate for the new function, which would activate new behavior after the project explicitly disables ISE or after the change lock records false.
- **Decides D9: per-target removed evidence.** A clean is evidence for a declared target only when the recorded `removed_paths` proves a matching removal under the existing file/directory semantics: a file target is itself removed; a directory target has at least one removed path at or beneath it. A positive total `removed` count does not cover a target with no matching removal. The clean entry records the actual removal path list; the gate compares each design target against it. Rejected: a single total count or a flat resolved-target flag, which would let one target hide another.
- **Decides D10: the latest clean is authoritative.** The gate selects the successful targeted clean step with the greatest id for the change instance and requires a later check with the same base revision and both frozen sets at `match`. A later clean with a positive removal and no later check invalidates an earlier clean/check pair. Rejected: accepting any matching clean/check pair, which would let a stale pair certify a later clean.
- **Decides D11: archive and recording-off compatibility.** The token file moves with the change directory and is verified at `givn/archive/<id>/.ise-rebuild-instance` after a successful archive. The targeted entries and token are written only through the existing recording mode; with recording off, no command entry, step entry, or token is created, and `check review` refuses for missing evidence. Rejected: bypassing `record.mode` with a direct history write, or creating a token without the evidence entry.
- **Decides D12: enforced instruction prose is served only in the active runtime path.** The five surfaces and `ise` receive `ENFORCEMENT_GUIDANCE` from `configured_guidance_section` only when the additional opt-in is active. The static files under `assets/instructions/` stay unchanged, so an inactive project receives byte-identical output. In the active path only, `design.md`'s whole placement sentence is replaced so the served text says that `Rebuild execution:` is part of the enforced `Rebuild decision` data in `## Decisions`, the previous three-axis execution note remains advisory, and the gate imposes no further placement rule. `ise.md`'s "no gate reads them" clause is replaced so the enforced gate reads `default_rebuild` while the three axes remain advisory. The inactive path serves the original sentences. When the `ise` instruction has no change context, only the project flag and the lenient setting decide; a single active change with a false lock still keeps it inactive. Rejected: static asset edits that would change inactive output, and a new renderer or asset conditional.

## Architecture Impact

```mermaid
flowchart LR
  C["givn/ise.yaml guidance.default_rebuild"] --> E["IseRebuildEnforcement"]
  M["change add-on lock"] --> E
  D["design.md Rebuild decision"] --> E
  R["design-review.md and review.md"] --> E
  H["givn/history/events.jsonl command and targeted step entries"] --> E
  E --> CD["givn check design"]
  E --> CT["givn check tasks"]
  E --> CR["givn check review"]
  E --> A["givn archive"]
  I["givn instructions design/design-review/tasks/implement/review"] --> G["ConfiguredIseGuidance"]
  C --> G
  M --> G
```

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `IseRebuildEnforcement` | verify-change and archive-change | `givn check design`, `givn check tasks`, `givn check review`, `givn archive` | `src/ise/enforcement.rs` | A second decision record (for example a machine-readable manifest) or a second evidence store |
| `ConfiguredIseGuidance` | obtain-effective-guidance | `givn instructions design`, `design-review`, `tasks`, `implement`, `review`, `ise` | `src/cli/instructions.rs` (`with_configured_guidance`, `configured_guidance_section`, `GUIDANCE_INSTRUCTION_IDS`) | A per-artifact section with a different field set, or a second configured guidance key |

`IseRebuildEnforcement` owns one responsibility: read the record and evidence and return a decision or a named refusal. `ConfiguredIseGuidance` owns the served section.

`create-change` and `rebuild-in-working-tree` are touched but add no Component interface. The first authors the design and review text; the second keeps its command behavior and only adds one targeted evidence entry through the existing recorder. `src/config/ise.rs` remains the internal strict loader, not a third Component interface.

## Data Model Changes

No persistent schema, database, configuration key, or JSON shape changes. The change adds internal types and line-based parsers:

```rust
pub(crate) enum RebuildDecision {
    Rebuild {
        targets: Vec<String>,
        execution: RebuildExecution,
    },
    Skip {
        reason: String,
    },
}

pub(crate) enum RebuildExecution {
    FreshContext,
    SameContext,
}

pub(crate) struct CleanEvidence {
    pub(crate) instance: String,
    pub(crate) revision: String,
    pub(crate) declared_targets: Vec<String>,
    pub(crate) removed_paths: Vec<String>,
    pub(crate) removed: usize,
}

pub(crate) struct CheckEvidence {
    pub(crate) instance: String,
    pub(crate) revision: String,
    pub(crate) declared_targets: Vec<String>,
    pub(crate) specification_match: bool,
    pub(crate) end_to_end_match: bool,
}

pub(crate) struct RebuildEvidence {
    pub(crate) clean: CleanEvidence,
    pub(crate) check: CheckEvidence,
}
```

The design record is text in `design.md`; the skip confirmation is text in `design-review.md` and `review.md`. The targeted evidence entries are `step` entries in the existing development record; the gate reads them with `HistoryStore` and never appends or rewrites them. The event log's `command` entries prove the CLI invocation; the `step` entries carry the structured evidence.

### Decision parser

`RebuildDecision::parse(design_text)` reuses `crate::state::actual_markdown` and the line handling of `src/ise/adopt.rs`:

- Fenced examples and HTML comments are removed before scanning; a quoted refusal text or a guidance snippet never declares a decision.
- A list marker (`- ` or `* `) and markdown emphasis or backticks around the line or value are accepted.
- A line whose trimmed content starts with `Rebuild decision:` is a declaration. Exactly one such line is required.
- `Rebuild targets:` is comma-separated; each entry is trimmed and non-empty; the line may appear at most once.
- `Rebuild execution:` accepts `fresh context` or `same context`; the line may appear at most once.
- `Rebuild skip reason:` is the rest of the line, trimmed and non-empty; the line may appear at most once.
- The three existing rebuild axes are parsed by `src/ise/adopt.rs`; this parser does not reread them and does not require the new record to sit in a particular `Decides D<n>` entry beyond the existing design rule.
- The change's own `design.md` declares D1 on dedicated lines; no other line in that file starts with `Rebuild decision:`.

### Target validation

`IseMatcher` from `src/ise/mod.rs` compiles the Ise configuration's `keep:`, `e2e:`, and `source:` entries. For every target:

- it is a project-relative path that normalizes inside the project; `..` or an absolute path is refused;
- `matcher.is_replaceable(target)` is true;
- `matcher.is_retained(target)` is false.

The design check does not add a target-existence rule. A target that resolves to no tracked file at the clean's base revision is handled in the evidence phase: the clean records the actual removed paths, and `check review` or archive refuses when a declared target has no matching removal. This keeps the rule inside the ISE evidence contract instead of inventing a second retention or source rule.

### Evidence reader

The gate reads `HistoryStore::read()` only after the opt-in predicate is active and requires three layers for each command:

- the existing `command` entry: `source == "givn"`, `scope == Scope::Change { id }`, `kind == "command"`, `name == "ise"`, `outcome == "ok"`, and a label beginning `ise clean` or `ise check --since`; a `--dry-run` label is not clean evidence;
- the targeted `step` entry: `source == "givn"`, the same scope, `name == "ise clean"` or `"ise check"`, `outcome == "ok"`, structured data, and the change-instance token;
- the instance token: `givn/changes/<id>/.ise-rebuild-instance` contains the same token as both targeted entries. The token file is created on the first successful opt-in clean evidence; it is not created for an inactive project.

The clean step data holds `instance`, `invocation`, `revision`, `declared_targets`, `removed_paths`, and `removed`. The gate first selects the clean step with the greatest id for the change instance among successful targeted clean entries with the matching token. It then requires:

- `removed > 0` for that clean;
- for every design target, a matching removed path: a file target is itself in `removed_paths`; a directory target has at least one removed path equal to or beneath `<target>/`. A positive total count never covers a target with no matching removal;
- `instance` equals the token file;
- a successful `ise clean` command entry with the same `invocation`, a greater id, and a non-dry-run label.

The check step data holds `instance`, `invocation`, `revision`, `declared_targets`, `specification`, and `end_to_end`. The gate requires:

- `specification` and `end_to_end` are `match`;
- `revision` equals the selected clean's `revision`;
- the check step id is greater than the selected clean step id;
- `instance` equals the selected clean's `instance` and the token file;
- a successful `ise check --since` command entry with the same `invocation` and a greater id;
- `declared_targets` equals the selected clean's `declared_targets`; a check with an empty set cannot cover a non-empty clean.

The command label is not used for target matching. A missing structured entry, a dry run, a target with no matching removal, a check before the selected clean, a revision mismatch, a token mismatch, or an insufficient match is a named refusal. A later clean with no later check invalidates an earlier clean/check pair, even when the earlier pair was valid. A local file can still be edited outside the recorder; this is a recorded-evidence gate, not a tamper-proof guarantee. A copied token file can still be copied; the token prevents accidental archived-id reuse, not deliberate forgery.

The positive evidence claim is narrow: the gate proves a non-empty clean at the recorded base revision, the declared targets that have a matching removed path, the recorded removed count, and a later check with both frozen sets at `match`. It does not prove implementation provenance, that the replacement was written from the Specification, that the old implementation was not restored, that the declared targets were actually rebuilt, or that the tests passed. The verification receipt and review cover tested behavior. The fresh-context session or subagent record is a recorded reference; it does not prove that the rebuild ran in that context or that the context was uncontaminated.

### Record parser exclusion

The decision parser accepts only actual markdown: fenced examples and HTML comments are not data. This follows the existing `src/ise/adopt.rs` boundary and keeps a quoted refusal text, a design example, or a comment from satisfying the gate.

### Skip confirmation

For `Rebuild decision: skip`, the gate requires:

- `design-review.md` contains `Rebuild skip confirmed: <reason>`;
- `review.md` contains `Rebuild skip confirmed: <reason>`;
- both reasons equal the design's `Rebuild skip reason` after whitespace normalization.

The design-review instruction also reports a missing or mismatched confirmation as a finding. The gate refuses before mutation; it never writes the confirmation. The skip remains limited to a bootstrap change whose scope cannot produce the rebuild evidence; it is not a general opt-out.

### Fresh-context proof

For a rebuild, `review.md` must carry the same `Rebuild execution` value as the design. When that value is `fresh context`, `review.md` must also contain one of:

- `Rebuild session: <title>`, and the event log has a change-scoped `kind == "session"` entry whose `data.title` equals `<title>` (or whose `session` field equals the value);
- `Rebuild subagent: <name>`, and the event log has a `kind == "subagent"` entry with `name == <name>` (or `data.subagent == <name>`) scoped to the change.

A `fresh context` claim without a matching record is a refusal. The evidence is a recorded context reference, not technical isolation, non-tampering, or a claim that the reviewer cannot see the author's conversation beyond the stated handover. When the harness cannot start a fresh context, the design records `same context` with its reason; the gate does not demand a session or subagent record, and design review checks the reason.

### Check design activation and preflight

`givn check design` first evaluates the additional opt-in. With the project `addons.ise` false it returns before reading or validating `givn/ise.yaml`, even when the change lock says true. With the project on and the change lock false it also returns before the file read. With a missing, invalid, false, or absent setting it returns the current `check design` result. Only after all guards pass and the value is `true` does it call the strict Ise-configuration preflight (the file must load and `e2e:` and `source:` must be disjoint) and then the decision/target checks.

`givn check tasks`, `givn check review`, and `givn archive` keep their existing strict Ise-configuration preflight and errors unchanged; those use the current lock-authoritative `ise_effective_for_change`. The new decision gate runs only after that existing preflight and only when the additional opt-in is active. With a missing, invalid, false, or absent setting, no new gate condition is added. The `ise` command errors, the existing `check tasks`/`check review` missing-or-malformed errors, and the old locked functions stay as they are.

### Refusal texts

The gate uses one prefix and names the missing item. The exact messages are:

```text
ise rebuild decision missing: design.md has no 'Rebuild decision: rebuild' or 'Rebuild decision: skip' while ise is effective and guidance.default_rebuild is true
ise rebuild decision repeated: design.md records more than one 'Rebuild decision:' line
ise rebuild decision invalid: '<value>' is not 'rebuild' or 'skip'
ise rebuild targets missing: 'Rebuild decision: rebuild' requires a non-empty 'Rebuild targets:' line
ise rebuild targets repeated: the 'Rebuild targets:' line appears more than once
ise rebuild target outside project: '<path>' is not a project-relative path inside the project
ise rebuild target outside source: '<path>' is outside every configured source: entry
ise rebuild target retained: '<path>' is part of the Specification (keep:/e2e:)
ise rebuild target not removed: no removed path matches declared target '<path>'
ise rebuild execution missing: 'Rebuild decision: rebuild' requires 'Rebuild execution: fresh context' or 'Rebuild execution: same context'
ise rebuild execution repeated: the 'Rebuild execution:' line appears more than once
ise rebuild execution invalid: '<value>' is not 'fresh context' or 'same context'
ise rebuild skip reason missing: 'Rebuild decision: skip' requires a non-empty 'Rebuild skip reason:'
ise rebuild skip reason repeated: the 'Rebuild skip reason:' line appears more than once
ise rebuild skip confirmed missing: design-review.md or review.md has no 'Rebuild skip confirmed: <reason>' matching the design's 'Rebuild skip reason:'
ise rebuild skip confirmed mismatch: 'Rebuild skip confirmed:' does not match the design's 'Rebuild skip reason:'
ise rebuild clean evidence missing: no successful Givn 'ise clean' evidence entry for the change instance
ise rebuild clean evidence insufficient: the latest clean removed no files or does not cover every declared target
ise rebuild check evidence missing: no successful Givn 'ise check --since' evidence entry after the latest clean
ise rebuild check evidence insufficient: the latest check did not report Specification: match and End-to-end tests: match
ise rebuild check evidence mismatch: the check revision '<rev>' does not match the clean revision '<rev>'
ise rebuild check evidence targets mismatch: the check declared targets do not match the latest clean
ise rebuild command evidence missing: the targeted entry has no matching successful command entry
ise rebuild review execution mismatch: review.md records '<value>' but design.md records '<value>'
ise rebuild fresh-context proof missing: review.md claims 'fresh context' without a matching 'Rebuild session:' or 'Rebuild subagent:' record
ise rebuild evidence source invalid: the evidence entry is not recorded by Givn
ise rebuild evidence instance missing: the change has no '.ise-rebuild-instance' token
ise rebuild evidence instance mismatch: the evidence entry belongs to a different change instance
ise rebuild evidence recording disabled: the development record is off; enable recording and rerun the real clean and check
```

`givn check design` and `givn check tasks` apply the decision and target/execution checks. `givn check review` and `givn archive` apply the decision check plus the evidence and confirmation checks. All four exit non-zero and keep the change artifacts unchanged.

### `implement` activation

`implement` is not a policy id and is not in the static known list. In `run_artifact`:

1. evaluate the project `addons.ise` guard; if false, use the pre-change unknown-artifact path before any change-context resolution or Ise file read;
2. resolve the change context (`--change` or the single active change); if none resolves, use the pre-change unknown-artifact path, because the alias needs a change;
3. evaluate the change lock; if it says `ise: false`, use the pre-change unknown-artifact path before any Ise file read;
4. evaluate the lenient `default_rebuild` read; if it is not true, use the pre-change unknown-artifact path;
5. when all guards pass, use the `tasks` artifact definition with the already-resolved change context, render the `tasks` content plus the enforced section, and report `id: implement` in the machine-readable path.

The unknown-artifact path uses the pre-change known list. The list does not contain `implement`, and the error text is unchanged. The generated `givn-implement` skill keeps its existing `givn instructions tasks` reference. The alias is not advertised outside the active opt-in case.

## Exact instruction and documentation edits

| File | Section | Edit |
|---|---|---|
| `src/cli/instructions.rs` | `GUIDANCE_INSTRUCTION_IDS` | Keep `steps`; add `design-review`, `tasks`, `implement`, `review`; keep `design` and `ise`. The new section is emitted only when opt-in is active; `steps` and the existing `design`/`ise` axes branch stay unchanged. |
| `src/cli/instructions.rs` | `configured_guidance_section` | Keep the existing `steps` branch unchanged. When opt-in is active, emit the full short section for `design`, `design-review`, `tasks`, `implement`, and `review`, and the enforcement documentation for `ise`; add `Rebuild decision`, `Rebuild targets`, `Rebuild execution`, `Rebuild skip reason`, `Rebuild skip confirmed`, `givn ise clean`, and `givn ise check --since`. The active path also uses `ACTIVE_GUIDANCE_ADVISORY` instead of the baseline "do not enforce it" sentence and replaces the whole `Rebuild execution` placement sentence plus the `ise` "no gate reads them" clause in the served content. When inactive, serve the current text and the baseline advisory unchanged. |
| `src/cli/instructions.rs` | `POLICY_INSTRUCTION_IDS`, `implement` alias, and unknown-id list | Do not add `implement` to the static policy list. Resolve in order: project `addons.ise` guard, change context, change-lock guard, lenient `default_rebuild` read. Only then resolve `implement` as the `tasks` instruction with the already-resolved change context and add it to the known-id list. When any guard fails, follow the pre-change unknown-artifact path and keep the known-id list unchanged. |
| `assets/skills/givn-implement/SKILL.md.tmpl` | served instruction reference | Unchanged. The generated skill keeps `givn instructions tasks`; `implement` is additive. |
| `assets/instructions/design.md` | unchanged | Static bytes stay unchanged. The enforced rules are served from `ENFORCEMENT_GUIDANCE` only when opt-in is active. In the active path, the whole `Rebuild execution` placement sentence is replaced: the marker is part of the enforced `Rebuild decision` data in `## Decisions`, the three-axis note stays advisory, and no further placement rule is claimed. |
| `assets/instructions/design-review.md` | unchanged | Static bytes stay unchanged. The enforced findings are served from `ENFORCEMENT_GUIDANCE` only when opt-in is active. |
| `assets/instructions/tasks.md` | unchanged | Static bytes stay unchanged. The enforced batch rule is served from `ENFORCEMENT_GUIDANCE` only when opt-in is active; the fresh-context start task stays as written. |
| `assets/instructions/review.md` | unchanged | Static bytes stay unchanged. The enforced decision, skip, evidence, execution-match, and fresh-context checks are served from `ENFORCEMENT_GUIDANCE` only when opt-in is active. |
| `assets/instructions/ise.md` | unchanged | Static bytes stay unchanged. The active path serves the enforced record, the four commands, the skip confirmation, and the evidence limits from `ENFORCEMENT_GUIDANCE`, and replaces "no gate reads them" with active wording. |
| `docs/ise.md` | Configured rebuild guidance and evidence limits | State the enforcement, the distinct record, the skip exception, and the H6 evidence limits. |
| `docs/reference.md` | `givn/ise.yaml` table and `givn instructions` row | State that `default_rebuild: true` activates the gate only when the project is on and the change lock is not false; add `givn instructions implement` as the change-first, lock-aware opt-in id. |
| `docs/glossary.md` | `Ise guidance`, `Rebuild execution`, `Ise rebuild decision` | Keep the three-axis definition; add the distinct `Rebuild decision` and `Rebuild skip confirmed`; scope the enforcement to `default_rebuild: true`. |
| `docs/internals-glossary.md` | Ise rebuild internals | Add the distinct `Rebuild decision` and `Rebuild skip confirmed`. |
| `docs/domain-model.md` | Change aggregate, relationships | Include the enforced record and the Change -> Development record evidence relationship. |
| `src/ise/clean.rs` and `src/ise/check.rs` | Command report | Add the actual removed path list and declared command targets (clean) and the `--since` revision plus declared targets (check) to the internal report; the rendered output and exit codes stay unchanged. |
| `src/cli/ise.rs` and `src/history.rs` | Evidence recording | Record one targeted `step` entry after a successful real `ise clean` and `ise check` only when the project/lock guards and opt-in are active, the command runs in a change scope, and the existing recording mode permits writing. Create the token only after the first clean entry is appended. Dry runs, project-off, lock-false, inactive, and recording-off cases record none. No blanket recording change. |
| `src/cli/check.rs` | `check design` branch | Evaluate the project guard, change context, and lock guard first; return before reading `givn/ise.yaml` when the project is off or the lock is false. With a missing, invalid, false, or absent setting preserve the current result. Only when active, run the strict preflight and the decision/target/execution check. Leave the existing `check tasks`/`check review` preflights and errors unchanged. |
| `src/cli/archive.rs` | archive gate | Call the same review gate before mutation. |
| `src/ise/enforcement.rs` | Opt-in, token, gate | Add `opt_in` with project-on plus lock-not-false guards, the strict active preflight, per-target removed matching, latest-clean selection, evidence/token checks, and refusal text. Missing/invalid cannot establish opt-in. |
| `givn/changes/<id>/.ise-rebuild-instance` | Instance token | Created only by the first successful opt-in clean evidence; read by both evidence entries and the gate. It is not created by `givn new` or for inactive projects. |
| `src/config/ise.rs` and `assets/ise.yaml.tmpl` | `default_rebuild` comment | State that `true` is enforced when `ise` is effective, and `false` is advisory. |
| `docs/arc42/09-architecture-decisions.md` and `docs/arc42/adr/ADR-028-hooks-and-mandatory-checks.md` | current amendment and current-member list | Record the enforced rebuild-decision member; ADR-010 owns the `default_rebuild` semantics. |
| `docs/arc42/08-crosscutting-concepts.md` | Ise opening sentence and development-record gates row | Replace "no rebuild record" with "no separate rebuild record store; the targeted evidence lives in the development record"; state that only the targeted ISE entries are read. |
| `givn/specs/inspect-development-history/usecase.md` | recording rule | State that the enforced rebuild gate reads only targeted ISE clean/check step entries; recording remains best-effort and adds no general lifecycle gate. |

## Use-Case Traceability

| Use-case contract element | Technical decision | Capability / evidence |
|---|---|---|
| When `ise` is effective and `default_rebuild` true, the design records the distinct enforced `Rebuild decision` or a non-empty skip reason | D1, D3 | `ise-rebuild-decision`, `serve-extended-rules` |
| Rebuild targets are under `source:` and outside `keep:`/`e2e:` | D3 | `givn-workflow-enforcement`, `ise-config` |
| Clean and check evidence is read from Givn-source targeted entries in the development record | D5 | `clean-replaceable-source`, `givn-workflow-enforcement` |
| A skip needs a matching `Rebuild skip confirmed` in design-review and review | D2, D3 | `ise-rebuild-decision`, `givn-workflow-enforcement`, `archive-proof` |
| A fresh-context claim needs the same execution value in design and review plus a matching recorded session or subagent reference | D3 | `ise-rebuild-decision`, `givn-workflow-enforcement` |
| `givn instructions implement` is a real call | D4 | `serve-extended-rules` |
| With `ise` off, or with `default_rebuild` false, absent, missing, or invalid, behavior is unchanged; no Ise file read in the off case, no new id, marker, gate, section, or history step, and static instruction bytes stay unchanged | D3, D4, D5, D12 | `ise-config`, `serve-extended-rules`, `givn-workflow-enforcement`, `clean-replaceable-source` |
| Evidence is bound to the current change instance, not only the change id | D7 | `givn-workflow-enforcement` same-id-after-archive scenario |
| The new function uses project-on and lock-not-false, while old locked functions keep their baseline | D8 | `ise-config`, `serve-extended-rules`, `givn-workflow-enforcement`, `clean-replaceable-source` lock scenarios |
| A clean proves a matching removed path for every declared target | D9 | `givn-workflow-enforcement` two-target scenario |
| The latest clean is authoritative and needs a later check | D10 | `givn-workflow-enforcement` later-clean scenario |
| The token survives archive and recording-off writes no evidence | D11 | `archive-proof` token scenario, `clean-replaceable-source` recording-off scenario, `givn-workflow-enforcement` recording-off review scenario |
| The evidence claim is limited to a non-empty clean, targets with a matching removed path, and a later frozen-set match | D5 | `instruction-integrity` evidence-limits scenario, `docs/ise.md` |

### Persona disposition

| Persona | Relevance | Evidence |
|---|---|---|
| developer--primary-user | Sets `default_rebuild` and reads the refusal text | `ise-config`, `givn-workflow-enforcement` |
| agent--technical-role | Writes the decision, runs the clean and check, records the skip reason | `ise-rebuild-decision`, `serve-extended-rules`, `clean-replaceable-source` |
| givn-maintainer--owner | Maintains the gate, the served text, and the event-log reader | `givn-workflow-enforcement`, `archive-proof` |

## Visual Design Contract

- Interface: terminal
- Viewports: not applicable
- Design system: not applicable
- Persona: developer--primary-user, agent--technical-role, givn-maintainer--owner
- Capture mechanism: `e2e/tests/harness/terminal_evidence.rs` writes `givn/changes/<id>/evidence/visual/<scenario-slug>/transcript.txt` from the real CLI run.
- Evidence path: `givn/changes/ise-default-rebuild-enforcement/evidence/visual/<scenario-slug>/transcript.txt`.
- Baseline: visible labels, no internal identifier or state name in visible text, no duplicated content, a clear refusal with the next action, and the configured language.

The visible surface is CLI text. No browser screen is involved. The E2E scenarios drive the real `givn` binary and read stdout/stderr.

## Step Definitions

| Capability | Regular step file | E2E step file | Permanent merge target |
|---|---|---|---|
| `ise-rebuild-decision` | `tests/steps/change_strategy_steps.rs` | `e2e/tests/steps/change_strategy_e2e_steps.rs` | same files |
| `prose-consolidation` | `tests/steps/prose_consolidation_steps.rs` | `e2e/tests/steps/prose_consolidation_e2e_steps.rs` | same files |
| `serve-extended-rules` | `tests/steps/serve_extended_rules_steps.rs` | `e2e/tests/steps/serve_extended_rules_steps.rs` | same files |
| `instruction-integrity` | `tests/steps/instruction_integrity_steps.rs` | `e2e/tests/steps/instruction_integrity_e2e_steps.rs` | same files |
| `givn-workflow-enforcement` | `tests/steps/workflow_enforcement_steps.rs` | `e2e/tests/steps/workflow_enforcement_e2e_steps.rs` | same files |
| `archive-proof` | `tests/steps/archive_proof_steps.rs` | `e2e/tests/steps/archive_proof_e2e_steps.rs` | same files |
| `ise-config` | `tests/steps/ise_config_steps.rs` | `e2e/tests/steps/ise_config_e2e_steps.rs` | same files |
| `clean-replaceable-source` | `tests/steps/clean_replaceable_source_steps.rs` | `e2e/tests/steps/clean_replaceable_source_e2e_steps.rs` | same files |
| `check-frozen-specification` | `tests/steps/check_frozen_specification_steps.rs` | `e2e/tests/steps/check_frozen_specification_e2e_steps.rs` | same files |

New fixture helpers live in `tests/steps/default_rebuild_support.rs`: `enforced_change`, `design_with_decision`, `review_with_confirmation`, `event_log_with_clean_and_check`, `event_log_with_subagent`, `event_log_with_session`, `event_log_with_agent_entry`, and `ise_off_project`. The new step phrases are bound in the per-capability files above; no delta step copy is introduced. The modified `ise-rebuild-decision` @e2e scenario keeps its existing title and is extended in `e2e/tests/steps/change_strategy_e2e_steps.rs`.

Terminal evidence path for every new or modified @e2e scenario:

`givn/changes/ise-default-rebuild-enforcement/evidence/visual/<scenario-slug>/transcript.txt`

The terminal baseline is the text the consumer reads: visible labels, no internal identifier or state name in visible text, a real title/heading where the interface presents one, no duplicated content, a clear error message with the next action, and the configured language. No browser screenshot is involved.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

`./run-tests.sh --non-e2e` executes the `.feature` files under `givn/specs/**` and the change's `specs/**`. `./run-tests.sh --e2e` executes the `@e2e` scope through the declared `e2e/` package.

Single-scenario command:

```text
GIVN_FEATURES=givn/changes/ise-default-rebuild-enforcement/specs \
  cargo test --locked --test features_runner -- --exact \
  'verify-change/givn-workflow-enforcement.feature::Check design refuses an enforced change without a rebuild decision'
```

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `RebuildDecision` | `enum` | Parsed enforced `rebuild` or `skip` record |
| `RebuildExecution` | `enum` | `fresh context` or `same context` |
| `CleanEvidence` | `struct` | Base revision, declared command targets, actual removed paths, removed count |
| `CheckEvidence` | `struct` | Check revision, declared targets, Specification and End-to-end match states |
| `IseRebuildEnforcement::opt_in` | `fn` | Lenient predicate: ise off returns before the file; missing/invalid/false/absent resolves inactive; true resolves active |
| `IseRebuildEnforcement::preflight` | `fn` | Strict active Ise-configuration load and `e2e:`/`source:` overlap check |
| `IseRebuildEnforcement::effective` | `fn` | Resolve the add-on lock and `default_rebuild` |
| `IseRebuildEnforcement::decision` | `fn` | Parse `design.md` through `actual_markdown` |
| `IseRebuildEnforcement::validate_targets` | `fn` | Validate targets against `IseMatcher` without an existence rule |
| `IseRebuildEnforcement::evidence` | `fn` | Read the command and targeted step entries with `source == "givn"`, select the latest clean, match per-target removed paths, and require the matching instance token |
| `IseRebuildEnforcement::instance_token` | `fn` | Read the active change token file and require both entries to match it |
| `IseRebuildEnforcement::confirm_skip` | `fn` | Read matching design-review.md and review.md confirmations |
| `IseRebuildEnforcement::fresh_context_proof` | `fn` | Read the review execution value and the matching session or subagent record |
| `HistoryRecorder::record_evidence` | `fn` | Append one targeted `step` entry with `source = givn` and structured data only after the project/lock/opt-in checks and the existing recording mode check; create the token only after a successful append |
| `configured_guidance_section` | `fn` | Emit the short served section for the five surfaces and `ise` |
| `IMPLEMENT_INSTRUCTION_ALIAS` | `const &str` | `implement` -> `tasks` resolution |

## Strict Mode

`tests/features_runner.rs` calls `.fail_on_skipped()`, so an undefined or pending step fails the run. `e2e/tests/e2e_runner.rs` also calls `.fail_on_skipped()` and exits non-zero when no scenario executed. New delta scenarios carry `@wip` until their bindings exist. New step bodies start as `unimplemented!("TODO")` during RED and are replaced before GREEN; no step body is left empty.

## E2E Smoke Test Infrastructure

- **E2E runner command:** `./run-tests.sh --e2e`, selecting only `@e2e` from the same `GIVN_FEATURES` path.
- **E2E step location:** `e2e/tests/steps/change_strategy_e2e_steps.rs`, `e2e/tests/steps/serve_extended_rules_steps.rs`, and `e2e/tests/steps/workflow_enforcement_e2e_steps.rs`; the existing `e2e/` package drives the compiled `givn` binary through `GIVN_BIN`.
- **Local test infrastructure:** no server, browser, database, or digital twin; the product is a CLI.
- **E2E framework choice:** cucumber-rs through the declared `e2e/` package; it drives the real CLI.
- **E2E strict-mode proof:** `e2e/tests/e2e_runner.rs` calls `.fail_on_skipped()` and exits non-zero when `failed > 0`, `skipped > 0`, or `stats.total() == 0`; the runner also refuses a product package in `e2e/Cargo.lock` and an unset or non-executable `GIVN_BIN`.

New and modified @e2e scenarios and their inventory rows:

| Use case | Capability | Consumer action | E2E scenario | Change |
|---|---|---|---|---|
| create-change | ise-rebuild-decision | read the design guidance for a rebuilding change | The design guidance requires one Ise rebuild decision for a rebuilding change | modified |
| obtain-effective-guidance | serve-extended-rules | request the implementation-step guidance by its own id | The implement instruction is served as its own id | added |
| verify-change | givn-workflow-enforcement | run the design check on an enforced change | Consumer runs check design on an enforced change and is blocked without a decision | added |
| verify-change | givn-workflow-enforcement | run the review check on an enforced rebuild | Consumer runs check review on an enforced rebuild and receives the evidence failure | added |

## External Boundary Cases

| Boundary | Adversarial case | Handling |
|---|---|---|
| Project off, lock true | Project `addons.ise: false` while the change lock says `ise: true`, with a valid `default_rebuild: true` file | The old locked functions stay active, but the new function returns inactive before the file read. `implement` stays unknown, the new gate stays off, and no targeted history/token is written. |
| Project off, lock false, invalid leftover | Project off while the change lock says false and `givn/ise.yaml` is invalid | Both old and new functions stay off. The file is not read or validated by the new function; the instruction output and history remain unchanged. |
| Project on, lock false | Project `addons.ise: true` while the change lock says `ise: false` | The old locked functions stay off and the new function stays off. No Ise file is read, `implement` remains unknown, the new gate stays off, and no targeted history/token is written. |
| Project on, lock true, default true | Project on, lock `ise: true`, valid `default_rebuild: true` | The new function is active. |
| Setting false or absent | Project on, lock true or absent, and `default_rebuild` is false or absent | Return inactive. The short section is omitted; no decision or evidence is required; `implement` remains unknown; no targeted history step is written; existing command entries remain. |
| Missing file, `ise` on | `ise` is on and `givn/ise.yaml` is missing | The lenient read resolves false. `check design` keeps its current result; `implement` remains unknown; no section or targeted step. The existing `check tasks`/`check review`/`ise` missing-config errors stay unchanged. |
| Invalid file, `ise` on | `ise` is on and `givn/ise.yaml` is invalid | The lenient read does not establish opt-in. `check design`, the served section, `implement`, and targeted history stay inactive; `check design` adds no new error. The existing `check tasks`/`check review`/`ise` configuration errors stay unchanged. |
| Opt-in active | `ise` is on and the file loads with `default_rebuild: true` | `check design` runs the strict preflight and decision/target checks; the other gates run the new check after their existing preflight; the five surfaces and `ise` carry the section; `implement` is served; the two ISE commands record targeted evidence. |
| Inactive `implement` | `ise` off, or `ise` on with false, absent, missing, or invalid configuration | `givn instructions implement` follows the pre-change unknown-artifact path; the known-id list is unchanged and does not contain `implement`. |
| Inactive history, project off | Project off while `ise clean`/`check` runs | The command refuses before the recorder finish. No command entry, step entry, or token is written. |
| Inactive history, project on without opt-in | Project on, lock true or absent, and false/absent/missing/invalid setting, while `ise clean`/`check` runs | The existing command entry is recorded; no targeted `step` entry and no instance token file are created. |
| Fenced example or HTML comment | A design quotes `Rebuild decision: skip` in a fenced block or `<!-- ... -->` | `state::actual_markdown` removes it; it is not a declaration. |
| Repeated field | The design records two `Rebuild decision`, `Rebuild targets`, `Rebuild execution`, or `Rebuild skip reason` lines | The parser refuses the repeated field by name. |
| Unknown value | `Rebuild decision: maybe` or `Rebuild execution: isolated` | The parser refuses the value and names the accepted values. |
| Target outside project | `../src/parser` or `/tmp/src` | The target is refused as not project-relative. |
| Target outside source | A target under `src/parser` while `source:` names only `src/tui` | The target is refused with the configured `source:` entries. |
| Target retained | A target under `docs/glossary.md` with `keep: docs/glossary.md` | The target is refused as part of the Specification. |
| Absent target | A declared target has no matching removed path | `check design` does not add a target-existence rule; the clean evidence records `removed_paths`, and `check review`/archive refuses `ise rebuild target not removed` when the target has no matching removal. |
| Dry run | The only `ise clean` entry carries `--dry-run` | No structured clean evidence is recorded; the gate refuses with `ise rebuild clean evidence missing`. |
| Whole-system clean | A component rebuild runs `givn ise clean` with no paths | The clean records the actual `removed_paths`; the gate accepts it only when every declared design target has a matching removed path. A positive total does not cover a target with no removal. |
| Component clean removed nothing | `givn ise clean src/parser` reports `Removed: 0` | The clean evidence records `removed: 0`; the gate refuses `ise rebuild clean evidence insufficient`. |
| Two targets, one removed | A clean removes files under `src/parser` but not `src/tui`, with a positive total | The clean evidence lists the actual removed paths; the gate refuses `ise rebuild target not removed` for `src/tui` even though `removed > 0`. |
| Later clean without check | Clean A, check A, clean B with positive removal, no check B | The gate selects clean B as the latest and refuses missing check evidence; the earlier A pair does not cover B. |
| Check before clean | The event log has a successful check entry before the clean | The gate refuses; the check step id must be greater than the clean step id. |
| Check revision mismatch | The check uses `--since` with a different revision than the clean base | The gate refuses `ise rebuild check evidence mismatch`. |
| Check target mismatch | The check evidence declares targets different from the latest clean | The gate refuses `ise rebuild check evidence targets mismatch`; an empty check set cannot cover a non-empty clean. |
| Command correlation | A targeted entry has no successful command entry with the same invocation | The gate refuses `ise rebuild command evidence missing`. |
| Check reports drift | The check step data has a non-`match` Specification or End-to-end set | The command exits 1, records no success evidence, and the gate refuses `ise rebuild check evidence insufficient`. |
| Agent-reported evidence | A hand-written or agent-reported entry claims `ise clean`/`ise check` | The gate requires `source == "givn"`; the entry is refused `ise rebuild evidence source invalid`. |
| Review execution mismatch | `review.md` records a different `Rebuild execution` than `design.md` | The gate refuses `ise rebuild review execution mismatch`. |
| Session proof | A fresh-context claim uses `Rebuild session: <title>` | The event log must have a change-scoped `kind == "session"` entry with that reported title (or `session` field). A name-only entry does not match. |
| Subagent proof | A fresh-context claim uses `Rebuild subagent: <name>` | The event log must have a change-scoped `kind == "subagent"` entry with that name. A same-named entry from another change does not match. |
| Escape hatch | The harness cannot start a fresh context | The design records `same context` with the reason; the gate accepts the value and design review checks the reason. |
| Skip abuse | A change records a skip without design-review and review confirmations | The gate refuses in `check review` and `archive`; design review reports the missing confirmation. |
| Skip reason mismatch | The design, design-review, and review reasons differ | The gate refuses `ise rebuild skip confirmed mismatch`. |
| Reused change id | The same change id and the same design record are reused after an archived change | The new active change has no token or a different instance token; the old evidence entries carry the old token and are refused `ise rebuild evidence instance mismatch`. |
| Token through archive | A legitimate rebuild with a committed token archives | The token is present at `givn/archive/<id>/.ise-rebuild-instance` with the same value after the move. |
| Recording off | An active opt-in change runs clean/check with the existing `record.mode: off` | No command entry, targeted step, or token is written. `check review` refuses missing evidence; no direct history write bypasses the mode. |
| Evidence limits | A clean/check pair is genuine but the old implementation was restored | The gate proves a non-empty clean, a matching removed path for every declared target, and a later frozen-set match, not implementation provenance, a rebuild run, or passing tests; the verification receipt and review cover tested behavior. |
| Fresh-context limits | A session or subagent record exists | The record is a reference, not proof that the rebuild ran there or that the context was uncontaminated. |
| Already archived changes | Nine archived changes have no decision or evidence | No backfill and no revalidation; the gate runs only for active changes. |

## Local Runnability

```text
cargo run -- instructions design --change ise-default-rebuild-enforcement
cargo run -- instructions implement --change ise-default-rebuild-enforcement
cargo run -- check design --change ise-default-rebuild-enforcement
```

The product is a local CLI; no database, container, service, or digital twin is involved. Test fixtures create temporary project roots and write `givn/history/events.jsonl` entries directly.

## Coverage Process Boundaries

Coverage is enabled (`addons.coverage: true`). The change edits `src/ise/enforcement.rs`, `src/ise/clean.rs`, `src/ise/check.rs`, `src/cli/instructions.rs`, `src/cli/check.rs`, `src/cli/archive.rs`, `src/cli/ise.rs`, and `src/history.rs`, so both instrumented replays exercise the gate, the targeted evidence recorder, and the renderer.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented test harness and `givn` binary | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` to `coverage/non-e2e-cobertura.xml` | `opt_in` returns inactive without reading when `ise` is off and for missing/invalid/false/absent; `decision` parses both values, ignores a fenced example, and rejects repeats; `evidence` rejects an agent-source entry, a target with no matching removal, and an instance mismatch |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` through `./run-tests.sh --e2e`) | instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only`, pattern exported through `LLVM_PROFILE_FILE` | `cargo llvm-cov report --cobertura` to `coverage/e2e-cobertura.xml` | the new `@e2e` scenarios drive `check design`, `check review`, and `instructions implement`; the clean/check evidence scenarios drive the targeted step recorder |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

Measured population: production source under `src/`. Excluded: tests, the E2E package, generated code, benchmark-owned probes. Changed after result: forbidden.

## Interaction Coverage Matrix

| Use case / capability | Inventory entry | @e2e scenario title | Change evidence | Real interface and driving mechanism |
|---|---|---|---|---|
| create-change / ise-rebuild-decision | read the design guidance for a rebuilding change (design-review guidance and the three axes are variants) | The design guidance requires one Ise rebuild decision for a rebuilding change | modified: extended with the distinct enforced `Rebuild decision` and its targets, execution, skip reason, and check names | CLI, compiled binary via `GIVN_BIN`; `givn instructions design --change <id>` |
| create-change / prose-consolidation | request canonical E2E guidance | Canonical E2E policy is emitted by specs instructions | permanent @e2e unchanged; the new served-ISE prose scenario is a regular variant | CLI, compiled binary via `GIVN_BIN` |
| create-change / prose-consolidation | synchronize and inspect generated E2E guidance | Generated guidance points to the canonical E2E policy | permanent @e2e unchanged; no generated skill call changes | CLI, compiled binary via `GIVN_BIN` |
| obtain-effective-guidance / serve-extended-rules | request effective instructions by id (artifact, policy, step, stack, addon-bound, challenge subject, JSON, and change context are variants) | An agent receives the extended instruction through the Givn CLI | permanent @e2e unchanged; the new outline and per-id scenarios are regular variants | CLI, compiled binary via `GIVN_BIN` |
| obtain-effective-guidance / serve-extended-rules | request the implementation-step guidance by its own id | The implement instruction is served as its own id | added | CLI, compiled binary via `GIVN_BIN`; `givn instructions implement --change <id>` |
| verify-change / givn-workflow-enforcement | run the change-scoped checks | Consumer runs check tasks and receives a change verification receipt | permanent @e2e unchanged; the new tasks preflight is a regular variant | CLI, compiled binary via `GIVN_BIN` |
| verify-change / givn-workflow-enforcement | request bare-check guidance without execution | Consumer invokes bare check and receives explicit non-executing guidance | permanent @e2e unchanged | CLI, compiled binary via `GIVN_BIN` |
| verify-change / givn-workflow-enforcement | write a runner result | The result helper writes four counts without a scope | permanent @e2e unchanged | CLI, compiled binary via `GIVN_BIN` |
| verify-change / givn-workflow-enforcement | run the review check on a change with use-case schema errors | Consumer runs review and receives every use-case schema problem in one pass | permanent @e2e unchanged | CLI, compiled binary via `GIVN_BIN` |
| verify-change / givn-workflow-enforcement | run the design check on an enforced change | Consumer runs check design on an enforced change and is blocked without a decision | added | CLI, compiled binary via `GIVN_BIN`; `givn check design --change <id>`; stderr assertion |
| verify-change / givn-workflow-enforcement | run the review check on an enforced rebuild | Consumer runs check review on an enforced rebuild and receives the evidence failure | added | CLI, compiled binary via `GIVN_BIN`; `givn check review --change <id>`; stderr assertion |
| archive-change / archive-proof | archive a completed change | Consumer archives a completed change and receives a proven archive | permanent @e2e unchanged; the new skip/refusal scenarios are regular variants | CLI, compiled binary via `GIVN_BIN` |
| archive-change / archive-proof | repair a blocked archive | Consumer repairs a blocked archive and the rerun proves it | permanent @e2e unchanged | CLI, compiled binary via `GIVN_BIN` |
| archive-change / archive-proof | inspect an unproven archive candidate | Consumer inspects an unproven archive candidate | permanent @e2e unchanged | CLI, compiled binary via `GIVN_BIN` |
| archive-change / archive-proof | archive a change after documentation-only review edits | Consumer archives a change after documentation-only review edits and the proof is reused | permanent @e2e unchanged | CLI, compiled binary via `GIVN_BIN` |
| configure-ise / ise-config | declare `keep:`, `e2e:`, and the replaceable `source:` entries (unknown key, repeated key, omitted key, absent source list, and an entry outside the project are refusal variants) | The declared entries are read by the project-health pass | permanent @e2e unchanged; the new activation scenarios are regular variants | CLI, compiled binary via `GIVN_BIN` |
| rebuild-in-working-tree / clean-replaceable-source | remove the replaceable source, wholly without a path or for named component paths (both backends, the dry run, and every refusal are variants) | Developer cleans the whole replaceable source from the working tree | permanent @e2e unchanged; the new evidence-entry scenario is a regular variant | CLI, compiled binary via `GIVN_BIN` |
| rebuild-in-working-tree / check-frozen-specification | confirm that the Specification and the End-to-end tests stayed unchanged since the base revision (changed, missing, and added paths and an unknown revision are variants) | Verifier confirms the Specification stayed frozen during the rebuild | permanent @e2e unchanged; the new invalid-base-configuration error scenario is a regular variant | CLI, compiled binary via `GIVN_BIN` |
| rebuild-in-working-tree / check-frozen-specification | report a sibling source change as outside a component's rebuild scope | A component check reports a sibling source change as outside scope | permanent @e2e unchanged | CLI, compiled binary via `GIVN_BIN` |
| inspect-development-history / development-record | run a lifecycle command | Consumer runs a lifecycle step and reads its recorded actions | permanent @e2e unchanged; the targeted ISE step entry is an additional recorded command evidence kind | CLI, compiled binary via `GIVN_BIN` |
| inspect-development-history / development-record | read the development record | Consumer reads the development record as machine-readable output | permanent @e2e unchanged; targeted step entries remain readable in the record | CLI, compiled binary via `GIVN_BIN` |
| fragments / instruction-integrity | resolve an instruction and expose the machine contract | An agent requests machine-readable artifact guidance | permanent @e2e unchanged | CLI, compiled binary via `GIVN_BIN` |
| fragments / instruction-integrity | request normal session-start instructions | Author starts a session with the universal dialog obligation | permanent @e2e unchanged | CLI, compiled binary via `GIVN_BIN` |

The remaining new scenarios are regular variants of these actions: target validation, absent target at the evidence phase, empty reason, false/absent setting, add-on off, check tasks preflight, check design preflight, archive refusal, skip confirmation, review/design execution mismatch, and clean/check evidence recording.

## Risks and Limits

- **Opt-in boundary.** With the project off or the change lock false, the new code returns before reading or validating `givn/ise.yaml`, adding an instruction id, recording a targeted step, or changing a gate result. The regression matrix covers project off with lock true/false and valid/invalid leftovers, project on with lock false, project on with lock true and false/absent/invalid/missing configuration, and the active case, including the old locked-function baseline. Missing or invalid cannot establish opt-in; existing `check tasks`/`check review`/`ise` errors stay unchanged.
- **Best-effort event log.** The development record is best-effort and can be off or fail to write. A missing record becomes a refusal, not a pass; the refusal names the missing command. This is the intended consequence of asking for recorded evidence.
- **Structured evidence, not labels.** The command label stays bounded at 120 characters, but target matching uses the targeted `step` entry's `removed_paths`, not the label. A truncated label with complete structured evidence is accepted; a missing or incomplete structured entry is a refusal. This is the targeted recording addition, not a blanket expansion.
- **Instance token.** The change-instance token is a random value in `givn/changes/<id>/.ise-rebuild-instance`, created only on the first opt-in clean evidence. It prevents accidental archived-id reuse and is not a deterministic design-record hash. A copied token file can still be copied; this is not a security boundary.
- **Provenance is recorded, not cryptographic.** The gate requires `source == "givn"` for both the command and the structured entry, so an agent-reported entry cannot satisfy it. A local file can still be edited outside the recorder; this is a recorded-evidence gate, not a tamper-proof guarantee.
- **Text parser.** The design and review markers are line-based, not a schema. A fenced example or HTML comment is ignored through `actual_markdown`; a malformed or repeated line is a named refusal. A future machine-readable record would be a separate change.
- **Skip exception.** A skip is intentionally available for a bootstrap change whose scope cannot produce the rebuild evidence. The reason and the two review confirmations are visible; design review and review are the safeguards. The gate cannot judge whether the reason is substantively correct.
- **Absent target.** No target-existence rule is added to `givn check design` or `givn ise clean`; a target that resolves to no tracked file is refused in the evidence phase because the clean's removed-path list cannot cover it.
- **Evidence limits.** The gate proves a non-empty clean at the base revision, a matching removed path for every declared target, and a later frozen-set match. It does not prove implementation provenance, that the old implementation was not restored, that the declared targets were rebuilt, or that the tests passed; the verification receipt and review cover tested behavior. A fresh-context session/subagent record is a reference, not proof that the rebuild ran there or that the context was uncontaminated.
- **No automatic rebuild.** The gate never runs `givn ise clean` or `givn ise check`; it only reads the evidence.

## Open Questions

None. D1, D2, and D3/Q1 are resolved above; D4 to D11 are design decisions with no carried question.
