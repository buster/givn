# 7. Deployment View

## 7.1 Product Artifact

The product is a native executable named `givn` with embedded manifests,
templates, instructions, and skill assets; the build is one feature-free binary
with no Cargo features and no model dependency.

```sh
cargo install --path . --locked
```

The release workflow publishes the crate and creates the GitHub release; a shell installer, Homebrew formula, and prebuilt binaries remain unwired.

## 7.2 Target Environments

- Linux, macOS, and Windows are intended; static musl linking and the release matrix are unproven.
- A project needs `git` or `fossil` on `PATH`; a root marker without its executable is refused before mutation.
- Acceptance needs both; the browser level adds Node.js and Chromium (`./setup-e2e-browser.sh`), the Maki level the pinned 0.8.0 binary (`./setup-e2e-harness.sh`); no scenario needs a server, a port, or a database.

## 7.3 Project Footprint

`givn init` and later syncs write these paths:

```text
givn/
├── config.yaml
├── commands.yaml
├── ise.yaml
├── specs/
├── changes/
├── archive/
└── history/        ignored: events.jsonl, reports/, pending/
```

| Path | Owner | Writer | Tracked/Ignored | Target |
|---|---|---|---|---|
| `givn/config.yaml`, `givn/commands.yaml` | Project | `init`, `upgrade`; `user-interfaces` is written by `init` or edited by the project; `visual-approval` is edited by the project and frozen by `givn new`; `clean-trunk` defaults on in 1.2.0 and is toggled with `givn addons`; `upgrade` writes the current package version | Tracked | none |
| `givn/ise.yaml` | Project | `init`, addon enable, `upgrade` backfill | Tracked | none |
| `givn/specs/`, `givn/changes/`, `givn/archive/` | Project | Lifecycle commands | Tracked | none |
| `givn/history/` | Givn | Recorder, `history`, `timeline` | Ignored | none |
| `docs/arc42/`, `docs/glossary.md`, `docs/domain-model.md` | Project | `init` scaffold | Tracked | none |
| `docs/design/tokens.json`, `docs/design/design-system.md`, `docs/design/screens/` | Project | Change authoring and `givn archive` promotion/removal; `init` never scaffolds them | Tracked | none |
| `givn/changes/<id>/verification/visual-approval-request.json`, `visual-approval-receipt.json` | Change | `givn visual request\|approve\|reject`; move with the change archive as evidence | Tracked when committed | none |
| `givn/changes/<id>/visual-migration.yaml`, `proposal.md`, `config-lock.yaml` | Change | `givn upgrade` writes the prepared visual migration change; the normal change lifecycle completes it | Tracked | none |
| `.githooks/commit-msg` | Givn, shared | `init`, `skills sync` | Tracked | Git |
| `.git/info/exclude` record block / `.gitignore` managed block | Local / Givn block | Recorder, `init`, `skills sync`, `upgrade` | Untracked / Tracked | Git |
| `.fossil-settings/ignore-glob` entry | Givn managed | `init`, `skills sync`, `upgrade` | Tracked | Fossil |
| `<target>/skills/<name>/SKILL.md` | Givn | `skills sync` | Selected | all targets |
| `.opencode/plugins/givn-attribution.js`, `givn-timeline.js` | Givn | `skills sync` | Selected | opencode |
| `.claude/hooks/givn-attribution.sh`, `givn-timeline.sh`, `settings.json` (`rules: versioned`) or `settings.local.json` (`rules: local-only`) registration | Givn | `skills sync` | Selected | claude |
| `.omp/hooks/pre/givn-attribution.js`, `givn-timeline.js` | Givn | `skills sync` | Selected | omp |
| `.maki/lua/givn-attribution.lua`, `givn-timeline.lua`, `plugin.toml` grants, `init.lua` fences | Givn | `skills sync` | Selected | maki |
| `AGENTS.md` project and policy blocks | Givn block | `init`, `skills sync` | Tracked | all |

Givn merges the Claude Code hook registrations into `.claude/settings.json`
when the project sets `rules: versioned` and into `.claude/settings.local.json`
when it uses `rules: local-only` (the default); the other settings file is
neither created nor modified.

No target receives generated command files. The `agents` target is a skills
mirror with no reporter. Maki loads only `init.lua`, so `lua/` modules stay
inert until the fence loads them. The record, full content, reports, pending
state, and the `e2e/` package stay outside any installed project or under the
ignored `givn/history/` root. The local Git dispatcher is recreated by `init` or
`skills sync`; a clone does not activate a checked-in hook.

## 7.4 Distribution Pipeline

```mermaid
flowchart LR
    dispatch[Dispatch: version or tag] --> version[Prepare version bump]
    version --> section[Generate release section]
    section --> gates[Run repository gates]
    gates --> tag[Record revision and annotated tag]
    tag --> publish[Publish crate with Trusted Publishing]
    publish --> release[Create GitHub release]
```

The workflow is `.github/workflows/release.yml`. A dispatch naming a version
prepares the bump and section; one naming an existing tag revalidates it and
publishes a missing release. `scripts/release-guard.sh base` refuses a package
version with no matching tag, and the section check refuses a release section
with no user-visible group. `cliff.toml` selects breaking changes, features, bug
fixes, performance changes, and reverts. Release binaries, installers, Homebrew,
and an exact target matrix remain unwired.

## 7.5 Upgrade

After a binary upgrade, `givn upgrade` refreshes the managed scaffold and
guidance. The 1.1.0 baseline ships an empty catalog, so a current-format project
gets one allowlist-only revision when files changed and no release migration
plan; retired configuration is refused with a manual-transition message
([migrations](../migrations/README.md)). A future route adds a second revision
with the aggregate plan. On the migration-free path, a configuration version
below `1.1.0` also prepares the normal visual migration change
`migrate-visual-contract-1-1-0` with `visual-migration.yaml`, an honest
proposal, and the strong action-required hint; repeated upgrades preserve it.
Project overrides, durable Arc42 chapters, project-authored visual files, and
user-owned `AGENTS.md` content outside givn blocks stay project-owned.

The command requires a version-controlled project and a clean checkout. It
reports the checkpoint, writes, published revisions, restoration, remaining
state, and pending work. It performs no reset or history rewrite; recovery is
manual or fix-forward.

*[Architecture documentation index](README.md)*
