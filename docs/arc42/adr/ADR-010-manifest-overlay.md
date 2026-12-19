---
status: accepted
date: 2026-06-19
decision-makers:
  - givn maintainers
consulted:
  - manifest design record
informed:
  - contributors and users
---

# Customize the manifest through an overlay

## Qualification

ADR-QUALIFICATION: PASS

### Qualification verdict

qualification: QUALIFIED
alternatives: PASS
architectural_impact: PASS
durable_consequence: PASS
lower_level_artifact: PASS
existing_adr_check: PASS
must_be_shared: SUPPORTING
routing: NEW_ADR
canonical_artifact: null
target_adr: null
replacement_adr: null

- [x] **Hard to reverse** - project overlays and upgrade behavior depend on merge precedence and artifact identity.
- [x] **Shapes quality attributes** - overlays provide customization without forking and preserve upgradeability.
- [x] **Structural** - the overlay patches the artifact dependency graph and archive gate.
- [x] **Must be shared** - project authors and commands must interpret the same effective manifest.

## Context and Problem Statement

Projects need to add, remove, or alter lifecycle artifacts while still receiving improvements to the embedded default graph. A fully replaced manifest would make every project responsible for future graph changes.

## Decision Drivers

- retain embedded defaults
- support add/modify/remove operations
- validate dependency and archive graphs
- keep project customization local

## Considered Options

- Eject and fully replace the manifest.
- Apply an overlay/patch to the embedded manifest.
- Hardcode a fixed lifecycle and expose only shell hooks.

## Decision Outcome

Chosen option: **Overlay/patch the embedded manifest**. Existing artifact ids are deep-merged field by field; new ids are appended; `remove: true` removes an artifact; the `apply` block replaces its effective block.

**Current amendment (prepare-0-9-10).** The generic overlay is the policy and
artifact-graph authority in `givn/config.yaml`. Executable settings are not a
second generic overlay: `givn/commands.yaml` is parsed through a dedicated
schema limited to `verify`, `coverage`, and `run`, and its block defaults are
resolved there. A policy key in the commands file and an executable key in the
policy file are refused by name before any use. Both files remain
project-owned; the split gives each kind of setting one authority.

**Current amendment (add-ise-addon-and-specification).** A third authority is
added for the declared Specification: `givn/specification.yaml` held six
categories (`behavior`, `definitions`, `assets`, `contracts`, `limits`, and
`e2e`) as path globs and one `source:` list of replaceable roots.
`definitions` owns the domain vocabulary and structural model; `assets` owns
templates and static rebuild inputs. The earlier `structure` category is
retired without an alias, so a config that declares it is refused by name and
the refusal names `definitions` and `assets`. It is not an overlay and adds no
manifest key. It is parsed by one strict read-only loader (unknown or missing
keys are refused by name), and only the one-time `ise` scaffold writes it: when
the addon becomes effective and the file is absent, and on a managed upgrade
when the addon is already effective and the file is absent, where the written
file joins the staged allowlist. An existing declaration is never written or
staged. The file is read only while `ise` is effective, so a project without
the addon never reads it. The alternatives were a `specification:` block in
`givn/config.yaml` (rejected: the lenient overlay top level hides a misspelled
block) and convention (rejected: convention cannot express the `source:`
partition).

**Current amendment (simplify-ise-boundary).** The Ise configuration is now
`givn/ise.yaml` and holds exactly three keys: `keep:` merges the six former
categories, `e2e:` names the separately compared End-to-end package, and
`source:` names the replaceable roots.

