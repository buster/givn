# Design: visual-approval

## Overview

The change makes human visual approval a core visual contract boundary for declared `web` and `tui` projects and corrects adopted ISE rebuild promotion. A project sets the top-level scalar `visual-approval` key in `givn/config.yaml` to `required` or `optional`; an absent key resolves `optional`. `givn new` freezes the resolved value in the change `config-lock.yaml`, so a mid-change edit cannot enable or disable the policy for that change. The strict `givn/ise.yaml` loader never accepts the key.

The approval mechanism is harness-neutral and agent-mediated. `givn visual request --change <id>` refreshes the deterministic `visual-diff.md`, computes the versioned visual approval digest, and writes `verification/visual-approval-request.json` under the change directory. The agent shows `visual-diff.md`, which now embeds the before and after screenshots through relative Markdown links, and asks the human in the harness or ACP client in use. `givn visual approve --change <id>` and `givn visual reject --change <id>` write `verification/visual-approval-receipt.json` with decision, digest, request id, timestamp, `approval_channel`, and optional note. The default channel is `agent-mediated`; `tty` is accepted only through an interactive terminal command. The contract relies on instructions and skills for the question and makes no cryptographic unforgeability claim.

Three boundaries define the work:

1. **Policy and lock boundary.** `VisualApprovalPolicy` reads and validates the top-level `visual-approval` key, `config-lock.yaml` records the frozen value, and every gate resolves the policy from the change lock only. The policy is core visual contract and works without `ise`; ISE rebuild approval rules, gates, and guidance are conditional on effective `ise`.
2. **Request, receipt, and digest boundary.** `VisualApproval` owns request and receipt files, the version 1 SHA-256 digest over `visual-diff.md`, `docs/design/design-system.md`, and `docs/design/screens/**/*.md`, request staleness, receipt staleness, decision commands, and gate findings. Writing under `verification/` never invalidates change verification.
3. **Gate and promotion boundary.** `VisualReviewGate` enforces a required receipt on `givn check review` and `givn archive`, including archive resume. `ScreenReferencePromotion` promotes fresh evidence from an adopted ISE rebuild after archive and leaves a discarded rebuild unchanged; rebuild comparison still uses the frozen canonical baseline and still requires one `Rebuild finding` outcome before any fix.

Legacy projects, `none`, and `cli` remain unchanged. A `Visual change: none` change needs no approval receipt. No new top-level command family plugs into a harness; the only new command group is the harness-neutral `givn visual request|approve|reject`.

## Decisions

- **Decides D1 (seed Q8):** `visual-approval` is the top-level scalar policy key in `givn/config.yaml` with values `required` and `optional`; an absent key resolves `optional` and requires no receipt. An invalid scalar, empty value, or list/object is refused by name without rewriting the file. `givn/ise.yaml` never carries the key and its strict loader refuses it as unknown. `config-lock.yaml` records the frozen policy at change start (`visual-approval: required|optional`), and a lock that omits the field resolves `optional`; a mid-change edit cannot disable or enable the policy for an existing change. The policy and generic approval flow work without the `ise` addon; ISE rebuild approval rules, gates, and guidance appear only while `ise` is effective for the change. Realized in `src/config/visual_approval.rs`, `src/config/overlay.rs`, `src/config/lock.rs`, `src/cli/new.rs`, `src/visual/review.rs`, and `assets/instructions/review.md`.
- **Decides D2 (seed Q9):** Approval is harness-neutral and agent-mediated. `givn visual request --change <id>` writes a pending `Visual approval request`; the agent shows `visual-diff.md` and records the human answer with `givn visual approve --change <id>` or `givn visual reject --change <id>`. The receipt records `decision`, `digest`, `request_id`, `timestamp`, `approval_channel`, and optional `note` under `verification/`. `approval_channel` defaults to `agent-mediated`; `tty` requires an interactive terminal (`std::io::stdin().is_terminal()`). Instructions and skills own the human question; Givn builds no harness plugin and claims no cryptographic unforgeability. Realized in `src/visual/approval.rs`, `src/cli/visual.rs`, `assets/instructions/review.md`, and `assets/templates/review.md`.
- **Decides D3:** The visual approval digest is version 1 SHA-256 over a canonical length-delimited byte stream with a version prefix covering the deterministic `visual-diff.md` content, `docs/design/design-system.md`, and sorted `docs/design/screens/**/*.md` path and content records. It excludes binary screenshots, `docs/design/tokens.json` in version 1, production source, tests, `review.md`, `design.md`, verification request and receipt files, and commit hashes. Requests and receipts carry `digest_version: 1` and `digest_algorithm: sha256`; an unsupported version is refused. A recomputed digest mismatch makes a request or receipt stale; rerunning tests with the same screenshot paths and unchanged visual Markdown keeps the receipt valid. The accepted version 1 limitation, stated in specs, instructions, reference docs, and risks, is that an in-place screenshot pixel change with unchanged visual Markdown does not invalidate the receipt. Realized in `src/visual/approval.rs` and `assets/instructions/review.md`.
- **Decides D4:** During rebuild comparison canonical Screen references stay frozen in `keep:` and a differing fresh reference requires one `Rebuild finding` outcome before any fix. After a successful archive of an adopted ISE rebuild, the approved rebuild evidence is promoted to the new canonical Screen references through `ScreenReferencePromotion` like a normal change; a discarded rebuild leaves canonical references unchanged. Archive resume re-evaluates the same promotion plan and approval gate. Realized in `src/visual/archive.rs`, `src/visual/rebuild.rs`, `src/cli/archive.rs`, and `assets/instructions/review.md`.
- **Decides D5:** A required policy blocks `givn check review` and `givn archive` (fresh and resume) with a missing, rejected, malformed, unsupported-version, or stale receipt; an agent `VISUAL-REVIEW: PASS` is insufficient. Optional or absent policy requires no receipt. A `Visual change: none` change requires no receipt. Legacy projects, declared `none`, and declared `cli` keep their existing contracts. For an ISE rebuild, `Rebuild outcome: discard` may proceed with the visual diff report and no receipt; `adopt` and archive promotion follow the policy. `visual-diff.md` embeds before and after screenshots for human review. Realized in `src/visual/review.rs`, `src/visual/diff.rs`, `src/cli/archive.rs`, and `src/integrity_hook.rs`. Approval applicability reads `VisualApprovalPolicy::effective_for_change` from the change lock and, for a rebuild, `config::lock::ise_effective_for_change` with `load_effective_at(project_root)` so the discard exemption exists only while `ise` is effective.

## Visual Design Contract

- Interface: none
- Viewports: not applicable
- Design system: not applicable
- Persona: developer--primary-user, agent--technical-role, givn-maintainer--owner

