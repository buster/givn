# Proposal: migrate-visual-contract

## Release note

Givn 1.1.0 prepares a visual migration change during upgrade, rejects the legacy visual path, and migrates projects through a normal visual change that promotes canonical screen references.

## Use-Case Context

- Use-case ID: `migrate-visual-contract`, `upgrade-a-project`, `declare-user-interfaces`, `create-change`, `verify-change`, `archive-change`, `initialize-project`, `rebuild-in-working-tree`, `inspect-development-history`
- Ideation topic: `visual-interface-contract`
- Seed path: `givn/ideation/visual-interface-contract/changes/migrate-visual-contract.md`
- Confirmed Personas: `developer--primary-user`, `givn-maintainer--owner`; the repository's browser capability also keeps `agent--technical-role` as a review lens.

## Review Context

- Review kind: self-review
- Reason: This is a major change spanning upgrade preparation, the rejected legacy path, visual gates and guidance in several commands, the project version, and the Givn repository's own migration. The planning session runs autonomously in one context and supplies no independent reviewer context; design review is performed in the same context and records its sign-off.

## Problem / Opportunity

Givn 1.0 introduced declared user interfaces and the durable visual contract, but kept an undeclared project on the legacy visual path with an advisory. The separate migration seed was left unimplemented: `givn upgrade` neither prepared a migration change nor reported a concrete next step, so a legacy project stayed on the old evidence layout indefinitely. The old layout bypasses the declared screen/state reference model, generated `visual-diff.md`, approval receipts, archive promotion, and rebuild verification.

The cutover cannot be silent. Existing projects below `1.1.0` have no `docs/design/tokens.json`, no screen descriptions, and use `evidence/visual/<scenario-slug>/...` or transcripts; a hard removal without a prepared change would leave their next visual gate with no recoverable path. The migration itself must be a normal visual change: declaring interfaces, describing screens, adding reference steps, producing evidence with the project harness, and using the existing review, approval, and archive promotion rules. Importing old screenshots automatically would invent canonical references from unverified evidence and hide drift.

The Givn repository itself is below `1.1.0` and carries browser `@e2e` scenarios that still capture the legacy evidence layout. Once 1.1.0 rejects the legacy path, the repository must leave it as part of this change, or the change cannot pass its own archive gate and the migration path would remain untested against Givn's real browser suite.

## Proposed Solution

Givn version advances to `1.1.0`. When `givn upgrade` runs on a project whose configuration version is below `1.1.0` and no release migration route or pending release migration owns the upgrade, it performs the managed upgrade and prepares one normal visual migration change (`migrate-visual-contract-1-1-0`) with a `visual-migration.yaml` metadata file and an honest proposal scaffold. The upgrade output carries a strong action-required hint naming the change, the rejected legacy path, and `givn status --change <id>`. The developer decides whether to carry out the change. Repeating the upgrade or finding an existing migration change preserves its files byte-for-byte and creates no second migration commit.

The prepared change does not create or rewrite any `docs/design/` file, token, screen description, reference step, or project specification. It records `config-lock.yaml` and the `visual-migration.yaml` metadata with the actual managed upgrade commit. The proposal asks for project-specific task derivation and carries no fabricated design-review pass, review pass, or implementation commit.

Givn 1.1.0 rejects the legacy visual path. An undeclared project is refused by `givn lint`, `givn lint --change`, `givn check design`, `givn check review`, and `givn archive` (fresh and resume) with a single named refusal that says the legacy visual path is rejected in Givn 1.1.0 and names `user-interfaces`. `givn status` stays readable and reports the rejection, naming the prepared migration change when one exists. Historical archived changes remain readable and are never rewritten. Legacy acceptance code is removed; only absence detection and the declared-project refusal of legacy contract fields remain.

A migration change is a normal visual change. The developer declares `user-interfaces` in `givn/config.yaml`; adds `docs/design/tokens.json`, `docs/design/design-system.md`, and screen descriptions under `docs/design/screens/`; adds `record visual reference` steps to the project's existing `@e2e` scenarios; runs the project harness to generate evidence under `evidence/visual/screens/...`; and completes the normal design, review, approval, and archive flow. Archive promotes the approved evidence to canonical screen references. There is no `Baseline references:` grammar, no migration-only evidence rule, and no import command; older legacy screenshots remain historical only. A `none` or `cli` migration declares the corresponding declaration without screen references; a plain `cli` project keeps its transcript contract.

For a project that already declares `web` or `tui`, upgrade preserves every project-authored visual file byte-for-byte, reports a missing `docs/design/**` retention entry in `givn/ise.yaml` or missing visual artifacts as an advisory without rewriting the file, and never invents tokens or screen descriptions. Existing managed upgrade, release migration pending detection, and recovery behavior are preserved.

