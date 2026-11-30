# Development record and report

Givn keeps a local journal of the work it observes and turns it into one
self-contained HTML report. This guide covers the record settings, the report
screens, and analytics over the raw JSONL store.

The record is **local runtime state**, written to `givn/history/events.jsonl`
and ignored by both backends. It never enters repository history. In a Git
project the tracked `.gitignore` carries a managed `# givn:begin:history` block
naming `givn/history/`, written by `givn init`, `givn skills sync`, and
`givn upgrade`; the worktree-local `.git/info/exclude` is also kept current on
every record write. It may contain sensitive content; it is not a
privacy-filtered or redacted store. The report is
one HTML file with no server, no network access, and no third-party JavaScript.

## Screens

The report of a change reads top to bottom: the change or topic and current state, six
KPI tiles, the workflow phase stack, then the statistics. Opening a phase
reveals its vertical time axis, one lane per recorded session side by side, and
the selected lane's log. Every phase has a Fit / 1 h / 15 m zoom. The linked
ideation group, when the change's proposal or seed names an existing topic,
sits above the change workflow with its own ideation phases and totals.

![Desktop development report: current state, KPI tiles, and the nine workflow phases with their durations, lanes, and statistics.](development-report-desktop.png)

*Desktop: current state, KPI tiles, the workflow stack, and each phase's lanes.*

![Mobile development report: current state, two-column KPI tiles, and the workflow phase stack.](development-report-mobile.png)

*Mobile: one column, two-column KPIs, full-width phase cards, and lanes scrolling horizontally inside a card.*

The screenshots use a demonstration change with seeded record data; the layout
and interactions are the product's own.

## Generate and read the report

```sh
givn timeline --change <id>            # one change
givn timeline --topic <id>             # one ideation topic
givn timeline                          # project report
givn timeline --change <id> --out path/to/report.html
```

The command writes `givn/history/reports/<change-or-topic-or-project>.html` by default, prints the
path, opens nothing, and records nothing. The file is self-contained: open it
directly in a browser; there is no port and no network request. A report of an
archived change renders without a live state; a linked topic with no recorded
entries states that instead of inventing phases.

The current state in the header is the change's derived state (stage label,
current workflow phase, next required artifact, task progress) at render time.
The topic report uses the ideation workflow (`frame`, `personas`,
`event-storming`, `use-case-definition`, `use-case-elaboration`, `handoff`).

## Settings

The capture control lives in `givn/config.yaml`:

```yaml
record:
  mode: on        # on (default) | off | full
```

| Mode | What is recorded | Notes |
|---|---|---|
| `on` (default) | Bounded metadata and the full question text: commands, phases, hooks, steps, revisions, turns, tool calls, subagent spans, waits, usage, cost, context, and reported metadata. Labels ≤ 120 chars, text metadata ≤ 240, error text ≤ 1,000, question text ≤ 4,000. No complete LLM-facing tool content. | The default when the key is absent or unreadable; an invalid value falls back to `on` with one warning. Labels, paths, prompts, and error text can still be sensitive. |
| `off` | Nothing new: no entry, no pending state, and no record-side ignore write. | Absolute: `givn history ingest --with-full-content` is ignored with one warning and exit 0. Existing entries remain. |
| `full` | `on` plus complete LLM-facing content: tool input/output, assistant/thinking text, user prompts, compaction summaries, plan content, subagent transcript excerpts. | Capped at 64 KiB per field and 256 KiB per entry; the store keeps every byte. Content is unfiltered: enable it deliberately. |

Lowering the mode keeps entries already captured; it never purges. `givn
upgrade` preserves the key. The intake enforces the mode and every bound, so a
stale reporter cannot turn content capture on by sending content.

### Sensitivity and retention

Recordings are local and git-ignored, not private. Even the default `on` mode
keeps command lines, file paths, error text, session labels, and full question
text; `full` adds unfiltered tool input/output, prompts, and assistant text. A
credential that appears inside captured work travels with that work. There is no
redaction, encryption, access-control, or filtering guarantee, and no retention
policy: the append-only store grows until the project removes it. Do not commit
`givn/history/`, do not publish it, and treat it as sensitive as the work it
records.

Recording is best-effort. Reporters use bounded waits and buffers; a slow or
failed helper is killed or abandoned after its deadline, and the agent action
continues. A failed write, flush, or rejected payload warns and is counted, but
never changes the outcome, exit code, or timing guarantee of the primary work.

Inspect the resolved setting:

```sh
givn history settings          # record mode: on (source: default)
givn history settings --json   # {"mode":"on","source":"default"}
```

`source` is `config` when `record:` names a valid mode and `default` otherwise.
The query is a read view: it appends no record entry. Reporters ask the same
question once per session and treat a failed query as `on`.

The report command's own settings are its flags: `--change`, `--topic`, and
`--out` (default `givn/history/reports/<change-or-topic-or-project>.html`). Reading the report and
the record (`givn history`, `givn history --json`) never records.

The record contains, per line: `schema`, `id`, `at` (UTC), `scope`
(`change|ideation|project` + id), `source` (`givn|agent`), `kind`, `name`,
`label`, `duration_ms` (may be absent), `outcome`, `session` (nullable),
`parent`, and `data` (kind-specific facts such as `usage`, `cost`,
`context_size`, `tool_call_id`, `error`, `agent/subagent`, `question`, and
`content` only in `full`).

## Harness metadata support