The change alters CLI output, configuration parsing, lock files, review and archive gates, the generated visual diff report, and served instructions. It introduces no browser-rendered or terminal-rendered screen of its own. The repository remains on the legacy visual path because `givn/config.yaml` does not declare `user-interfaces`; the migration change owns that declaration.

## Use-Case Traceability

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| `verify-change`: approval policy declaration, default, lock freeze, core without ISE, ISE refusal | D1; `src/config/visual_approval.rs`, `src/config/overlay.rs`, `src/config/lock.rs`, `src/cli/new.rs` | `visual-approval`: invalid policy, lock freeze, mid-change disable/enable, core without ISE, refused in `ise.yaml` |
| `verify-change`: harness-neutral request, approve, reject, channel, receipt fields | D2, D3; `src/visual/approval.rs`, `src/cli/visual.rs` | `visual-approval`: request/approve/reject `@e2e`, missing request, stale request, unsupported channel, TTY refusal and TTY terminal receipt, legacy refusal |
| `verify-change`: digest scope, versioning, staleness, limitations | D3; `src/visual/approval.rs` | `visual-approval`: rerun stability, excluded inputs, stale request; `visual-review-gate`: stale receipt after Markdown change, unsupported digest version, malformed receipt |
| `verify-change`: review gate required/optional/backend-only/none/cli/legacy | D5; `src/visual/review.rs`, `src/integrity_hook.rs` | `visual-review-gate`: agent-PASS refusal, approved receipt pass, rejected/stale/version/malformed refusals, absent/optional/backend-only/none/cli/legacy pass |
| `verify-change`: visual diff report embeds before and after screenshots | D5; `src/visual/diff.rs` | `visual-diff-report`: modified `@e2e` scenario, new-only and removed-only embed scenarios |
| `verify-change`: guidance serves approval flow and gates ISE rebuild approval text | D1, D2; `assets/instructions/review.md`, `assets/templates/review.md` | `visual-approval`: three guidance scenarios |
| `archive-change`: fresh and resume approval gate, rejection/staleness before mutation | D5; `src/cli/archive.rs`, `src/visual/review.rs` | `archive-proof`: missing/rejected/stale refusal, approved pass, resume missing/stale/rejected refusal |
| `archive-change`: adopted rebuild promotion and discarded rebuild no promotion | D4; `src/visual/archive.rs`, `src/visual/rebuild.rs`, `src/cli/archive.rs` | `screen-reference-promotion`: adopt promotion, required policy promotion, refused unapproved adopt, discard unchanged |
| `rebuild-in-working-tree`: frozen comparison baseline, adopt approval, discard proceeds | D4, D5; `src/visual/rebuild.rs`, `src/visual/review.rs`, `src/visual/archive.rs` | `verify-rebuild-visuals`: frozen-before-archive, required receipt refusal, approved pass, discard proceeds |

### Persona disposition

`Interface: none` exempts this change from the `PERSONAS:` review gate; no artificial `PERSONAS:` entry is recorded. The confirmed Personas are review lenses for the CLI text, configuration, and durable documents this change modifies.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Sets the approval policy, sees the embedded visual diff, records or receives approval, and archives a visual change or rebuild. | D1, D2, D5; policy, request/approve/reject, gate, and archive scenarios |
| `agent--technical-role` | Follows the served review guidance, asks the human in the harness, and records the answer without self-approving. | D2, D3, D5; guidance and request/decision scenarios |
| `givn-maintainer--owner` | Maintains the policy reader, lock field, digest, core/ISE separation, and rebuild promotion semantics. | D1, D3, D4; component table, config/lock units, and archive/rebuild scenarios |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing pin; no new toolchain or edition change. |
| Test runner and Gherkin harness | Existing `cargo nextest` / `cargo test` and `cucumber` 0.23 per `Cargo.lock` | Existing locked dependencies; no new dependency. |
| JSON, YAML, and SHA-256 | Existing `serde_json`, `serde_yaml_ng`, `sha2` per `Cargo.lock` | Reuse existing locked crates; no new dependency. |
| Terminal detection | Existing `std::io::IsTerminal` | Same check as the add-on operator override path; `script` provides the PTY test driver. |

No new crate is added. Digest hashing uses the existing `sha2` dependency. Request and receipt files are JSON written with `serde_json`; no timestamp library is added, Unix seconds come from the existing `proof::unix_now()`.

The test runner commands remain `./run-tests.sh --non-e2e` (non-`@e2e` scenarios across `givn/specs/**` and the change specs selected by `GIVN_FEATURES`) and `./run-tests.sh --e2e` (the standalone `e2e` package). Single-scenario invocation is `GIVN_FEATURES=givn/changes/visual-approval/specs cargo test --locked --test features_runner -- --exact '<usecase>/<capability>.feature::<scenario title>'`.

## Architecture Impact

```mermaid
flowchart LR
  CFG["givn/config.yaml visual-approval"] --> POL["VisualApprovalPolicy"]
  LOCK["config-lock.yaml visual-approval"] --> POL
  POL --> VIS["givn visual request|approve|reject"]
  POL --> GATE["VisualReviewGate"]
  DIFF["visual-diff.md with embeds"] --> APV["VisualApproval"]
  MARK["design-system.md and screens/**/*.md"] --> APV
  APV --> REQ["Visual approval request"]
  APV --> REC["Visual approval receipt"]
  APV --> REQ
  REQ --> VIS
  REC --> GATE
  VIS --> DIFF
  VIS --> APV
  GATE --> CHECK["givn check review"]
  GATE --> ARCH["givn archive fresh and resume"]
  REBUILD["RebuildVisuals"] --> GATE
  ARCH --> PROMO["ScreenReferencePromotion"]
  PROMO --> DESIGN["docs/design/screens/**"]
  INS["instructions and templates"] --> POL
```

Affected modules and assets:

