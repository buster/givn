# Proposal: screen-reference-descriptions

## Release note

Givn requires each embedded Screen reference in a Screen description to carry a short visible description of the depicted screen state.

## Use-Case Context

- Use-case ID: `describe-screens`
- Ideation topic: none
- Seed path: none
- Confirmed Personas: `developer--primary-user`, `external-contributor--open-source-consumer`, `givn-maintainer--owner`; the change affects screen-description authoring, lint output, and the durable visual contract.

## Review Context

- Review kind: self-review
- Reason: This is a small, single-capability extension of screen-description validation and guidance; no independent reviewer context is available, so design review runs in the same context.

## Problem / Opportunity

A Screen description embeds its canonical Screen references in `docs/design/screens/<screen>.md`, usually under `## References`. Currently the References section only needs image links. A list such as:

```markdown
- ![inbox setup 80x24](inbox/80x24--setup.png)
```

renders an image with no visible indication of what the state shows. The alt text is typically the path or a state label, not a description. A developer reading the Markdown cannot tell that `setup` shows the setup screen without opening the image.

## Proposed Solution

Every canonical Screen reference embedded in the `References` section carries a short visible description of the depicted screen state on the same line as the image, for example:

```markdown
- Setup screen: ![inbox setup 80x24](inbox/80x24--setup.png)
```

A reference line that contains only the image and optional Markdown list or heading syntax is refused by `givn lint`, naming the screen description and the reference path. Descriptions remain short: they identify what the screen state shows, not a pixel-level or coordinate account. The guidance for screen descriptions shows the format and requires the description, and the durable documentation and Givn's own Screen description use it.

## Capability Routing

`givn spec route --change screen-reference-descriptions` reported no signal (top candidates tied at 17.00). The decision is recorded directly without a recommendation column.

| Proposed capability | Decision | Rationale |
|---|---|---|
| `screen-descriptions` | `EXTEND screen-descriptions` | The behavior extends the existing `Screen description` validation and authoring guidance under `describe-screens`. |

## Out of Scope

- Changing core Screen-reference path grammar, PNG validation, image dimensions, or promotion.
- Changing visual approval, review verdicts, rebuild comparison, or the archive copy of visual evidence.
- Requiring descriptions for CLI transcripts, external links, or non-image Markdown links.
- Evaluating whether prose is semantically accurate; lint checks that visible description text is present, not its meaning.

## Open Questions

None.
