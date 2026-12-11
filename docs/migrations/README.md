# Manual transition to the 1.0 contract

Givn 1.0 is the supported migration baseline. The shipped catalog is empty: no
embedded 0.x routes, no automatic 0.7/0.8/0.9 conversion, and no alias for
retired configuration. Repair the configuration, regenerate guidance, and
review the result through version control. A project with an unknown format
must keep its old values and translate the settings it uses.

## From 0.9.x to 1.0.0

`1.0.0` ships the two-test-level runner protocol, outline JSON schema 5, the
opt-in `ise` addon, and the removal of the `verify`/`verify-e2e` hook names.

| Break | Action |
|---|---|
| Outline JSON schema 5 | Update JSON consumers for the current `givn outline report --json` shape. |
| `ise` addon is opt-in | Run `givn addons enable ise` before using `givn ise clean` or `givn ise check`; a fresh init omits the key. |
| `verify` and `verify-e2e` hooks removed | Remove them from `post:` lists; `givn check tasks` and `givn archive` run `verify.command` and `verify.e2e_command` directly. |
| Runner result `scope` field retired | Write only `total`, `passed`, `failed`, and `skipped`; unknown fields are ignored. |
| `architecture_principles`, `dev_principles`, and `challenge` are built-in core | Remove the keys from `givn/config.yaml`. They are accepted and ignored on load, and `givn addons list` reports them as `[built-in]`. |
| `givn graph`, `givn spec coverage`, and `givn check migration` removed | Use `givn status --json` for artifact and change state; the other two have no replacement. |

### v1.0 runner migration

Projects that contributed runners to the 0.x contract must:

1. Remove the `GIVN_RESULT_SCOPE` branch, including `change`; Givn no longer sets it.
2. Make `verify.command` run `non_e2e` (`not @e2e` against `GIVN_FEATURES`) and `verify.e2e_command` run only `@e2e` against the same path.
3. Remove `scope` from the result JSON; write only the four counts.
4. Use `givn test-result --cucumber-json <path>` when the runner writes a Cucumber JSON report.
5. Rerun `givn check tasks --change <id>` once per active change; it rewrites the receipt as schema 4 with `non_e2e` and `e2e` levels.
6. Keep archive unchanged: both levels use the same two commands against the merged corpus.

