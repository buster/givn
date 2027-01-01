# 10. Quality Requirements

Scenarios describe quality boundaries of the current checkout. They are
acceptance targets, not a claim that every open change has passed them.

## 10.1 Quality Tree

```mermaid
graph TD
    Q[givn quality]
    Q --> CFG[Configurability]
    CFG --> CASCADE[Per-facet cascade]
    CFG --> OVERLAY[Manifest overlay and commands schema]
    Q --> INST[Installability]
    INST --> BIN[One feature-free binary, embedded defaults]
    Q --> UP[Upgradeability]
    UP --> SCAFFOLD[Managed scaffold preserves overrides]
    UP --> ALLOW[Allowlist-only revision, clean-tree preflight]
    Q --> EVID[Reliable evidence]
    EVID --> MERGE[All-or-nothing delta merge]
    EVID --> RECEIPT[Fresh receipt on stable inputs]
    EVID --> FORWARD[Forward-only archive, resumable candidate]
    EVID --> HONEST[Unavailable is not zero]
    Q --> CONTRACT[Contract clarity]
    CONTRACT --> PROJECTION[Projected interaction inventory]
    CONTRACT --> ADR[Selective ADR register]
    CONTRACT --> CHECKS[Binary-owned mandatory checks]
```

## 10.2 Quality Scenarios

| ID | Goal | Scenario | Expected response | Verification |
|---|---|---|---|---|
| QC-1 | Configurability | A project ejects one design template. | The ejected template is used; the instruction still resolves from embedded or separately overridden content. | `givn instructions design --json` |
| QC-2 | Configurability | An overlay adds or removes an artifact. | The effective graph changes only after validation; cycles and dangling references fail by name. | `givn status`, `givn lint` |
| QC-3 | Installability | A maintainer installs with the standard command. | One feature-free binary, no npm, root, or language runtime. | `cargo install --path . --locked` |
| QC-4 | Upgradeability | A project upgrades with uncommented overrides. | Managed scaffold content refreshes; user-owned values survive byte for byte. | `givn upgrade`, then `git diff` |
| QC-5 | Upgradeability | A project has uncommitted work. | Upgrade fails before writing and the worktree is unchanged. | `givn upgrade` exits 1 |
| QC-6 | Reliable evidence | Archive receives a modified scenario with no permanent title match. | Merge aborts before writing the permanent file. | `./run-tests.sh --non-e2e` |
| QC-7 | Reliable evidence | The merged candidate fails a test level. | Candidate and pending receipt remain; the permanent tree is not rolled back. | `givn status --change <id>` |
| QC-8 | Reliable evidence | A runner writes no result, declares failures or skips, or reports non-reconciling counts. | Proof blocks fail-closed and the candidate stays unproven. | `givn check tasks --change <id>` |
| QC-9 | Reliable evidence | Archive is interrupted before or after the change leaves its active location. | A rerun finishes without deleting either directory; conflicting copies are refused. | `givn archive --change <id>` |
| QC-10 | Contract clarity | An accepted delta would leave an unlisted `@e2e` scenario, a missing interaction, or an undeclared feature. | Review and lint block with a finding naming use case, capability, and scenario; archive refuses before mutation. | `givn check review --change <id>` |
| QC-11 | Contract clarity | A checked scenario has a duplicate, unreachable, or unlabelled shared revision. | Check tasks and review report every finding at once; a valid batch revision passes. | `givn check tasks --change <id>` |
| QC-12 | Contract clarity | A built-in hook is marked `allow_failure: true`. | The mandatory check stays required; only custom shell hooks may fail. | `givn check review --change <id>` |
| QC-13 | Reliable evidence | The outline report runs twice over the same tree and toolchain. | Human text and JSON are byte-identical: sorted traversal, project-relative paths, no timestamp or absolute path. | `givn outline report --json`, twice, then `cmp` |
| QC-14 | Reliable evidence | Cohesion or complexity is unavailable for a unit. | Text says `unavailable`, JSON says `null`, LCC is omitted rather than copied from TCC. | `givn outline report --json` |
| QC-15 | Contract clarity | A rebuild edits or deletes a frozen Specification or `e2e:` path. | `givn ise check --since` names each changed, missing, or added path and exits non-zero. | `givn ise check --since <revision>` |
| QC-16 | Contract clarity | An `ise`-effective change with `guidance.default_rebuild: true` lacks a `Rebuild decision`, valid rebuild targets, the latest clean evidence with a matching removed path for every declared target and its later check, or the reviewed confirmation for a skip. With `ise` off or an inactive setting, no new check or surface appears. | `givn check design`, `givn check tasks`, `givn check review`, and `givn archive` name the missing decision, target, or evidence and exit non-zero; a rebuild needs clean/check evidence, a skip needs the matching design-review and review confirmations. | `givn check design --change <id>`, `givn check review --change <id>`, `givn archive --change <id>` |
| QC-17 | Contract clarity | A declared `web`/`tui` project or change omits the durable `docs/design/` structure, `Visual Design Contract`, affected-state reference steps, valid image evidence, or a `Rebuild finding` on a rebuild difference; an undeclared project exercises the rejected legacy path. | The declaration reader, `givn lint`, `givn check design`, `givn check review`, and `givn archive` name the missing file, screen, state, size, or finding and exit non-zero; an undeclared project is refused with the shared missing-declaration message. | `givn lint`, `givn check design --change <id>`, `givn check review --change <id>`, `givn archive --change <id>` |
| QC-18 | Contract clarity | A declared visual change or adopted ISE rebuild has a frozen `visual-approval: required` policy and lacks an approved receipt, or has a rejected, stale, malformed, or unsupported-version receipt; the visual contract Markdown or visual diff changes after approval. | `givn check review` and `givn archive` (including resume) name `Visual approval receipt` and the stale, rejected, missing, or digest-version condition and exit non-zero; `givn visual request\|approve\|reject` records the harness-neutral receipt or refusal; optional/absent policy, declared `none`, `cli`, and discarded rebuilds keep their documented paths; an undeclared legacy project is refused. | `givn visual request --change <id>`, `givn visual approve --change <id>`, `givn visual reject --change <id>`, `givn check review --change <id>`, `givn archive --change <id>` |
| QC-19 | Upgradeability | A project below 1.1.0 runs `givn upgrade` on the migration-free path. | One prepared normal visual migration change (`migrate-visual-contract-1-1-0`, `visual-migration.yaml`, honest proposal, config lock) is committed after the managed revision with a strong hint; no `docs/design/` content is created, existing changes and release migrations are preserved, and repeated upgrade creates no second commit. | `givn upgrade`, `givn status --change migrate-visual-contract-1-1-0`, `givn lint` |
| QC-20 | Contract clarity | A clean-trunk project starts a change off the default branch, with a dirty checkout, with an active change or unproven archive on the default branch, or with an existing `givn/<slug>` branch; or archives outside `givn/<slug>`. | `givn new` and `givn archive` exit non-zero before mutation, name the addon, condition, and offending branch or change ids, and give the next action; the happy path creates `givn/<slug>` on Git and Fossil; disabled, behavior is unchanged. | `givn new <id>`, `givn archive --change <id>` |
| QC-21 | Upgradeability | A project runs a command with a configuration version older than, newer than, missing from, or unreadable against the installed Givn release, or with a matching version. | Matching versions proceed; older or unreadable markers refuse project commands before work, name both versions and `givn upgrade`, and write nothing except that upgrade remains allowed and advances the marker; newer configurations refuse every command including upgrade; global help, version, and completions remain available. | `givn status`, `givn new <id>`, `givn upgrade`, `givn --version`, `givn completions bash` |
| QC-22 | Reliable evidence | A developer selects scenarios by path, tag expression, or title and runs `givn coverage`; a selector, tag expression, report, or command is invalid, or the level is single or mixed. | Only the selected scenarios reach `GIVN_FEATURES` in a temporary filtered corpus; `GIVN_COVERAGE_LEVELS` carries the detected level; single-level runs parse one report and skip merge while `both` runs merge; text and JSON report the selected scenarios and touched files with covered/valid counts and compact ranges; archive coverage files and `README.md` stay unchanged; refusals exit non-zero with an actionable message. | `givn coverage`, `./measure-coverage.sh` with `GIVN_COVERAGE_LEVELS` |
| QC-23 | Reliable evidence | A developer selects scenarios with `--knowledge <ID>` while the kokomo addon is enabled or disabled, names an unknown record, names a record with no linked acceptance criteria, or resolves acceptance criteria that match no scenario. | The trace names requested records in first-request order and sorted `AC-*` IDs; only scenarios carrying a resolved `@AC-*` tag are selected, combined with other selector kinds by AND and with other knowledge IDs by OR; every refusal exits non-zero naming the record, AC ID, or the disabled `kokomo` addon and invokes no coverage command; text prints `Knowledge trace:` before selected scenarios and touched files; JSON carries the `knowledge` object only when requested. | `givn coverage --knowledge <ID>`, `--dry-run`, `--json` |
| QC-24 | Reliable evidence | A knowledge vault holds a record whose body mentions another record, a record whose relation fields use aliased, section-anchored, or path-qualified wikilinks, and a record that reaches an acceptance criterion only through a multi-hop chain. | A selector resolves only through the declared relation fields of each record: a body wikilink changes no trace; the aliased, section-anchored, and path-qualified target reaches the same record and acceptance criteria; the `Subdomain` to `BoundedContext` to `Epic` to `Story` to `AcceptanceCriterion` chain resolves to its acceptance criteria. | `givn coverage --knowledge <ID>`, `--dry-run`, `knowledge/*.md` fixtures |

