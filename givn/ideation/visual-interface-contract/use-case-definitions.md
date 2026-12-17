# Use Case Definitions: visual-interface-contract

Cut from `eventstorming.md` (stable event IDs). Existing permanent use cases
keep their IDs, levels, and contracts; this topic defines their delta plus
the new use cases and capabilities. Levels: `!` user goal (change-sized),
`+` summary, `-` subfunction (never becomes a use case). Every event has
exactly one owner; "Consumes" lists inclusion or observation, not ownership.
`[Qn]` marks a definition whose behavior depends on an open question; the
marker names the question (see `questions.md`). Open questions are never
presented as decided.

Vocabulary: a project declares its `User interface`s (`web`, `tui`, `cli`,
`none`); a `Screen` owns a `Screen description` and canonical `Screen
reference`s per `Screen state` and `Screen capture size`; `@e2e` scenarios carry
`Visual reference step`s; review uses a `Visual diff report` and, when
required, a `Visual approval receipt`. All nine terms are confirmed (user,
2026-12-17).

## Summary table

| ID | Level | Status | Actors / personas | Goal (delta in italics) | Owns events | Consumes |
|---|---|---|---|---|---|---|
| `declare-user-interfaces` | ! | new, `[gated]` on Q10, Q11 | Developer (primary); Supporting: Givn (developer--primary-user, givn-maintainer--owner) | Declare the user interfaces of the project so the visual contract gates apply. *The declaration is a project-level list (`web`, `tui`, `cli`, `none`) frozen in the change lock; `web` and `tui` activate fail-closed visual gates, `cli` keeps transcripts, `none` exempts; unknown values refuse; projects without the key stay legacy.* | A1, A2, A3, G4 | — |
| `describe-screens` | ! | new, `[gated]` on Q12, Q13, Q14 | Developer (developer--primary-user, givn-maintainer--owner, external-contributor--open-source-consumer) | Describe the project's visual interface through durable screen descriptions and tokens. *Tokens live in `docs/design/tokens.json` and are linted; each screen has `docs/design/screens/<screen>.md` with embedded canonical references; the first UI change must establish the structure `[Q12]`; removed screens/descriptions leave no orphans `[Q13]`; motion and interaction requirements live in the description `[Q14]`.* | B1, B2, B3, B4, B5 | A1-A3 |
| `migrate-visual-contract` | ! | new, `[gated]` on Q11 | Developer (developer--primary-user, givn-maintainer--owner) | Migrate an existing project to declared user interfaces and a durable visual contract. *One migration change declares the user interfaces, introduces tokens, screen descriptions, visual reference steps, and imports existing screenshots as baseline references once `[Q11]`.* | G1, G2 | A1-A3, B1-B3, C2, D1-D5, E2 |
| `create-change` | ! | existing, modified, `[gated]` on Q10, Q12 | Developer; Supporting: Authoring agent (developer--primary-user, agent--technical-role, givn-maintainer--owner) | Create a change ready to carry from intent to executable specification. *The visual design contract is fail-closed for declared `web`/`tui`; affected screens and states must have visual reference steps; a rebuild decision never records visual-none `[Q10]`; a visual rebuild difference is classified as a Rebuild finding.* | C1, C2, C3, C4, F1, F8 | A1-A3, B3, B4, D1 |
| `verify-change` | ! | existing, modified, `[gated]` on Q8, Q9, Q13 | Developer; Supporting: Reviewer (developer--primary-user, agent--technical-role) | Check a change for structural validity, applicable verification evidence, and completed review without treating advisory structural matches as proof or blockers. *Visual reference completeness is fail-closed; a visual diff report shows before/after references; a configured human approval requires a TTY receipt bound to the visual evidence digest `[Q8][Q9]`; removed references are checked `[Q13]`.* | D1, D2, D3, D4, D5, D6 | C1-C4, B3, B4 |
| `archive-change` | ! | existing, modified, `[gated]` on Q13 | Developer (developer--primary-user, givn-maintainer--owner) | Archive a completed change with proven publication. *The visual gate and configured approval receipt must hold; approved screen references replace the canonical targets under `docs/design/screens/`; archive keeps its copy and leaves no orphan references `[Q13]`.* | E1, E2 | D2-D6 |
| `configure-ise` | ! | existing, modified | Developer; Supporting: Authoring agent (developer--primary-user, givn-maintainer--owner) | Declare the boundary between the Specification and the Source code in the Ise configuration. *While `ise` is effective, `docs/design/**` is in `keep:` and is readable by a clean-room rebuild.* | E3 | A1-A3 |
| `rebuild-in-working-tree` | ! | existing, modified, `[gated]` on Q8, Q9, Q14 | Developer; Supporting: Agent; Supporting: Independent verifier (developer--primary-user, agent--technical-role, givn-maintainer--owner) | Rebuild replaceable source in the project working tree from the Specification, and confirm that the Specification and the End-to-end tests stayed unchanged while the source was replaced. *The retained `@e2e` suite re-records every canonical screen reference; completeness is checked even with `Behavior change: none`; the visual diff compares frozen references against fresh references; configured human approval gates `adopt` `[Q8][Q9]`; canonical references stay frozen and differences become findings; interaction/animation checks follow the screen description `[Q14]`.* | F2, F3, F4, F5, F6, F7 | E3, B1-B4, C1-C4, D2-D6 |
| `upgrade-a-project` | ! | existing, modified, `[gated]` on Q11 | Project maintainer; Supporting: Authoring agent (developer--primary-user, givn-maintainer--owner) | Cross a supported release gap with reviewable managed revisions, preserving user-owned content and accurately reporting recovery from a committed checkpoint. *A legacy project without declared user interfaces keeps the legacy path and gets an advisory; upgrade never forces migration `[Q11]`.* | G3 | A1-A3 |
| `initialize-project` | ! | existing, modified | Developer; Supporting: Authoring agent (developer--primary-user, givn-maintainer--owner) | Set up a Givn project and its agent integrations. *Initialization records the declared user interfaces (through `declare-user-interfaces`) and seeds `docs/design/**`; a library or API project can declare `none` and stays exempt.* | — | A1-A3 |
| `author-change` | + | existing, unchanged contract | Developer; Authoring agent (developer--primary-user, agent--technical-role) | Set up a Givn project and create changes with the guidance to carry them from intent to executable specification. *No direct delta; the visual contract delta lives in its children `initialize-project`, `create-change`, and the new `declare-user-interfaces`/`describe-screens`.* | — | — |
| `maintain-project` | + | existing, unchanged contract | Project maintainer (developer--primary-user, givn-maintainer--owner) | Keep a project's documentation and managed files current across releases. *No direct delta; the visual contract delta lives in `upgrade-a-project` and `migrate-visual-contract`.* | — | — |

