# Change seed: migrate-visual-contract

Status: implemented in migrate-visual-contract

- Use-case IDs: `migrate-visual-contract`, `upgrade-a-project`
- Topic: `visual-interface-contract`
- Personas: `developer--primary-user`, `givn-maintainer--owner`
- Suggested start: third; depends on `visual-interface-contract` (and may run after `visual-approval`)
- Handoff: ready for `/givn-propose`

## Accepted decisions

### Inherited visual contract decisions from the topic

- Context: a migration targets the confirmed durable visual contract; it must
  not introduce a second layout or drop the screen/state reference model.
- Options:
  1. **Target the confirmed contract: screen/state-level references, three
     durable artifacts under `docs/design/`, generated diff plus archive
     promotion.**
     In practice: a migrated project gains `tokens.json`,
     `docs/design/screens/<screen>.md`, embedded references, and normal
     `visual-diff.md`/archive promotion.
     Gain: one consistent contract for migrated and new projects.
     Cost: one migration change per existing project.
  2. **Keep the legacy evidence layout after migration.**
     Gain: no migration work.
     Cost: canonical references remain scattered in archive history;
     rebuilds cannot preserve UI.
- Chosen: **target the confirmed contract**. Rejected: keeping the legacy
  layout because it defeats the purpose of migration.

## Open questions

### Q11 — How do existing projects migrate to the new contract?

- Blocks: upgrade behavior, gate activation, and the migration change seed's
  behavior.
- Context: none of `duty2cal`, `watn`, or `flugplaner` has
  `docs/design/tokens.json` or `docs/design/screens/<screen>.md`; all use
  `evidence/visual/<scenario-slug>/...`; `watn` uses `transcript.txt`; `ise`
  is off for `duty2cal` and `watn`, on for `flugplaner`. A hard cutover would
  break their next change.
- Question: how does an existing project migrate to the declared user
  interfaces and the new visual contract without breaking its current
  workflow?
- Options:
  1. **Legacy path until a deliberate migration change declares user
     interfaces and introduces tokens, screen descriptions, visual reference
     steps, and baseline references; upgrade only reports an advisory.**
     In practice: `givn upgrade` leaves the project working; one migration
     change adds `interfaces: [web]`, `tokens.json`, `screens/plan-form.md`,
     imports `docs/screenshots/*.png` as baselines, and then strict gates
     apply.
     Gain: no forced rewrite; migration is reviewable and bound to a change.
     Cost: a migration change per existing project; two layouts coexist in
     givn code until migration completes.
  2. **Upgrade automatically scaffolds tokens and screen stubs.**
     Gain: less manual migration.
     Cost: givn would invent design content from old evidence; may produce
     wrong baselines and hides drift; agent could still disable by removing
     files.
  3. **Hard cutover with the new givn version.**
     Gain: one layout.
     Cost: existing projects fail their next check until migrated.
- Resolution: open.
