# Instruction: domain-modeling

Establish and enforce the domain language and durable structure of the project.
This is an active discipline, not a one-shot step: challenge fuzzy terms the
moment they appear, keep the project's glossary current, and keep the
structural model honest as the language crystallises. Design and specs must use
exactly the vocabulary in the glossary.

For every user-facing question, follow the effective policy from
`givn instructions dialog`; load it once per context before the first question.

## Use-case vocabulary

The selected use-case contract (`givn/specs/<usecase-id>/usecase.md`) is the
domain contract shared by
{{#if addons.knowledge}}
Kokomo discovery, proposal, specs, design, implementation, review, and archive.
{{else}}
ideation, proposal, specs, design, implementation, review, and archive.
{{/if}}
Keep its stable ID and exact terms throughout the change. Treat
confirmed Personas as stakeholder review lenses and Actors as interaction
roles; do not collapse the two or invent either one.

## Document ownership

{{#if addons.knowledge}}
In knowledge-base mode the sole vocabulary and structural authority is the
shared vault under `knowledge/` (see `givn instructions knowledge`). Read the
vault through vaultdb. `Term` (`knowledge/terms/TERM-*.md`) and `Persona`
(`knowledge/personas/PER-*.md`) are shared records: Givn may create or update them only
with `status: draft` and `confidence: assumed`; confirmation and promotion stay
with the human or Requirements Engineer. All other Kokomo-owned records are
read-only to Givn; a gap or change proposal goes through a `Feedback` record
(`knowledge/feedback/FB-*.md`) targeting Kokomo and shared domain records.
Do not create editable copies of vault records; any documentation view derived
from the vault is generated and read-only. Givn references Kokomo and shared
records by `[[ID]]`; Kokomo and shared records never link to Givn records.
{{else}}
Two durable documents have separate owners:

- `docs/glossary.md` is the sole vocabulary authority for domain terms.
  Givn-internal CLI, harness, and file-format terms belong in the technical
  reference, never in this domain glossary.
- `docs/domain-model.md` is the thin structural map.

Vocabulary belongs in the glossary. Structure belongs in the domain model.
Behaviour belongs to use-case contracts and specifications. Apply the three
checks before writing:

1. **Ownership** - what knowledge belongs in this document, and which existing
   source governs the rest?
2. **Added value** - does this section explain a boundary or relationship, or
   merely paraphrase scenarios?
3. **Change impact** - did this change alter the structure or an included
   explanatory view? If not, leave the model unchanged.

The domain model is not a rulebook. Link each relationship to its governing contract or specification rather than copy them. A rule that changes without a
structural change must not force a model edit. A no-op document edit, a
timestamp, or a boilerplate rewrite is not evidence of maintenance.
{{/if}}

{{#if addons.knowledge}}
Keep shared `Term` and `Persona` records honest as draft/assumed content when
Givn learns a gap; propose changes to Kokomo-owned records through `Feedback`
instead of editing them. Never invent structure to complete a diagram or
table. The locked collections and relation fields are defined in
`knowledge/CONVENTIONS.md`.
{{else}}
This includes maintaining the project's glossary inline and keeping the model
honest. The rule is to create it only when it is absent; do not invent structure to complete a
diagram or table.
{{/if}}

## Active discipline

- **Challenge generic or overloaded terms.** When conversation or the specs use
  a word that could mean many things ("list", "item", "user", "trip"), force a
  precise domain noun. When the name matters, do not choose it alone: describe
  the concept in one sentence, propose up to three candidate names with what
  each evokes and any collision it carries, and accept the user's own name.
  Example: "You wrote 'list'. The concept is 'the set of items one household
  plans to buy together'. Candidates: ShoppingList (the household's shared
  plan), Basket (short, but collides with the store's checkout basket). Which
  name should the record use, or what is yours?"
- **Name aggregates with domain nouns.** Every consistency boundary gets a
  domain noun as its root (`ShoppingList`, not `List`). If the natural name is
  a framework word, the naming is wrong.
- **Probe edge-case scenarios.** Stress-test a term with a concrete scenario
  that forces the boundary explicit (offline add, two phones, trip reset,
  reconnect).
- **Cross-reference with code.** Where code names exist, check they match the
  agreed terms. On disagreement, flag and resolve it here; do not leave spec
  and code diverging.
- **Update the glossary inline.** Capture a resolved term immediately, before
  moving on. Do not batch it to the end.
{{#if addons.knowledge}}
  Update `knowledge/terms/TERM-*.md` as a shared record; when Givn introduces
  or edits it, keep `status: draft` and `confidence: assumed`.
{{else}}
  Update `docs/glossary.md`.
{{/if}}

## Document lifecycle

{{#if addons.knowledge}}
- Read the vault; Givn may create or update shared `Term` and `Persona`
  records only with `status: draft` and `confidence: assumed`, and proposes
  changes to Kokomo-owned records through `Feedback`. Create a record only
  when the concept exists in established knowledge.
- Reuse the existing records across changes; never create a per-change copy.
- Fill records from established knowledge. Do not invent bounded contexts,
  aggregate boundaries, relationships, or external systems to complete a
  diagram or table.
- Distinguish established structure from a proposed model and from unknown
  structure. Name each unresolved structural question and what depends on
  resolving it. Do not let an assumption silently become project truth.
- A project may legitimately have one bounded context, no external system, or
  no aggregate-detail view. Do not require every supported notation type.
- Keep `terms/TERM-*.md` focused on vocabulary; link to `[[BC-*]]`, `[[AGG-*]]`,
  and `[[RULE-*]]` rather than copying structure into the term body.
{{else}}
- Create `docs/glossary.md` or `docs/domain-model.md` only when it is absent.
  `givn init` and `givn addons enable` scaffold them from the embedded
  templates; an existing file is project-owned and is never overwritten.
- On later changes, reuse the existing model. Do not overwrite it and never
  create a per-change copy. The durable document is never a per-change copy.
- Fill the model from established knowledge. Do not invent bounded contexts,
  aggregate boundaries, relationships, or external systems to complete a
  diagram or table.
- Distinguish established structure from a proposed model and from unknown
  structure. Name each unresolved structural question and what depends on
  resolving it. Do not let an assumption silently become project truth.
- A project may legitimately have one bounded context, no external system, or
  no aggregate-detail view. Do not require every supported notation type.
- Keep the glossary focused on vocabulary. Its definitions may link to the
  domain model for relationships or boundaries instead of describing those
  structures again.
{{/if}}

## Migration from an arc42 glossary

{{#if addons.knowledge}}
An older project may still carry term definitions in
`docs/arc42/12-glossary.md`. Migrate by agent direction, never by an automatic
rewrite: move each term into `knowledge/terms/TERM-*.md`, preserve wording and
ordering, keep surrounding knowledge in its owning record, and leave chapter 12
as a link to the vault convention with no definition table. Never silently drop
consumer-authored definitions. Do not present two unqualified authoritative
definitions.
{{else}}
An older project may still carry term definitions in
`docs/arc42/12-glossary.md`. Migrate by agent direction, never by an automatic
rewrite:

1. Create `docs/glossary.md` from the scaffold when it is absent.
2. Move every term entry from `docs/arc42/12-glossary.md` into the glossary;
   preserve their wording and ordering, and keep any surrounding knowledge that
   belongs to a use-case contract or the domain model.
3. Leave chapter 12 as a link to `../glossary.md` with no definition table.
   The final state is to leave chapter 12 as a link, not a second table.
4. Do not present two unqualified authoritative definitions. Complete the move
   before relying on the new glossary.

Never silently drop consumer-authored definitions. If a table is nonstandard
or mixed with structural material, separate vocabulary from structure and
record where the behavioural material now lives.
{{/if}}

## Glossary maintenance and term introduction

{{#if addons.knowledge}}
Record the agreed terms in `knowledge/terms/TERM-*.md` with their definition,
context, spec wording, code name, and Anti-terms (rejected synonyms). A Term
written or changed by Givn stays `status: draft` with `confidence: assumed`
until the human or Requirements Engineer confirms it. Keep behavioural
invariants in their governing `Rule` record and link it; the term record does
not become a second home for aggregates, boundaries, or events.
{{else}}
Record in `docs/glossary.md` the agreed terms with their definition, spec
wording, code symbol, and Anti-terms (rejected synonyms). Keep behavioural
invariants in their governing use-case contract or specification; the glossary
may name the term and link to that owner. It does not become a second home for
aggregates, boundaries, or lifecycle events.
{{/if}}

{{#if addons.knowledge}}
A term may become `confirmed` in `knowledge/terms/TERM-*.md` only when all
three exist:
{{else}}
A term may become `confirmed` in the legacy term record
(`domain-terms.md` in `givn-ideation`) only when all three exist:
{{/if}}

1. **Genus + differentia** - "a `<Term>` is a `<kind>` that `<distinguishes
   it>`". Example: "a Component interface is the callable surface at which one
   Component's implementation can be replaced".
2. **Contrast pair** - "`Term`, not `<near neighbour>`" with the distinction.
3. **One concrete domain sentence** using the term.

If the genus slot cannot be filled, the term is not ready. Example failure:
"a Substrate is a kind of ___" has no referent, so the underlying concepts
must be named separately. Generic words never qualify on their own: `list`,
`item`, `data`, `record`, `entity`, `node`, `object`, `manager`, `service`,
`handler`, `container`. Name the domain noun and give its contrast pair.

## Structural model

{{#if addons.knowledge}}
The durable model lives in the vault collections under `knowledge/`
(`bounded-contexts/`, `aggregates/`, `subdomains/`, `context-relationships/`, and
`interfaces/`). Query and traverse it through vaultdb; keep collection schemas
and relations aligned with `knowledge/vaultdb-schema.yaml` and
`knowledge/CONVENTIONS.md`.
{{else}}
The durable model lives at `docs/domain-model.md`; `givn init` writes the
scaffold from `assets/templates/domain-model.md`. Read that template for the
full shape. It defines these sections, in this order:

- `## Scope and modeling status` - stated in established structure, proposed
  model, or unknown terms, never planned behavior as implemented.
- `## Diagram notation and legend` - notation only, not part of the domain model.
  A Mermaid `flowchart TB` with `layout: elk` shows a `Collapsed consistency boundary`
  aggregate and an `External system`; shape, border, and labels carry meaning
  without color.
- `## Structural overview` - established names only, with every relationship
  individually traceable in the rendered view.
- `## Boundaries and responsibilities` - bounded-context and aggregate tables.
- `## Relationships` - each row links its Governing contract or specification.
- `## Open modeling questions` - unresolved structural questions only.

The legend is a separate section from the structural overview. A rendered-diagram review is required: open the rendered Mermaid result and inspect that
relationships remain individually traceable, labels are legible, contrast
survives the theme, and width fits the viewport; syntactically plausible Mermaid source is not evidence
of readability. Larger models use an overview plus focused diagrams.

Do not add lifecycle, event, policy, or aggregate-detail sections by default.
Add a focused section only when it provides a specific benefit. A domain
lifecycle may describe the *domain's own* observable states (for example open /
item added / item bought / trip reset) and link the governing rules rather than
copying them. Do not describe the givn change lifecycle as a domain lifecycle.
{{/if}}

## Review maintenance

Review and design-review check the owners, not a duplicate model:
{{#if addons.knowledge}}
vocabulary against the term records (`knowledge/terms/TERM-*.md`), structure
against the structural owner (`knowledge/` domain records), and behaviour
against the governing use-case contract and specifications. Ask whether the
change altered structure. If it did, update the model and review the rendered
view; if it did not, leave the model unchanged.
{{else}}
vocabulary against the term records (`docs/glossary.md`), structure against the
structural owner (`docs/domain-model.md`), and behaviour against the governing
use-case contract and specifications. Ask whether the change altered structure.
If it did, update the model and review the rendered view; if it did not, leave
the model unchanged.
{{/if}}

## Rules

- Stay in domain language. No class names, DB schemas, or framework types
  (except inside the `Code symbol` column).
- Derive everything from the proposal and specs; do not invent new behaviour.
- If a term is ambiguous, pick the interpretation the proposal supports and
  flag it. Do not leave it open for the design to guess.
- No generic nouns where a domain noun exists. `List` is a framework word;
  `ShoppingList`, `Entry` are domain words. Rename.
- One verb per action. List rejected synonyms explicitly in the anti-terms
  column.
- Keep the glossary short: one page that design, review, and implementation
  build on.
- One authoritative definition per term. When a term, schema, or governing
  rule changes, sweep README, glossary, ADRs, docs, tests, and code symbols for
  old values. Update them or mark them stale at their entry point.
- When a source must remain unmodified, add a dated stale note at its entry
  point and point to the operative source. Never leave two unqualified
  definitions.

Examples:

  authoritative: the current brief governs this change; the stale policy
    document carries a dated note pointing to it.
  sweep: a glossary names `TENANT_PRIMARY`, but the code uses a literal;
    rename or remove the symbol reference.
  sweep: a risk chapter says a migration backfills rows, but the design says
    it does not; correct the chapter before review.
