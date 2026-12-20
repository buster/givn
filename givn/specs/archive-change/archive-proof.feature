Feature: Archive Proof

  Scenario: Archive requires a committed project state
    Given  a givn project with a completed change "proof-demo" ready to archive
    And  the project has an uncommitted change to "src/lib.rs"
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr names "src/lib.rs"
    And  the change directory still exists under givn/changes/
    And  no archive candidate exists for "proof-demo"

  Scenario: An untracked file blocks the archive
    Given  a givn project with a completed change "proof-demo" ready to archive
    And  the project has an untracked file "notes.txt"
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr names "notes.txt"
    And  the change directory still exists under givn/changes/

  Scenario Outline: Archive publishes the merged candidate before running the full suite
    Given  a <backend> project with a completed change "proof-demo" ready to archive
    And  the full suite fails against the merged permanent specs
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  the change directory has been moved to givn/archive/
    And  the permanent specs contain the merged delta scenarios
    And  the archive candidate is recorded as unproven
    And  the candidate revision is published
    And  the candidate revision contains exactly the merged corpus paths
    Examples:
      | backend |
      | Git |
      | Fossil |

  Scenario: Each test level runs once against the merged permanent specs
    Given  a givn project with a completed change "proof-demo" whose delta adds an @e2e scenario
    And  the runner records every invocation with its test level and features path
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits 0
    And  the runner was invoked once for the non_e2e test level with features path "givn/specs"
    And  the runner was invoked once for the e2e test level with features path "givn/specs"

  Scenario Outline: A test-level result that does not prove the suite blocks proof
    Given  a givn project with a completed change "proof-demo" ready to archive
    And  the full suite passes but its runner result is <result>
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr mentions the runner result
    And  the archive candidate is recorded as unproven
    And  the change directory has been moved to givn/archive/
    Examples:
      | result |
      | missing |
      | malformed |
      | declaring failed scenarios |
      | declaring skipped scenarios |
      | whose counts do not reconcile |
      | declaring zero scenarios |

  Scenario: The e2e test level is not applicable when no end-to-end scenario is merged
    Given  a givn project with a completed change "proof-demo" ready to archive
    And  the full suite passes against the merged permanent specs
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits 0
    And  the verification receipt records the e2e test level as not applicable

  @archive-proof
  Scenario: The non_e2e test level is not applicable when the merged corpus has only @e2e scenarios
    Given  a givn project with a completed change "e2e-only" whose delta adds only an @e2e scenario
    When  the user runs `givn archive --change e2e-only`
    Then  the command exits 0
    And  the verification receipt records the non_e2e test level as not applicable
    And  the verification receipt records the e2e test level scenario counts

  @archive-proof
  Scenario: A no-behavior-change archive with no scenarios records both test levels as not applicable
    Given  a completed change declares "Behavior change: none" with an empty permanent corpus
    And  changed-scenario verification is recorded as not applicable
    And  applicable identity, integrity and review checks pass
    When  the developer runs `givn archive --change maintenance-demo`
    Then  the command exits 0
    And  the verification receipt records the non_e2e test level as not applicable
    And  the verification receipt records the e2e test level as not applicable

  @archive-proof
  Scenario Outline: Repairing a failed candidate forward proves it without repeating the merge
    Given  an unproven archive candidate "proof-demo" in a <backend> project
    And  its non_e2e test level passed but its e2e test level failed
    And  the developer commits a repair changing only inputs relevant to the e2e test level
    When  the developer runs `givn archive --change proof-demo`
    Then  the archive becomes proven after fresh passing end-to-end verification
    And  the unchanged non_e2e test level result is reused without another execution
    And  each merged scenario appears exactly once in the permanent specs
    And  the receipt names the repaired revision and the reused test-level evidence
    Examples:
      | backend |
      | Git |
      | Fossil |

  Scenario: An already proven archive refuses another archive run
    Given  a proven archive "proof-demo"
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr says the archive is already proven

  Scenario: A legacy archive without a receipt refuses another archive run
    Given  a legacy archive "proof-demo" without a verification receipt
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr says the archive is already archived

  Scenario: A change present as both active and archived is refused as corrupt
    Given  a change "proof-demo" that exists both under givn/changes/ and givn/archive/
    And  the pending archive candidate conflicts with the active change
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr says the pending archive candidate conflicts with the active change
    And  the pending receipt is unchanged
    And  the change directory still exists under givn/changes/

  Scenario: An unproven archive candidate is surfaced by project status
    Given  an unproven archive candidate "proof-demo" whose full suite failed
    When  the user runs `givn status`
    Then  stdout lists "proof-demo" as an unproven archive
    And  stdout routes the developer to `givn archive --change proof-demo`

  Scenario: Instructions route an unproven archive candidate to its resume command
    Given  an unproven archive candidate "proof-demo" whose full suite failed
    When  the user runs `givn instructions`
    Then  stdout routes the developer to `givn archive --change proof-demo`

  Scenario: Finalization refuses a tree change outside the declared evidence
    Given  a givn project with a completed change "proof-demo" ready to archive
    And  the full suite passes against the merged permanent specs
    And  the coverage command writes an undeclared source file
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr says the tested tree changed
    And  the archive candidate is recorded as unproven

  @e2e
  Scenario Outline: Consumer archives a completed change and receives a proven archive
    Given  a committed <backend> project with a completed change "proof-real" ready to archive
    And  the project reports scenario counts for every test level
    When  the user invokes `givn archive --change proof-real`
    Then  the command succeeds
    And  the archive at givn/archive/proof-real/ carries a proven verification receipt
    Examples:
      | backend |
      | Git |
      | Fossil |

  @e2e @archive-proof
  Scenario: Consumer repairs a blocked archive and the rerun proves it
    Given  a committed givn project with an unproven candidate whose test levels passed but finalization publication failed
    And  the publication blocker is repaired without changing relevant verification inputs
    When  the user invokes `givn archive --change proof-repair`
    Then  the command succeeds and terminal output reports a proven archive
    And  the archive carries a proven receipt reusing its passed test-level evidence
    And  no verification suite runs again
    And  the terminal transcript is captured for this scenario

  @e2e
  Scenario: Consumer inspects an unproven archive candidate
    Given  a committed givn project with an unproven archive candidate "proof-pending"
    When  the user invokes `givn status`
    Then  stdout lists "proof-pending" as an unproven archive
    And  stdout routes the developer to resume it with `givn archive --change proof-pending`

  Scenario Outline: A proven archive records a verification receipt binding the tested revision
    Given  a <backend> project with a completed change "proof-demo" ready to archive
    And  the full suite passes against the merged permanent specs
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits 0
    And  the archive candidate is proven
    And  the verification receipt names the tested revision
    And  the verification receipt records the non_e2e test level scenario counts
    And  the history has a finalization revision after the tested revision
    And  the finalization revision contains only the resolved evidence paths
    Examples:
      | backend |
      | Git |
      | Fossil |

  Scenario Outline: A rejected candidate revision leaves the archive unproven and repairable
    Given  a <backend> project with a completed change "proof-demo" ready to archive
    And  a commit hook rejects the archive candidate revision
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr names the candidate revision rejection
    And  the archive candidate is recorded as unproven
    When  the commit hook accepts the archive candidate revision
    And  the user runs `givn archive --change proof-demo`
    Then  the command exits 0
    And  the archive candidate is proven
    And  the tested revision contains the merged permanent specs
    Examples:
      | backend |
      | Git |
      | Fossil |

  Scenario: A rejected candidate revision on Git leaves the merge staged
    Given  a givn project with a completed change "proof-demo" ready to archive
    And  a commit hook rejects the archive candidate revision
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  the merged state is staged but not committed
    And  the archive candidate is recorded as unproven

  Scenario: A rejected candidate revision on Fossil leaves the merged state uncommitted
    Given  a Fossil project with a completed change "proof-demo" ready to archive
    And  a commit hook rejects the archive candidate revision
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  the merged state is present in the checkout but not committed
    And  the archive candidate is recorded as unproven

  Scenario: A Fossil EXTRA file blocks the archive
    Given  a Fossil project with a completed change "proof-demo" ready to archive
    And  the project has an EXTRA file "notes.txt"
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr names "notes.txt"
    And  the change directory still exists under givn/changes/
    And  no file in the project changed

  Scenario: A Fossil edited file blocks the archive
    Given  a Fossil project with a completed change "proof-demo" ready to archive
    And  the project has an edited file "src/lib.rs"
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr names "src/lib.rs"
    And  the change directory still exists under givn/changes/
    And  no file in the project changed

  Scenario: Archive requires a version-controlled project
    Given  a project root without a Git worktree or a Fossil checkout
    And  a completed change "proof-demo" with all required artifacts
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr names the project root and the missing version-controlled project
    And  the change directory still exists under givn/changes/
    And  no file in the project changed

  Scenario: Archive requires the project root to be the checkout root
    Given  a givn project nested inside a larger Git repository
    And  a completed change "proof-demo" ready to archive
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr names the project root and the worktree top level
    And  the change directory still exists under givn/changes/
    And  no file in the project changed

  Scenario: A Fossil checkout without the fossil executable is refused by name
    Given  a Fossil checkout whose project root is the checkout root
    And  a completed change "proof-demo" with all required artifacts
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change proof-demo` without the `fossil` executable on PATH
    Then  the command exits non-zero
    And  stderr names the missing `fossil` executable
    And  the change directory still exists under givn/changes/
    And  no file in the project changed

  Scenario: A change present as both active and archived without a receipt is refused as corrupt
    Given  a change "proof-demo" that exists both under givn/changes/ and givn/archive/
    And  the archive candidate has no verification receipt
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr says the project state is corrupt and both directories exist
    And  the change directory still exists under givn/changes/

  Scenario: An interrupted archive move resumes from an identical pending candidate
    Given  an interrupted archive move for change "proof-demo" with an identical pending candidate
    And  the full suite passes against the merged permanent specs
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits 0
    And  the archive candidate is proven
    And  the change directory no longer exists under givn/changes/
    And  each merged scenario appears exactly once in the permanent specs
    And  the verification receipt names the tested revision

  Scenario: An interrupted merge resumes from its pending candidate
    Given  a pending archive candidate "proof-demo" whose delta merge did not complete
    And  the full suite passes against the merged permanent specs
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits 0
    And  the archive candidate is proven
    And  the permanent specs contain the merged delta scenarios
    And  each merged scenario appears exactly once in the permanent specs

  Scenario: An in-flight delta file is retried without duplicating its scenarios
    Given  a pending archive candidate "proof-demo" whose delta file was applied but not recorded
    And  the full suite passes against the merged permanent specs
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits 0
    And  the archive candidate is proven
    And  each merged scenario appears exactly once in the permanent specs

  Scenario: A failed archive move keeps the change retryable
    Given  a givn project with a completed change "proof-demo" ready to archive
    And  the archive location is blocked
    And  the full suite passes against the merged permanent specs
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr names the archive location
    And  the change directory still exists under givn/changes/
    And  no archive candidate exists for "proof-demo"
    When  the archive location is unblocked
    And  the user runs `givn archive --change proof-demo`
    Then  the command exits 0
    And  the archive candidate is proven

  Scenario Outline: Change evidence does not block the archive
    Given  a givn project with a completed change "proof-demo" ready to archive
    And  the change has an uncommitted evidence file "<evidence>"
    And  the full suite passes against the merged permanent specs
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits 0
    And  the archive candidate is proven
    And  the archived change contains the evidence file "<evidence>"
    Examples:
      | evidence |
      | evidence/final.log |
      | verification/notes.txt |

  @archive-proof
  Scenario: A rejected finalization publication leaves the archive unproven
    Given  an archive candidate has passed every applicable test level and coverage measurement
    And  a commit hook rejects the evidence-only finalization publication
    When  the developer runs `givn archive --change proof-demo`
    Then  the command exits non-zero and names the finalization rejection
    And  the candidate remains unproven and repairable in place
    When  the hook accepts publication and the developer retries with unchanged relevant inputs
    Then  the archive becomes proven using the recorded test-level results and coverage
    And  no verification suite or coverage measurement runs again

  Scenario: An interrupted archive move is surfaced by project status
    Given  an interrupted archive move for change "proof-demo" with an identical pending candidate
    When  the user runs `givn status`
    Then  stdout lists "proof-demo" as an unproven archive
    And  stdout routes the developer to resume it with `givn archive --change proof-demo`

  Scenario: Archive refuses a stale change verification receipt before merging
    Given  a clean committed givn project with a change whose delta specs pass
    And  the change has a current verification receipt
    And  the delta specs changed after the receipt
    When  the user runs `givn archive --change verify-demo` without committing the fixture
    Then  the command exits non-zero
    And  stderr says the verification receipt is stale
    And  the change directory still exists under givn/changes/
    And  no archive candidate exists for "verify-demo"

  Scenario: Archive reuses the change receipt and runs only the merged suite
    Given  a clean committed givn project with a change whose delta specs pass
    And  the runner records every invocation with its test level and features path
    When  the user runs `givn archive --change verify-demo`
    Then  the command exits 0
    And  the archive candidate is proven
    And  the runner was invoked once for the non_e2e test level with features path "givn/specs"
    And  the runner was never invoked with a change features path

  Scenario: CLI interaction transcripts are declared evidence
    Given  a clean committed givn project with a change whose delta specs pass
    And  the change has an uncommitted evidence file "evidence/cli/session.txt"
    And  the full suite passes against the merged permanent specs
    When  the user runs `givn archive --change verify-demo`
    Then  the command exits 0
    And  the archive candidate is proven
    And  the archived change contains the evidence file "evidence/cli/session.txt"

  @e2e
  Scenario: Consumer archives a change after documentation-only review edits and the proof is reused
    Given  a clean committed change with a green change verification receipt recorded at an earlier revision
    And  the developer commits only proposal, design, design-review, tasks, review, arc42, use-case narrative, README, and evidence edits after that revision
    And  the verify command records every invocation with its test level and features path
    When  the developer runs `givn archive --change review-proof-demo`
    Then  the command exits 0
    And  the archive is proven
    And  the change suite was not invoked again
    And  the merged non_e2e test level ran once with features path "givn/specs"
    And  stdout says the change verification receipt was reused
    And  the archive terminal transcript is captured for this scenario

  Scenario: Archive reuses a proof committed with its receipt
    Given  a clean committed change with a green change verification receipt recorded at an earlier revision
    And  the developer commits only the verification receipt after that revision
    And  the verify command records every invocation with its test level and features path
    When  the developer runs `givn archive --change review-proof-demo`
    Then  the command exits 0
    And  the archive is proven
    And  the change suite was not invoked again

  Scenario Outline: Archive refuses a proof after tested content changed
    Given  a clean committed change with a green change verification receipt recorded at an earlier revision
    And  the <changed content> is changed and committed after that revision
    When  the developer runs `givn archive --change review-proof-demo`
    Then  the command exits non-zero
    And  stderr says the verification receipt is stale
    And  stderr names the changed boundary
    And  the change directory still exists under givn/changes/
    And  no archive candidate exists for "review-proof-demo"
    Examples:
      | changed content |
      | delta feature |
      | verify command |
      | source code |

  @archive-proof
  Scenario: Evidence-only recovery reuses successful test levels and runs only the failed test level
    Given  an unproven candidate has a passed non_e2e test level and a failed e2e test level
    And  only archive evidence has changed since those executions
    And  the end-to-end runner now produces a fresh valid passing result
    When  the developer retries `givn archive --change proof-demo`
    Then  the archive becomes proven
    And  the non_e2e test level is not executed again
    And  only the failed e2e test level executes

  @archive-proof
  Scenario: A changed relevant input invalidates each affected test level before reuse
    Given  an unproven candidate has passed regular and e2e test level results
    And  a committed source repair changes relevant inputs shared by both test levels
    When  the developer retries `givn archive --change proof-demo`
    Then  neither stale test-level result is reused as proof
    And  each affected test level executes once against the repaired candidate
    And  proof requires fresh valid passing results for the repaired inputs

  @archive-proof
  Scenario: Retry uses cheap input checks rather than blanket review revalidation
    Given  an unproven candidate has completed merging and passed verification
    And  finalization publication failed
    And  its relevant inputs and accepted review evidence are unchanged
    When  the developer retries `givn archive --change proof-demo`
    Then  revision and relevant-content checks confirm reusable evidence
    And  the completed merge and review are not repeated
    And  no full verification run is required solely because this is a retry

  @archive-proof
  Scenario: Archive-directory evidence exemptions remain broad during proof reuse
    Given  an unproven candidate has valid passed verification results
    And  only files within the exempt archive directory have changed
    When  the developer retries `givn archive --change proof-demo`
    Then  those changes do not invalidate the recorded test-level results
    And  proof reuse does not require an evidence-output allowlist
    And  the command reports that executable changes inside exempt paths may escape cheap input checks

  @archive-proof
  Scenario: A stale passing result cannot prove a new archive execution
    Given  a merged archive candidate has an old passing non_e2e result file
    And  the non_e2e test level is required and its runner exits successfully without writing output
    When  the developer runs `givn archive --change proof-demo`
    Then  the old result was removed before execution
    And  the candidate remains unproven because fresh output is missing

  @archive-proof
  Scenario: Scope inputs are captured before archive verification and checked afterward
    Given  a merged archive candidate is ready for non_e2e test level
    And  the runner writes fresh valid passing output but changes a relevant source file during execution
    When  the developer runs `givn archive --change proof-demo`
    Then  the candidate remains unproven because relevant inputs changed during execution
    And  no passing test-level evidence is rebound to the modified inputs

  @archive-proof
  Scenario: No-behavior-change archive retains merged-candidate verification
    Given  a completed change declares "Behavior change: none", explicitly skips specs and has no delta feature files
    And  changed-scenario verification is recorded as not applicable
    And  applicable identity, integrity and review checks pass
    When  the developer runs `givn archive --change maintenance-demo`
    Then  archive does not require invented delta scenarios or a changed-scenario receipt
    And  applicable merged-candidate verification still runs before the archive is proven

  @archive-proof
  Scenario Outline: An inconsistent no-behavior-change archive exemption is refused before mutation
    Given  a completed change declares "Behavior change: none"
    And  the change has <delta state> and <specs disposition>
    And  changed-scenario verification is recorded as not applicable
    When  the developer runs `givn archive --change maintenance-demo`
    Then  the command exits non-zero and names <reason>
    And  no active change, archive receipt or permanent specification is mutated
    And  no merged-candidate verification runner executes
    Examples:
      | delta state | specs disposition | reason |
      | executable delta features | an explicitly skipped specs artifact | executable deltas contradicting no behavior change |
      | no delta feature files | no explicit specs skip | the missing explicit specs skip |

  @archive-proof
  Scenario: Archive refuses a projected interaction-inventory mismatch before moving the change
    Given  a givn project with a completed change "archive-projection" ready to archive
    And  the change's delta adds an E2E scenario "Consumer cancels an order" without an interaction row
    When  the user runs `givn archive --change archive-projection`
    Then  the command exits non-zero
    And  stderr contains "interaction inventory mismatch"
    And  stderr contains "use case 'demo-cap'"
    And  stderr contains "capability 'demo-cap'"
    And  stderr contains "unlisted @e2e scenario 'Consumer cancels an order'"
    And  the change directory still exists under givn/changes/
    And  no archive candidate exists for "archive-projection"

  @archive-proof
  Scenario: Archive publishes a consistent projected interaction inventory
    Given  a givn project with a completed change "archive-projection" ready to archive
    And  the change's delta adds an E2E scenario "Consumer cancels an order" with its interaction row
    When  the user runs `givn archive --change archive-projection`
    Then  the command exits 0
    And  the change directory no longer exists under givn/changes/

  @archive-proof
  Scenario: Archive refuses a merged candidate whose interaction inventory is inconsistent
    Given  an unproven archive candidate "archive-projection" with a merged corpus and no test levels
    And  the permanent interaction inventory does not declare an E2E scenario that the merged corpus contains
    When  the user runs `givn archive --change archive-projection`
    Then  the command exits non-zero
    And  stderr contains "interaction inventory mismatch"
    And  stderr contains "use case 'demo-cap'"
    And  stderr contains "capability 'demo-cap'"
    And  the candidate remains unproven and repairable in place
    And  no test level ran for the candidate

  @archive-proof
  Scenario: Archive refuses an enforced change without the enforced rebuild decision before moving
    Given  a completed change with ise effective and default_rebuild true whose design has no enforced Rebuild decision
    And  the change otherwise passes the archive preflight
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change enforced-change`
    Then  the command exits non-zero
    And  stderr contains "Rebuild decision"
    And  the change directory is still under givn/changes/
    And  no archive candidate is published

  @archive-proof
  Scenario: Archive refuses an enforced rebuild without clean evidence before moving
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context`
    And  the change otherwise passes the archive preflight
    And  the change event log records no Givn-source successful `ise clean` evidence for the declared targets
    And  the review records `Rebuild execution: same context`
    When  the user runs `givn archive --change enforced-change`
    Then  the command exits non-zero
    And  stderr contains "ise clean"
    And  the change directory is still under givn/changes/

  @archive-proof
  Scenario: Archive refuses an enforced rebuild without check evidence before moving
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context`
    And  the change otherwise passes the archive preflight
    And  the change event log records Givn-source successful `ise clean` evidence for the declared targets
    And  the change event log records no Givn-source successful `ise check --since` evidence after the clean
    And  the review records `Rebuild execution: same context`
    When  the user runs `givn archive --change enforced-change`
    Then  the command exits non-zero
    And  stderr contains "ise check --since"
    And  the change directory is still under givn/changes/

  @archive-proof
  Scenario: Archive refuses an enforced skip without the reviewed confirmation
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project`
    And  the change otherwise passes the archive preflight
    And  the review records no `Rebuild skip confirmed` line
    When  the user runs `givn archive --change enforced-change`
    Then  the command exits non-zero
    And  stderr contains "Rebuild skip confirmed"
    And  the change directory is still under givn/changes/

  @archive-proof
  Scenario: Archive refuses a skip confirmed only in review
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project`
    And  the change otherwise passes the archive preflight
    And  the design-review records no `Rebuild skip confirmed` line
    And  the review records `Rebuild skip confirmed: isolated fixture project`
    When  the user runs `givn archive --change enforced-change`
    Then  the command exits non-zero
    And  stderr contains "Rebuild skip confirmed"
    And  the change directory is still under givn/changes/

  @archive-proof
  Scenario: Archive accepts a reviewed skip before moving
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project`
    And  the design-review records `Rebuild skip confirmed: isolated fixture project`
    And  the review records `Rebuild skip confirmed: isolated fixture project`
    And  the change otherwise passes the archive preflight
    When  the user runs `givn archive --change enforced-change`
    Then  the command exits 0
    And  the change directory has been moved to givn/archive/

  @archive-proof
  Scenario: Archive preserves the instance token for an enforced rebuild
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context`
    And  the change has Givn-source clean and check evidence and a committed `.ise-rebuild-instance` token
    And  the change otherwise passes the archive preflight
    And  the review records `Rebuild execution: same context`
    When  the user runs `givn archive --change enforced-change`
    Then  the command exits 0
    And  `givn/archive/enforced-change/.ise-rebuild-instance` exists with the same token

  @archive-proof
  Scenario: Archive refuses a declared visual change whose visual review gate fails
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-fail" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change's review.md contains no visual verdict
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-fail`
    Then  the command exits non-zero
    And  stderr contains "VISUAL-REVIEW"
    And  the change directory still exists under givn/changes/

  @archive-proof
  Scenario: Archive accepts a declared visual change with a passing verdict and no approval receipt
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-ready" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has no visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-ready`
    Then  the command exits 0

  @archive-proof
  Scenario: Archive refuses a declared visual change with a required approval policy and no receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed change "visual-approval-missing" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-approval-missing`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"
    And  the change directory still exists under givn/changes/

  @archive-proof
  Scenario: Archive refuses a declared visual change with a rejected approval receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed change "visual-approval-rejected" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has a rejected visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-approval-rejected`
    Then  the command exits non-zero
    And  stderr contains "rejected"
    And  the change directory still exists under givn/changes/

  @archive-proof
  Scenario Outline: Archive refuses a declared visual change whose approval receipt is stale
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed change "visual-approval-stale" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    And  the visual approval digest input "<path>" changes after approval
    When  the user runs `givn archive --change visual-approval-stale`
    Then  the command exits non-zero
    And  stderr contains "stale"
    And  the change directory still exists under givn/changes/
    Examples:
      | path |
      | docs/design/screens/reader.md |
      | visual-diff.md |

  @archive-proof
  Scenario: Archive accepts a declared visual change with a required approved receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed change "visual-approval-ready" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-approval-ready`
    Then  the command exits 0

  @archive-proof
  Scenario Outline: Archive resume refuses a declared visual change whose required approval receipt does not hold
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  an unproven declared visual archive candidate "visual-approval-resume" whose required approval receipt is "<state>"
    When  the user runs `givn archive --change visual-approval-resume`
    Then  the command exits non-zero
    And  stderr contains "<error>"
    And  the archive candidate is recorded as unproven
    Examples:
      | state | error |
      | missing | Visual approval receipt |
      | stale | stale |
      | rejected | rejected |

  @archive-proof
  Scenario: Archive resume accepts a declared visual change with a required approved receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  an unproven declared visual archive candidate "visual-approval-resume-ok" whose required approval receipt is "approved"
    When  the user runs `givn archive --change visual-approval-resume-ok`
    Then  the command exits 0

  @archive-proof
  Scenario Outline: Archive with clean-trunk refuses to run on the default branch
    Given  a committed <backend> project with clean-trunk enabled on the default branch
    And  a completed clean-trunk change "proof-demo" ready to archive on branch "givn/proof-demo"
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr names the clean-trunk addon
    And  stderr names the change branch "givn/proof-demo"
    And  stderr guides the user to fast-forward merge the change branch into the default branch after archiving
    And  the change directory remains under givn/changes/
    And  no archive candidate exists for "proof-demo"
    Examples:
      | backend |
      | Git |
      | Fossil |

  @archive-proof
  Scenario: Archive with clean-trunk refuses on a detached HEAD
    Given  a committed Git project with clean-trunk enabled on a detached HEAD
    And  a completed clean-trunk change "proof-demo" ready to archive on branch "givn/proof-demo"
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr names the clean-trunk addon
    And  stderr names the change branch "givn/proof-demo"
    And  the change directory remains under givn/changes/

  @archive-proof
  Scenario: Archive with clean-trunk refuses to run on another branch
    Given  a committed Git project with clean-trunk enabled on branch "other-work"
    And  a completed clean-trunk change "proof-demo" ready to archive on branch "givn/proof-demo"
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits non-zero
    And  stderr names the clean-trunk addon
    And  stderr names the current branch "other-work"
    And  stderr names the change branch "givn/proof-demo"
    And  the change directory remains under givn/changes/

  @archive-proof
  Scenario Outline: Archive with clean-trunk accepts the change branch
    Given  a committed <backend> project with clean-trunk enabled on branch "givn/proof-demo"
    And  a completed clean-trunk change "proof-demo" ready to archive
    And  the full suite passes against the merged permanent specs
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits 0
    And  the archive at givn/archive/proof-demo/ carries a proven verification receipt
    Examples:
      | backend |
      | Git |
      | Fossil |

  @archive-proof
  Scenario Outline: Disabled clean-trunk leaves archive behavior unchanged
    Given  a committed <backend> project with clean-trunk disabled on the default branch
    And  a completed clean-trunk change "proof-demo" ready to archive
    And  the full suite passes against the merged permanent specs
    When  the user runs `givn archive --change proof-demo`
    Then  the command exits 0
    And  the archive at givn/archive/proof-demo/ carries a proven verification receipt
    Examples:
      | backend |
      | Git |
      | Fossil |
