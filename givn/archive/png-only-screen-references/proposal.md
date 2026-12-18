# Proposal: png-only-screen-references

## Release note

Givn requires PNG screen references for every declared visual interface and refuses SVG, so its guidance and visual gates prescribe PNG only.

## Use-Case Context

- Use-case ID: `describe-screens`, `create-change`, `verify-change`, `archive-change`, `migrate-visual-contract`
- Ideation topic: none
- Seed path: none
- Confirmed Personas: `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner`; the change alters served guidance and visual validation used by developers, agents, and maintainers.

## Review Context

- Review kind: self-review
- Reason: This is a major change spanning served instructions and templates, canonical reference paths and validation, archive promotion, and specifications across five use cases. The planning session runs in one context and supplies no independent reviewer context, so design review is performed in the same context.

## Problem / Opportunity

Givn's served visual guidance uses a format placeholder (`<ext>`) instead of prescribing an image format, and the durable visual contract accepts either PNG or SVG. The gates derive SVG as the required extension for a declared `tui` interface. A consumer upgrading a terminal project therefore records SVG screen references even when the project wants PNG images. The format choice leaks into screen descriptions, reference steps, evidence paths, review validation, and archive promotion, and produces a second image format that the project does not want.

## Proposed Solution

Served instructions, templates, and the durable visual contract prescribe PNG screen references only for every declared `web` or `tui` interface. Every canonical Screen reference uses `docs/design/screens/<screen>/<screen-capture-size>--<state>.png`; reference steps, change evidence, and archive promotion use the same `.png` path. Guidance no longer presents `<ext>` or SVG as an option.

A screen reference whose path ends in `.svg` is refused as malformed rather than selected by interface. Review validates PNG content and dimensions for every declared interface; a terminal reference must still match its declared terminal capture size (`80x24` or `120x40`), and invalid or empty files are refused. Lint, design check, review, archive, migration, and rebuild paths all treat PNG as the sole Screen reference format.

Existing PNG references and all unrelated non-reference SVG content stay unchanged. Historical archived changes remain readable and untouched. Projects holding SVG screen references must replace them with PNG references through the normal visual change flow.

## Capability Routing

`givn spec route --change png-only-screen-references` reported no signal (top candidates tied at 17.00). The decision and rationale are recorded directly without a recommendation column.

| Proposed capability | Decision | Rationale |
|---|---|---|
| `screen-descriptions` | `EXTEND screen-descriptions` | The canonical Screen reference rule and its TUI example require PNG images only; malformed references must use the `.png` pattern. |
| `visual-reference-step` | `EXTEND visual-reference-step` | TUI reference steps name the canonical `.png` path and served design/step guidance prescribes PNG without offering SVG. |
| `visual-design-contract` | `EXTEND visual-design-contract` | Served design guidance and the ejected design template prescribe `.png` instead of `<ext>` and reject the SVG option. |
| `prose-consolidation` | `EXTEND prose-consolidation` | The canonical specs guidance scenario asserts the merged path grammar with `.png` rather than `<ext>`. |
| `visual-review-gate` | `EXTEND visual-review-gate` | Review validates PNG headers and dimensions for all declared interfaces, refuses SVG reference paths, and removes the SVG content parser branch. |
| `screen-reference-promotion` | `EXTEND screen-reference-promotion` | Archive promotes a TUI change's evidence to the canonical `.png` reference. |
| `visual-contract-migration` | `EXTEND visual-contract-migration` | Migration evidence and canonical references use the `.png` path instead of `<ext>`. |

## Out of Scope

- Changing unrelated SVG content, including the generated development-report timeline diagram and repository workflow diagrams.
- Automatically converting or importing existing SVG screen references in consumer projects, or migrating passuff in this change.
- Changing visual approval policy, approval receipts, the visual approval digest, token schema, screen capture size defaults, or the CLI transcript contract.
- Rewriting or deleting historical archived changes.
- Production implementation in this planning change; implementation follows the task list.

## Open Questions

None. The user fixed the decision: guidance prescribes PNG references and does not offer SVG as an option.