| Location | Change |
|---|---|
| `src/config/visual_approval.rs` | New strict `visual-approval` policy reader and validator (`required`/`optional`, absent `optional`, invalid refused by name, effective from change lock with absent field `optional`). |
| `src/config/overlay.rs` | Add `"visual-approval"` to `POLICY_KEYS`, validate the raw config document through `VisualApprovalPolicy`, and add the ignored `OverlayDoc` field. |
| `src/config/lock.rs` | Add optional `visual-approval` to `AddonLock`, write the resolved policy in `write_for_change`, keep operator overrides, and read it for effective policy. |
| `src/cli/new.rs` | Load the project policy and pass it to the lock writer; a refused policy aborts before the change directory is created. |
| `src/main.rs`, `src/cli/mod.rs`, `src/cli/visual.rs` | Add the `visual` command group with `request`, `approve`, `reject`, `--change`, `--channel`, and `--note`; the CLI adapter enforces the terminal requirement for `tty` and prints concise results. |
| `src/visual/approval.rs` | New `VisualApproval` Component: digest inputs and versioning, request id, request and receipt schemas, atomic JSON writes, request staleness, decision recording, receipt verification findings. |
| `src/visual/diff.rs` | Render the deterministic four-column table with plain status and canonical path plus relative Markdown embeds for before and after screenshots; new entries show only after, removed entries only before. |
| `src/visual/review.rs` | Evaluate the approval requirement from effective interfaces, design contract, frozen policy, effective ISE state, and rebuild outcome; add `VisualApproval` findings to review and archive outcomes. |
| `src/visual/archive.rs` | Promote rebuild evidence for `Rebuild outcome: adopt`, return an empty plan for `discard`, and keep normal promotion, removal, and contract validation. |
| `src/visual/rebuild.rs` | Expose the recorded rebuild outcome for promotion (wrap `ise::adopt` parsing) while keeping comparison, completeness, and `Rebuild finding` rules unchanged. |
| `src/cli/archive.rs` | Run the visual review and approval gate on the archive resume branch before applying the resume plan or rerunning verification. |
| `src/integrity_hook.rs` | No new dispatch shape; `VisualReviewGate` adds the approval findings through the existing declared path. |
| `assets/instructions/review.md` | Add the core declared-branch approval flow and optional/absent rule; update the ISE-only rebuild paragraph with adopt/discard approval and frozen-then-promoted canonical references. |
| `assets/instructions/design.md` | Add the declared-branch policy note; update the ISE-only rebuild paragraph for adopt/discard approval and promotion. |
| `assets/templates/review.md` | Replace the no-receipt statement with policy-aware approval wording. |
| `assets/config.yaml.tmpl` | Document the `visual-approval` policy key, values, absent default, lock freeze, and separation from `givn/ise.yaml`. |
| `docs/reference.md`, `docs/glossary.md`, `docs/internals-glossary.md`, `docs/domain-model.md` | Document the command group, config and lock key, digest and receipt schemas, updated `Visual approval receipt` definition, new approval terms, and aggregate responsibilities. |
| `docs/arc42/` | Update the affected chapters and ADR-010 and ADR-028 amendments recorded in `arc42.md`. |

### Component interfaces and Components

The change has external boundaries (CLI, project filesystem, SCM publication) and complex gate rules, so new responsibilities are separated Components. Each Component interface is consumer-shaped and named by its consumer use case.

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `VisualApprovalPolicy` | verify-change (visual-approval) | `givn new` lock write, `VisualReviewGate`, `givn visual`, `givn check review`, `givn archive` | `src/config/visual_approval.rs` | A second policy source (for example `ise.yaml`) or a per-change override beyond the lock |
| `VisualApproval` | verify-change (visual-approval) | `givn visual` CLI, `VisualReviewGate`, `VisualDiffReport` consumer path | `src/visual/approval.rs` | A second receipt format, a remote approval store, or a harness-specific approval channel |
| `VisualDiffReport` | verify-change (visual-diff-report) | `givn check review`, `VisualApproval` request | `src/visual/diff.rs` | A second report renderer or an external viewer |
| `VisualReviewGate` | verify-change (visual-review-gate) | `givn check review`, `givn archive` fresh and resume | `src/visual/review.rs` | A separate approval gate disjoint from the visual review gate |
| `RebuildVisuals` | rebuild-in-working-tree (verify-rebuild-visuals) | `VisualReviewGate`, `ScreenReferencePromotion` | `src/visual/rebuild.rs` | A second rebuild evidence source or a non-canonical comparison target |
| `ScreenReferencePromotion` | archive-change (screen-reference-promotion) | `givn archive` fresh and resume | `src/visual/archive.rs` | Promotion to a second store or remote asset host |

`src/visual/approval.rs` internal helpers (canonical digest stream, JSON writes, request id derivation) are private and need no Component interface. `src/cli/visual.rs` is the CLI adapter and holds no approval rule beyond channel validation and output formatting.

## Data Model Changes

### Visual approval policy and change lock

`givn/config.yaml` gains one top-level key:

```yaml
visual-approval: required
# or: visual-approval: optional; absent means optional
```

`VisualApprovalPolicy` parses the raw top-level value before the manifest is used:

- accepted scalar values are `required` and `optional`; an absent key in a present config or a missing config file resolves `Optional`;
- a list, object, empty scalar, null, or unknown value is refused by name (`visual-approval`) without rewriting the file;
- `givn/commands.yaml` refuses `visual-approval` as a policy key owned by `givn/config.yaml`; `givn/ise.yaml` refuses it as an unknown strict-schema key;
- `load` is read-only; `givn new` loads the policy before creating the change directory so a refused config leaves no partial scaffold.

`config-lock.yaml` gains one field:

```yaml
visual-approval: required
```

`AddonLock` gains `visual_approval: Option<VisualApprovalPolicy>` serialized as `visual-approval`. `write_for_change` always records the resolved policy for a new change. `VisualApprovalPolicy::effective_for_change(change_dir)` reads the lock; a lock that records the field is authoritative, and a lock without the field (a pre-change lock) resolves `Optional`. `config::lock::check` does not compare policy drift: a mid-change edit applies to later changes only and cannot disable or enable the active change's gate.

### Approval request, receipt, and digest

Files live under the change verification directory, which existing evidence rules already exclude from tested-content digests and archive dirty-path refusals:

```text
givn/changes/<id>/verification/visual-approval-request.json
givn/changes/<id>/verification/visual-approval-receipt.json
```

Request schema:

```json
{
  "schema": 1,
  "change": "reader-change",
  "request_id": "va-0123456789abcdef",
  "status": "pending",
  "digest_version": 1,
  "digest_algorithm": "sha256",
  "digest": "<64 lowercase hex>",
  "requested_at": 1767225600
}
```

Receipt schema:

```json
{
  "schema": 1,
  "change": "reader-change",
  "decision": "approved",
  "digest_version": 1,
  "digest_algorithm": "sha256",
  "digest": "<64 lowercase hex>",
  "request_id": "va-0123456789abcdef",
  "timestamp": 1767225660,
  "approval_channel": "agent-mediated",
  "note": "optional"
}
```

- `decision` is `approved` or `rejected`; `approval_channel` is `agent-mediated` or `tty`; `note` is optional and omitted when empty.
- `timestamp` and `requested_at` are Unix seconds from `proof::unix_now()`.
- `request_id` is `va-` plus the first 16 lowercase hex characters of SHA-256 over `<change>\n<digest_version>\n<digest>\n<requested_at>`.
- Writes go to a sibling temporary file and rename into place so a partial write is never read as a request or receipt.

