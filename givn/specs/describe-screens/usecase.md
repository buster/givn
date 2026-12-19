<!-- givn:base-sha256:59fbdb6c54ad23c8a1cbceee62b06e61273b6831d63378512fa9c79c5c0f5dca -->
# Use case: describe-screens

## Level

!

## Actors

- Developer

## Goal

Describe the project's visual interface through durable screen descriptions and tokens.

## Trigger

The developer establishes the visual contract of a fresh declared UI project or changes a token, screen, state, or canonical screen reference.

## Preconditions

- The project declares a `User interface` containing `web` or `tui`, including a project that changes from `none` to `web` or `tui`, or the change that makes the declaration effective is in progress.
- The developer owns the visual design of the project.

## Main flow

1. The developer records machine-readable design values in `docs/design/tokens.json`; the system validates the token schema, contrast, reduced-motion definitions, and declared screen capture sizes.
2. The developer writes or updates `docs/design/design-system.md` with the global design rules.
3. The developer writes or updates `docs/design/screens/<screen>.md` with the screen's hierarchy, layout per screen capture size, overlays, focus and keymap, and motion, and embeds every canonical screen reference of the screen under `docs/design/screens/<screen>/` with a short visible description of the depicted screen state.
4. The developer removes or renames a screen, state, or reference; the change lists the removed canonical references explicitly and the system refuses a dead link or an orphan reference file.
5. The system validates the durable contract set and exposes it to change design, review, archive, and rebuild.

## Extensions

- 1: a token value is malformed, a colour pair fails its contrast threshold, a reduced-motion definition is missing, or a screen capture size is invalid → the system refuses with a named finding and leaves the previous valid state untouched; protects the minimal guarantee.
- 3: a screen description is missing a required section, embeds no reference, links to a missing file, embeds a reference of another screen, or embeds a reference without a visible description → the system refuses naming the screen and the item; protects the minimal guarantee.
- 3: a canonical reference file under `docs/design/screens/<screen>/` is not embedded by that screen's description → the system refuses it as an orphan naming the file; protects the success guarantee.
- 4: a removed reference is not listed by the change, or a listed removed reference is not a canonical path → the system refuses naming the path; protects the success guarantee.
- 5: the declared user interfaces are `none` or `cli` → no durable visual contract set is required; the project stays exempt or keeps transcripts; protects the success guarantee.

## Rules

- Durable visual contract artifacts are exactly `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/<screen>.md`, with canonical `Screen reference` files under `docs/design/screens/<screen>/<screen-capture-size>--<state>.png`; no manifest and no separate handbook exist, and `givn lint` refuses any other file under `docs/design/`.
- `docs/design/design-system.md` carries the global design rules and does not replace the machine-lintable token values in `docs/design/tokens.json`.
- `tokens.json` holds the colour roles, typography scale, spacing scale, motion values with a reduced-motion definition, contrast pairs, and the declared screen capture sizes for each declared `web` and `tui` interface; `web` entries are viewport pixel strings and include `360x780` and `1920x1080`, while each `tui` entry pairs a terminal cell grid (`cells`, columns x rows) with its PNG image pixel size (`pixels`, width x height) and the required cell grids include `80x24` and `120x40`.
- A `Screen description` states the screen's hierarchy, layout per Screen capture size, overlays, focus and keymap, and motion, and embeds every canonical Screen reference of that screen with a short visible description of the depicted screen state.
- Each canonical Screen reference in `References` carries its description as visible Markdown text outside the image syntax on the same line, for example `- Setup screen: ![inbox setup 80x24](inbox/80x24--setup.png)`. A line containing only the image and optional list or heading markers is refused naming the screen and the reference path.
- A canonical Screen reference file name is `<screen-capture-size>--<state>.png` with a PNG image; the path key is the viewport pixel size for `web` and the terminal cell grid for `tui`; the PNG dimensions equal the declared pixel size (the viewport pixels for `web`, the declared `pixels` mapped from `cells` for `tui`); an SVG reference is refused; every reference belongs to exactly one screen, state, and size.
- Interaction and animation requirements live in the screen description plus `@e2e` assertions on keymap, focus, overlay open or close, and reduced motion; no video evidence is required, and an optional human-reviewed motion video is never required.
- Removal or rename of a screen, state, or reference leaves no orphan file and no dead link; a rename is a removal plus a new Screen reference.
- A library, API, or machine-only project declaring `none` carries none of these artifacts and stays exempt; when it later changes the declaration to `web` or `tui`, its first UI change establishes the durable contract set.

## Examples

- A reading application records `docs/design/tokens.json` with colour, typography, spacing, and motion tokens, and `docs/design/screens/reader.md` embedding `reader/360x780--default.png`, `reader/1920x1080--default.png`, and `reader/1920x1080--toc-open.png`, each with a short visible description of its state.
- A TUI project records `docs/design/screens/vault.md` with the `120x40` two-pane layout, the `80x24` single-pane fallback, token entries `{ "cells": "80x24", "pixels": "800x480" }` and `{ "cells": "120x40", "pixels": "1200x800" }`, and embedded renders `vault/120x40--default.png` and `vault/80x24--default.png` whose PNG dimensions are `1200x800` and `800x480`.
- A setup screen reference is recorded as `- Setup screen: ![inbox setup 80x24](inbox/80x24--setup.png)`; a bare `- ![inbox setup 80x24](inbox/80x24--setup.png)` is refused because the state has no visible description.
- A developer removes the `toc-open` state from `reader.md` and lists both canonical files as removed; the change-scoped check accepts the pending removals and archive deletes both files.
- A developer leaves `reader/1920x1080--toc-open.png` unembedded; `givn lint` refuses it as an orphan and names the file.

## Minimal guarantee

A refused token or screen description leaves the previous valid visual contract intact and no file is silently deleted.

## Success guarantee

Every declared screen has a validated description with all canonical references embedded with a short visible description, `tokens.json` passes its checks, no orphan or dead link exists, and the contract set is available to design, review, archive, and rebuild.

## Personas

- developer--primary-user
- external-contributor--open-source-consumer
- givn-maintainer--owner

## Capabilities

- visual-tokens
- screen-descriptions

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| visual-tokens | validate the design system token set | Consumer validates the design system token set |
| screen-descriptions | validate the screen description and embedded references | Consumer validates the screen description and embedded references |

## Includes

- none

## Extends

- none

## Out of scope

- Running `@e2e` and producing change-scoped visual evidence: `verify-change` and `create-change`.
- Promoting references into `docs/design/screens/`: `archive-change`.
- Rendering terminal frames: the project's E2E harness.
- Human visual approval receipts: the `visual-approval` change.

## Diagram

```mermaid
flowchart TB
  DEV([Developer]) --> TOK["Record tokens.json"]
  DEV --> RULES["Record design-system.md"]
  DEV --> DESC["Write screen description and embed references"]
  TOK --> VTOK["Validate schema, contrast, motion, sizes"]
  RULES --> VDESC
  DESC --> VDESC["Validate sections, links, embedded references, descriptions, orphans"]
  VTOK --> OK{"Valid?"}
  VDESC --> OK
  OK -->|no| REFUSE["Name the missing or invalid item; keep previous state"]
  OK -->|yes| AVAILABLE["Visual contract set available to design, review, archive, rebuild"]
```