This change also migrates the Givn repository itself: the repository declares `user-interfaces: [cli, web]`, writes its durable tokens and development-report screen description, adds `record visual reference` steps to the existing browser `@e2e` scenarios, generates their evidence, and promotes the canonical references through the same normal visual change path.

## Capability Routing

`givn spec route --change migrate-visual-contract` reported no signal (top candidates tied). The decision and rationale are recorded directly without a recommendation column.

| Proposed capability | Decision | Rationale |
|---|---|---|
| `visual-contract-migration` | `NEW in migrate-visual-contract` | The new use case owns the migration change as a normal visual change, the no-baseline-import rule, the unfinished-migration refusal, and the `none`/`cli` migration path. |
| `apply-a-managed-upgrade` | `EXTEND apply-a-managed-upgrade` | Upgrade prepares the visual migration change, reports the strong hint, preserves existing changes, preserves declared visual files, and keeps release migration precedence. |
| `user-interface-declaration` | `EXTEND user-interface-declaration` | An absent declaration is refused instead of carrying an accepted legacy advisory; status reports the rejection and pending change. |
| `visual-design-contract` | `EXTEND visual-design-contract` | The design check and served guidance no longer accept the legacy contract form and serve the declared form with a missing-declaration notice. |
| `prose-consolidation` | `EXTEND prose-consolidation` | Specs guidance serves the declared visual-contract evidence policy and withdraws the legacy branch assertions. |
| `visual-review-gate` | `EXTEND visual-review-gate` | The review gate refuses an undeclared project; legacy acceptance scenarios are removed and the E2E smoke moves to the declared path. |
| `screen-reference-promotion` | `EXTEND screen-reference-promotion` | Archive and archive resume refuse a legacy project before promotion; normal migration promotion is unchanged. |
| `initialize-a-project` | `EXTEND initialize-a-project` | Initialization warns that an unset declaration leaves the legacy path rejected and no longer presents it as accepted. |
| `development-report` | `EXTEND development-report` | The Givn self-migration adds visual reference steps to the existing browser `@e2e` scenarios. |
| `development-record` | `EXTEND development-record` | The Givn self-migration adds visual reference steps to the existing browser `@e2e` scenarios. |
| `agent-activity-reporting` | `EXTEND agent-activity-reporting` | The Givn self-migration adds visual reference steps to the existing browser `@e2e` scenario. |
| `visual-approval` | `EXTEND visual-approval` | The undeclared legacy project is refused by the shared refusal on approve and reject decisions, matching request. |

## Out of Scope

- Importing legacy screenshots or transcripts as canonical screen references, a `Baseline references:` grammar, or a migration import command.
- Writing project design content (`tokens.json`, screen descriptions, design-system updates) during `givn upgrade`.
- Rewriting project-owned `givn/ise.yaml`, tokens, screen descriptions, canonical references, or specs during upgrade.
- Keeping the legacy visual contract parser, evidence layout acceptance, verdict/persona gate, or legacy guidance as accepted 1.1.0 behavior.
- Deleting or rewriting historical archived files; they stay readable as history.
- Changing the durable visual contract schema, the visual approval digest version, the three-axis Ise rebuild decision, or the release migration catalog contract.
- Making `givn init` scaffold tokens or screen descriptions.
- Production implementation in this planning change; implementation follows the task list.

## Open Questions

### D1 (seed Q11) — How does upgrade trigger the visual migration?

- Question: when does `givn upgrade` prepare a visual migration change, what does it write, how does it stay idempotent, and when does the developer carry it out?
- Options:
  1. **`givn upgrade` prepares a normal visual migration change when the config version is below `1.1.0`.** The managed upgrade bump and prepared scaffold are separate revisions; the scaffold has `visual-migration.yaml`, `proposal.md`, and `config-lock.yaml`, touches no `docs/design/` file, and prints a strong action-required hint. Gain: a concrete, reviewable migration change exists without inventing design content; cost: one extra preparation revision and change directory; in practice: a `1.0.0` project runs `givn upgrade`, gets managed revision A, prepared change commit B, and the hint naming `migrate-visual-contract-1-1-0`.
  2. **Upgrade only prints an advisory; the developer starts the change manually.** Gain: no automatic change directory; cost: no concrete change, no deterministic idempotence, and easy to ignore; in practice: a warning without a change.
  3. **Upgrade scaffolds tokens and screen stubs inline.** Gain: files exist immediately; cost: invents design values and hides missing decisions; in practice: placeholder tokens and an empty screen description.
