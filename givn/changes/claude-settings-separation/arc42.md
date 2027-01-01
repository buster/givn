# arc42 Documentation Update: claude-settings-separation

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, capability, or stakeholder changed; generated guidance stays skills-only. | |
| 2 | 02 architecture-constraints | No | No new constraint is introduced; the calculated-allowlist and target-ownership constraints stay unchanged. | |
| 3 | 03 context-and-scope | No | No new command, external interface, or user-facing surface; `rules:` already governs generated agent files. | |
| 4 | 04 solution-strategy | No | No strategy change; the existing tool-integration policy is applied to one more managed file. | |
| 5 | 05 building-block-view | No | No new module or building block; `skills::targets` keeps its responsibility and gains a policy-aware path helper. | |
| 6 | 06 runtime-view | No | No new command or sequence; `givn init` and `givn skills sync` keep their execution order. | |
| 7 | 07 deployment-view | Yes | The project footprint table named a fixed `settings.local.json` Claude registration. | The `.claude/` footprint row now names `.claude/settings.json` under `rules: versioned` and `.claude/settings.local.json` under `rules: local-only`, and states the other file is neither created nor modified. |
| 8 | 08 crosscutting-concepts | Yes | Section 8.7 defines where generated agent files and merged integrations are written under each `rules:` policy. | Section 8.7 now records the policy-selected Claude settings merge target and that the managed-upgrade allowlist stages only the shared file under `versioned`. |
| 9 | 09 architecture-decisions | Yes | ADR-013 owns the generated agent integration destinations and is amended for the policy-selected Claude settings file. | The current-amendment row for ADR-013 in chapter 09 and the ADR file record the policy-selected Claude settings registration target and preserved user entries. |
| 10 | 10 quality-requirements | No | No new quality attribute or quality scenario; the behavior is covered by the delta specification and existing checks. | |
| 11 | 11 risks-and-technical-debt | Yes | Switching a project to `rules: versioned` leaves pre-existing hook entries in the local settings file, an actionable unresolved downside of the amended decision. | R-189 records the possible duplicate hook execution from stale `.claude/settings.local.json` entries and the manual remediation. |
| 12 | 12 glossary | No | No new domain term; file paths stay operational terms documented in the reference and internals glossary. | |

## Notes

```text
Architectural commitment: fixes which Claude Code settings file Givn owns and merges under each `rules:` policy, shared by skills sync, init reporting, managed-upgrade staging, and rule cleanliness.
Real alternatives: keep every hook registration in `.claude/settings.local.json` regardless of policy (status quo); always merge into `.claude/settings.json`; select the target by the active rules policy (chosen).
Durable consequence: reversal requires coordinated changes across sync, init reporting, the managed-upgrade allowlist, and rule ignore entries, and projects that committed `.claude/settings.json` under versioned keep stale registrations until removed.
Existing-decision search: active register checked; ADR-013 owns generated agent integration destinations and has been amended for each target change; ADR-023 and ADR-072 own the managed-upgrade allowlist; no ADR records the `rules:` policy file selection.
ADR action: AMEND_ADR
ADR target: docs/arc42/adr/ADR-013-agent-integration.md
```

The amended ADR's actionable downside is recorded as R-189 in chapter 11. Diagrams
in the updated chapters remain Mermaid; no ASCII art was added.

---

## Status

STATUS: DONE
