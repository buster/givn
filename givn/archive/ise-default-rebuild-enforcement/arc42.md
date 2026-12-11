# arc42 Documentation Update: ise-default-rebuild-enforcement

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | Yes | The working-tree rebuild capability gains an enforced default; the capability table must not describe the rebuild as advisory-only. | Added the `default_rebuild: true` enforcement phrase and the rebuild-versus-skip distinction to the working-tree rebuild row. |
| 2 | 02 architecture-constraints | Yes | The binary owns a new non-deactivatable gate over the change record and the development record, with its own project-and-lock opt-in. | Added TC-55 for the additional opt-in, per-target removal, latest clean, Givn-recorded evidence, token, recording mode, fresh-context proof, and skip-confirmation contract. |
| 3 | 03 context-and-scope | Yes | The CLI surface gains `givn check design` enforcement, the `implement` instruction id, and archive refusals; the `givn/ise.yaml` guidance is no longer wholly advisory. | Updated the technical context and scope entries for the enforced guidance, the rebuild/skip distinction, and the new instruction id. |
| 4 | 04 solution-strategy | Yes | The strategy paragraph that separates the rebuild values says the guidance executes nothing; `default_rebuild: true` now gates the lifecycle. | Updated the strategy paragraph to name the enforced default, the event-log evidence for a rebuild, and the reviewed confirmation for a skip. |
| 5 | 05 building-block-view | Yes | A new `ise::enforcement` module and the extended guidance renderer are building blocks. | Added the enforcement module and its responsibility; extended the ISE and instructions rows. |
| 6 | 06 runtime-view | Yes | New runtime flows: the project-and-lock opt-in, the enforced design check, the tasks preflight, the latest-clean review/archive evidence check, the instance token, recording mode, and the change-first `implement` alias. | Added 6.22 with the lock baseline, inactive/active branches, the four call sites, per-target and latest-clean evidence, and the refusals. |
| 7 | 07 deployment-view | No | No packaging, installation, or runtime footprint change; the gate ships in the same binary. | |
| 8 | 08 crosscutting-concepts | Yes | The Ise section must state the project-and-lock opt-in, per-target removal, latest-clean selection, recording mode, and how the token binds the evidence; the opening "no rebuild record" sentence is stale. | Extended 8.29 with lock baseline, per-target and latest-clean evidence, recording mode, token, and evidence limits; corrected the opening sentence. |
| 9 | 09 architecture-decisions | Yes | ADR-010 records `default_rebuild` as advisory and states that no gate reads it; ADR-028's mandatory-member list does not name the new gate. | Amended ADR-010's current amendment and register entry with the enforced semantics; extended ADR-028's current-member list and the chapter 09 register. |
| 10 | 10 quality-requirements | Yes | The gate is a new verifiable quality scenario under contract clarity and reliable evidence. | Added QC-16. |
| 11 | 11 risks-and-technical-debt | Yes | The best-effort event log, targeted evidence entries, the change-instance token, per-target/latest-clean limits, recording-off behavior, and the reviewed skip exception are actionable limits. | Added one risk row and the mitigation; no blanket recording expansion. |
| 12 | 12 glossary | Yes | `Ise guidance`, `Rebuild execution`, and the new rebuild and skip records change the vocabulary. | Distinguished the three-axis `Ise rebuild decision` from the enforced `Rebuild decision`; updated `Ise guidance` and `Rebuild execution`; added `Rebuild skip confirmed`. |

## ADR qualification

ADR action: AMEND
ADR target: `docs/arc42/adr/ADR-010-manifest-overlay.md`

- **Architectural commitment: yes, existing commitment.** ADR-010 owns the `givn/ise.yaml` guidance schema. The change keeps the schema and changes the meaning of `default_rebuild` from advisory to enforced when `ise` is effective.
- **Real alternatives: yes.** The proposal records the advisory-versus-enforced stance, the event-log evidence source, and the skip exception. Each shapes the lifecycle contract.
- **Durable consequence: yes.** Every change in an `ise`-effective project with `default_rebuild: true` must now record a `Rebuild decision` and its applicable evidence or reviewed confirmation before review and archive; reversal requires another guidance change and an ADR amendment.
- **Existing-decision search: ADR-010 and ADR-028.** ADR-010 records the guidance schema and the current "no gate reads it" sentence; no other ADR owns `default_rebuild`. ADR-028 owns the non-deactivatable mandatory-check boundary, and its current-member list must name the new gate. ADR-028 is amended only for that member list; the `default_rebuild` semantics live in ADR-010.

Route `AMEND`: extend ADR-010's `configure-ise-rebuild-guidance` amendment with the enforced `default_rebuild` semantics and the evidence-source choice; amend ADR-028's current-member list for the new gate. No new ADR is created and no ADR is superseded.

## Notes

- The enforcement is one opt-in predicate and one gate component; it does not add a schema, database, or new persistent store. With `ise` off the new code returns before reading `givn/ise.yaml`; with `ise` on and `default_rebuild` false, absent, missing, or invalid, the surfaces and history stay unchanged. The hard-rule matrix is the regression evidence.
- The three-axis `Ise rebuild decision` remains the rebuilding record. The enforced `Rebuild decision: rebuild|skip` is a distinct `Decides D<n>` record; a rebuild records both, a skip records only the enforced record and no rebuild axis.
- `Rebuild decision: skip` is an exception with a non-empty reason and a matching `Rebuild skip confirmed` in design-review and review. It is not a `Rebuild finding` outcome.
- The development record remains best-effort. Only when opt-in is active and the command runs in a change scope, `ise clean` and `ise check` record one targeted evidence entry each. The gate requires Givn-source entries, a matching change-instance token, and turns a missing, incomplete, or insufficient record into a named refusal, not a pass. No blanket recording expansion and no new persistent store.
- The `implement` instruction id is an opt-in-only alias of the implementation-step guidance; it is not a new lifecycle artifact, does not appear in the known-id list when inactive, and does not change the generated skill's existing `givn instructions tasks` reference.
- `docs/reference.md` gains the `givn instructions implement` id. The final review records the README impact decision.
- The change-instance token is a minimal random marker under the active change, created only on the first opt-in clean evidence. It prevents accidental archived-id reuse; it is not a general history or workflow change and is not a security boundary.
- The evidence claim is limited to a non-empty clean at the base revision, a matching removed path for every declared target, the removed count, and a later frozen-set match. It does not prove implementation provenance, a rebuild run, a restored old implementation, or passing tests; the verification receipt and review cover behavior. The fresh-context record is a reference, not proof that the rebuild ran there or that the context was uncontaminated.
- Chapter 08 now says the addon has no separate rebuild record store and its targeted evidence lives in the development record. No Mermaid diagram changes in the durable chapters beyond the new runtime-view flow; the design carries the full flow diagram.

## Status

STATUS: DONE