- Question status: answered — binding user decision for `migrate-visual-contract` (seed Q11).
- Resolution: **option 1**: a project below `1.1.0` receives one prepared visual migration change id `migrate-visual-contract-1-1-0`; `visual-migration.yaml` records schema version 1, source and target versions, tool version, and the actual managed upgrade commit; `proposal.md` is an honest project-specific-task prompt; `config-lock.yaml` records the change start; preparation never creates or rewrites any `docs/design/` file, token, screen description, reference step, or project spec; a separate preparation commit follows the managed revision; upgrade prints the strong hint naming the change, `givn 1.1.0`, the rejected legacy path, and `givn status --change <id>`; the developer decides whether to complete it; repeating upgrade or finding an existing prepared change or deterministic change directory preserves them byte-for-byte, reports the existing change, and creates no second migration commit. The existing release migration route and pending `migration.yaml` detection stay authoritative and unchanged, and the Givn package version becomes `1.1.0`.
- Rejected: option 2 because no concrete change or idempotence signal exists; option 3 because upgrade must not invent project design content.

### D2 (seed Q11) — What happens to the legacy visual path in 1.1.0?

- Question: does an undeclared project keep legacy visual acceptance in 1.1.0, and what remains of the legacy code and historical archives?
- Options:
  1. **Reject the legacy visual path in 1.1.0 while preserving read-only history.** All visual gates and checks refuse an undeclared project with one named refusal; `status` stays readable; archived history remains readable and untouched; legacy acceptance code is deleted. Gain: one accepted path and a clean removal; cost: undeclared projects must declare or migrate before their next visual gate; in practice: `givn lint`, `check design`, `check review`, and `archive` exit non-zero naming `user-interfaces` and `1.1.0`.
  2. **Keep the legacy path accepted until migration.** Gain: nothing breaks immediately; cost: two accepted layouts remain in 1.1.0 and the cutover never happens; in practice: the old screenshot layout still passes review.
  3. **Delete legacy archives too.** Gain: no old files; cost: destroys history and breaks read-only inspection; in practice: archived evidence disappears.
- Question status: answered — binding user decision for `migrate-visual-contract` (seed Q11).
- Resolution: **option 1**: undeclared projects are refused by `givn lint`, `givn lint --change`, `givn check design`, `givn check review`, and `givn archive` fresh and resume with one shared refusal naming the missing `user-interfaces` declaration and that the legacy visual path is rejected in Givn 1.1.0; `givn status` remains exit 0 but reports the rejection and a pending prepared change; historical archived changes stay readable and untouched; `src/visual/legacy.rs` acceptance code is removed while `UserInterfaces::Legacy` stays only as absence detection and declared projects still refuse legacy contract fields.
- Rejected: option 2 because 1.1.0 must not accept the old path; option 3 because historical archives must remain readable.

### D3 (seed Q11) — How is a project migrated to the durable visual contract?

- Question: is migration a normal visual change or a special import/evidence path, and how are old screenshots treated?
- Options:
  1. **Normal visual change with no baseline import.** The migration change declares `user-interfaces`, adds tokens, design system, and screen descriptions, adds `record visual reference` steps to existing `@e2e` scenarios, runs the harness for evidence under `evidence/visual/screens/`, and uses normal review, approval, and archive promotion. Gain: one contract and one review path; cost: each web/tui project rewrites its existing scenarios and produces fresh evidence; in practice: a legacy browser project adds two reference steps per `@e2e` scenario and archives promoted references.
  2. **Special migration evidence path plus baseline import.** Gain: fewer step edits; cost: a second acceptance path bypasses the reference-step, diff, and approval rules and copies stale screenshots as canonical; in practice: `Baseline references:` imports old PNGs.
- Question status: answered — binding user decision for `migrate-visual-contract` (seed Q11).
- Resolution: **option 1**: the migration change is a normal visual change; there is no `Baseline references:` grammar, no import command, and no migration-only evidence acceptance; old legacy screenshots remain historical only and are never auto-imported; canonical references are promoted only from evidence generated by `@e2e` visual reference steps through normal review and archive; a migration change that supplies only legacy evidence is refused by the normal gates.
- Rejected: option 2 because it creates a parallel acceptance path and imports unverified, stale images as canonical truth.

### D4 (seed Q11) — What version trigger and migration precedence apply?

- Question: which version condition triggers preparation, and how do release migrations and repeated upgrades interact with it?
- Options:
  1. **Config version below `1.1.0` is sufficient; release migration remains authoritative.** Read the config version, treat missing or unparseable markers as below `1.1.0`, prepare the visual migration only on the migration-free managed upgrade path, and keep pending `migration.yaml` and catalog routes unchanged. Gain: simple deterministic trigger and no regression to release migrations; cost: 0.x configuration markers also prepare a visual migration when the upgrade succeeds; in practice: 0.9.20 and 1.0.0 projects below 1.1.0 both get the prepared change.
  2. **Trigger on missing `docs/design/tokens.json` or legacy evidence directory.** Gain: skips declared projects; cost: heuristic detection, false positives, and partial migrations still slip; in practice: a project with tokens but no screens skips migration.
  3. **Add the visual migration as an ordinary release catalog bundle.** Gain: one catalog route; cost: the release bundle is a maintenance plan with a different evidence model and skips the prepared normal visual change; in practice: a catalog entry writes `migration.yaml` and `.givn-skip` instead of the normal change scaffold.
