# Design review: ise-default-keep

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Findings

### F1: The spec did not assert that `e2e:` and `source:` stay empty (resolved)

- Branch: Scope, Missing scenarios.
- Evidence: the proposal promises that the seed leaves `e2e:` and `source:` empty, but the modified enable scenario and the positive seed scenario asserted only the `keep:` entries. The upgrade scenario also omitted the two empty lists.
- Resolution: `specs/initialize-project/enable-optional-addons.feature` and `specs/upgrade-a-project/apply-a-managed-upgrade.feature` now assert `the Ise configuration declares no e2e entry` and `... no source entry` in every seeded scenario.

### F2: The existing scaffold step parser assumes inline list values (resolved)

- Branch: Testability, Tech choices.
- Evidence: `tests/steps/enable_optional_addons_ise_steps.rs` treats every top-level list as `[...]` and every indented line as guidance. A block-style `keep:` list would be parsed as guidance and fail.
- Resolution: `design.md` now states that the scaffold assertion reads the written file through the production `IseConfig` loader, so block lists, empty `e2e:`/`source:`, and guidance values are asserted without a second parser.

### F3: The directory probe did not specify symlink behavior (resolved)

- Branch: Risk, Tech choices.
- Evidence: a directory probe that follows symlinked directories could cycle, and the external-boundary table named only a symlink to a file.
- Resolution: `design.md` now states that the walk does not follow symlinked directories; a symlink to a regular file still seeds through `Path::is_file`.

### F4: `Interface: terminal` would demand visual evidence the change does not produce (resolved)

- Branch: Visual design contract, Interface classification.
- Evidence: the change does not introduce or visibly change a rendered screen; it writes a YAML file. A terminal classification triggers the visual review evidence rule, but no transcript belongs to this change.
- Resolution: the Visual Design Contract now records `Interface: none` with the reason: no browser or terminal-rendered screen, only the generated YAML file and the existing stdout path.

### F5: The structural-model assessment was not recorded (resolved)

- Branch: Structural model, Ubiquitous language.
- Evidence: the plan introduced a seed concept but did not state whether `docs/domain-model.md` changes.
- Resolution: `design.md` now states that the change adds no component boundary or relationship and leaves `docs/domain-model.md` unchanged; the new term `Ise configuration seed` is recorded in `docs/glossary.md`.

### F6: The template comment replacement was vague (resolved)

- Branch: Tech choices, Testability.
- Evidence: `design.md` said the list comment changes but did not give the text, so the implementation could leave the old "Each list starts empty" statement in place.
- Resolution: `design.md` now carries the exact replacement comment for `assets/ise.yaml.tmpl`.

## Branch walk

| Branch | Finding |
|---|---|
| Scope | F1 resolved. The spec now covers every observable rule in the proposal: existing durable paths, absent paths, generated and historical paths, empty `e2e:`/`source:`, and the shared enable and upgrade entry points. |
| Tech choices | Placeholder rendering plus one shared renderer is the smallest option. A YAML serializer would lose comments; replacing `keep: []` by string match would be brittle. No simpler alternative found. |
| Missing scenarios | F1 resolved. The empty-directory rule is covered by the negative scenario because `givn/specs/` exists and is empty in the default fixture. The existing preservation and repeated-enable scenarios cover the non-rewrite rules. |
| Testability | Every new Then asserts concrete entries or counts. RED is reachable because the current scaffold writes `keep: []`. The design names `.fail_on_skipped()`, `unimplemented!` stubs, and the exact single-scenario command. |
| Two-test-level runner coverage | `./run-tests.sh --non-e2e` runs the retained corpus and the delta; `./run-tests.sh --e2e` runs the `@e2e` level. No source root is replaced, so no coupled step definitions are rebuild work. |
| E2E fidelity | No new `@e2e` scenario. The changed behavior is a variant of two existing actions, and the existing smoke scenarios remain the single evidence per normalized action. |
| Interaction Coverage | Both touched inventory entries appear in the matrix: `enable-optional-addons` and `apply-a-managed-upgrade`. No entry is missing. |
| Risk | The most likely failure is the scaffold assertion parser rejecting the block list; F2 records the mitigation. The second risk is a raw placeholder reaching a generated file; the renderer rejects a missing placeholder and the modified scenarios read the file through the loader. |
| Use-case and Persona context | `initialize-project` and `upgrade-a-project` keep their goals, primary actors, capabilities, and typed relationships. Personas are the existing developer, agent, and maintainer lenses; none is invented. The use-case scope rejection criteria are not triggered. |
| Decision ledger | D1 is decided with the explicit path list; D2 is explicitly out of scope with the reason. No unresolved question. |
| Component interfaces and Components | KISS precedence applies: one command path, one filesystem dependency, no complex business rules. No Component interface is required, and the design deletes the subsection. |
| Decision timing | D1 is foundational and answered now. D2 is out of scope, not carried. No scenario depends on a carried answer. |
| Ise rebuild decision | The change does not rebuild, so it records no rebuild decision and no axis. |
| Visual design contract | F4 resolved to `Interface: none` with the rationale. No screenshot or transcript is required. |
| Deferrals | None. |
| Persona review | Developer, agent, and maintainer relevance and evidence are recorded in the design. No `PERSONAS:` gate applies because the interface is none. |
| Interface classification | No browser-rendered or terminal-rendered screen exists; the generated YAML file is project content, not a rendered interface. The opposite classification does not hold. |
| ADR qualification | `arc42.md` records no architectural commitment, no durable consequence, and no real alternative that survives reversal cost. ADR action is `NONE`; the canonical homes are `design.md` and the two use-case contracts. |
| Architecture documentation | All 12 rows carry Yes/No and a reason. Rows 5, 8, and 12 are updated in `docs/arc42/05-building-block-view.md`, `docs/arc42/08-crosscutting-concepts.md`, and `docs/glossary.md`. No ASCII art was added. `STATUS: DONE` is supported by the edits. |
| Ubiquitous language | `Ise configuration seed` is in `docs/glossary.md`; the design and specs use it consistently. |
| Structural model | No structural change; `docs/domain-model.md` is unchanged, and the design says so. |

## Questions

No unresolved human question. Every finding was answerable from the plan, the current code, and the operator's earlier decision on explicit durable paths.

## Design updates applied

- Added empty `e2e:`/`source:` assertions to both delta features.
- Recorded the production-loader rewrite for the scaffold step assertions.
- Recorded the symlink rule for directory probes.
- Changed the Visual Design Contract to `Interface: none`.
- Recorded the structural-model no-change decision.
- Added the exact template comment replacement.

## Verdict

DESIGN-REVIEW: PASS