## `declare-user-interfaces` (new, `[gated]` on Q10, Q11)

- Goal: declare the user interfaces of the project so the visual contract
  gates apply.
- Level: `!`; Actors: Developer (primary), Supporting: Givn.
- Precondition: an initialized Givn project.
- Boundary: the project-level declaration and the effective gate selection,
  including legacy and non-UI exemptions. It owns A1-A3 and G4. The durable
  visual artifacts themselves are `describe-screens`; migration is
  `migrate-visual-contract`; upgrades report compatibility through
  `upgrade-a-project`.
- Behavior to elaborate:
  - Declaration values are `web`, `tui`, `cli`, `none`, as a list for
    hybrids (`[cli, web]`); the exact key and file are Q10 (open); an unknown
    value refuses (A1, A3).
  - The declaration is frozen in the active change's config lock; no
    mid-change edit switches the gates (A1).
  - A project without the key stays on the legacy path; givn reports an
    advisory and never silently activates strict gates (A2, G3).
  - `web` and `tui` activate fail-closed visual contract gates; `cli` keeps
    the transcript contract; `none` exempts libraries, APIs, and machine-only
    tools (A3, G4).
- Stakeholders: developer--primary-user (predictable gates, no forced
  migration), givn-maintainer--owner (one explicit source of gate selection).

## `describe-screens` (new, `[gated]` on Q12, Q13, Q14)

- Goal: describe the project's visual interface through durable screen descriptions and tokens.
- Level: `!`; Actors: Developer.
- Precondition: the project declares a user interface containing `web` or
  `tui` (or the change that makes it effective).
- Boundary: the durable visual contract under `docs/design/`: tokens,
  global rules, screen descriptions, and the structural requirement for the
  first UI change. It owns B1-B5. Visual-reference-producing steps are
  `create-change`; review and promotion are `verify-change` and
  `archive-change`.
