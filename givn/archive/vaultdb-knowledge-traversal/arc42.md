# arc42 Documentation Update: vaultdb-knowledge-traversal

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | Yes | The Scenario coverage row names how knowledge records resolve to acceptance criteria. | Added that the resolution runs through relation fields. |
| 2 | 02 architecture-constraints | Yes | The library dependency and the relation-only traversal rule are durable constraints. | Extended TC-62 with the `vaultdb-core` read, the relation field rule, and the typed hop check; added TC-63 for the library boundary. |
| 3 | 03 context-and-scope | Yes | The scenario coverage scope bullet names the resolution path. | Extended the bullet to the vault link graph and declared relation fields. |
| 4 | 04 solution-strategy | Yes | The scenario coverage strategy paragraph names where selectors resolve. | Named the `vaultdb-core` link graph over relation-only record projections. |
| 5 | 05 building-block-view | Yes | A new external library enters the dependency table and the coverage module responsibility changes. | Added `vaultdb-core` to §5.5 and updated the `cli::coverage`, `coverage` row in §5.3. |
| 6 | 06 runtime-view | Yes | §6.27 owns the `givn coverage` flow and its knowledge resolution row. | Updated the flowchart node and the Knowledge resolution row. |
| 7 | 07 deployment-view | No | No persisted file, configuration key, or deployment artifact is added; the library compiles into the existing binary. | |
| 8 | 08 crosscutting-concepts | Yes | §8.9 owns the scenario coverage selection pipeline. | Replaced the frontmatter read wording with the `vaultdb-core` load, the relation-only graph, and the typed hop check. |
| 9 | 09 architecture-decisions | Yes | Linking `vaultdb-core` is a new architectural commitment. | Added ADR-084 to the register in `docs/arc42/adr/README.md`; the chapter 09 amendment table is unchanged because no existing record changed. |
| 10 | 10 quality-requirements | Yes | A new verifiable quality scenario covers the traversal invariants. | Added QC-24. |
| 11 | 11 risks-and-technical-debt | Yes | The duplicated-parser risk narrows to two YAML parsers, and the full-content link extraction of the library is a new risk. | Rewrote R-187 and added R-188. |
| 12 | 12 glossary | No | No new user-facing vocabulary; `Knowledge selector` and `Knowledge trace` already exist in the linked glossaries. | |

## ADR qualification

```text
Architectural commitment: coverage knowledge resolution reads the vault through the vaultdb-core library and builds its link graph over relation-only record projections; the vault engine becomes a build dependency, and the relation-only typed edge rule becomes a durable resolution boundary.
Real alternatives: keep the mirrored in-process parser; invoke the vaultdb CLI as a subprocess; resolve over the library's full-content link graph without the typed edge check.
Durable consequence: the binary carries the vaultdb-core dependency tree including serde_yaml 0.9 beside serde_yaml_ng, and a vaultdb-core change to frontmatter parsing or link extraction changes coverage resolution; reversal removes the dependency and restores the mirrored parser.
Existing-decision search: ADR-083 owns the shared knowledge vault contract and the canonical relation direction, ADR-002 owns the Rust implementation, and ADR-069 owns the feature-free single binary; no record covers how Givn reads the vault in process for coverage selection.
ADR action: NEW_ADR
ADR target: docs/arc42/adr/ADR-084-vaultdb-core-knowledge-graph.md
```

## Notes

- The change does not rebuild: `guidance.default_rebuild` is false and no
  `Ise rebuild decision`, rebuild axis, or `Rebuild execution` is recorded.
  `Cargo.toml` and `Cargo.lock` live inside the existing `keep:` entries, the
  source edits live under the existing `source:` (`src/**`, `tests/**`)
  entries, and the documentation edits live under `keep:` (`docs/arc42/**`
  except chapter 02, which is its own `keep:` entry). `givn/ise.yaml` is
  unchanged.
- No ASCII art diagram was added; chapter 5 keeps its Mermaid layer diagram,
  chapter 6 keeps its Mermaid flowchart, and `design.md` adds one Mermaid
  component diagram.
- The `knowledge/` vault stays the demo domain fixture; the proposal places
  new knowledge records out of scope, so Givn's project vocabulary stays in
  `docs/glossary.md` and `docs/internals-glossary.md`.

---

## Status

STATUS: DONE