The full contract is in [the reference](../reference.md#verification-and-recovery) and `givn instructions testrunner`.

## Before you start

1. Use the target Givn binary; do not mix old and new binaries.
2. Commit or stash unrelated work. `givn upgrade` requires a clean checkout.
3. Note the checkpoint: `git rev-parse HEAD`, or `fossil info`.
4. Keep the old configuration diff visible. There is no automatic rollback; recovery is manual from the checkpoint or fix forward.

## 1. Remove retired addon keys

Retired keys are refused by name and never converted. Built-in-core keys are
accepted and ignored: they are not retired, and removing them is optional.

| Retired key | Current key | What changes for the project |
|---|---|---|
| `absolute_mode` | `communication_policy` | The managed block is now `communication-policy`; the dialog obligation is independent of the addon. |
| `grill_me` | none (built-in `challenge`) | Delete the key. The behavior is the built-in `givn-challenge` skill and challenge instruction; no gate is added. |
| `grill_with_docs` | none (built-in `challenge`) | Same replacement. Project prompts belong in the challenge instruction or an extension, not a second generated command. |

Edit `givn/config.yaml` by hand:

```yaml
addons:
  communication_policy: true
```

A missing addon key resolves its declared default: `arc42`,
`communication_policy`, `readme`, `coverage`, `domain_modeling`, and `outline`
default `true`; `ise` defaults `false`. Write `false` for default-on addons you
do not want. `givn skills sync` removes recognizable Givn commands and reports
custom files for review.

## 2. Move executable settings into `givn/commands.yaml`

`givn/config.yaml` owns policy and structure; `givn/commands.yaml` owns
`verify`, `coverage`, and `run`. Givn 1.0 refuses executable settings in
`config.yaml` and policy keys in `commands.yaml` before writing. The expected
shape is in [the reference](../reference.md#givncommandsyaml). Keep
`givn missing-run-command` only with no startable product; review and archive
refuse an unconfigured declaration.

## 3. Transition from generated commands to skills

Givn 1.0 generates skills only. Invocation is target-specific; see
[Agent skills and targets](../reference.md#agent-skills-and-targets). Persisted
targets live in `givn/config.yaml`:

```yaml
skills:
  targets: [opencode, claude, omp, maki]
```

Run `givn skills sync`. It regenerates the selected skills, removes recognizable
Givn command files from earlier releases, and preserves a custom command whose
name matches but whose content is not Givn-generated; review that notice and
port or delete the stale command. `givn-start` replaces `givn-explore`; sync
removes a recognizable generated explore skill and preserves a custom
same-named file with a notice.

`absolute_mode` content becomes the `communication_policy` addon block. The
retired `absolute-mode` block in `AGENTS.md` is removed during sync; surrounding
human content is preserved. Review the diff.

## 4. Update commit usage

`givn commit` requires explicit paths:

```sh
givn commit -m "<release note>" -- givn/changes/<id> src/path tests/steps/path
```

It never stages every pending change. The release note is the message subject;
the batch name and scenario title, where applicable, are in the body. Givn does
not enforce Conventional Commits and does not compose the subject. Commit one
completed behavior batch and preserve unrelated work. A raw Git commit gets
attribution from the checked-in `commit-msg` hook; a raw Fossil check-in gets
none. `givn commit` works on both.

## 5. Run the managed refresh

Commit the changed configuration, skills, and reporters, then:

```sh
givn upgrade
```

The command requires a clean checkout, captures a checkpoint, refreshes the
managed scaffold, skills, managed `AGENTS.md` blocks, and ignore state, and
creates one allowlist-only managed revision when files changed. It runs the same
integration merge as `givn skills sync`, including the Maki `session_read`
grant; merged Maki files stay user-owned. It creates no migration change
because the shipped catalog has no pre-1.0 route.

If built-in-core keys remain, upgrade still succeeds and names each key as
removable, together with the two-level runner contract it cannot verify.
`givn instructions` repeats the keys as a text-only advisory until removal.

A project with retired keys, executable settings in `config.yaml`, or malformed
YAML is refused before any file is written. Fix the named setting and rerun.

## 6. Verify the transition

1. `givn status` reports the expected change, stage, and SCM backend.
2. `givn instructions` reports the next action and names the skill.
3. `givn instructions dialog` loads the dialog policy; the communication policy controls presentation, not the obligation to ask answerable questions.
4. `givn instructions challenge` loads the built-in challenge policy.
5. `givn check tasks --change <id>` runs the configured verification and writes a fresh receipt.
6. `givn check review --change <id>` passes the review gates without running suites.
7. `givn archive --change <id>` completes the gate sequence.
8. `git diff` (or `fossil diff`) shows only intended managed changes plus manual repairs.

## 7. Recovery and limitations

`givn upgrade` is not a transaction; see [Upgrade recovery](../reference.md#upgrade-recovery) for the failure report and non-rollback rules. Recover from the checkpoint manually (`git restore` or `fossil update`) or fix forward, then rerun. An interrupted archive is separate: repair the candidate and rerun `givn archive --change <id>`; see [Archive verification and recovery](../reference.md#archive-verification-and-recovery).

Not supported by this transition:

- automatic conversion of an arbitrary 0.x configuration;
- aliases for retired addon keys;
- embedded pre-1.0 migration bundles or aggregate plans;
- a claim that a `givn_config_version` marker proves migration completion.

## Future migration bundles

The catalog remains the release-owned mechanism for future transitions. A
future bundle declares a unique id, advancing source and target versions, a
deterministic order, and Proposal/Design assets under `assets/migrations/`. The
resolver follows multiple bundles in order, treats a bundle as covering later
patch releases of its source minor line, and creates one aggregate maintenance
change when a route exists. The current catalog declares its schema and ships
`migrations: []`; synthetic fixtures exercise the future-route contract without
fabricating a shipped route.

*[Documentation index](../INDEX.md)*