- Behavior to elaborate:
  - Tokens live in `docs/design/tokens.json`; `design-system.md` carries
    global rules without repeating token values; `givn lint` validates
    schema, contrast, reduced-motion, and terminal sizes (B1, B2).
  - Each screen owns `docs/design/screens/<screen>.md` with hierarchy,
    layout per screen capture size, overlays, focus/keymap, motion, and
    embedded canonical references (B3, B4).
  - A fresh `web`/`tui` project establishes tokens, the design system, at
    least one screen description, and at least one visual reference step
    before a `Visual change: none` change can pass [Q12] (B5).
  - A renamed or removed screen, state, or reference leaves no orphan file
    and no dead link [Q13] (B3, B4).
  - Interaction and animation requirements are stated in the screen
    description and E2E assertions, or tighter evidence is decided [Q14]
    (B3).
- Stakeholders: developer--primary-user (one authoritative visual source;
  readable handbuch), external-contributor--open-source-consumer (plain
  Markdown and images without givn), givn-maintainer--owner (no duplicated
  facts).

## `migrate-visual-contract` (new, `[gated]` on Q11)

- Goal: migrate an existing project to declared user interfaces and a
  durable visual contract.
- Level: `!`; Actors: Developer.
- Precondition: an existing project without declared user interfaces or
  durable visual artifacts.
- Boundary: the one deliberate migration change and the one-time baseline
  import. It owns G1 and G2; declaring the interfaces, describing screens,
  and the normal review/archive flow are consumed from their own use cases.
- Behavior to elaborate:
  - The migration change declares the user interfaces, adds tokens,
    screen descriptions, and visual reference steps; the declaration is
    frozen in the change's config lock (G1).
  - Existing archived screenshots or `docs/screenshots/` seed the first
    canonical references once; the import is reviewed and approved like any
    visual change; the legacy evidence layout stops being required after
    migration [Q11] (G2).
- Stakeholders: developer--primary-user (no forced rewrite; reviewable
  migration), givn-maintainer--owner (two layouts coexist honestly until
  migration).

## `create-change` (existing, modified, `[gated]` on Q10, Q12)

- Goal unchanged; the design and change-creation flow gains the visual
  contract and rebuild obligations.
- Capability statuses:
  - `visual-design-contract` modified: the Visual Design Contract is
    fail-closed against the declared user interfaces; a `web`/`tui` change
    cannot omit it or declare `Interface: none`; a backend-only change may
    declare `Visual change: none` with reason; a rebuild never declares
    `Visual change: none` [Q10] (C1).
  - new capability `visual-reference-step`: the delta feature carries
    `Then record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.<ext>"`;
    lint/check requires one for every affected screen state; fresh projects
    need at least one [Q12] (C2, C3).
  - design-review gate checks the fail-closed contract, tokens, screen
    descriptions, and visual reference steps before sign-off (C4).
  - `ise-rebuild-decision` modified: a `web`/`tui` rebuild records the visual
    verification obligation (F1).
  - `rebuild-finding` modified: a visual difference is classified with the
    existing four outcomes before any fix (F8).
- Boundary: change authoring and its design/check phase. Visual reference execution
  is owned by `verify-change`/`rebuild-in-working-tree` through the project
  harness; the durable descriptions are `describe-screens`.
- Stakeholders: developer--primary-user (no silent omission of the visual
  contract), agent--technical-role (deterministic step path and checks).

## `verify-change` (existing, modified, `[gated]` on Q8, Q9, Q13)

- Goal unchanged; the verification evidence and review gate gain visual
  reference completeness, the visual diff report, and configurable human
  approval.
- Capability statuses:
  - `visual-review-gate` modified: the E2E harness records screen
    references into `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.<ext>`;
    completeness checks every visual reference step, validates image
    dimensions/header, refuses duplicates, and never writes `docs/design/`
    during the change (D1, D2).
  - new capability `visual-diff-report`: generates `visual-diff.md` with
    before (`docs/design/screens/...`) and after
    (`evidence/visual/screens/...`) links for every affected screen state
    and screen capture size (D3, D4).
  - new capability `visual-approval`: when approval is configured
    required, `givn visual approve --change <id>` runs at a TTY and writes a
    `Visual approval receipt` bound to the visual evidence digest; archive
    recomputes it and refuses stale or missing receipts [Q8][Q9] (D5, D6).
  - removed references are listed and checked [Q13] (D2, D3).
