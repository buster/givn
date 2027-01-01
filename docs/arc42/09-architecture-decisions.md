# 9. Architecture Decisions

Chapter 9 is a one-file-per-decision ADR register. The active register, status
rules, qualification gate, evidence, relationship map, and ID history live in
[`adr/README.md`](adr/README.md).

Superseded and deprecated records move to the ADR archive; this checkout keeps
no archived ADR files, and retired identifiers are not reused. `ADR-050` and
`ADR-051` are reserved and
unassigned. Individual ADRs preserve decision rationale and links. Current architecture facts remain in the relevant Arc42 chapters or implementation; the register is not a second copy of those facts.

## Current Amendments

An amendment changes an existing record's scope while preserving its rationale
and identity. It does not create a parallel decision.

| Record | Current amendment |
|---|---|
| [ADR-010](adr/ADR-010-manifest-overlay.md) | `givn/config.yaml` owns policy and graph, `givn/commands.yaml` owns `verify`/`coverage`/`run` settings, and `givn/ise.yaml` owns the declared Specification. The top-level `user-interfaces` key in `givn/config.yaml` declares `web`, `tui`, `cli`, or `none` (scalar or list); the bare `interfaces` key and invalid values are refused by name without rewriting the file, and the declaration is frozen as `user-interfaces` in `config-lock.yaml`. A declared `web`/`tui` project carries the durable `docs/design/` contract, Visual Design Contract, reference steps, diff report, promotion, and rebuild visual verification; Givn 1.1.0 rejects the undeclared legacy path with one shared missing-declaration refusal and keeps historical archives readable. On the migration-free managed upgrade path, a configuration version below `1.1.0` prepares a normal visual migration change (`migrate-visual-contract-1-1-0`, `visual-migration.yaml`) with an honest proposal and strong hint, preserving existing changes and release migration precedence; preparation creates no design content. The top-level `visual-approval` policy (`required`/`optional`, absent `optional`) is frozen as `visual-approval` in `config-lock.yaml` and gates review and archive on a harness-neutral digest-bound approval receipt when required; adopted rebuild evidence is promoted on archive while comparison stays frozen. Canonical Screen references are PNG images only and SVG references are refused; served guidance and templates prescribe `.png`. TUI screen capture sizes pair cell grids with PNG pixel sizes; review and rebuild validate pixels against the declaration while paths keep the cell key. Managed writes are limited to the one-time `ise` scaffold, the one-time default-`guidance:` backfill, and the prepared visual migration change in `givn upgrade`. A key in the wrong file is refused. With the project on, the change lock not `ise:false`, and `guidance.default_rebuild: true`, the value is enforced by the rebuild-decision gate. A project-wide off dominates the lock for every Ise function, so a recorded `ise: true` cannot revive them. |
| [ADR-013](adr/ADR-013-agent-integration.md) | The invocation surface is skills-only. `.opencode`, `.agents`, `.claude`, `.omp`, and `.maki` receive `<target>/skills/<name>/SKILL.md`; no target receives generated command files. Maki receives the development reporter and commit attribution through merged user-owned configuration. The Claude Code hook registrations merge into `.claude/settings.json` under `rules: versioned` and into `.claude/settings.local.json` under `rules: local-only`; only the policy-selected file is created or modified. |
| [ADR-023](adr/ADR-023-versioned-config-upgrade.md) | The managed upgrade runs on Git and Fossil through the SCM interface, captures a checkpoint, stages only the calculated allowlist, and reports partial state. The 1.0 baseline ships an empty catalog; retired 0.x keys require manual repair. Givn 1.1.0 prepares one normal visual migration change (`migrate-visual-contract-1-1-0`, `visual-migration.yaml`) on the migration-free path when the configuration version is below 1.1.0, keeps pending release `migration.yaml` detection and catalog routes authoritative, preserves existing changes byte-for-byte, and prints a strong action-required hint; preparation creates no `docs/design/` content. Dispatch enforces `givn_config_version` as a command-entry compatibility boundary: older or unreadable markers allow only `givn upgrade`, newer configurations refuse every command, matching versions proceed, and global commands are exempt. |
| [ADR-028](adr/ADR-028-hooks-and-mandatory-checks.md) | Mandatory review checks stay non-deactivatable: integrity (including the declared visual contract gate, the required visual approval receipt gate, and the shared legacy-path refusal), the run declaration, change-scoped lint, overlap/retirement/routing, the verification receipt, and scenario commits. The outline addon is advisory; no `OUTLINE` or `READABILITY` verdict is required. The enforced rebuild-decision member is added to `check design`, `check tasks`, `check review`, and `archive` when `ise` is effective and `default_rebuild` is true. |
| [ADR-070](adr/ADR-070-forward-only-archive-proof.md) | A verification receipt binds a stable execution witness: revision, selected features, command, tested content, and test level. A no-behavior-change declaration reports applicability instead of a fabricated green result. Archive evidence is reused per test level only while inputs and results match. An adopted rebuild also retains the component corpus. |
| [ADR-072](adr/ADR-072-witness-bounded-publication.md) | Witness-bounded publication is unchanged. `givn commit` additionally uses explicit selected paths on both backends; archive publication remains the archive's own boundary. |
| [ADR-081](adr/ADR-081-worktree-first-ise-rebuild.md) | The `ise` addon rebuilds replaceable source in the working tree. `givn ise clean` deletes tracked files under `source:` that no `keep:` or `e2e:` entry covers, and `givn ise check --since <revision>` confirms the Specification and end-to-end tests stayed unchanged. The external rebuild directory and its verification keys are retired. |
| [ADR-083](adr/ADR-083-knowledge-vault-contract.md) | The knowledge vault is the sole Kokomo discovery-state source behind `addons.kokomo`: the CLI derives steps 3 through 8 via `kokomo::flow`, planning fields (`Process.backbone_order`, `Process.backbone_role`, `Story.order`, `Story.depends_on`, `Decision.affects`) join the vault schema, four knowledge-mode hard gates guard the state directory, `givn new`, `Change.implements`, deprecated targets, and per-milestone Story order, and `kokomo/state/` is removed and rejected. The addon's behavior sits behind one `src/kokomo/` facade; the command surface is `givn kokomo check\|status`, absent from the command tree while the addon is disabled, the instruction id is `kokomo`, the installed skill is `givn-kokomo`, and `addons.knowledge` is refused as a retired key with `kokomo` as its manual replacement. |
| [ADR-084](adr/ADR-084-vaultdb-core-knowledge-graph.md) | `givn coverage --knowledge <ID>` resolves vault records through `vaultdb-core`: the link graph is built over relation-only record projections, each traversed hop is verified against the typed relation fields the schema marks `coverage_trace: true`, and a body wikilink adds no acceptance criterion to a trace. The `--knowledge` flag keeps its name; its addon gate reads `addons.kokomo` and refuses with `kokomo addon is disabled`. |

## Historical Amendments

ADR-028 was amended by `run-command`, `visual-ui-review`,
`web-ui-verification-hardening`, and `persona-identity-reuse`. ADR-013 was
amended by `require-agent-target`, `keep-agent-prompt-open`, `add-omp-agent-target`,
and `development-timeline`. ADR-070 was amended by `review-friction-hardening`,
and ADR-071 by `maintain-project`. ADR-083 and ADR-084 were amended by
`rename-knowledge-addon-to-kokomo`. The individual ADR files and the register
carry the detail.

The earlier conditional outline review member and its `add-readability-*`
amendments are historical rationale only. They do not describe the current
gate.

*[Architecture documentation index](README.md)*
