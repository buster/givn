Review kind: independent
Author: orchestrator
Reviewer context: deepseek/deepseek-flash (native review, thinking max)

# Design review: D12.1 resolution

## Scope

This is the focused re-review of D12.1 only. The earlier H8 to H12 resolution
and the D12 static-asset/inactive-path checks remain unchanged and are not
re-opened. No code or author artifact was changed by this review.

Verified hashes, all matching the orchestrator's values:

```text
fa6277d90797e64ab9e0c73774d9aa724b3c69916571a33e36a4df3f4e9eebd9  givn/changes/ise-default-rebuild-enforcement/design.md
831f724c0cd64432cbc2a5eed2f324fa046d4ca743901c36ee3bc94833e6496e  src/cli/instructions.rs
a5bcbb077bea50d97f9eb959817a139af69cc5e9155673dfa96e98dc975b8750  givn/changes/ise-default-rebuild-enforcement/specs/obtain-effective-guidance/serve-extended-rules.feature
```

Prior state that remains recorded:

Rebuild skip confirmed: The existing CLI components are not rebuilt for this change; it adds the gate check and proves the rebuild and skip paths in isolated test projects.

## D12.1 resolution

The active design guidance now replaces the whole baseline placement claim, not
only its `no gate reads it` tail.

- `design.md:10` states that active requests replace the whole `Rebuild
  execution` placement sentence; `design.md:55` records D12 and `design.md:263`
  records the exact edit.
- `src/cli/instructions.rs:408-422` replaces:
  `It sits beside the three axis lines inside the same entry; it is not a
  rebuild axis and no gate reads it.`
  with:
  ``Rebuild execution:` is part of the enforced `Rebuild decision` data
  recorded in `## Decisions`; the previous three-axis execution note remains
  advisory and is not a fourth axis. The gate reads valid `Rebuild execution:`
  lines in the `## Decisions` section and imposes no further placement rule.`
- This matches the actual parser. `src/ise/enforcement.rs:111` scans the
  decision fields and `:215` returns the whole `## Decisions` section. The
  served rule now names `## Decisions` and explicitly says there is no further
  placement rule, so it no longer claims a distinct-record location that the
  parser does not enforce.
- The static assets under `assets/instructions/` remain unchanged.
  `git status --short` and `git diff` show no change to `design.md`, `ise.md`,
  `design-review.md`, `tasks.md`, or `review.md`. The baseline placement
  sentence remains at `assets/instructions/design.md:62`; the inactive path
  still serves it unchanged.

## Discriminating assertion and test

The new scenario `The active design guidance rewrites the execution placement
claim` is at
`specs/obtain-effective-guidance/serve-extended-rules.feature:35-40`. Its
bindings in `tests/steps/default_rebuild_steps.rs:676-702` require the active
text to contain the new `## Decisions` placement rule and the no-further-rule
sentence, and to be free of both the baseline `It sits beside the three axis
lines inside the same entry` claim and `no gate reads it`.

Focused test result:

```text
Scenario: The active design guidance rewrites the execution placement claim
5 steps (5 passed)

Scenario: The inactive design guidance keeps the advisory-only sentence
4 steps (4 passed)
```

The inactive baseline remains unchanged, and the active contradiction is now
removed rather than merely reworded.

## Result

D12.1 is resolved. The active design surface explains the actual `## Decisions`
scope without a distinct-record claim or a new proximity rule; the static
assets and baseline path are unchanged; the new assertion discriminates the old
placement claim from the new one. No separate human sign-off is required by
the loaded design-review workflow. No code or author artifact was changed by
this review.

DESIGN-REVIEW: PASS
