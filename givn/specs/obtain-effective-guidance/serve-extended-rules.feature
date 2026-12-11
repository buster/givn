Feature: The served instruction carries the built-in guidance and the project's extension

  @e2e
  Scenario: An agent receives the extended instruction through the Givn CLI
    Given  a Givn project with an active change
    And  the project records an extension for the proposal instruction
    When  the agent requests the proposal instructions through the Givn CLI
    Then  the command exits 0
    And  the served content carries the built-in proposal rules
    And  the served content carries the project's rule in the marked extension section

  Scenario: The built-in guidance is served alone when no extension exists
    Given  a Givn project with an active change
    When  the agent requests the specs instructions through the Givn CLI
    Then  the served content carries the built-in specs rules
    And  the served content carries no extension section

  Scenario: The extension adds to the built-in guidance without replacing or reordering it
    Given  a Givn project with an active change
    And  the project records an extension for the proposal instruction
    And  the extension carries the rule "Never write a release note"
    When  the agent requests the proposal instructions through the Givn CLI
    Then  every built-in rule of the proposal instruction remains in the served content
    And  the built-in guidance appears before the marked extension section
    And  the contradicting project rule appears beside the built-in release-note rule

  Scenario: The machine-readable path carries the same extended content as the text path
    Given  a Givn project with an active change
    And  the project records an extension for the proposal instruction
    When  the agent requests the proposal instructions as JSON through the Givn CLI
    Then  the response identifies the artifact and its generated paths and prerequisites
    And  the response carries the same instruction content as the text path
    And  the response carries the project's rule in the marked extension section

  Scenario: The extension applies on top of a project-owned replacement
    Given  a Givn project with an active change
    And  a project-owned replacement for the proposal instruction
    And  the project records an extension for the proposal instruction
    When  the agent requests the proposal instructions through the Givn CLI
    Then  the served content carries the replacement text
    And  the served content carries the project's rule in the marked extension section

  Scenario: A guidance request changes nothing in the project
    Given  a Givn project with an active change
    And  the project records an extension for the proposal instruction
    When  the agent requests the instructions for every served step
    Then  no project file changed

  @serve-extended-rules
  Scenario: Served implementation guidance requires behavioral RED before production edits
    Given  a coherent named behavior batch is planned in tasks with scenarios validation and an intended commit boundary
    When  the author requests the implementation and steps guidance
    Then  tests and bindings must run before production edits for new behavior
    And  the observed RED must be a meaningful behavioral failure rather than missing bindings syntax registration fixtures or environment failure
    And  the actual command and short observed failure are recorded compactly as batch implementation evidence
    And  minimum implementation is followed by actual GREEN and REFACTOR checks recorded briefly

  @serve-extended-rules
  Scenario: Immediately passing tests protect existing behavior without a production edit
    Given  a distinct requirement already holds before its regression test is written
    When  the author reads the implementation guidance for an immediately passing test
    Then  the requirement is explicitly recorded as existing behavior protected
    And  no production edit is made for that requirement
    And  another requirement in the same coherent batch may still require behavioral RED and production edits

  @serve-extended-rules
  Scenario: Skipped RED is admitted rather than reconstructed from history
    Given  production behavior was edited before the requirement's behavioral test was run
    When  the author reads the test-first evidence guidance
    Then  the skipped RED must be admitted
    And  backdated evidence history rewriting and deliberately breaking finished behavior are forbidden
    And  mutation or discrimination tests cannot be claimed as historical RED
    And  separate RED GREEN and REFACTOR commits or retrospective phase-shaped history gates are not required

  @serve-extended-rules
  Scenario: A coherent behavior batch is completed with its actual explicit-path revision
    Given  a behavior batch has completed its actual GREEN and REFACTOR checks
    When  the author reads the batch completion guidance
    Then  the intended explicit-path diff is inspected before a coherent completed batch commit
    And  the actual revision is recorded before scenario tasks are completed
    And  commit selections name the batch files explicitly rather than implicitly staging all work
    And  no production diff is required for each scenario that protects existing behavior

  @serve-extended-rules
  Scenario: Refactor guidance uses the outline once for supported changed components and their neighbors
    Given  a behavior batch changes supported and unsupported components
    When  the author reads the REFACTOR guidance
    Then  supported changed components receive one advisory outline inspection per batch
    And  the assessment discloses which languages and components the outline covers and which it omits
    And  unsupported components receive direct source assessment without forced outline analysis
    And  the assessment asks whether responsibilities are cohesive public interfaces narrow dependencies correctly directed and decomposition understandable
    And  suspected problems are confirmed against source before conclusions or edits
    And  structural call order is not represented as a complete runtime trace
    And  uncertain or omitted edges limit the conclusions
    And  a later structural edit is the reason to regenerate a stale outline rather than every small edit
    And  the report is reused until structural changes make its relevant evidence stale
    And  nonstructural edits alone do not require rerunning the outline

  @serve-extended-rules
  Scenario: Unsupported outline languages receive source assessment without a waiver
    Given  a behavior batch changes unsupported components
    When  the author reads the REFACTOR guidance
    Then  the same responsibility interface dependency and decomposition questions are assessed directly against source
    And  unavailable outline support is not failure or a reason for a waiver
    And  no outline verdict metric waiver or forced reviewer context is required

  @serve-extended-rules
  Scenario: Encountered cleanup is a separate GREEN refactoring batch
    Given  the author encounters a concrete cleanup opportunity while implementing agreed behavior
    When  the author reads the cleanup guidance
    Then  the cleanup is made in a separate behavior-preserving refactoring commit with explicit paths and actual GREEN checks
    And  the cleanup does not authorize speculative features or a broad abstraction rewrite

  @serve-extended-rules
  Scenario: Served development guidance requires modular boundaries from the start
    Given  a project is about to make its first production implementation
    When  the author requests the architecture-principles guidance
    Then  the guidance requires cohesive responsibility modules narrow Component interfaces external adapters separate composition and explicit dependency direction
    And  a narrow module API is acceptable unless isolation or substitution needs an explicit interface

  @serve-extended-rules
  Scenario: Refactor guidance treats an unreadable changed unit as a finding
    Given  a behavior batch changes a unit whose outline cannot carry its story
    When  the author reads the REFACTOR guidance
    Then  the outline must state the unit's responsibility and ordered call flow without bodies or comments
    And  unit type method parameter return and called-type names must state the domain operation
    And  generic machinery names are readability findings
    And  metrics and classifications never overrule an unreadable outline
    And  source confirms a suspected problem rather than substituting for the outline story
    And  an unreadable changed unit is fixed in REFACTOR or recorded as a substantive review finding

  @serve-extended-rules
  Scenario: Implementation guidance routes to the shared step mechanics
    Given  a Givn project with an active change
    When  the author requests the tasks instruction
    Then  the served guidance names givn instructions steps as the step mechanics

  @serve-extended-rules
  Scenario: The start guidance recommends a proportionate outcome
    Given  a Givn project
    Then  the served start instruction contains "Answer and stop"
    And  the served start instruction contains "Direct work without a Givn change"
    And  the served start instruction contains "givn-ideation"
    And  the served start instruction contains "givn-propose"
    And  the served start instruction contains "proportionality"
    And  the served start instruction contains "creates no workflow artifacts"
    And  the served start instruction contains "do not assume every modification requires a Givn change"

  @serve-extended-rules
  Scenario: The start guidance preserves direct-work obligations
    Given  a Givn project
    Then  the served start instruction contains "Read the relevant code"
    And  the served start instruction contains "focused correction"
    And  the served start instruction contains "regression coverage"
    And  the served start instruction contains "Report the modification and verification evidence"
    And  the served start instruction contains "Do not create a proposal, design, task list, or archive ceremony"
    And  the served start instruction contains "authorization to edit is not authorization to commit"

  @serve-extended-rules
  Scenario: The start guidance keeps the handoff with the user
    Given  a Givn project
    Then  the served start instruction contains "wait unless continuation is already authorized"
    And  the served start instruction contains "An ordinary request to discuss is not authorization"
    And  the served start instruction contains "Direct entry remains available"

  @serve-extended-rules
  Scenario: The start guidance is available without optional addons
    Given  a project root with givn/ initialised without addons
    Then  the served start instruction contains "Answer and stop"
    And  the served start instruction contains "Direct work without a Givn change"

  @serve-extended-rules
  Scenario: The retired explore instruction has no callable alias
    Given  a Givn project
    When  the user runs `givn instructions explore`
    Then  the command fails
    And  stderr contains "explore"

  @serve-extended-rules
  Scenario: A project-owned explore override cannot restore a callable alias
    Given  a Givn project with a project-owned explore instruction override
    When  the user runs `givn instructions explore`
    Then  the command fails
    And  stderr contains "givn instructions start"

  @serve-extended-rules
  Scenario: The ise instruction is served while ise is effective
    Given  an ise-enabled project
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction names the six rebuild obligations

  @serve-extended-rules
  Scenario: An ise instruction request with the addon off is refused by name
    Given  an initialized project with ise disabled
    When  the user requests the `ise` instruction
    Then  the command exits non-zero
    And  stderr contains "unknown artifact 'ise'"
    And  stderr does not contain "addons enable ise"
    And  the unknown-instruction error does not list "ise" as a known id
    And  no served instruction content is printed

  @serve-extended-rules
  Scenario: The machine-readable ise path carries the same content as the text path
    Given  an ise-enabled project
    When  the user requests the `ise` instruction as machine-readable output
    Then  the command exits 0
    And  the machine-readable instruction field equals the served text

  @serve-extended-rules
  Scenario: Core step guidance names the stack instruction pattern
    Given  a Givn project with an active change
    When  the author requests the steps instructions through the Givn CLI
    Then  the served text names `givn instructions steps-<stack>` for rust, python, node, java, go, and ruby

  @serve-extended-rules
  Scenario: Core step guidance carries no stack body
    Given  a Givn project with an active change
    When  the author requests the steps instructions through the Givn CLI
    Then  the served text carries no per-runner step-definition path
    And  the served text carries no empty-body stub form
    And  the served text carries no per-runner binding instruction
    And  the served text still requires one step definition file per capability
    And  the served text keeps the archive binding-token list for every runner

  @serve-extended-rules
  Scenario: Design guidance names the stack instruction pattern and carries no runner table
    Given  a Givn project with an active change
    When  the author requests the design instructions through the Givn CLI
    Then  the served text names `givn instructions steps-<stack>` for rust, python, node, java, go, and ruby
    And  the served text carries no per-runner strict-mode mechanism
    And  the served text carries no per-stack single-scenario run command
    And  the served text still requires the runner's strict-mode proof

  @serve-extended-rules
  Scenario: Specs and review guidance carry no stack body
    Given  a Givn project with an active change
    When  the author requests the specs and review instructions through the Givn CLI
    Then  neither served text names a stack instruction
    And  neither served text carries a per-runner mechanism

  @serve-extended-rules
  Scenario: The tasks guidance points at the stack mapping and carries no stack body
    Given  a Givn project with an active change
    When  the author requests the tasks and reverse-engineering tasks instructions through the Givn CLI
    Then  the tasks text names "steps" as the stack mapping
    And  neither served text carries a per-runner step path, stub, or strict mechanism
    And  both served texts still require the strict-mode proof

  @serve-extended-rules
  Scenario Outline: Every stack instruction is served only on its own request with its runner body
    Given  a Givn project with an active change
    And  the author has requested the steps instructions
    When  the author requests "<id>"
    Then  the command exits 0
    And  the served text carries "<binding>"
    And  the served text carries "<stub>"
    And  the served text carries "<strict>"
    And  the served text carries "<command>"
    And  the previously served steps text carries none of the stub, strict mechanism, or run command
    And  the previously served steps text carries no per-runner binding instruction
    Examples:
      | id | binding | stub | strict | command |
      | steps-rust | `#[given(` | `unimplemented!()` | `.fail_on_skipped()` | `cargo test --test features_runner -- --name "<title>"` |
      | steps-python | `@given(` | `raise NotImplementedError("TODO")` | `raise` | `behave -n "<title>"` |
      | steps-node | `.Given(` | `return "pending";` | `--strict` | `cucumber-js --name "<title>"` |
      | steps-java | `@Given(` | PendingException("TODO") | `--strict` | `mvn test -Dcucumber.filter.name="<title>"` |
      | steps-go | `ctx.Step(` | `return godog.ErrPending` | fails by default | `go test ./... -run TestFeatures` |
      | steps-ruby | `Given(` | `pending("TODO")` | fail on pending | `cucumber --name "<title>"` |

  @serve-extended-rules
  Scenario: The machine-readable stack path carries the same content as the text path
    Given  a Givn project with an active change
    When  the author requests "steps-rust" as machine-readable output
    Then  the command exits 0
    And  the machine-readable instruction field equals the served text

  @serve-extended-rules
  Scenario: An unknown stack instruction id is refused by name with the known list
    Given  a Givn project with an active change
    When  the author requests "steps-rustt"
    Then  the command exits non-zero
    And  stderr names "steps-rustt"
    And  stderr lists the known instruction ids including "steps-rust"

  @serve-extended-rules
  Scenario: The ise instruction documents the whole-system working-tree rebuild
    Given  a Givn project with ise effective
    Then  the served ise instruction contains "whole-system rebuild"
    And  the served ise instruction contains "component_executed=<executed>/<declared>"

  @serve-extended-rules
  Scenario: The design guidance requires the component runner for a whole-system rebuild
    Given  a Givn project with ise effective
    Then  the served design instruction contains "one step-definition file per capability"
    And  the served design instruction contains "leaves the retained component corpus without a runner is incomplete"

  @serve-extended-rules
  Scenario: The design-review guidance reviews the two-test-level runner
    Given  a Givn project with ise effective
    Then  the served design-review instruction contains "Two-test-level runner coverage"

  @serve-extended-rules
  Scenario: The tasks guidance keeps the retained corpus when the delta is skipped
    Given  a Givn project with ise effective
    Then  the served tasks instruction contains "The skip removes the change's delta scenario batch"

  @serve-extended-rules
  Scenario: The tasks guidance defers use-case context and small deviations to their owners
    Given  a Givn project
    Then  the served tasks instruction contains "each scenario task names its owning"
    And  the served tasks instruction contains "not copied verbatim into the task"
    And  the served tasks instruction contains "technical detail adjustment"
    And  the served tasks instruction contains "restart is required only when"
    And  the served design-review instruction contains "does not un-gate this review"
    And  the served review instruction contains "small technical adjustment"

  @serve-extended-rules
  Scenario: The review guidance treats a missing declared test level as critical
    Given  a Givn project with ise effective
    Then  the served review instruction contains "A declared test level with no executed result is a critical finding"

  @serve-extended-rules
  Scenario: Served ise guidance names the two worktree rebuild commands
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names "givn ise clean" as the command that removes the replaceable source
    And  the guidance names "givn ise check --since" as the read-only frozen-Specification check
    And  the guidance carries no rebuild-directory command

  @serve-extended-rules
  Scenario: Served ise guidance requires both test levels after a rebuild
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance requires the component command "verify.command" and the End-to-end command "verify.e2e_command"
    And  the guidance states that a green End-to-end suite or a coverage number never substitutes for the component corpus

  @serve-extended-rules
  Scenario: Served ise guidance keeps the optional clean-room export outside Givn's commands
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names "git archive" and "fossil tarball" as the manual export
    And  the guidance states that the export is an optional manual audit outside Givn's commands
    And  the guidance states that Givn writes no record for the export

  @serve-extended-rules
  Scenario: Served ise guidance names the three rebuild axes
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names "Rebuild scope", "Rebuild access", and "Rebuild outcome"
    And  the guidance records "component" or "system", "working-tree" or "clean-room", and "adopt" or "discard"
    And  the guidance states that a change that does not rebuild records no Ise rebuild decision

  @serve-extended-rules
  Scenario: Served ise guidance teaches the worktree sequence from a committed base revision
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance requires the base revision to be committed before the rebuild
    And  the guidance requires the replacement to be rebuilt without consulting version-control history
    And  the guidance requires "givn ise check --since <base-revision>" before adopt or discard

  @serve-extended-rules
  Scenario: Served ise guidance restores discarded code on Git and Fossil
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance states that "git restore" restores discarded code under Git
    And  the guidance states that "fossil revert" restores discarded code under Fossil
    And  the guidance requires every finding from a discard to be classified as a "Rebuild finding"

  @serve-extended-rules
  Scenario: Served ise guidance names the two lightweight records
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names "Ise rebuild decision" and "Rebuild finding"
    And  the guidance keeps one home for each record
    And  the guidance states that a change that does not rebuild records no Ise rebuild decision

  @serve-extended-rules
  Scenario: Served ise guidance states the three keys and the replaceable source roots
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names "keep", "e2e", and "source"
    And  the guidance states that "source:" names the replaceable roots
    And  the guidance defines "Component", "Component interface", and "Source code"
    And  the guidance states that the Ise configuration is an implicit Specification entry

  @serve-extended-rules
  Scenario: Served ise guidance states that the worktree rebuild makes no clean-room claim
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance states that a passing worktree verification proves tested behaviour
    And  the guidance states that the previous implementation stays accessible in history
    And  the guidance states that the worktree rebuild makes no clean-room claim

  @serve-extended-rules
  Scenario: Served ise guidance removes untracked rebuild output on discard
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names "git clean -fd" as the Git discard cleanup
    And  the guidance names "fossil clean" as the Fossil discard cleanup
    And  the guidance states that untracked files block the next clean

  @serve-extended-rules
  Scenario: Served ise guidance binds the active delta through the change checks
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names "givn check tasks --change <id>" as the delta and component execution
    And  the guidance names "givn check review --change <id>" as the evidence check
    And  the guidance states that "givn ise check --since" compares the base Specification

  @serve-extended-rules
  Scenario: Served ise guidance shows several clean paths including coupled unit tests
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names "givn ise clean src/parser tests/parser" as several paths
    And  the guidance states that the named paths may include coupled unit tests

  @serve-extended-rules
  Scenario: The ise instruction reflects configured rebuild guidance and fresh subagent setting
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance scope "system", access "working-tree", outcome "adopt", fresh_subagent true, and default_rebuild true
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states the configured rebuild guidance with scope "system", access "working-tree", and outcome "adopt"
    And  the served instruction states that the three rebuild axes are guidance and that default rebuild is enforced when true
    And  the served instruction includes fresh subagent rebuild guidance
    And  the served instruction states that fresh subagents are the default rebuild context
    And  the served text does not describe the enforced record as unenforced

  @serve-extended-rules
  Scenario: The steps instruction includes fresh subagent rebuild guidance when fresh_subagent is true
    Given  an ise-enabled project with an active change whose Ise configuration sets fresh_subagent true
    When  the author requests the steps instructions through the Givn CLI
    Then  the command exits 0
    And  the served text includes fresh subagent rebuild guidance

  @serve-extended-rules
  Scenario: A malformed Ise configuration warns on stderr and falls back to default guidance when serving instructions
    Given  an ise-enabled project with a malformed Ise configuration
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  stderr warns about the malformed Ise configuration
    And  the served instruction states the configured rebuild guidance with scope "component", access "working-tree", and outcome "adopt"

  @serve-extended-rules
  Scenario: The ise instruction tells a change without an explicit trigger not to rebuild by default
    Given  an ise-enabled project whose Ise configuration sets guidance default_rebuild false
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states that a new change rebuilds only when it explicitly records a rebuild decision
    And  the served instruction does not state that new changes rebuild by default

  @serve-extended-rules
  Scenario: The ise instruction states that new changes rebuild by default when default rebuild is true
    Given  an ise-enabled project whose Ise configuration sets guidance default_rebuild true
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states that a new change is expected to rebuild by default

  @serve-extended-rules
  Scenario: The configured guidance names the fresh-context handover and the same-context fallback
    Given  an ise-enabled project whose Ise configuration sets guidance fresh_subagent true
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states that the fresh context receives the change id, the Specification paths, the test commands, and the instruction reference
    And  the served instruction states that the fresh context receives neither the deleted code, design notes about the previous implementation, nor the producing conversation
    And  the served instruction names `same context` with a reason when the harness cannot start a fresh context

  @serve-extended-rules
  Scenario: The ise instruction states the same-context default and the explicit request override when fresh_subagent is false
    Given  an ise-enabled project whose Ise configuration sets guidance scope "component", access "working-tree", outcome "adopt", and fresh_subagent false
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states the configured rebuild guidance with scope "component", access "working-tree", and outcome "adopt"
    And  the served instruction states that the current context is the default rebuild context
    And  the served instruction states that a fresh subagent runs only on explicit human request
    And  the served instruction states that the explicit request never changes the configuration

  @serve-extended-rules
  Scenario: The ise instruction states that a human request overrides a fresh-subagent default
    Given  an ise-enabled project whose Ise configuration sets guidance scope "system", access "working-tree", outcome "adopt", and fresh_subagent true
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states that a human request for a same-context rebuild overrides the fresh-subagent default
    And  the served instruction states that the override never changes the configuration

  @serve-extended-rules
  Scenario: The steps instruction states the same-context default when fresh_subagent is false
    Given  an ise-enabled project with an active change whose Ise configuration sets fresh_subagent false
    When  the author requests the steps instructions through the Givn CLI
    Then  the command exits 0
    And  the served text states that the current context is the default rebuild context
    And  the served text states that a fresh subagent runs only on explicit human request

  @serve-extended-rules
  Scenario Outline: The enforced rebuild section is served for the design and downstream guidance
    Given  an ise-enabled project with an active change whose Ise configuration sets guidance default_rebuild true
    When  the author requests the "<instruction>" instructions through the Givn CLI
    Then  the command exits 0
    And  the served text names the effective scope, fresh_subagent, and default_rebuild values
    And  the served text names the `Rebuild decision` values
    And  the served text names `Rebuild targets`, `Rebuild execution`, and `Rebuild skip reason`
    And  the served text names "givn ise clean" and "givn ise check --since"
    And  the served text does not describe the enforced record as unenforced
    Examples:
      | instruction |
      | design |
      | design-review |
      | tasks |
      | implement |
      | review |

  @serve-extended-rules
  Scenario: The active design guidance rewrites the execution placement claim
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild true
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design text carries the active execution placement rule
    And  the served design text does not carry the baseline execution placement claim

  @serve-extended-rules
  Scenario: The inactive design guidance keeps the advisory-only sentence
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild false
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served text states that check and archive do not enforce the configured guidance

  @serve-extended-rules
  Scenario: The inactive ise guidance keeps the advisory-only sentence
    Given  an ise-enabled project with default_rebuild false
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served text states that check and archive do not enforce the configured guidance

  @serve-extended-rules
  Scenario: The source maintenance guidance is served while default_rebuild is false
    Given  an ise-enabled project whose Ise configuration sets guidance default_rebuild false
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served text carries the source maintenance rule

  @serve-extended-rules
  Scenario Outline: The design guidance carries the source maintenance rule while default_rebuild is false
    Given  an ise-enabled project with an active change whose Ise configuration sets guidance default_rebuild false
    When  the author requests the "<instruction>" instructions through the Givn CLI
    Then  the command exits 0
    And  the served text carries the source maintenance rule
    Examples:
      | instruction |
      | design |
      | design-review |

  @e2e @serve-extended-rules
  Scenario: The implement instruction is served as its own id
    Given  an ise-enabled project with an active change whose change lock records ise true and whose Ise configuration sets guidance default_rebuild true
    When  the agent requests `givn instructions implement --change enforced-change`
    Then  the command exits 0
    And  the served content carries the implementation-step rules
    And  the served content carries the enforced rebuild section
    And  the terminal transcript is captured for this scenario

  @serve-extended-rules
  Scenario Outline: The enforced rebuild section is omitted for an inactive setting
    Given  an ise-enabled project with an active change whose Ise configuration <setting>
    When  the author requests the "<instruction>" instructions through the Givn CLI
    Then  the command exits 0
    And  the served text does not carry the enforced rebuild section
    And  the served text does not carry the skip source policy
    And  the served text does not name "Rebuild decision: rebuild"
    And  the served text does not name "Rebuild skip confirmed"
    Examples:
      | setting | instruction |
      | sets guidance default_rebuild false | design |
      | sets guidance default_rebuild false | design-review |
      | sets guidance default_rebuild false | tasks |
      | sets guidance default_rebuild false | review |
      | sets guidance default_rebuild false | ise |
      | omits the default rebuild setting | design |
      | omits the default rebuild setting | design-review |
      | omits the default rebuild setting | tasks |
      | omits the default rebuild setting | review |
      | omits the default rebuild setting | ise |

  @serve-extended-rules
  Scenario Outline: The ISE block loads the selected ise instruction in both settings
    Given  an ise-enabled project with an active change whose Ise configuration <setting>
    When  the author requests the "<instruction>" instructions through the Givn CLI
    Then  the command exits 0
    And  the served text names the ise loader directly before the Ise rebuild decision checks
    And  the served text names the advisory Ise rebuild decision checks
    Examples:
      | setting | instruction |
      | sets guidance default_rebuild true | design-review |
      | sets guidance default_rebuild false | design-review |
      | omits the default rebuild setting | design-review |

  @serve-extended-rules
  Scenario Outline: The active setting serves the direct skip source policy
    Given  an ise-enabled project with an active change whose Ise configuration sets guidance default_rebuild true
    When  the author requests the "<instruction>" instructions through the Givn CLI
    Then  the command exits 0
    And  the served text carries the skip source policy
    And  the served text requires the planned and actual source paths
    And  the served text names committed, pending, and untracked changes
    And  the served text names added, edited, and deleted paths and both rename paths
    And  the served text keeps the existing `source:` matcher without an extension or previous-rebuild exception
    And  the served text requires evidence separate from the skip marker lines
    Examples:
      | instruction |
      | design |
      | design-review |
      | ise |

  @serve-extended-rules
  Scenario: The design-review skip source policy forbids a PASS while it is open
    Given  an ise-enabled project with an active change whose Ise configuration sets guidance default_rebuild true
    When  the author requests the "design-review" instructions through the Givn CLI
    Then  the command exits 0
    And  the served text does not permit `DESIGN-REVIEW: PASS` while the skip source rule is open

  @serve-extended-rules
  Scenario: The ise instruction resolves the explicitly selected change lock
    Given  an ise-enabled project with an active change whose Ise configuration sets guidance default_rebuild true
    And  a second active change "locked-change" whose change lock records ise false
    When  the agent requests `givn instructions ise --change locked-change`
    Then  the command exits 0
    And  the served text does not carry the skip source policy
    And  the served text does not name the ise loader
    When  the agent requests `givn instructions ise --change enforced-change`
    Then  the command exits 0
    And  the served text carries the skip source policy

  @serve-extended-rules
  Scenario: A change lock with ise false drops the ISE block from design-review
    Given  an ise-enabled project with an active change whose change lock records ise false and whose Ise configuration sets guidance default_rebuild true
    When  the author requests the "design-review" instructions through the Givn CLI
    Then  the command exits 0
    And  the served text does not name the ise loader
    And  the served text does not carry the enforced rebuild section
    And  the served text does not carry the skip source policy
    And  the served text does not name "Rebuild skip confirmed"

  @serve-extended-rules
  Scenario: An ise-off project drops the ISE block from design-review
    Given  a project with ise disabled, and an active change whose change lock records ise true
    When  the author requests the "design-review" instructions through the Givn CLI
    Then  the command exits 0
    And  the served text does not name the ise loader
    And  the served text does not carry the enforced rebuild section
    And  the served text does not carry the skip source policy

  @serve-extended-rules
  Scenario: The ise instruction documents the default-rebuild enforcement
    Given  an ise-enabled project whose Ise configuration sets guidance default_rebuild true
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction names `Rebuild decision`, `Rebuild targets`, `Rebuild execution`, and `Rebuild skip reason`
    And  the served instruction states that the enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`
    And  the served instruction names `Rebuild skip confirmed`
    And  the served instruction names `givn check design`, `givn check tasks`, `givn check review`, and `givn archive`
    And  the served instruction states that the enforcement applies only while `ise` is effective and `default_rebuild` is true

  @serve-extended-rules
  Scenario Outline: The implement instruction is unavailable when opt-in is inactive
    Given  a project with <ise_state>, <config_state>, and an active change
    When  the agent requests `givn instructions implement --change enforced-change`
    Then  the command exits non-zero
    And  stderr contains "unknown artifact 'implement'"
    And  stderr does not list "implement" in the known ids
    Examples:
      | ise_state | config_state |
      | ise disabled | valid leftover with default_rebuild true |
      | ise disabled | invalid leftover |
      | ise enabled | default_rebuild false |
      | ise enabled | default_rebuild absent |
      | ise enabled | invalid configuration |
      | ise enabled | missing configuration |

  @serve-extended-rules
  Scenario Outline: The implement id follows the additional lock-aware opt-in
    Given  a project with <project>, a change lock that records <lock>, and an active change whose Ise configuration sets default_rebuild true
    When  the agent requests `givn instructions implement --change enforced-change`
    Then  the command <result>
    And  the known ids <known>
    Examples:
      | project | lock | result | known |
      | ise disabled | ise true | exits non-zero | do not list implement |
      | ise disabled | ise false | exits non-zero | do not list implement |
      | ise enabled | ise false | exits non-zero | do not list implement |
      | ise enabled | ise true | exits 0 | list implement |

  @serve-extended-rules
  Scenario: The retired dev-principles instruction is refused with a pointer to steps
    Given  a Givn project
    When  the user runs `givn instructions dev-principles`
    Then  the command fails
    And  stderr contains "dev-principles"
    And  stderr contains "givn instructions steps"

  @serve-extended-rules
  Scenario: The steps instruction requires thoroughness before reduction
    Given  a Givn project with an active change
    When  the author requests the steps instructions through the Givn CLI
    Then  the command exits 0
    And  the served steps instruction requires thinking thoroughly before cutting
    And  the served steps instruction requires taking no shortcuts on effort
    And  the served steps instruction requires keeping only the essential

  @serve-extended-rules
  Scenario: The steps instruction carries the folded coding rules
    Given  a Givn project with an active change
    When  the author requests the steps instructions through the Givn CLI
    Then  the command exits 0
    And  the served steps instruction rejects hypothetical providers and registries
    And  the served steps instruction forbids leftover aliases, re-exports, and commented-out scaffolding
    And  the served steps instruction forbids warning suppression or special-casing instead of fixing the cause
    And  the served steps instruction treats code ownership as collaborative

  @serve-extended-rules
  Scenario: The architecture-principles instruction weighs effort after the full analysis
    Given  a Givn project
    When  the author requests the architecture-principles instruction through the Givn CLI
    Then  the command exits 0
    And  the served guidance forbids rejecting a sound solution because the refactor costs effort
    And  the served guidance requires cutting unnecessary layers and interfaces after the full analysis

  @serve-extended-rules
  Scenario: The review instruction checks for effort shortcuts and removable code or documentation
    Given  a Givn project with an active change
    When  the reviewer requests the review instructions through the Givn CLI
    Then  the command exits 0
    And  the served review instruction requires checking for effort shortcuts
    And  the served review instruction requires checking for code or documentation that can be removed

  @serve-extended-rules
  Scenario: The command help omits Ise while the project disables the addon
    Given  an initialized project with ise disabled
    When  the user runs `givn --help`
    Then  the command exits 0
    And  stdout does not contain "Remove replaceable source and confirm the frozen Specification"
    And  stdout does not contain "  ise "
    When  the user runs `givn help`
    Then  the command exits 0
    And  stdout does not contain "Remove replaceable source and confirm the frozen Specification"
    When  the user runs `givn help ise`
    Then  the command exits non-zero
    And  stderr contains "unrecognized subcommand 'ise'"
    When  the user runs `givn ise --help`
    Then  the command exits non-zero
    And  stderr contains "unrecognized subcommand 'ise'"
    When  the user runs `givn completions bash`
    Then  the command exits 0
    And  stdout does not contain "ise"
    And  stdout does not contain "__disabled"
    When  the user runs `givn __disabled clean`
    Then  the command exits non-zero
    And  stderr contains "unrecognized subcommand '__disabled'"

  @serve-extended-rules
  Scenario: The Ise command remains available while the project enables the addon
    Given  an ise-enabled project
    When  the user runs `givn --help`
    Then  the command exits 0
    And  stdout contains "Remove replaceable source and confirm the frozen Specification"

  @serve-extended-rules
  Scenario Outline: An ise-off project serves no Ise-specific rule through the <instruction> instruction
    Given  a project with ise disabled, and an active change whose change lock records ise true
    When  the author requests the "<instruction>" instructions through the Givn CLI
    Then  the command exits 0
    And  the served text does not contain "<absent>"
    Examples:
      | instruction | absent |
      | design | replaces a source root |
      | design-review | `source:` root is replaced |
      | review | adopted rebuild |