Digest version 1 canonical stream:

```text
givn-visual-approval-digest\n
version: 1\n
algorithm: sha256\n
input: visual-diff.md\n
bytes: <decimal byte length>\n
<exact visual-diff.md bytes>\n
input: docs/design/design-system.md\n
bytes: <decimal byte length>\n
<exact bytes>\n
input: docs/design/screens/<screen>.md\n
bytes: <decimal byte length>\n
<exact bytes>\n
...
```

Inputs are ordered: change-relative `visual-diff.md` first, then project-relative `docs/design/design-system.md`, then every `docs/design/screens/**/*.md` file in lexicographic project-relative path order. Only `.md` files under `docs/design/screens/` are walked recursively. Missing `visual-diff.md` or `docs/design/design-system.md` is a named refusal. The digest excludes every binary screenshot (canonical and evidence), `docs/design/tokens.json`, production source, tests, `review.md`, `design.md`, request and receipt JSON, and commit hashes. `digest_version` is the version boundary: version 1 is the only accepted value; a later version requires a new digest implementation and a new accepted version value.

Staleness rules:

| Subject | Valid when | Stale or invalid when |
|---|---|---|
| `Visual approval request` | File parses, schema is 1, change matches, digest version is 1, digest algorithm is `sha256`, and the recomputed current digest equals `digest` | File missing or malformed, change mismatch, unsupported schema/version/algorithm, or recomputed digest differs |
| `Visual approval receipt` | File parses, schema is 1, change matches, decision is `approved`, digest version is 1, digest algorithm is `sha256`, channel is accepted, request id and timestamp are present, and the recomputed current digest equals `digest` | File missing or malformed, decision is `rejected`, change mismatch, unsupported schema/version/algorithm/channel, missing request id or timestamp, or recomputed digest differs |

`givn visual request` and `givn visual approve|reject` refuse without a pending request or with a stale request and write no receipt. A new request after a digest change carries the new digest; a new decision writes a new receipt. Rerunning tests with the same screenshot paths and unchanged visual Markdown keeps `visual-diff.md` bytes stable, so the digest and receipt stay valid. An in-place screenshot pixel change with unchanged visual Markdown does not change the version 1 digest; this limitation is documented in the spec, instructions, reference docs, and risks.

### Visual diff report embeds

`VisualDiffReport::render` keeps the status table and adds the two image columns:

```markdown
# Visual diff report: <change>

| Status | Canonical screen reference | Before | After |
|---|---|---|---|
| new | docs/design/screens/reader/1920x1080--default.png | (none) | ![after](evidence/visual/screens/reader/1920x1080--default.png) |
| changed | docs/design/screens/reader/1920x1080--toc-open.png | ![before](../../../docs/design/screens/reader/1920x1080--toc-open.png) | ![after](evidence/visual/screens/reader/1920x1080--toc-open.png) |
| removed | docs/design/screens/reader/1920x1080--toc-open.png | ![before](../../../docs/design/screens/reader/1920x1080--toc-open.png) | (none) |
```

The canonical column stays the plain project-relative path. The link from the change directory `givn/changes/<id>/visual-diff.md` or `givn/archive/<id>/visual-diff.md` to a canonical project path is always `../../../<canonical>`, and the evidence link is always `evidence/visual/screens/...` relative to the change directory. Sorting is status rank (`new`, `changed`, `removed`), canonical path, and evidence path; no timestamps or absolute paths appear. `givn check review` and `givn visual request` both write the same rendered bytes.

### Command behavior

| Command | Behavior |
|---|---|
| `givn visual request --change <id>` | Resolve the change; require effective declared `web`/`tui` interfaces and a visual change contract with a non-empty diff (legacy, `none`, `cli`, and `Visual change: none` refuse naming the declared web/tui requirement or absence of a visual diff); write `visual-diff.md` fresh via `VisualDiffReport`; compute the version 1 digest; write `verification/visual-approval-request.json` with status `pending`; print request id and digest; exit 0. |
| `givn visual approve --change <id> [--channel agent-mediated|tty] [--note <text>]` | Default channel `agent-mediated`; for `tty`, refuse when stdin is not an interactive terminal naming `interactive terminal` and write no receipt. Read the pending request; refuse when absent naming `Visual approval request`; recompute the current digest and refuse with `stale` when the request digest differs or is unsupported; write `verification/visual-approval-receipt.json` with decision `approved`, request id, current digest, timestamp, channel, optional trimmed note; print the decision and request id; exit 0. |
| `givn visual reject --change <id> [--channel agent-mediated|tty] [--note <text>]` | Same validation and file write as `approve` with decision `rejected`; exit 0. |

Unknown channel values are refused by `clap` before the command runs. Writing a receipt overwrites a previous receipt for the same change. The request file stays for traceability; grant evaluation binds the receipt to the current digest, not to the request file's presence.

### Refusal message obligations

| Condition | Required message content |
|---|---|
| Policy invalid | `visual-approval` and the offending value or shape; file bytes unchanged |
| Visual approval request missing | `Visual approval request` |
| Request stale | `stale` |
| Receipt missing | `Visual approval receipt` and `missing` |
| Receipt rejected | `rejected` |
| Receipt stale digest | `stale` |
| Receipt unsupported digest version | `digest version` |
| Receipt malformed | `Visual approval receipt` |
| `tty` channel without terminal | `interactive terminal` |
| Visual approval command on legacy, `none`, or `cli` | `declared` |
| Visual approval request on a backend-only `Visual change: none` change | `visual diff` |
| Unknown channel | clap error naming the supplied value |
| Visual diff embed mismatch | the offending canonical path or relative link |

The gate finding path is `verification/visual-approval-receipt.json`; request and decision refusals exit 1 and CLI usage errors exit 2.

### Gate dispatch

`VisualReviewGate` evaluates approval only after a declared `web` or `tui` visual change is otherwise recognized:

```text
approval applies when:
  effective interfaces have web or tui
  and the Visual Design Contract is not Visual change: none
  and the contract interface is web or tui
  and VisualApprovalPolicy::effective_for_change(change_dir) is Required
  and not (ise is effective for the change
           and design_records_rebuild(design)
           and recorded rebuild outcome is discard)

when approval applies:
  VisualApproval::gate_findings(project_root, change_dir) must be empty
```

Implications:

