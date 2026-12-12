---
status: accepted
date: 2026-11-14
decision-makers: project maintainer
consulted: none
informed: none
---

# Addon materialization is declared on the addon registry entry

## Context and Problem Statement

`givn addons list` must report whether each addon's materialized files exist.
Those paths today live inside the individual scaffold routines in
`src/cli/addons.rs`, and the generated skill name lives in a separate match
function. A report needs the same paths; taking a second copy creates a silent
divergence whenever a scaffold gains a file.

## Decision Drivers

- One source of truth for the paths an addon writes.
- A missing declaration must be detected mechanically, not in review.
- The enable path and the report must not be able to disagree.

## Considered Options

- Declare the materialization on the `AddonSpec` registry entry.
- Keep a check table beside the registry, used only by the report.
- Derive the paths by re-running each scaffold into a temporary probe directory.

## Decision Outcome

Chosen option: "Declare the materialization on the `AddonSpec` registry entry",
because it is the only option where an undeclared addon fails to build and both
consumers read the same value.

### Consequences

- Good, because the scaffold routines dispatch on the declaration, so a new
  path is reported the moment it is scaffolded.
- Bad, because four registry entries must declare an explicit `None` and their
  authors must confirm the addon truly writes nothing, which is a judgement the
  compiler cannot make.

### Confirmation

The capability's scenarios assert the reported state against real fixture
files, and the exhaustive match in `scaffold_enabled` fails the build when a
registry entry lacks a declaration.

## Pros and Cons of the Options

### Declare the materialization on the `AddonSpec` registry entry

- Good, because undeclared addons fail to compile.
- Good, because the enable path and the report read one value.
- Bad, because the registry type grows a field every addon must fill.

### Keep a check table beside the registry

- Good, because no existing code changes.
- Bad, because a scaffold that gains a path leaves the report silently wrong.

### Derive the paths by re-running each scaffold into a probe directory

- Good, because no declaration exists to drift.
- Bad, because scaffolding has side effects beyond file creation, and a probe
  run could write outside its directory.

## More Information

Introduced by the `addon-artifact-report` change. Recorded in
`docs/arc42/05-building-block-view.md` (`config::addons`) and glossary terms
**Addon materialization** and **Materialization state**.