The first symbol is what the installed harness exposes; the second is what
Givn's reporter records today: `✓` available/recorded, `◐` partial, `—`
absent/not recorded. Sources: the four harness inventories and the current
generated reporters.

| Field | omp 18.11.3 | Claude Code 2.1.266 | opencode 2.0.26 | Maki 0.7.0 |
|---|---|---|---|---|
| Turn index / count | ✓✓ | ◐— (`num_turns`/`prompt_id`; no hook index) | ◐— (derived from message seq) | —— (`num_turns` counts model round-trips, not turns) |
| Stop reason | ✓✓ | ✓— (assistant transcript/headless, not recorded) | ✓✓ | ✓✓ |
| Model | ✓✓ | ✓✓ (transcript) | ✓✓ | ◐◐ (TUI-only; headless may omit) |
| Cost | ✓✓ | ◐✓ (transcript cost-state) | ✓✓ | ✓✓ |
| Context size / window | ✓✓ | ◐— (statusline/transcript, not parsed) | ◐— (window only; used context derived) | ✓✓ |
| Session title | ✓— (session API only, not recorded) | ✓— (`SessionStart` title not parsed) | ✓✓ | ✓✓ (`SessionTitleChanged` names the lane) |
| Transcript path | ✓— (session manager, not recorded) | ✓— (used for usage/cost, not recorded) | ◐— (export only) | —— |

The table is the durable copy of the archived design's per-harness
availability matrix, with the second symbol taken from the implemented
reporters. Re-verified with fresh harness probes on 2026-10-17 (omp 18.11.3,
Claude Code 2.1.266, opencode 2.0.26, Maki 0.6.3): Claude exposes its stop
reason in the assistant transcript and headless result (not in a hook, and not
recorded by Givn), and its cost is a transcript rollup; opencode derives its
turn index and used context and exposes a transcript only through an export;
Maki's `num_turns` counts model round-trips, not turns. The Maki column was re-verified against 0.7.0 on 2026-11-01: session titles are recorded from `SessionTitleChanged`, question answers and full-mode tool output are read from `tool_result` blocks, each subagent is recorded once, and a subagent's own transcript contributes its tool calls under its own session. Known capture gaps are
visible in that second symbol: omp and Claude do not record the session title or
transcript path their surfaces expose; Claude's partial context signal is not
parsed; Maki's session title exists only as a wait label, and its headless turns
may omit the model.

For report data, **omp is the richest choice**: every turn-level field the
report renders (index, stop reason, model, cost, context size/window) is present,
plus tool call ids, subagent lifecycle, retries, and permission waits. Claude
Code is strongest for subagent, permission, wait, and content detail but lacks a
turn index, and its stop reason and cost are transcript/result reads it does
not record, as are title and context; opencode is a solid middle ground with
stop reason, model, cost, and title, though its turn index and used context are
derived; Maki supplies stop reason, cost, context, and round-trips, with the
headless gaps and the missing `task`-tool subagent span (`R-90`). Question text
is always captured by all four; per-subagent tool attribution remains
session-based (`R-93`).

All four reporters are best-effort and bounded: they hold a bounded buffer, use
a short helper deadline for settings/intake, warn and count dropped events, and
never block or fail the agent action they observe. A missing measurement is
rendered as unavailable, not as zero.

## Analytics on the JSONL store

The store is one JSON object per line at `givn/history/events.jsonl`. It is
local and ignored; **never commit it**. Each line carries `id`, `at` (UTC),
`scope` (`change|ideation|project` + id), `source`, `kind`, `name`, `label`,
`duration_ms` (may be absent), `outcome`, `session`, `parent`, and `data`
(kind-specific: `usage`, `cost`, `context_size`, `tool_call_id`, `error`,
`agent/subagent`, `question`, and `content` only in `full` mode).

Five traps before summing:

- `duration_ms` is measured; absent is not zero.
- Durations overlap: a turn overlaps its tools and subagent spans. Sum one kind,
  or use a phase's wall time, never all kinds together.
- The recorder records its own intake commands (`history ingest`,
  `history harness-hook`). Exclude them for work analytics.
- Token fields are per turn; `usage.input`, `usage.output`, and
  `usage.reasoning` are incremental, while `context_size` repeats the context
  each turn. Do not sum `context_size` as unique tokens.
- Cost is reported by the harness for a turn, not computed by Givn. A turn
  without a measured cost is unavailable, not zero, and values from different
  harnesses or providers are not comparable without checking their accounting.

Two `jq` recipes cover the common ad-hoc questions; add filters as needed.

**Where did the measured time go, by kind?**

```sh
jq -s 'group_by(.kind)
  | map({kind:.[0].kind, n:length, s:((map(.duration_ms // 0)|add)/1000|floor)})
  | sort_by(-.n)' givn/history/events.jsonl
```

**Which single steps took longest, ignoring the recorder's own commands?**

```sh
jq -s 'map(select(.duration_ms != null
    and ((.kind=="command" and ((.label//"")|test("^history (ingest|harness-hook)\\b"))) | not)))
  | sort_by(-.duration_ms) | .[:5]
  | .[] | [((.duration_ms/1000*10|round)/10), .kind, (.name//"")]
  | @tsv' -r givn/history/events.jsonl
```

## See also

- [Architecture, chapter 8.25](arc42/08-crosscutting-concepts.md) — the record's ownership, capture limits, and report packaging.
- [Design system](design/design-system.md) — the report's tokens, primitives, breakpoints, and reference views.
- [CLI and configuration reference](reference.md) — command flags and every configuration key.