- A missing, rejected, malformed, unsupported-version, or stale receipt produces a finding; an agent `VISUAL-REVIEW: PASS` cannot clear it.
- A `Visual change: none` change, a legacy project, a declared `none` project, a declared `cli` change, and an optional or absent policy produce no approval finding.
- An adopted ISE rebuild under effective `ise` requires the receipt when the policy is `required`; a discarded ISE rebuild does not.
- The same `VisualReviewGate::check` runs from the integrity hook on `givn check review` and from `ensure_visual_review_gate` on fresh archive and archive resume.

### Rebuild promotion

`ScreenReferencePromotion::compute` reads the design's rebuild declaration:

- `RebuildVisuals::outcome(change_dir)` returns the parsed `Rebuild outcome` when the design records all three axes and `Ok(None)` when no rebuild is recorded.
- When the design records a rebuild and the outcome is not `adopt` (including `discard`), the plan is empty: archive leaves canonical references unchanged.
- When the design records `Rebuild outcome: adopt`, the normal target collection runs: targets come from delta reference steps and `Screens:` with declared token sizes, every target needs fresh evidence, every target must be embedded by a current screen description, and `apply` promotes evidence bytes to canonical paths after merge. Canonical references stay frozen during `givn check review` and `RebuildVisuals::verify`; only the archive applies the plan.
- `VisualArchivePlan::touched_paths` includes promoted canonical paths so the resume clean-state allowlist and candidate publication cover them.

## Command Ownership and Surface Behavior

| Command | Owned check or behavior |
|---|---|
| `givn new <id>` | Validates the project `visual-approval` key and writes the resolved policy into the new change `config-lock.yaml`. |
| `givn visual request --change <id>` | Refreshes `visual-diff.md`, computes digest version 1, writes the pending request. |
| `givn visual approve\|reject --change <id>` | Validates the pending request and current digest, enforces the terminal requirement for `tty`, writes the receipt with decision, digest, request id, timestamp, channel, and note. |
| `givn check review --change <id>` | Writes `visual-diff.md` fresh, then `VisualReviewGate` enforces required approval receipt findings alongside existing visual, verdict, Persona, and rebuild checks. |
| `givn archive --change <id>` | Fresh path runs `VisualReviewGate::for_archive` before mutation; resume path runs the same gate on the archived candidate before applying the resume plan or rerunning tests. |
| `givn check design --change <id>` | Unchanged; approval applies at review and archive, not design. |
| `givn lint` | Validates `givn/config.yaml` through the policy reader, so an invalid `visual-approval` is refused by name before any gate; strict `givn/ise.yaml` refuses the key as unknown. |
| `givn instructions review\|design` | Serves the core declared approval flow; serves the ISE rebuild approval rules only inside the effective `addons.ise` condition. |

## Instruction, Template, and Documentation Edits

| Artifact | Change |
|---|---|
| `assets/instructions/review.md` | In the declared visual branch, replace the no-receipt sentence with: the frozen `visual-approval` policy rules; when `required`, run `givn visual request --change <id>`, show `visual-diff.md` (with embedded before/after screenshots) to the human in the harness or ACP client, ask the human, and record the answer with `givn visual approve --change <id>` or `givn visual reject --change <id>`; the receipt fields; `agent-mediated` default and `tty` terminal-only option; digest scope and staleness; the v1 in-place screenshot limitation; the exact phrase `no Visual approval receipt` in the optional/absent sentence; no cryptographic unforgeability claim. Inside the existing `{{#if addons.ise}}` block, state that an adopted rebuild requires the receipt when required, a discarded rebuild may proceed with the diff report (using the exact phrases `adopted rebuild` and `discarded rebuild`), canonical references stay frozen during comparison, and archive promotes adopted rebuild evidence. |
| `assets/instructions/design.md` | In the declared visual branch, add the policy key, absent default, lock freeze, core mechanism, and request/approve/reject flow. Inside the existing `{{#if addons.ise}}` block, update the rebuild obligation to state adopt requires the receipt when required, discard may proceed with the report, canonical references stay frozen during comparison, and archive promotes adopted rebuild evidence. |
| `assets/templates/review.md` | Replace the no-receipt statement in the declared visual branch with the policy-aware approval wording and commands; keep the existing `VISUAL-REVIEW: PASS`, Persona, and legacy branches unchanged. |
| `assets/config.yaml.tmpl` | Add commented documentation for the top-level `visual-approval` key, accepted values, absent `optional` default, `givn/ise.yaml` prohibition, and per-change lock freeze. |
| `docs/reference.md` | Add `givn visual request\|approve\|reject` to the CLI table, `visual-approval` to configuration and lock sections, the digest/receipt schemas and staleness to the visual surface table, and the rebuild adopt-promotion correction. |
| `docs/glossary.md`, `docs/internals-glossary.md`, `docs/domain-model.md` | Update `Visual approval receipt`, add `Visual approval request` and `Visual approval policy`, add digest/request/receipt technical terms, update the `Config lock` definition, and record the Project configuration and Change aggregate responsibilities. |

The ISE rebuild approval rules and guidance stay inside standalone `{{#if addons.ise}}...{{/if}}` lines nested in the declared branch; a project without effective ISE receives no ISE-only rebuild approval guidance. The core approval commands and digest guidance appear for every declared visual project.

## Step Definitions

One permanent step file per capability; no delta step copy is created. Shared fixture builders live in `tests/steps/visual_contract_support.rs` and `e2e/tests/steps/visual_contract_support.rs` and are extended with policy, request, receipt, and candidate builders.

| Capability | Regular step file | E2E step file | Permanent merge target |
|---|---|---|---|
| `visual-approval` | `tests/steps/visual_approval_steps.rs` | `e2e/tests/steps/visual_approval_e2e_steps.rs` | same files |
| `visual-review-gate` | `tests/steps/visual_review_gate_steps.rs` | `e2e/tests/steps/visual_review_gate_steps.rs` | same files |
| `visual-diff-report` | `tests/steps/visual_diff_report_steps.rs` | `e2e/tests/steps/visual_diff_report_e2e_steps.rs` | same files |
| `archive-proof` | `tests/steps/archive_proof_steps.rs` | `e2e/tests/steps/archive_proof_e2e_steps.rs` | same files |
| `screen-reference-promotion` | `tests/steps/screen_reference_promotion_steps.rs` | `e2e/tests/steps/screen_reference_promotion_e2e_steps.rs` | same files |
| `verify-rebuild-visuals` | `tests/steps/verify_rebuild_visuals_steps.rs` | `e2e/tests/steps/verify_rebuild_visuals_e2e_steps.rs` | same files |

## Step Phrase Bindings

Register the new modules in `tests/steps/mod.rs` and `e2e/tests/steps/mod.rs`. New step phrases and fixture bindings:

