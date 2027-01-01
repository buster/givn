# arc42 Documentation Update: knowledge-coverage

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | Yes | The Scenario coverage capability row lists the `givn coverage` selectors and outputs. | Added the repeatable knowledge selector and the knowledge trace to the Scenario coverage row. |
| 2 | 02 architecture-constraints | Yes | The selector rules, addon gate, relation resolution, and trace output become durable coverage constraints. | Extended TC-62 with the `--knowledge` selector, resolution contract, refusals, and output fields. |
| 3 | 03 context-and-scope | Yes | The CLI surface synopsis and the in-scope and out-of-scope lists change because knowledge-record resolution is now part of scenario coverage. | Extended the CLI interface row and the scenario coverage scope bullet; replaced the deferred knowledge-coverage bullet with the narrower remaining limit. |
| 4 | 04 solution-strategy | Yes | The scenario coverage strategy paragraph enumerates selector kinds resolved in Givn. | Extended the paragraph to include knowledge records resolved to `@AC-*` tags in Givn. |
| 5 | 05 building-block-view | Yes | The coverage module gains an internal knowledge resolver inside the same component. | Updated the `cli::coverage`, `coverage` module responsibility row to name knowledge record resolution and `coverage::knowledge`. |
| 6 | 06 runtime-view | Yes | The `givn coverage` runtime flow gains a knowledge resolution step, refusal branches, and trace output. | Updated §6.27 synopsis, flowchart, selector row, knowledge resolution row, text/JSON report rows. |
| 7 | 07 deployment-view | No | No persisted file, configuration key, or deployment artifact is added; the command reads the existing `knowledge/` vault and only adds a CLI flag. | |
| 8 | 08 crosscutting-concepts | Yes | §8.9 owns the scenario coverage selection pipeline and output contract. | Extended the §8.9 scenario coverage paragraph with the knowledge selector, addon gate, relation resolution, refusals, and trace output. |
| 9 | 09 architecture-decisions | No | No ADR action: the route is `CANONICAL_ARTIFACT` to `docs/reference.md` and chapters 6.27/8.9, with rationale in `design.md`. | |
| 10 | 10 quality-requirements | Yes | A new verifiable quality scenario covers knowledge resolution, refusals, and trace output. | Added QC-23. |
| 11 | 11 risks-and-technical-debt | Yes | The coverage resolver mirrors the vault frontmatter and wikilink parsing of `givn knowledge check`, so the two implementations can drift. | Added R-187. |
| 12 | 12 glossary | Yes | The CLI and report vocabulary gains the knowledge selector and knowledge trace terms. | Added `Knowledge selector` and `Knowledge trace` to `docs/internals-glossary.md`, updated `Scenario coverage` in `docs/glossary.md`, and extended the chapter 12 link sentence. |

## ADR qualification

```text
Architectural commitment: the repeatable --knowledge selector adds a read-only resolution boundary from the knowledge vault into scenario coverage; the canonical relation table and the Knowledge trace text and JSON fields become a stable CLI and report contract.
Real alternatives: invoking the vaultdb CLI or re-running givn knowledge check as a subprocess; a separate knowledge coverage command; duplicating acceptance criterion links in givn/commands.yaml; keeping manual @AC-* tag collection.
Durable consequence: the canonical knowledge relation fields and filename-stem wikilink resolution bind coverage selection; a vault schema or relation change affects selection, and reversal removes the selector, the gate, and the trace fields.
Existing-decision search: the chapter-09 register and docs/arc42/adr/ hold no knowledge-to-coverage resolution record; ADR-083 owns the shared knowledge vault contract and canonical relation direction, ADR-010 owns configuration authority (the commands schema is unchanged), and ADR-070 owns archive proof.
ADR action: CANONICAL_ARTIFACT
ADR target: docs/reference.md coverage command contract and chapters 6.27 and 8.9, with rationale in design.md
```

## Notes

- The change does not rebuild: `guidance.default_rebuild` is false and no
  `Ise rebuild decision`, rebuild axis, or `Rebuild execution` is recorded. New
  source lives under `src/**`, tests under `tests/**`, and documentation under
  `docs/arc42/**`, `docs/reference.md`, `docs/glossary.md`, and
  `docs/internals-glossary.md`; all are inside the existing `source:` or
  `keep:` entries. `givn/ise.yaml` is unchanged.
- The `knowledge/terms/` vault stays the demo domain fixture; the proposal
  places new knowledge records out of scope, so Givn's project vocabulary stays
  in `docs/glossary.md` and `docs/internals-glossary.md`, which chapter 12
  links.
- The resolver reads the vault in process and mirrors `givn knowledge check`
  parsing instead of invoking `vaultdb`; R-187 records the duplication boundary.
- No ASCII art diagram was added; chapter 5 keeps its Mermaid layer diagram and
  chapter 6 keeps its Mermaid flowchart.

---

## Status

STATUS: DONE