**Current amendment (configure-ise-rebuild-guidance).** The Ise configuration
takes one optional fourth top-level key: `guidance:` holds `scope` (`component`
by default, or `system`), `access` (`working-tree` by default), `outcome`
(`adopt` by default), and `fresh_subagent` (`false` by default). An absent
section, an absent key, and a `null` section resolve to those defaults. The
strict loader refuses `clean-room`, `discard`, an unknown `scope` value, an
unknown nested key, and a non-boolean `fresh_subagent` by name with the
supported values, and leaves the file bytes unchanged. The values are advisory
input to the `Ise rebuild decision`: `givn instructions` appends them to the
served `design`, `ise`, and `steps` instructions, and no gate reads them in the
original advisory scope; the `ise-default-rebuild-enforcement` amendment below
enforces `default_rebuild`. The no-write rule is narrowed by exactly one managed write: while `ise` is
effective and the file lacks a top-level `guidance:` key, `givn upgrade`
appends the default block and its comments once, preserves every existing
`keep:`, `e2e:`, and `source:` byte, and stages the path in the managed
revision. A file that already declares `guidance:`, a document whose first
meaningful line starts a top-level flow mapping, and a document the strict scan
refuses stay byte-for-byte, are reported as project-owned, and are staged by
neither path. Alternatives were a nested `addons.ise.guidance` block in
`givn/config.yaml` (rejected: it splits Ise configuration across two
authorities and turns the flat boolean `addons:` map into mixed types) and
never touching an existing file (rejected: existing projects would never see
the documented defaults or their comments).

**Current amendment (add-default-rebuild-setting).** The `guidance:` mapping
gains a fifth key: `default_rebuild` is a boolean, `false` by default, where
`false` states that a new change rebuilds only when it explicitly records a
rebuild decision and `true` states that a new change is expected to rebuild.
The strict loader refuses a non-boolean value by name with the supported
values, and the value stays advisory until the `ise-default-rebuild-enforcement`
amendment below; no gate reads it in the original scope. The backfill gains one
nested shape beside the whole-block append: when a block-style `guidance:` block
lacks `default_rebuild`, `givn upgrade` inserts the comment line and
`  default_rebuild: false` after the last recognized indented guidance key,
preserves every other byte, and stages the path. A block-style block that
already declares the key or has no locatable indented key line, a flow-style
block, and an unparsable document stay byte-for-byte and are reported
project-owned. Alternatives were
`trigger: explicit | always` or `rebuild: explicit | always` (rejected: a fourth
noun that overlaps the three axes or collides with the axis names) and leaving
an existing block untouched until the project edits it (rejected: the project
would never see the key in its file even though the effective value is already
`false`).

**Current amendment (ise-fresh-subagent-default).** `fresh_subagent` is the
default rebuild context, not a permission. `false` rebuilds in the current
context, `true` starts a fresh subagent with no prior implementation context,
and an explicit human request overrides either default in either direction.
The override never edits `givn/ise.yaml`; a change that edits the field to
record a one-off request is a design-review finding. Every rebuilding change
records one `Rebuild execution` value of `fresh context` or `same context`,
following the default unless the human requests otherwise, with the reason when
a requested fresh context cannot start. The value stays inside the existing
`Ise rebuild decision` entry, is not an axis, and no gate reads it in the
original scope; the `ise-default-rebuild-enforcement` amendment below reads the
fresh-context claim when `default_rebuild: true` is active. The served
`design`, `ise`, and `steps` guidance states the resolved default, the override
rule, and the handover for both boolean values. Alternatives were using only
fresh-context vocabulary and leaving the human request path implicit (rejected:
the implicit path produced a configuration edit in a real rebuild) and making
the setting a hard requirement (rejected: it contradicts the operator's
request override).

**Current amendment (ise-default-rebuild-enforcement).** When the project has
`ise` enabled, the change lock does not record `ise:false`, and
`default_rebuild` is true, the value is no longer advisory for the new
function. (fix-ise-disabled-isolation) A project-wide off dominates the lock for every
Ise function; a recorded `ise: true` cannot revive them. The
`design`, `design-review`, `tasks`, `implement`, and `review` guidance carry a
short enforced section, and `givn check design`, `givn check tasks`,
`givn check review`, and `givn archive` require a recorded `Rebuild decision`
and its evidence. The three-axis `Ise rebuild decision` remains the separate
rebuilding record. A rebuild names `Rebuild targets` under `source:` and
outside `keep:`/`e2e:` plus `Rebuild execution`; a skip names a non-empty
`Rebuild skip reason` and a matching `Rebuild skip confirmed` in design-review
and review. `givn check review` and `givn archive` select the latest Givn-source targeted
`ise clean` step entry with a matching removed path for every declared target
and require a later `ise check --since` step entry against its base; the command
entry alone is not enough and the commands themselves are unchanged. The
targeted entries and token respect the existing recording mode. With the project
off or the change lock `ise:false` the new code reads no Ise file; with the
guards passed and `default_rebuild` false, absent, missing, or invalid, the new
enforcement gate stays inactive. While the project is on, the change lock remains the per-change authority. Alternatives were a
separate lockfile or manifest for rebuild evidence (rejected: it duplicates the
development record and adds a second authority) and no skip exception
(rejected: a bootstrap change would have to rebuild the enforcer before the
gate exists).

