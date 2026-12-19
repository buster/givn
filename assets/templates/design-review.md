# Design Review: {{CHANGE_ID}}

Review kind: self-review
Author: <author id>
Reviewer context: <reviewer id>

## Design review log

The table is the scannable index; the full record for each question is
written in a per-question block below it. The `Question` cell holds the short
title, not the whole record.

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | | | |

### Q1 — <short title in domain language>

- Status: open | closed <date> (<decider>)
- Blocks: <the decision or work item this question blocks, one line>
- Context: <why the question exists — the problem, the constraints, and what
  changes depending on the answer, 2-5 sentences>
- Question: <full standalone question>
- Recommended: <the recommended answer, with its reason>
- Options:
  1. **<option name>** — <what it means>
     In practice: <concrete example of what the user sees or the system does>
     Gain: <what improves>
     Cost: <what gets harder or is given up>
- Resolution: **<chosen option>** because <reason>. Rejected: <option>
  because <reason>; <option> because <reason>.

## Resolved by codebase exploration

Items answered without user input by exploring the existing codebase.

| Branch | Finding |
|---|---|
| | |

## Open questions

Questions that could not be resolved and were flagged explicitly.

| # | Question |
|---|---|
| | |

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | | |
| Typed Includes / Extends relationships | | |
| Confirmed Persona coverage | | |
| Actor and Persona distinction | | |

### Persona review

One row per confirmed persona, recording the relevance and the evidence. A
visual design contract for a rendered interface requires at least one confirmed
Persona; `Interface: none` is exempt from the `PERSONAS:` gate. When no persona
is confirmed, record the reason. A change with visible user or CLI text output
names relevant Personas when they inform the design, without an artificial
`PERSONAS:` entry for `Interface: none`.

| Persona | Relevance | Evidence |
|---|---|---|
| | | |

## Architecture documentation (arc42) check

N/A if the arc42 addon is not enabled (`addons.arc42` in `givn/config.yaml`).
Otherwise, read `arc42.md`'s full 12-row assessment once. Confirm every row
carries an explicit Yes/No and a reason, then open only the chapters marked
"Yes" — this is one check, not a second 12-row derivation:

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| | | | |

- [ ] Every row in `arc42.md` carries an explicit Yes/No and a reason; no
      "No" without a reason and no omitted row.
- [ ] Every chapter marked Yes was opened once and matches design.md, not
      placeholder or stale text.
- [ ] The design contains no architecture fact that requires a chapter marked
      "No"; an omission is a finding.
- [ ] Every qualified ADR candidate in design.md has a corresponding MADR entry
      in chapter 09; non-qualifying decisions name exactly one canonical target.
- [ ] Every actionable, unresolved MADR downside has a counterpart entry in
      chapter 11 (risks-and-technical-debt).
- [ ] Every ADR candidate uses the concise qualification recorded once in the
      change assessment and names its route-specific target; `Must be shared`
      is supporting evidence only. The ADR and this review do not repeat the
      assessment as another qualification worksheet.
- [ ] The first change that introduces arc42 established all twelve chapters;
      this change checks only its affected chapters.

## Design updates

Edits applied to existing artifacts as a result of design review.

| Artifact | Change summary |
|---|---|
| | |

## Small technical adjustments after sign-off

A small technical detail adjustment during implementation (a changed
step-definition file path, a renamed internal helper, an equivalent command
flag) that leaves observable behavior, external contracts, and component
interfaces unchanged is recorded directly in `design.md` and checked by the
final review; it does not un-gate design-review. A substantive plan change
(observable behavior, external contract, component interface, architecture
boundary, test framework or strategy) requires design-review again.

## Sign-off

- [ ] Every branch of the design tree has been walked.
- [ ] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [ ] All questions are resolved.
- [ ] `design.md` reflects any decisions reached during design review.
- [ ] `specs/**/*.feature` updated if any missing scenarios were identified.
- [ ] `givn lint --change {{CHANGE_ID}}` exits 0 or 2 (no parse errors).
- [ ] Architecture documentation (arc42) check completed above (or marked
      N/A because the addon is not enabled) — never left blank.

**DESIGN-REVIEW: PASS** <!-- change to FAIL if any question remains unresolved -->