- Question status: answered — binding user decision for `migrate-visual-contract` (seed Q11).
- Resolution: **option 1**: any config version below `1.1.0` triggers preparation on the managed-upgrade path, while an existing pending release migration (`migration.yaml`) or a resolved release catalog route remains unchanged and authoritative; the visual migration uses its own `visual-migration.yaml` marker so release pending detection and idempotence stay untouched; `Cargo.toml` and the package version advance to `1.1.0` so the upgrade target and written configuration version are `1.1.0`.
- Rejected: option 2 because version is the declared trigger and heuristics are ambiguous; option 3 because a release maintenance bundle cannot perform the normal visual change flow.

### D5 (seed Q11) — What does upgrade do for a declared `web` or `tui` project?

- Question: does upgrade touch project-authored visual files or retention configuration for an already declared project?
- Options:
  1. **Preserve project-authored files and report advisories only.** Keep tokens, `design-system.md`, screen descriptions, and canonical references byte-for-byte; report a missing `docs/design/**` `keep:` entry in `givn/ise.yaml` or missing visual artifacts as an advisory without rewriting; never invent design content. Gain: user-owned visual content stays authoritative; cost: the developer must fill gaps and edit `ise.yaml` by hand; in practice: an edited `tokens.json` and `ise.yaml` are unchanged after upgrade and the report names the missing retention entry.
  2. **Rewrite or backfill visual files and `ise.yaml`.** Gain: fewer manual edits; cost: overwrites project-owned files and invents design values; in practice: upgrade adds a default `docs/design/**` keep entry and placeholder tokens.
- Question status: answered — binding user decision for `migrate-visual-contract` (seed Q11).
- Resolution: **option 1**: upgrade preserves every project-authored visual contract file and project-edited `givn/ise.yaml` byte-for-byte; for a declared `web` or `tui` project it reports an advisory when `docs/design/**` is not retained by `keep:` and when durable visual artifacts are missing, and never invents tokens or screen descriptions; existing managed upgrade, release migration, and failure-recovery behavior remain unchanged.
- Rejected: option 2 because upgrade must not overwrite project-authored files or fabricate design content.

### D6 (seed Q11) — How do `none` and `cli` projects migrate?

- Question: must a non-UI or plain CLI project add screen references when it migrates?
- Options:
  1. **Declare `none` or `cli` with no screen references.** `none` stays exempt; `cli` keeps the transcript contract; both are valid migration change declarations. Gain: non-UI projects migrate honestly without inventing screens; cost: none beyond declaring the correct interface; in practice: a library migration declares `user-interfaces: [none]` and passes design without `docs/design/`.
  2. **Require screen references for all migrations.** Gain: one uniform rule; cost: forces libraries and CLI tools to invent screens or stay on the rejected legacy path; in practice: a library cannot migrate.
- Question status: answered — binding user decision for `migrate-visual-contract` (seed Q11).
- Resolution: **option 1**: a `none` migration needs no screen references and leaves the project exempt; a `cli` migration needs no screen references and keeps the transcript contract; neither stays undeclared; the legacy path remains rejected for both.
- Rejected: option 2 because it fabricates visual structure for non-visual products.

### D7 — How does the Givn repository itself leave the legacy path?

- Question: is Givn's own project migration part of this change or a later change?
- Options:
  1. **Migrate the Givn repository in this change.** Update `givn/config.yaml` to version `1.1.0` and `user-interfaces: [cli, web]`, add `docs/design/tokens.json` and the development-report screen description, add `record visual reference` steps to the existing browser `@e2e` scenarios, update the browser harness to the screens evidence layout, and let archive promote the references. Gain: the repository passes the 1.1.0 gates and the migration is proven on a real browser suite; cost: the change carries the project's own visual migration batch; in practice: the browser scenarios record the canonical `development-report` states and archive promotes them.
  2. **Defer Givn's migration to a later change.** Gain: smaller feature change; cost: the repository stays on the legacy path that 1.1.0 rejects and this change's own archive gate refuses; in practice: a prepared follow-up change must run first.
- Question status: answered — binding planning decision for `migrate-visual-contract`.
- Resolution: **option 1**: this change includes the Givn repository's normal visual migration batch as its final behavior batch; it declares `[cli, web]`, keeps `docs/design/design-system.md`, adds the tokens and the development-report screen description, modifies the existing browser `@e2e` scenarios with reference steps, updates the browser harness to write evidence under `evidence/visual/screens/`, and allows normal review and archive promotion to establish the canonical references.
- Rejected: option 2 because the 1.1.0 cutover would block this change's own archive and leave the migration untested on the repository's browser suite.
