Feature: Instruction and skill guidance remains complete and machine-readable

  Scenario: Canonical E2E guidance rejects weaker interface evidence
    Given the canonical specs guidance is requested
    When an author reads the interaction and E2E policy
    Then the guidance requires primary assertions on the named real interface
    And the guidance rejects repository-only evidence for a higher-level interface
    And the guidance requires a real browser for browser UI interactions
    And the guidance treats an unresolved interface obstacle as a design gap

  Scenario: An author requests the canonical interaction and E2E guidance
    Given a Givn project with an active change
    When the author requests the specs instructions through the Givn CLI
    Then the CLI output contains the complete interaction and E2E policy
    And the CLI output no longer advertises retrieval commands

  @instruction-integrity
  Scenario: Design guidance requires the complete E2E setup record
    Given  a Givn project with an active change
    When  the author requests the design instructions through the Givn CLI
    Then  the guidance requires two tiered runners and the appropriate real interface driver
    And  bootstrap requires a project runner to execute the selected Gherkin features from GIVN_FEATURES
    And  bootstrap requires two tiered runners over the selected Gherkin features
    And  bootstrap requires fresh actual counts in GIVN_RESULT_FILE
    And  bootstrap distinguishes setup failure from a behavior assertion RED
    And  the runner contract keeps missing malformed zero failed and skipped results fail-closed
    And  the commands template points to the runner contract instead of shipping a generic runner script
    And  runner strictness is proved at initial setup and after relevant runner version invocation or failure-configuration changes
    And  local infrastructure is required only for dependencies the product actually has
    And  the guidance retains framework justification interaction coverage and applicable visual evidence

  Scenario: Machine-readable instructions describe the effective artifact
    Given the effective specs artifact metadata is available
    When an agent inspects the specs instructions as JSON
    Then the response identifies the artifact
    And the response lists the generated paths and prerequisites
    And the response contains the resolved instruction text

  Scenario: Artifact instructions reject an unsafe change context
    Given the effective specs artifact metadata is available
    When an agent requests the specs instructions for an unsafe change context
    Then the Givn CLI rejects the request with a clear kebab-case error

  Scenario: Project instruction overrides survive skill synchronization
    Given a project specs instruction override is prepared
    When the agent synchronizes skills and requests the specs instructions
    Then the resolved instruction contains the project override
    And the project override file remains unchanged

  @e2e
  Scenario: An agent requests machine-readable artifact guidance
    Given a Givn project with an active change
    When the agent requests the specs instructions as JSON through the Givn CLI
    Then the response is valid JSON with artifact paths prerequisites and instructions

  Scenario: Retrieval guidance distinguishes build capabilities
    Given  a Givn project with an active change
    When  the author requests the specs instructions through the Givn CLI
    Then  the returned guidance does not mention engine-backed retrieval commands
    And  the returned guidance does not offer advisory or blocking retrieval paths
    And  the returned guidance keeps the deterministic spec toolchain wording

  @instruction-integrity
  Scenario: Review guidance names the deterministic classification gates
    Given  a Givn project with an active change
    When  the reviewer requests the review instructions through the Givn CLI
    Then  the guidance requires split-or-keep for each reported long scenario with a brief keep reason
    And  a chosen split must be completed before sign-off
    And  shape-match pairs are advisory discovery rather than mandatory classifications
    And  advisory findings are not completed verification evidence

  Scenario: The canonical dialog policy is retrievable through the Givn CLI
    Given  a Givn project with an active change for the dialog policy
    When  the author requests the dialog policy through the Givn CLI
    Then  the returned policy applies to every user-facing question inside and outside a named workflow
    And  the returned policy assumes project familiarity without assuming knowledge of every referenced artifact
    And  the returned policy requires the decision subject brief sourced context and concrete consequences for each answer
    And  the returned policy requires material later-change costs and the benefit purchased by difficult commitments
    And  the returned policy directs the author to settle discoverable facts and confirmed constraints before asking
    And  the returned policy distinguishes authoring obligations from runtime enforcement

  @instruction-integrity
  Scenario: The canonical dialog policy demonstrates the full question record
    Given  an initialized Givn project
    When  the author requests the dialog policy through the Givn CLI
    Then  the concise policy requires decision-relevant context alternatives consequences and resolution
    And  chosen and rejected alternatives retain their reasons
    And  routine clarification does not require invented alternatives
    And  confirmations explain acceptance and revision consequences without making consent a rule waiver
    And  the policy indexes the companion regression examples by question type

  Scenario: The dialog policy is retrievable without an active change
    Given  a project root with givn/ initialised
    When  the author requests the dialog policy through the Givn CLI without a change
    Then  the command exits 0
    And  the returned general policy governs question preparation without requiring a selected change
    And  the returned policy distinguishes routine clarification from decisions that require alternatives and consequences

  Scenario: An unresolvable instruction id keeps the known-artifact error
    Given  a project root with givn/ initialised
    When  the author requests an unknown instruction through the Givn CLI
    Then  the command fails
    And  stderr contains "unknown artifact"

  Scenario: The design-review template carries the per-question record shape
    Given  a givn project
    When  the user runs `givn eject design-review:template`
    Then  the ejected design-review template contains "Branch"
    And  the ejected design-review template contains "Outcome"
    And  the ejected design-review template contains "In practice:"
    And  the ejected design-review template contains "Recommended:"
    And  the ejected design-review template contains "Rejected:"

  Scenario: The review instruction carries the use-case scope rejection criteria
    Given  the review instructions are requested
    When  the reviewer reads the use-case scope criteria
    Then  the guidance rejects a goal conjunction
    And  the guidance rejects a missing primary actor
    And  the guidance rejects a capability that fails the placement test
    And  the guidance rejects a mutating scenario under an observing goal
    And  the guidance rejects an extension without a step reference
    And  the guidance rejects a precondition established by the flow
    And  the guidance rejects mechanism vocabulary in the goal trigger or guarantees
    And  the guidance rejects a component- or channel-shaped name
    And  the guidance rejects an oversized leaf
    And  the guidance rejects relationship misuse

  Scenario: The design-review guidance points at the use-case scope criteria
    Given  the design-review instructions are requested
    When  the reviewer reads the use-case branch
    Then  the guidance points at the use-case scope criteria

  Scenario: The specs guidance carries the capability placement test
    Given  a Givn project with an active change
    When  the author requests the specs instructions through the Givn CLI
    Then  the returned guidance carries the placement test
    And  the returned guidance rejects a channel as an answer
    And  the returned guidance requires goal-shaped capability names

  Scenario: The proposal instruction carries the question status rule
    Given  the proposal instructions are requested
    When  an author reads the question status rule
    Then  the guidance requires each intersecting seed question to have its status recorded
    And  the guidance names the answered carried and out-of-scope statuses
    And  the guidance rejects a bare deferral to the design
    And  the guidance assigns stable question IDs
    And  the guidance marks the status rule advisory without an ideation source

  Scenario: The design and design-review guidance carry the decision ledger
    Given  the design and design-review instructions are requested
    When  a maintainer reads the ledger contract
    Then  the guidance requires a decisions ledger mapping each question ID
    And  the guidance records decisions as "Decides D" with their realization
    And  the guidance records the seed question reference beside the ledger ID
    And  the design-review guidance treats an unresolved unrecorded question as a finding

  Scenario: The review instruction rejects an unqualified guarantee with an open prerequisite
    Given  the review instructions are requested
    When  the reviewer reads the use-case scope criteria
    Then  the guidance rejects an unqualified guarantee whose prerequisite is open

  Scenario: The proposal design and design-review templates carry the ledger shapes
    Given  a givn project
    When  the user runs `givn eject proposal:template`
    And  the user runs `givn eject design:template`
    And  the user runs `givn eject design-review:template`
    Then  the file "givn/artifacts/proposal/proposal.md" contains "Question status"
    And  the file "givn/artifacts/design/design.md" contains "## Decisions"
    And  the file "givn/artifacts/design/design.md" contains "Decides D"
    And  the file "givn/artifacts/design-review/design-review.md" contains "ledger"

  Scenario: The propose guidance carries the no-signal routing rule
    Given  a givn project
    And  the proposal instructions are requested
    When  an author reads the routing rule
    Then  the guidance tells the author to omit the recommendation when route reports no signal
    And  the guidance keeps the recorded decision mandatory
    When  the user runs `givn eject proposal:template`
    Then  the file "givn/artifacts/proposal/proposal.md" contains "no signal"

  @instruction-integrity
  Scenario: Dialog teaching contrasts show complete decisions rather than bare labels
    Given  an initialized Givn project
    When  the author follows the dialog policy index to its companion regression examples
    Then  the companion retains the scope-approval target-selection behavior-choice persistent-format-commitment and discoverable-diagnosis examples
    And  the examples distinguish hypothetical teaching records from current product behavior
    And  each good example supplies its decision record and concrete answer consequences
    And  the diagnostic example reports the researched assertion defect without asking the person to inspect unseen scenarios
    And  no answer violates a confirmed one-answer constraint

  @instruction-integrity
  Scenario: Migration consent does not imply an unverified recovery guarantee
    Given  an initialized Givn project
    When  the author reads the persistent-format-commitment example linked from the dialog policy
    Then  the example distinguishes recovery requiring verification from recovery already supported
    And  the less-committing answer leaves saved projects unchanged without promising a reversible upgrade
    And  unknown compatibility facts must be established or consent narrowed before rollout approval

  Scenario: A project dialog override remains the effective policy after synchronization
    Given  an initialized Givn project with a project-owned dialog instruction override
    And  the override requires human approval before broadening the selected project scope
    When  the author synchronizes guidance and requests the dialog instructions through the Givn CLI
    Then  the returned policy is the project-owned dialog override rather than the bundled default
    And  the project-owned override remains unchanged on disk
    And  the synchronized entry guidance directs authors to the effective policy rather than a bundled policy copy

  @e2e @instruction-integrity
  Scenario: Author starts a session with the universal dialog obligation
    Given  an initialized Givn project without an active change
    When  the author requests the normal Givn startup instructions through the Givn CLI
    Then  the startup guidance requires loading the effective dialog policy before the context's first user-facing question
    And  the bootstrap owns that obligation independently of optional addons and named skills
    And  the policy is loaded once per context and reloaded if lost
    And  the startup guidance says to load givn-start for new or unclassified work
    And  the startup guidance makes ideation and a Givn change the default for behavior, UI, and spec changes
    And  the startup guidance names givn new as the direct alternative
    And  the terminal startup output recommends givn-start and the direct change command
    And  the terminal transcript is captured for this scenario

  @instruction-integrity
  Scenario: Machine-readable startup guidance retains the dialog obligation while reporting an active change
    Given  an initialized Givn project with an active change awaiting specifications
    When  the author requests the normal Givn startup instructions as JSON
    Then  the response preserves the active change identity and next required artifact
    And  the response includes the same universal effective-dialog loading obligation in its guidance
    And  the response does not embed a second complete dialog policy
    And  the response says the reported step applies when continuing that change
    And  the response says the reported step does not authorize unrelated work

  @instruction-integrity
  Scenario: The characterization guidance requests the reverse review from Givn
    Given  a givn project with all agent skill targets enabled
    When  the user runs `givn skills sync`
    Then  every selected target receives a givn-characterize skill directing the author to `givn instructions review-reverse`
    And  no separately generated characterization command is installed

  Scenario: The generated guidance references resolve with the default configuration
    Given  a givn project with all agent skill targets enabled
    When  the user runs `givn skills sync`
    Then  every guidance reference resolves in the consumer project or is owned by a named creation step
    And  every agent target Givn supports is covered by the synchronized guidance

  Scenario: The generated guidance references resolve without addons
    Given  a project root with givn/ initialised without addons
    When  the user runs `givn skills sync`
    Then  every guidance reference resolves in the consumer project or is owned by a named creation step

  Scenario: The printed instructions reference only resolvable files
    Given  a Givn project with an active change
    When  the author requests every instruction Givn prints
    Then  every printed guidance reference resolves in the consumer project or is owned by a named creation step

  Scenario: An undeclared reference in an installed skill fails the check
    Given  a givn project with all agent skill targets enabled
    And  a givn-ideation skill override that names the missing file "givn/reference-that-resolves-nowhere.md"
    When  the user runs `givn skills sync`
    Then  the installed reference check fails and names "givn/reference-that-resolves-nowhere.md"

  Scenario: A printed reference that resolves nowhere fails the check
    Given  a Givn project with an active change
    And  a specs instruction override that names the missing file "givn/reference-that-resolves-nowhere.md"
    When  the author requests the specs instructions through the Givn CLI
    Then  the printed reference check fails and names "givn/reference-that-resolves-nowhere.md"

  Scenario: A configured target without synchronized guidance fails the check
    Given  a givn project with all agent skill targets enabled
    When  the skills of the agent target ".claude" are removed
    Then  the configured-target check fails and names the agent target ".claude"

  @instruction-integrity
  Scenario: Every instruction id named by generated guidance resolves through the Givn CLI
    Given  a givn project with all agent skill targets enabled and an active change
    When  the user runs `givn skills sync`
    Then  every generated skill names a served instruction
    And  every named instruction id resolves through the Givn CLI

  Scenario: Every generated direction is invokable in its documented context
    Given  a givn project with all agent skill targets enabled and an active change
    When  the user runs `givn skills sync`
    Then  every direction to an artifact instruction names the change context it needs
    And  every direction to a policy or step instruction names no change context
    And  every named instruction id resolves in the context the direction names

  @instruction-integrity
  Scenario: Every generated skill and command directs to exactly one served instruction id
    Given  a givn project with all agent skill targets enabled and an active change
    When  the user runs `givn skills sync`
    Then  the command succeeds
    And  every generated skill directs to exactly one served instruction id
    And  no separately authored agent command is generated

  @instruction-integrity
  Scenario: Relevant dialog examples are required before the first question of their type
    Given  the effective dialog policy has been loaded in the current context
    When  the author prepares the first question of a type indexed by the policy
    Then  the policy requires reading that type's companion examples before presenting the question
    And  repeated questions of that type do not require rereading examples retained in context
    And  questions remain one at a time

  @instruction-integrity
  Scenario Outline: Givn shipped templates render parser-compatible documents and examples
    Given  Givn's shipped "<asset>" template with its documented example values
    When  a Givn maintainer renders the template for its documented use
    Then  frontmatter is valid wherever the document requires it
    And  Markdown fences are balanced and preserve the intended example boundaries
    And  ordinary parsers for the documented formats accept the step tables and configuration samples without Givn-specific repairs
    Examples:
      | asset |
      | artifact documents |
      | agent skills |
      | step tables |
      | verification configuration |

  @instruction-integrity
  Scenario Outline: Current shipped guidance and help exclude harness-project leakage without rewriting history
    Given  Givn's current "<surface>" and preserved historical evidence
    When  a Givn maintainer inspects the release's consumer-facing content
    Then  harness-project paths fixture names and recording content are absent from current consumer guidance
    And  legitimate generic examples remain usable outside Givn's own repository
    Examples:
      | surface |
      | shipped guidance assets |
      | command help |

  @instruction-integrity
  Scenario: Givn release distribution excludes local recordings and harness fixtures
    Given  a Givn release checkout containing local runtime recordings and harness fixtures
    When  a Givn maintainer prepares the release distribution
    Then  the distributed package contains neither runtime recordings nor harness fixtures
    And  this Givn distribution requirement installs no release gate in consumer projects

  @instruction-integrity
  Scenario: Machine-readable no-active startup guidance carries the start route
    Given  an initialized Givn project without an active change
    When  the author requests the normal Givn startup instructions as JSON
    Then  the response names givn-start as the next skill
    And  the response keeps givn new as the direct command
    And  the response presents the direct command as optional

  @instruction-integrity
  Scenario: The active-change startup guidance qualifies its next step
    Given  an initialized Givn project with an active change awaiting specifications
    When  the author requests the normal Givn startup instructions through the Givn CLI
    Then  the startup guidance says the reported step applies when continuing that change
    And  the startup guidance says the reported step does not authorize unrelated work

  @instruction-integrity
  Scenario: The ise instruction carries the six rebuild obligations
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction names Specification completeness, the two-layer test boundary, persisted-state continuity, the Ise rebuild decision, implementation freedom, and the Rebuild finding classification
    And  the served instruction uses the established Component, Component interface, contract, Specification, Source code, and System vocabulary

  @instruction-integrity
  Scenario: The review guidance asks the outside-scope question without a gate
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the review guidance
    Then  the command exits 0
    And  the served review guidance asks for the "Changed outside scope" line and its paths
    And  the served review guidance states that outside-scope changes are advisory
    And  the served review guidance keeps the manual clean-room audit outside the record
    And  the served review guidance states that the answer is a review question, never a gate

  @instruction-integrity
  Scenario: Every instruction id a served instruction names resolves
    Given  a Givn project with an active change and the guidance reference check available
    When  the maintainer runs the guidance reference check over every served instruction
    Then  every instruction id a served instruction names resolves in the context that instruction needs
    And  every instruction id an effective addon instruction names resolves
    And  the check names no unresolved instruction id

  @instruction-integrity
  Scenario: A dangling stack instruction id fails the reference check by name
    Given  a Givn project with an active change
    And  a steps instruction override that names "steps-rustt"
    When  the maintainer runs the guidance reference check over the served steps guidance
    Then  the check fails
    And  it names "steps-rustt"

  @instruction-integrity
  Scenario: A policy instruction named with a change context is a finding
    Given  a Givn project with an active change and the guidance reference check available
    And  a served instruction names "proposal" without a change context
    And  a served instruction names "steps" with a change context
    When  the maintainer runs the guidance reference check over the served guidance
    Then  the check fails
    And  it names "steps" and the extra change context
    And  it reports no finding for "proposal"

  @instruction-integrity
  Scenario: The ise instruction names only instruction ids that resolve
    Given  a Givn project with the ise addon enabled and the guidance reference check available
    When  the maintainer requests the ise instruction and runs the reference check over it
    Then  the served text names "steps" as the mapping for the change's stack mechanics
    And  the served text names "steps-rust" as one stack instruction example
    And  the served text names the artifact instruction that owns the Ise rebuild decision record and the one that owns the Rebuild finding record
    And  every named instruction id resolves

  @instruction-integrity
  Scenario: The review guidance keeps every surviving obligation
    Given  a Givn project with an active change
    When  the maintainer requests the review instructions through the Givn CLI
    Then  the served text carries "`@e2e` tag integrity"
    And  the served text carries "two test levels"
    And  the served text carries "receipt reading"
    And  the served text carries "opposite classification"
    And  the served text carries "local run command"
    And  the served text carries "second `@e2e` file"
    And  the served text carries "Design match:"
    And  the served text carries "Interaction coverage maps"
    And  the served text carries "no fourth bucket"

  @instruction-integrity
  Scenario: The ise instruction says declared keep or e2e entries survive archiving
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the served instruction says a declared specification entry must survive `givn archive`
    And  the served instruction names the archive location a change's artifacts move to

  @instruction-integrity
  Scenario: The ise instruction reports outside-scope changes from the check
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction names the "Changed outside scope" line
    And  the served instruction states that outside-scope changes never change the exit code

  @instruction-integrity
  Scenario: The ise instruction keeps discarded rebuilt code out of the project
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states that a discard rebuild does not adopt the rebuilt Source code into the project
    And  the served instruction states that "git restore" restores the working tree under Git
    And  the served instruction states that "fossil revert" restores the working tree under Fossil

  @instruction-integrity
  Scenario: The ise instruction teaches the working-tree rebuild sequence
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction teaches the working-tree rebuild sequence in order
    And  the served instruction states that the rebuild happens in the current project working tree

  @instruction-integrity
  Scenario: The ise instruction states the working-tree rebuild limitation
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states that a passing working-tree verification proves tested behaviour
    And  the served instruction states that it does not prove the Specification alone was sufficient
    And  the served instruction states that the working-tree rebuild makes no clean-room claim

  @instruction-integrity
  Scenario: The ise instruction restarts verification when the Specification changes after a rebuild starts
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states that a changed Specification or E2E suite after the rebuild starts records a new frozen revision
    And  the served instruction states that the relevant verification reruns against it

  @instruction-integrity
  Scenario: The ise instruction cites the principle source
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction cites https://iseprinciple.org

  @instruction-integrity
  Scenario: The ise instruction's file references resolve in a consumer project
    Given  a Givn project with the ise addon enabled and the guidance reference check available
    When  the consumer requests the `ise` instruction
    Then  the command exits 0
    And  the served ise instruction's file references resolve in the consumer project

  @instruction-integrity
  Scenario: Printed guidance omits the opt-in ise rules
    Given  a Givn project with an active change and the guidance reference check available
    When  the author requests every instruction Givn prints
    Then  the printed guidance carries no ise-only phrases

  @instruction-integrity
  Scenario: The ise instruction states the two worktree commands
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction names "givn ise clean" as the removal command
    And  the served instruction names "givn ise check --since" as the read-only Specification check

  @instruction-integrity
  Scenario: The ise instruction keeps the manual clean-room export outside Givn's commands
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction names "git archive" and "fossil tarball" as the manual export
    And  the served instruction states that the export omits `.git` or `.fslckout`
    And  the served instruction states that Givn writes no record and enforces nothing for the export

  @instruction-integrity
  Scenario: The ise instruction names the worktree as the rebuild location
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states that version control protects the previous state
    And  the served instruction states that no external rebuild directory, lockfile, or verification record exists

  @instruction-integrity
  Scenario: The ise instruction carries the rebuild execution obligation
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild true
    When  the consumer requests the `ise` instruction
    Then  the served instruction names the default rebuild context under `guidance.fresh_subagent`
    And  the served instruction states that a human request overrides the default without editing the configuration
    And  the served instruction names `Rebuild execution` value `same context` as the fallback
    And  the served instruction names the distinct enforced `Rebuild decision`, `Rebuild targets`, and `Rebuild skip reason` fields
    And  the served instruction states that the enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`
    And  the served instruction names `Rebuild skip confirmed`
    And  the served instruction names `givn check design`, `givn check tasks`, `givn check review`, and `givn archive`
    And  the served instruction still names Specification completeness and the two-layer test boundary

  @instruction-integrity
  Scenario: The ise instruction states the clean and check evidence limits
    Given  an ise-enabled project whose Ise configuration sets guidance default_rebuild true
    When  the user requests the `ise` instruction
    Then  the served instruction states that the evidence proves a non-empty clean at the base revision, a matching removed path for every declared target, and a later frozen-set match
    And  the served instruction states that it does not prove implementation provenance, a rebuild run, a restored old implementation, or passing tests
    And  the served instruction states that the session or subagent record is not proof that the rebuild ran there or that the context was uncontaminated

  @instruction-integrity
  Scenario: Specs guidance keeps scenarios domain-level and reuses step phrases
    Given  the shipped "specs" guidance is requested
    When  a maintainer reads the test-suite guidance
    Then  the specs guidance bans response-field paths and JSON schema leaks
    And  the specs guidance bans raw CLI flags stdout mechanics and private helper names
    And  the specs guidance requires reusing or parameterizing an existing step before adding a phrase
    And  the specs guidance places data-only variants in one Scenario Outline with Examples

  @instruction-integrity
  Scenario: Design guidance requires a capable runner and a minimal classic unit-test surface
    Given  the shipped "design" guidance is requested
    When  a maintainer reads the test-suite guidance
    Then  the design guidance requires a runner supporting Scenario Outlines with Examples Background data tables and shared step definitions
    And  the design guidance requires strict failure for undefined ambiguous or pending steps
    And  the design guidance requires one shared step module reachable from every capability
    And  the design guidance limits classic unit tests to production paths Cucumber cannot reasonably reach

  @instruction-integrity
  Scenario: Design-review guidance rejects an under-capable test suite
    Given  the shipped "design-review" guidance is requested
    When  a maintainer reads the test-suite guidance
    Then  the design-review guidance rejects a runner lacking Scenario Outlines with Examples Background data tables and shared step definitions
    And  the design-review guidance rejects a runner without strict failure for undefined ambiguous or pending steps
    And  the design-review guidance rejects classic unit tests that duplicate Cucumber-observable behavior or lack a named production path
    And  the design-review guidance rejects copied common step bindings and scenario-per-data-variant plans

  @instruction-integrity
  Scenario: Tasks and step guidance require shared literal bindings and outline data variants
    Given  the shipped "tasks" guidance is requested
    And  the shipped "steps" guidance is requested
    And  the shipped "steps-python" guidance is requested
    When  a maintainer reads the test-suite guidance
    Then  the tasks guidance requires a shared step module loaded for every capability
    And  the tasks guidance requires one literal binding per phrase and one Scenario Outline for data-only variants
    And  the tasks guidance restricts classic unit tests to design-approved production paths Cucumber cannot reach
    And  the steps guidance requires one literal binding per phrase and a shared step module reachable from every capability
    And  the steps guidance keeps step bodies as thin shared glue
    And  the steps-python guidance requires literal decorator phrases and the shared step module for every capability

  @instruction-integrity
  Scenario: Review guidance requires proven runner capabilities and justified classic unit tests
    Given  the shipped "review" guidance is requested
    When  a maintainer reads the test-suite guidance
    Then  the review guidance requires each remaining classic unit test to protect a distinct Cucumber-unreachable production path
    And  the review guidance treats a duplicate scenario or test-infrastructure-only test as a finding
    And  the review sign-off requires proven Scenario Outlines with Examples Background data tables shared step bindings and strict failure
    And  the review sign-off rejects near-duplicate scenarios and duplicate or dead step bindings

  @instruction-integrity
  Scenario: Design guidance requires authoritative external contracts and schema-enforcing test doubles
    Given  the served "design" instruction is requested for external contracts
    When  the maintainer reads the external-contract guidance
    Then  the design guidance requires the external contracts and test doubles section
    And  the design guidance requires an authoritative contract source and field mapping
    And  the design guidance requires the double shape and validation plus malformed-request coverage
    And  the design guidance rejects false-green boundaries and permissive doubles
    And  the design guidance requires fragments or discriminators for union and interface types

  @instruction-integrity
  Scenario: Design-review guidance requires a schema-faithful test double
    Given  the served "design-review" instruction is requested for external contracts
    When  the maintainer reads the external-contract guidance
    Then  the design-review guidance requires the external contracts and test doubles branch
    And  the design-review guidance requires a schema-faithful double that rejects provider-invalid requests
    And  the design-review guidance treats a permissive double or missing contract source as a finding

  @instruction-integrity
  Scenario: Challenge guidance treats a permissive external-service double as a bug class
    Given  the served "challenge" instruction is requested for external contracts
    When  the maintainer reads the external-contract guidance
    Then  the challenge guidance requires fixtures derived from the provider contract
    And  the challenge guidance requires the double to reject schema-invalid selections payloads and enum values
    And  the challenge guidance requires rejecting direct member selections on union and interface types
    And  the challenge guidance treats a permissive external-service double as a bug class

  @instruction-integrity
  Scenario: Review guidance requires external contract conformance
    Given  the served "review" instruction is requested for external contracts
    When  the maintainer reads the external-contract guidance
    Then  the review guidance requires the external contract conformance section
    And  the review guidance treats a green suite behind a permissive double as not contract evidence
    And  the review guidance requires external adapters and their test doubles to match the documented provider contract at sign-off

  @instruction-integrity
  Scenario: The design template carries the external contracts table
    Given  a project root with givn/ initialised
    When  the user runs `givn eject design:template`
    Then  the command succeeds
    And  the ejected design template contains "## External contracts and test doubles (mandatory)"
    And  the ejected design template contains "| External boundary | Contract source | Operations and fields | Domain mapping | Test-double enforcement |"

  @instruction-integrity
  Scenario: Knowledge mode serves and installs only Kokomo discovery guidance
    Given  a Givn project with the knowledge addon enabled and every agent target selected
    When  the author synchronizes the selected guidance through the Givn CLI
    Then  every selected target holds the knowledge skill and every Kokomo discovery skill
    And  no selected target holds the ideation skill
    And  the knowledge-mode served instructions contain no ideation guidance
    And  the knowledge-mode served instructions carry the Kokomo discovery requirements
    And  the knowledge-mode startup guidance names Kokomo discovery and no ideation
    And  requesting the ideation instructions through the Givn CLI is refused with the Kokomo discovery route
    And  the knowledge-mode project hint and proposal scaffold name the knowledge mode

  @instruction-integrity
  Scenario: Ideation mode serves and installs only the legacy ideation guidance
    Given  a Givn project with the knowledge addon disabled and every agent target selected
    When  the author synchronizes the selected guidance through the Givn CLI
    Then  every selected target holds the ideation skill
    And  no selected target holds the knowledge skill or any Kokomo discovery skill
    And  the ideation-mode served instructions contain no Kokomo knowledge guidance
    And  the ideation-mode served instructions carry the ideation discovery requirements
    And  the ideation-mode startup guidance names ideation and no Kokomo discovery
    And  requesting the knowledge instructions through the Givn CLI fails without a knowledge-mode route
    And  the ideation-mode project hint and proposal scaffold name the ideation mode

  @instruction-integrity
  Scenario: Disabling the knowledge addon restores the ideation skill set
    Given  a Givn project with the knowledge addon enabled and every agent target selected
    When  the user runs `givn addons disable knowledge`
    Then  every selected target holds the ideation skill
    And  no selected target holds the knowledge skill or any Kokomo discovery skill