## 10.3 Verification Signals

- `cargo check` and `cargo clippy` validate the build; the repository runner
  exercises the single feature-free build.
- Cucumber scenarios under `givn/specs/` exercise the CLI and filesystem
  boundaries. E2E scenarios invoke the compiled binary in temporary projects
  through the standalone `e2e` package.
- Deterministic checks exercise delivered CLI and generated documents,
  override precedence, and human-content preservation.
- Coverage keeps distinct non-E2E and E2E reports; the test levels are never merged.
- `givn lint` returns parse, use-case, or interaction findings as `1`,
  duplicate or empty scenarios as `3`, WIP as `2`, and clean as `0`.
- `givn spec duplicates` scans the permanent corpus, reports exact and
  structural findings, and writes no audit state.
- A green archive receipt binds the tested revision, delta and command digests,
  tested content, and per-level counts; a mismatch leaves the candidate
  unproven.
- The generated-guidance check walks a temporary project's installed skills and
  printed instructions and fails any rooted reference the project neither has
  nor can create through a named creation step. A companion check resolves
  every named instruction id in the context the direction names.
- Fresh-context exercises on unseen decisions record concrete judgments in
  ordinary review evidence. They add no model dependency, online test service,
  numerical score guarantee, or runtime chat interception.

*[Architecture documentation index](README.md)*