| Phrase | Kind | Location | Behavior |
|---|---|---|---|
| `the project sets \`visual-approval: <value>\` in \`givn/config.yaml\`` | Given | `visual_approval_steps.rs`, `visual_approval_e2e_steps.rs` | Replace or append the top-level key preserving the rest of config. |
| `the user changes the visual approval policy to \`<value>\`` | When | `visual_approval_steps.rs` | Replace the top-level key after change start, preserving `user-interfaces`. |
| `the change lock for "<id>" records \`visual-approval: <value>\`` | Then | `visual_approval_steps.rs` | Parse `config-lock.yaml` and assert the value. |
| `the project disables the \`ise\` addon` | Given | `visual_approval_steps.rs` | Set `addons.ise: false` in config preserving other keys. |
| `the project adds \`visual-approval: required\` to \`givn/ise.yaml\`` | Given | `visual_approval_steps.rs` | Append the unknown key to the strict Ise configuration. |
| `the change "<id>" declares a complete visual change with passing review` | Given | `visual_approval_steps.rs` | Write contract, delta reference steps, evidence, review verdict, Persona, and run declaration on the existing change. |
| `the change has a pending visual approval request` | Given | `visual_approval_steps.rs`, `visual_approval_e2e_steps.rs` | Run `givn visual request --change <id>` through the CLI fixture. |
| `the change has an approved visual approval receipt` | Given | `visual_approval_steps.rs` | Run request then approve through the CLI fixture. |
| `the change has a rejected visual approval receipt` | Given | `visual_approval_steps.rs` | Run request then reject through the CLI fixture. |
| `the visual approval request records a digest and a request id` / `records status "<status>"` | Then | `visual_approval_steps.rs`, `visual_approval_e2e_steps.rs` | Parse `verification/visual-approval-request.json`. |
| `the visual approval receipt records decision "<decision>" and approval channel "<channel>"` / `records decision "<decision>" and the note "<note>"` / `records the request id and digest of the pending request` / `records a timestamp` | Then | `visual_approval_steps.rs`, `visual_approval_e2e_steps.rs` | Parse `verification/visual-approval-receipt.json` and compare with request fields. |
| `no visual approval receipt exists` | Then | `visual_approval_steps.rs` | Assert `verification/visual-approval-receipt.json` is absent. |
| `the visual diff report changes after the approval request` | Given | `visual_approval_steps.rs` | Append deterministic content to `visual-diff.md` after request. |
| `the visual approval digest input "<path>" changes after approval` | Given | `visual_approval_steps.rs` | Mutate a visual Markdown file or `visual-diff.md` after receipt. |
| `the approval-excluded file "<path>" changes after approval` | Given | `visual_approval_steps.rs` | Mutate `tokens.json`, `review.md`, or `design.md` without changing the digest. |
| `the visual evidence images are rewritten in place` | Given | `visual_approval_steps.rs` | Rewrite evidence PNG bytes with different valid bytes at the same paths. |
| `the visual approval receipt digest version is changed to <n>` / `the visual approval receipt is malformed` / `the visual approval receipt is not readable` / `the visual approval receipt field "<field>" is <value>` | Given | `visual_approval_steps.rs` | Edit the JSON receipt. |
| `the visual approval request is malformed` / `the visual approval request is not readable` / `the visual approval request field "<field>" is <value>` | Given | `visual_approval_steps.rs` | Edit the JSON request. |
| `the visual approval digest input "<path>" is removed` | Given | `visual_approval_steps.rs` | Remove a digest input file. |
| `the developer runs the visual approval command for "<id>" in a terminal` | When | `visual_approval_steps.rs` | Run `script -qec "givn visual approve --change <id> --channel tty"` via the existing `run_command_in_terminal` helper. |
| `a legacy project with a required approval policy and a visual change` | Given | `visual_approval_steps.rs` | Build a legacy project with required policy, a change started after the policy, legacy visual contract, screenshots, review verdict, and complete run declaration. |
| `an unproven declared visual archive candidate "<id>" whose required approval receipt is "<state>"` | Given | `archive_proof_steps.rs` | Build a completed declared visual change with required policy and approved receipt, run archive against a failing suite to create a pending candidate, then remove, reject, or stale the receipt according to state while keeping the candidate recoverable. |
| `a completed rebuild change "<id>" with a discarded outcome and fresh differing rebuild evidence` | Given | `screen_reference_promotion_steps.rs` | Build the existing rebuild fixture with `Rebuild outcome: discard`, recorded canonical bytes, and differing fresh evidence. |
| `an adopted rebuild change "<id>" with canonical screen references` | Given | `verify_rebuild_visuals_steps.rs` | Build the existing rebuild fixture with `Rebuild outcome: adopt`. |
| `the canonical screen reference "<path>" bytes are recorded` | Given | `verify_rebuild_visuals_steps.rs` | Record canonical bytes for the existing `is unchanged` assertion. |
| `the generated \`visual-diff.md\` embeds the before and after screenshots for "<canonical>"` / `embeds only the after screenshot for "<canonical>"` / `embeds only the before screenshot for "<canonical>"` | Then | `visual_diff_report_steps.rs`, `visual_diff_report_e2e_steps.rs` | Assert the exact relative Markdown embed links and absence of the other side where specified. |
| `the generated \`visual-diff.md\` embeds the before and after screenshots` | Then | `visual_approval_e2e_steps.rs` | Assert both relative embed links for both default web sizes. |

Single-scenario invocation:

```text
GIVN_FEATURES=givn/changes/visual-approval/specs \
  cargo test --locked --test features_runner -- --exact \
  'verify-change/visual-approval.feature::Consumer requests visual approval and receives a pending request'
```

## Strict Mode

The runner uses `tests/features_runner.rs` with cucumber-rs `.fail_on_skipped()` in both the normal and nextest paths. Undefined or pending steps fail the run. The not-implemented stub during RED is `unimplemented!("TODO")` in a step body; the step body is never `{}`, `pass`, or `return`. The E2E runner is `e2e/tests/e2e_runner.rs` with the same strict cucumber configuration and no product crate link. The setup task proves strictness once for both runners and removes the probes before the batch work.

## Local Runnability & Digital Twins

The product is a CLI with no server, database, queue, or external service. Local run command:

```sh
cargo run -- status
```