**Current amendment (visual-interface-contract).** `givn/config.yaml` gains one top-level policy key, `user-interfaces`, accepting a scalar or list of `web`, `tui`, `cli`, and `none`. The bare `interfaces` key and every empty, unknown, duplicate, or mixed-`none` declaration are refused by name without rewriting the file. The declaration is frozen as `user-interfaces` in `config-lock.yaml` when a change starts; a lock without the key follows the current declaration, and an absent project key kept the legacy visual path with an advisory (superseded by the migrate-visual-contract amendment below). A declared `web` or `tui` project carries the durable `docs/design/` contract (`tokens.json`, `design-system.md`, `screens/<screen>.md`, canonical screen references, with no manifest or handbook), a fail-closed Visual Design Contract, explicit visual reference steps, generated `visual-diff.md`, archive promotion and removal, and rebuild visual verification; canonical references stay frozen on a rebuild. The existing legacy evidence layout and gates stayed unchanged at that point (superseded by the migrate-visual-contract amendment below: Givn 1.1.0 rejects the undeclared legacy path and prepares a normal visual migration change). Alternatives were `run.interfaces` in `givn/commands.yaml` (rejected: product policy belongs in the policy authority), deriving interfaces from `run.product_type` (rejected: cannot represent hybrids or `tui` versus `cli`), and the bare `interfaces` key (rejected: the binding name is `user-interfaces`).

**Current amendment (visual-approval).** `givn/config.yaml` gains the top-level scalar policy key `visual-approval` with values `required` and `optional`; an absent key resolves `optional`, an invalid value is refused by name without rewriting the file, and `givn/ise.yaml` never carries the key. The resolved policy is frozen as `visual-approval` in `config-lock.yaml` when a change starts (a lock without the field resolves `optional`), so a mid-change edit applies to later changes only. When `required`, `givn check review` and `givn archive` (fresh and resume) require an approved `Visual approval receipt` matching the version 1 SHA-256 digest over deterministic `visual-diff.md`, `docs/design/design-system.md`, and `docs/design/screens/**/*.md`; screenshot binaries, `tokens.json`, source, tests, `review.md`, `design.md`, verification files, and commit hashes are excluded, and the in-place pixel limitation is stated. The approval flow is harness-neutral and agent-mediated through `givn visual request|approve|reject`; the policy and generic mechanism are core visual contract while ISE rebuild approval rules and guidance require effective `ise`. During a rebuild comparison canonical Screen references remain frozen; after a successful archive of an adopted rebuild, approved rebuild evidence is promoted to the new canonical references, while a discarded rebuild leaves them unchanged.

**Current amendment (migrate-visual-contract).** Givn 1.1.0 makes the declared `user-interfaces` path mandatory. An undeclared project is refused by every visual gate with one shared missing-declaration message; `givn status` stays readable and reports the rejection and any pending prepared change, and historical archives stay readable and untouched. The legacy visual contract parser, review gate, evidence layout acceptance, and guidance branches are removed; declared projects still refuse legacy contract fields. On the migration-free managed upgrade path, a configuration version below `1.1.0` prepares one normal visual migration change (`migrate-visual-contract-1-1-0`, `visual-migration.yaml`, honest proposal, `config-lock.yaml`) in a separate commit with a strong hint; release pending `migration.yaml` detection and catalog routes keep precedence, existing changes are preserved byte-for-byte, and preparation creates no `docs/design/` content. Migration is a normal visual change with no baseline import or migration-only evidence acceptance; `none` and `cli` migrations need no screen references. Alternatives were keeping legacy acceptance in 1.1.0 (rejected: two accepted layouts), importing old screenshots (rejected: unverified canonical truth and a bypassed reference-step/diff path), and upgrade scaffolding design content (rejected: invents project design values).

