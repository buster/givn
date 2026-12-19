# arc42 Documentation Update: status-visual-approval

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes. | |
| 2 | 02 architecture-constraints | No | The existing `visual-approval` configuration constraint is unchanged; status only reports its effective value. | |
| 3 | 03 context-and-scope | No | No external system, interface, context, or command is added; the existing status output gains one line and one JSON field. | |
| 4 | 04 solution-strategy | No | The visual-contract strategy and configuration authority are unchanged. | |
| 5 | 05 building-block-view | No | No building block, module, or Component interface is added or repartitioned; the status adapter gains a read-only projection. | |
| 6 | 06 runtime-view | Yes | §6.5 describes the `givn status` runtime surface. | §6.5 now states that status reports the effective user interfaces and visual-approval policy, using the frozen change policy for a named change. |
| 7 | 07 deployment-view | No | No deployment, packaging, or binary change. | |
| 8 | 08 crosscutting-concepts | No | The config authority and lock rules are unchanged; the status projection reads the existing policy without a new cross-cutting rule. | |
| 9 | 09 architecture-decisions | No | No decision qualifies for an ADR: the change is a local status output projection with no durable contract or migration boundary. | |
| 10 | 10 quality-requirements | No | No quality scenario or threshold changes. | |
| 11 | 11 risks-and-technical-debt | No | The change adds no ADR and no actionable unresolved downside requiring a chapter 11 entry. | |
| 12 | 12 glossary | No | No new domain term: `Visual approval policy`, `Config lock`, and effective status reporting already exist in `docs/glossary.md`; the glossary stays unchanged. | |

## Notes

The existing-decision search over the chapter-09 register and
`docs/arc42/adr/` found no status-output record. `visual-approval` policy
ownership remains in ADR-010; this change adds no new architectural decision.

```text
Architectural commitment: none — status output extends the existing CLI adapter in src/cli/status.rs and reports the existing policy reader result.
Real alternatives: report the effective policy in status output, or require the developer to read givn/config.yaml and config-lock.yaml directly.
Durable consequence: none — reversal removes one text line, one JSON field, and the documentation sentence, with no migration or external contract.
Existing-decision search: chapter 09 register and docs/arc42/adr/ have no status-output record; ADR-010 owns the visual-approval policy itself.
ADR action: CANONICAL_ARTIFACT
ADR target: docs/reference.md `givn status` row, with the rationale in design.md
```

`docs/arc42/06-runtime-view.md`, `docs/reference.md`, `README.md`, and
`assets/config.yaml.tmpl` are updated in place. The policy schema, lock schema,
and approval gate behavior stay unchanged.

---

## Status

STATUS: DONE
