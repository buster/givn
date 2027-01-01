# arc42 Documentation Update: cobertura-empty-lines

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, capability, or stakeholder changes; this is parser tolerance for valid Cobertura input. | |
| 2 | 02 architecture-constraints | No | No new constraint; the existing Cobertura parsing contract is unchanged. | |
| 3 | 03 context-and-scope | No | No command, external interface, or user-facing surface changes. | |
| 4 | 04 solution-strategy | No | No strategy change; the existing shared parser remains the single Cobertura reader. | |
| 5 | 05 building-block-view | No | No new module or building block; `src/cobertura.rs` keeps its responsibility. | |
| 6 | 06 runtime-view | No | No new command or execution sequence; `givn coverage` and archive flow are unchanged. | |
| 7 | 07 deployment-view | No | No deployment or footprint change. | |
| 8 | 08 crosscutting-concepts | No | No crosscutting contract change; the parser now accepts empty Cobertura collections as valid input. | |
| 9 | 09 architecture-decisions | No | No architectural choice qualifies for an ADR; this is an implementation fix in the existing parser. | |
| 10 | 10 quality-requirements | No | No new quality attribute or scenario; the existing coverage reporting guarantees stay. | |
| 11 | 11 risks-and-technical-debt | No | No new architectural downside; aggregate-only report hardening remains out of scope and already belongs to existing coverage risk tracking if later scheduled. | |
| 12 | 12 glossary | No | No new domain term; Cobertura and coverage terms already exist. | |

## Notes

```text
Architectural commitment: none; the existing Cobertura parser boundary and report model stay unchanged.
Real alternatives: reject reports with empty classes, or tolerate empty Cobertura collections (chosen).
Durable consequence: none; behavior change is local to deserialization defaults and covered by parser tests.
Existing-decision search: ADR-084 and coverage gate docs cover the shared coverage pipeline; no ADR records empty-container tolerance.
ADR action: CANONICAL_ARTIFACT
ADR target: src/cobertura.rs tests and the measure-scenario-coverage specification
```

No arc42 chapter file needed an update. Diagrams in affected chapters remain
Mermaid; none were added.

---

## Status

STATUS: DONE