**Current amendment (png-only-screen-references).** Canonical Screen references are PNG images only, named `docs/design/screens/<screen>/<screen-capture-size>--<state>.png` for every declared interface; SVG screen reference paths and SVG content are refused, the format-selection type and SVG image parser are removed, and review and rebuild validate PNG headers and dimensions. Served design, steps, specs, and review guidance and ejected templates prescribe `.png` and never offer a format placeholder or SVG option. Existing PNG references are unchanged; a project holding SVG screen references must re-record them as PNG through the normal visual change flow, while historical archived changes stay readable and untouched. Alternatives were keeping PNG for web and SVG for TUI (rejected: two formats, ambiguous guidance, and unwanted SVG for terminal projects) and keeping SVG as an optional accepted format (rejected: the contract must prescribe PNG only).


**Current amendment (tui-cell-pixel-sizes).** For a declared `tui` interface, each `screen_capture_sizes` entry pairs a terminal cell grid (`cells`) with its PNG pixel size (`pixels`), for example `{"cells":"80x24","pixels":"800x480"}`; `web` entries remain viewport pixel strings. Canonical TUI reference paths keep the cell grid (`80x24--state.png`), and review and rebuild validate PNG IHDR dimensions against the declared `pixels` instead of comparing cells with pixels. The required TUI defaults `80x24` and `120x40` match cell grids; the required web defaults `360x780` and `1920x1080` match viewport pixels. A project holding old TUI string entries or cell-count PNG screenshots is refused until it updates tokens and captures real pixel dimensions; served guidance and templates describe cells and pixels. Alternatives were treating TUI cell counts as pixel dimensions (rejected: refuses real terminal screenshots and forces artificial PNGs) and renaming canonical TUI paths to pixel dimensions (rejected: path keys remain the terminal grid and resolve pixels from tokens).
### Consequences

- The effective graph is the embedded manifest plus `givn/config.yaml`; `givn/commands.yaml` supplies only the executable `verify`, `coverage`, and `run` values through its dedicated schema.
- Graph validation rejects dangling dependencies and cycles.
- A project can intentionally change lifecycle order and archive requirements, so the effective manifest must be inspected when debugging state.
- An existing Ise configuration is written only by the two backfill shapes: the whole default block when its top-level `guidance:` key is missing, and the `default_rebuild` line when a block-style `guidance:` block lacks it; every other byte of that project-owned file stays unchanged and unstaged.
- `givn/config.yaml` owns the `user-interfaces` and `visual-approval` policy keys; `config-lock.yaml` records both frozen values. An undeclared project is refused by every visual gate in Givn 1.1.0; status reports the rejection and historical archives stay readable. Canonical Screen references are PNG images only; SVG references are refused and guidance prescribes `.png`. TUI tokens pair cell grids with PNG pixel sizes, canonical paths keep the cell grid, and review and rebuild validate the declared pixels.

### Confirmation

Overlay tests cover add, deep merge, remove, optional artifacts, cycle rejection, dangling references, and addon expansion. The Ise-configuration and managed-upgrade scenarios cover default resolution, each refusal message, the append path, the nested-insertion path, the byte-for-byte path, and the repeated-upgrade path.

## Pros and Cons of the Options

### Overlay/patch

- Good, because projects inherit new embedded defaults while retaining overrides.
- Bad, because precedence and partial merge rules must be explicit.

### Fully replaced manifest

- Good, because the effective graph is obvious in one file.
- Bad, because upgrades cannot improve the graph without manual migration.

### Fixed lifecycle with hooks

- Good, because validation is simpler.
- Bad, because projects must fork or cannot express legitimate workflow variants.

## More Information

See [chapter 8.2](../08-crosscutting-concepts.md#82-manifest-and-overlaypatch) and [ADR-024](ADR-024-configurable-artifact-graph.md).