The verification commands are `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. No isolated network or container is required; no third-party dependency exists and therefore no digital twin. The `@e2e` package resolves the built `givn` binary through `GIVN_BIN`; the non-`@e2e` runner invokes the compiled binary in temporary project roots. The `tty` channel test uses util-linux `script` through the existing `run_command_in_terminal` helper.

## E2E Smoke Test Infrastructure

- **Interface type:** CLI across every capability; `@e2e` scenarios spawn the compiled `givn` binary in a temporary project root.
- **E2E runner command:** `./run-tests.sh --e2e` (runs the `e2e` package, selects `@e2e` scenarios). `verify.e2e_command` is already configured; `verify.command` is `./run-tests.sh --non-e2e` and excludes `@e2e`.
- **E2E step location:** one file per capability in `e2e/tests/steps/`, listed in the Step Definitions table; shared fixture builders in `e2e/tests/steps/visual_contract_support.rs`.
- **Local test infrastructure:** temporary project directories, fixture `givn/config.yaml` and `givn/commands.yaml`, fixture screen descriptions, canonical reference images, and evidence images generated by the scenario setup; no browser, server, or port is needed.
- **E2E framework choice and justification:** cucumber-rs in the standalone `e2e` package, because the real interface is the CLI binary and the package verifies that no product crate is linked. Existing `e2e/tests/harness/mod.rs` spawns the binary with `GIVN_BIN` and a temp working directory.
- **E2E strict-mode proof:** `.fail_on_skipped()` in `e2e/tests/e2e_runner.rs`; an undefined step fails the run. The setup task re-proves it with an undefined probe.

### Interaction Coverage Matrix

All inventory entries in the owning use-case documents are listed. New `@e2e` scenarios are the three `visual-approval` actions; the modified `visual-diff-report` scenario keeps its existing inventory row. Other entries are existing regular or e2e variants.

| Use case / capability inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `verify-change` / `visual-approval`: request visual approval for a visual change | Consumer requests visual approval and receives a pending request (added) | CLI | Run `givn visual request --change visual-change` in a declared web fixture; assert exit 0, request JSON fields, and `visual-diff.md` embeds. |
| `verify-change` / `visual-approval`: approve a pending visual approval request | Consumer approves a pending visual approval and receives a receipt (added) | CLI | Run `givn visual approve --change visual-change` against a pending request; assert exit 0 and receipt fields. |
| `verify-change` / `visual-approval`: reject a pending visual approval request | Consumer rejects a pending visual approval and receives a rejection receipt (added) | CLI | Run `givn visual reject --change visual-change --note ...`; assert exit 0 and rejected receipt fields. |
| `verify-change` / `visual-diff-report`: read the generated visual diff report for an affected screen state | Consumer reads the generated visual diff report for an affected screen state (modified) | CLI | Run `givn check review --change diff-change`; read `visual-diff.md` and assert status, paths, and relative embeds. |
| `verify-change` / `validate-artifact-ids`: check an unknown artifact | Consumer invokes givn check with an unknown artifact and gets a helpful error | CLI | Run `givn check <unknown>` and read stderr. |
| `verify-change` / `visual-review-gate`: run the review check on a visual change | A visual change with complete evidence passes review | CLI | Run `givn check review --change <id>` against a fixture with valid evidence and assert exit status and stderr. |
| `verify-change` / `visual-review-gate`: read the visual review guidance | Review guidance requires the visual verdict and persona lenses | CLI | Run `givn instructions review --change visual-ui-review` and read stdout. |
| `verify-change` / `spec-overlap-gates`: detect a duplicate title | A duplicate title across two permanent spec files is a hard error | CLI | Run `givn lint` in a fixture with duplicate titles and assert exit 3. |
| `verify-change` / `spec-overlap-gates`: inspect duplicate JSON | The json output reports duplicate-title findings machine-readably | CLI | Run `givn lint --json` and parse stdout. |
| `verify-change` / `resolve-change-directories`: run integrity in a change | Consumer runs the integrity check on a change inside givn/changes and the correct directory is detected | CLI | Run `givn check review --change <id>` inside `givn/changes/`. |
| `verify-change` / `resolve-change-directories`: reject placeholder commit evidence | Integrity check detects a placeholder COMMIT hash in tasks.md and fails | CLI | Run `givn check review --change <id>` with a placeholder and assert failure. |
| `verify-change` / `check-specification-health`: lint the specification corpus | All clean .feature files report a clean summary on stdout | CLI | Run `givn lint` and read stdout and stderr. |
| `verify-change` / `givn-workflow-enforcement`: run the change-scoped checks | Consumer runs check tasks and receives a change verification receipt | CLI | Run `givn check tasks --change <id>` and read the receipt. |
| `verify-change` / `givn-workflow-enforcement`: run the design check on an enforced change | Consumer runs check design on an enforced change and is blocked without a decision | CLI | Run `givn check design --change <id>` and read exit status and stderr. |
| `verify-change` / `givn-workflow-enforcement`: run the review check on an enforced rebuild | Consumer runs check review on an enforced rebuild and receives the evidence failure | CLI | Run `givn check review --change <id>` and read exit status and stderr. |
| `verify-change` / `givn-workflow-enforcement`: request bare-check guidance without execution | Consumer invokes bare check and receives explicit non-executing guidance | CLI | Run `givn check` and read stdout. |
| `verify-change` / `givn-workflow-enforcement`: write a runner result | The result helper writes four counts without a scope | CLI | Run `givn test-result` and read the result file. |
| `verify-change` / `givn-workflow-enforcement`: run the review check on a change with use-case schema errors | Consumer runs review and receives every use-case schema problem in one pass | CLI | Run `givn check review --change <id>` and read stderr. |
| `archive-change` / `archive-proof`: archive a completed change | Consumer archives a completed change and receives a proven archive | CLI | Run `givn archive --change <id>` and read stdout/stderr. |
| `archive-change` / `archive-proof`: repair a blocked archive | Consumer repairs a blocked archive and the rerun proves it | CLI | Repair the fixture and rerun `givn archive`. |
| `archive-change` / `archive-proof`: inspect an unproven archive candidate | Consumer inspects an unproven archive candidate | CLI | Run `givn status --change <id>` and read archive state. |
| `archive-change` / `archive-proof`: archive a change after documentation-only review edits | Consumer archives a change after documentation-only review edits and the proof is reused | CLI | Run `givn archive` after a doc-only edit and read the receipt. |
| `archive-change` / `grouped-merge-for-new-capabilities`: archive a new capability | Consumer archives a new capability and the merged spec lands in its declared use case | CLI | Run `givn archive` and read the permanent spec. |
| `archive-change` / `preserve-scenario-docstrings`: archive a modified scenario | Consumer archives a modified scenario and the permanent spec keeps the docstring | CLI | Run `givn archive` and read the permanent feature. |
| `archive-change` / `extract-coverage-gate`: archive with coverage | Consumer archives a change with coverage enabled and the coverage summary appears in README | CLI | Run `givn archive` and read README. |
| `archive-change` / `enforce-post-merge-e2e-gate`: archive an E2E delta | Consumer archives a delta that adds e2e scenarios and is blocked without a configured runner | CLI | Run `givn archive` without a configured e2e runner and read stderr. |
| `archive-change` / `require-merged-step-definitions`: archive a change whose delta step definitions are already in the permanent test tree | Consumer archives a change whose delta step definitions are already in the permanent test tree | CLI | Run `givn archive` and read exit status. |
| `archive-change` / `require-durable-retained-paths`: archive a change whose declared retained paths survive the move | Consumer archives a change whose declared retained paths survive the move | CLI | Run `givn archive` and read exit status. |
| `archive-change` / `screen-reference-promotion`: archive a visual change and promote the approved references | Consumer archives a visual change and the approved references are promoted | CLI | Run `givn archive --change visual-ready`; assert exit 0, canonical bytes equal evidence, archived evidence retained. |
| `rebuild-in-working-tree` / `clean-replaceable-source`: remove the replaceable source | Developer cleans the whole replaceable source from the working tree | CLI | Run `givn ise clean` and read the working tree and report. |
| `rebuild-in-working-tree` / `check-frozen-specification`: confirm that the Specification and the End-to-end tests stayed unchanged | Verifier confirms the Specification stayed frozen during the rebuild | CLI | Run `givn ise check --since HEAD~1` and read the report. |
| `rebuild-in-working-tree` / `check-frozen-specification`: report a sibling source change as outside a component's rebuild scope | A component check reports a sibling source change as outside scope | CLI | Run `givn ise check --since <base> src/component` and read the report. |
| `rebuild-in-working-tree` / `verify-rebuild-visuals`: rebuild a declared screen and re-record every canonical reference | Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared | CLI | Run `givn check review --change visual-rebuild`; assert exit 0 and `visual-diff.md` lists every canonical reference. |

## External Boundary Cases

| Boundary | Wrong identity | Malformed shape | Timeout / partial | Replay |
|---|---|---|---|---|
| `givn/config.yaml` `visual-approval` | unknown value such as `always` | list, object, empty scalar, null | read failure names the file and leaves bytes | repeated reads and refusals leave bytes unchanged |
| `givn/ise.yaml` visual approval key | `visual-approval` inside the strict Ise configuration | unknown key refusal | no partial entry set | repeated lint reports the same refusal |
| `config-lock.yaml` policy | lock for another change or missing field | malformed YAML or invalid policy value | interrupted `givn new` leaves no partial change directory | lock field is authoritative; missing field resolves `optional` |
| Approval request | change id mismatch, wrong digest version or algorithm | invalid JSON, missing request id/status/digest | temporary write followed by rename; absent request | repeated request overwrites the pending request; stale request refuses decision |
| Approval receipt | wrong change id, wrong request id, wrong channel, unsupported digest version | invalid JSON, missing decision/digest/timestamp | temporary write followed by rename; malformed receipt refuses | repeated decision overwrites the receipt; stale digest refuses |
| Digest inputs | missing `visual-diff.md` or `docs/design/design-system.md` | unreadable path names the file | no partial digest | deterministic sorted paths and lengths; changing a visual Markdown file or diff changes the digest |
| `visual-diff.md` report | canonical or evidence path missing from table | malformed table shape | not applicable | regenerated fresh on every review and request; deterministic order and links |
| Archive promotion and resume | removed path not canonical; rebuild outcome not adopt | orphan, missing evidence, unembedded target | interrupted promotion is repairable because the plan is deterministic and idempotent | resume rechecks the approval gate and re-applies the plan; discarded rebuild leaves canonical unchanged |
| Rebuild visual gate | adopted rebuild without required receipt | malformed or stale receipt | not applicable | repeated review/archive gives the same refusal until request and decision are refreshed |
| `givn visual` CLI | wrong subcommand or change id | unknown channel, missing `--change`, TTY channel without terminal | usage error exits 2; command refusals exit 1 | repeated request/approve/reject is idempotent for the same digest |
| Instructions | non-declared project or ISE ineffective | unavailable `user_interfaces.declared` or `addons.ise` condition | fail-closed conditional render | same project state yields the same guidance |

Sensitivity checks cover identity (change id, request id, digest version, channel), alternative coverage (`web`, `tui`, legacy, `none`, `cli`, backend-only, optional, absent, required), boundaries (0/1 scenarios, digest version 1 versus 2, missing files, empty notes), and precedence (change lock over project config, required gate over agent verdict, discarded rebuild exemption only under effective ISE).

## Risks and Limits

- **Agent-mediated approval is a trust boundary, not cryptographic proof.** An agent that ignores the served review instruction can invoke the default `agent-mediated` channel. Mitigation: instructions and skills require showing `visual-diff.md` and asking the human; the receipt records the channel and digest; the optional `tty` channel requires an interactive terminal. The limits state that no cryptographic unforgeability is claimed.
- **Version 1 digest excludes binary screenshots and `tokens.json`.** An in-place screenshot pixel change with unchanged visual Markdown does not invalidate the receipt, and a token-only edit does not either. Mitigation: the limitation is stated in the spec, instructions, reference docs, and this design; the versioned digest allows a later version to include binaries; removing screenshots or changing their paths still changes `visual-diff.md` and invalidates the receipt.
- **The visual diff embeds must remain valid as the report moves.** The relative canonical link assumes the report stays at `givn/changes/<id>/visual-diff.md` or `givn/archive/<id>/visual-diff.md`. Mitigation: both locations have the same depth and the renderer owns the fixed `../../../` prefix; tests assert both review and archive paths.
- **Archive resume can observe partly promoted rebuild references.** On an interrupted adopted rebuild archive, canonical references may already equal the fresh rebuild evidence. Mitigation: the receipt digest excludes binaries, the resume plan is idempotent, and the resume gate treats matching evidence as no difference.
- **A discard rebuild can leave an archived change without promotion.** The change remains evidence and review record; canonical references stay unchanged. Mitigation: the design and specs state that only adopted rebuilds promote, and the discard path is tested.
- **Legacy and non-UI projects remain on their paths.** No approval gate applies to legacy, `none`, or `cli` changes, and `Visual change: none` needs no receipt. Mitigation: explicit gate dispatch and scenarios cover each exemption.
- **ISE rebuild approval guidance is conditional.** A project without effective `ise` must not receive ISE-only rebuild approval text. Mitigation: guidance sits inside `{{#if addons.ise}}`; tests cover both effective states.

## Open Technical Questions

None. The binding user decisions settle the policy key and default, the harness-neutral request and receipt mechanism, the digest scope and limitation, the rebuild promotion correction, and the gate scope. The remaining choices follow from the existing configuration, lock, visual gate, archive, and instruction architecture.