- Boundary: evidence checks, diff report, and approval verification.
  Producing references is the project harness; promotion is
  `archive-change`; durable descriptions are `describe-screens`.
- Stakeholders: developer--primary-user (readable before/after review),
  agent--technical-role (fail-closed deterministic checks).

## `archive-change` (existing, modified, `[gated]` on Q13)

- Goal unchanged; archive publication promotes approved screen references
  into the durable contract.
- Capability statuses:
  - `archive-proof` modified: archive requires the visual gate and
    configured approval receipt; approved screen references from
    `evidence/visual/screens/**` replace matching targets under
    `docs/design/screens/**`; archive keeps its own copy; removed or renamed
    screens leave no orphan references [Q13] (E1, E2).
- Boundary: archive gate and promotion. The diff report and approval are
  `verify-change`; screen descriptions are `describe-screens`.
- Stakeholders: developer--primary-user (one canonical home after archive),
  givn-maintainer--owner (archive proves publication).

## `configure-ise` (existing, modified)

- Goal unchanged; while `ise` is effective the durable visual contract is
  explicitly retained.
- Capability status: `ise-config` modified: `docs/design/**` is included in
  `keep:` (seed or configuration), readable as the Specification by a
  clean-room rebuild, and guarded by `givn ise check` (E3).
- Boundary: the Ise boundary and retention. Rebuild execution and
  verification are `rebuild-in-working-tree`.
- Stakeholders: developer--primary-user (rebuild can read the visual
  contract), givn-maintainer--owner (specification boundary explicit).

## `rebuild-in-working-tree` (existing, modified, `[gated]` on Q8, Q9, Q14)

- Goal unchanged; a rebuild proves the visual interface from the retained
  Specification and E2E suite.
- Capability statuses:
  - new capability `verify-rebuild-visuals`: the rebuilt context reads
    tokens, design system, screen descriptions, and canonical references
    from the Specification; the retained `@e2e` suite re-records every
    canonical screen reference; completeness fails if one is missing; a
    visual diff compares frozen references against fresh references even
    when `Behavior change: none`; configured human approval gates `adopt`
    [Q8][Q9] (F2-F6).
  - `check-frozen-specification` unchanged: `docs/design/**` stays frozen
    in `keep:`; canonical references are not overwritten by re-recorded
    images; adopt keeps frozen references; a difference is a `Rebuild
    finding` (F7).
  - interaction and animation requirements from the screen description and
    E2E assertions cover behavior [Q14] (F3, F5).
- Boundary: rebuild execution, re-recording, rebuild diff, approval, and
  outcome. The rebuild design decision is `create-change`; finding
  classification is `create-change/rebuild-finding`.
- Stakeholders: developer--primary-user (rebuild preserves the interface),
  agent--technical-role (enumerable requirements and fail-closed checks),
  givn-maintainer--owner (frozen Specification honesty).

## `upgrade-a-project` (existing, modified, `[gated]` on Q11)

- Goal unchanged; an upgrade never breaks or silently migrates legacy
  projects.
- Capability status: `apply-a-managed-upgrade` modified: a project without
  declared user interfaces keeps the legacy evidence layout and gate
  behavior; the upgrade reports an advisory and does not force migration
  [Q11] (G3).
- Boundary: crossing release gaps. Migration itself is
  `migrate-visual-contract`.
- Stakeholders: developer--primary-user (upgrade safety), givn-maintainer--owner
  (truthful migration path).

## `initialize-project` (existing, modified)

- Goal unchanged; initialization records declared user interfaces and
  seeds `docs/design/**`.
- Capability status: `initialize-a-project` modified: `givn init` asks for
  and records the user interface declaration through
  `declare-user-interfaces`; a library/API project may declare `none` and
  stays exempt; `docs/design/**` remains in the Ise seed.
- Boundary: initial setup. Gateway selection and persistent declaration are
  `declare-user-interfaces`; durable visual artifacts are `describe-screens`.
- Stakeholders: developer--primary-user (clear first setup), givn-maintainer--owner
  (one declaration source).
