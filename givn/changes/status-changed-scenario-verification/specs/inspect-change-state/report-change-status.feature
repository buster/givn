@givn.delta @report-change-status
Feature: report-change-status

  @givn.modified @e2e
  Scenario: Detail mode — active change with all required done (text)
    Given  a project root with givn/ initialised
    And  a change "done" exists with all required artifacts complete
    And  the change has no verification receipt
    When  the user invokes `givn status --change done`
    Then  the command exits 0
    And  stdout reports that required artifacts are complete
    And  the status reports changed-scenario verification state "missing"
    And  stdout contains a line "Changed-scenario verification:"
    And  stdout contains a line "Gates:  review, archive"
    And  stdout does not claim "ready-to-archive" or "Ready to archive"
    And  the terminal transcript is captured for this scenario

  @givn.modified
  Scenario Outline: Status reports receipt freshness separately from artifact completion
    Given  a change "done" exists with all required artifacts complete
    And  <receipt condition>
    When  the user runs <command>
    Then  the command exits 0
    And  the status reports required artifacts as complete
    And  the status reports changed-scenario verification state "<verification state>"
    And  the status does not claim that artifact completion establishes archive readiness
    Examples:
      | receipt condition | command | verification state |
      | a green receipt matches the current relevant inputs | `givn status --change done` | current |
      | tested executable inputs changed after a green receipt | `givn status --change done` | stale |
      | no verification receipt exists | `givn status --change done` | missing |
      | a green receipt matches the current relevant inputs | `givn status --change done --json` | current |
      | tested executable inputs changed after a green receipt | `givn status --change done --json` | stale |
      | no verification receipt exists | `givn status --change done --json` | missing |

  @givn.added
  Scenario: Status reports changed-scenario verification as pending before tasks
    Given a project root with givn/ initialised
    And a change "pending-demo" exists with artifact "proposal.md"
    When the user runs `givn status --change pending-demo`
    Then the command exits 0
    And stdout contains a line "Changed-scenario verification:"
    And the status reports changed-scenario verification state "pending"
    And stdout contains "first required in tasks"
    And stdout contains a line "Gates:  review, archive"

  @givn.added
  Scenario: Status reports changed-scenario verification block details for a current receipt
    Given a change "done" exists with all required artifacts complete
    And a green receipt matches the current relevant inputs
    When the user runs `givn status --change done`
    Then the command exits 0
    And the status reports changed-scenario verification state "current"
    And stdout contains "current (2 scenarios at "
    And stdout contains a line "Gates:  review, archive"

  @givn.added
  Scenario: Status reports documentation-only reuse with both revisions
    Given a change "done" exists with all required artifacts complete
    And a green receipt matches the current relevant inputs
    And the developer commits only documentation after the green receipt
    When the user runs `givn status --change done`
    Then the command exits 0
    And the status reports changed-scenario verification state "documentation-only reuse"
    And stdout contains "tested "
    And stdout contains ", HEAD "
    And stdout contains "2 scenarios"

  @givn.added
  Scenario: Status reports stale changed-scenario verification with reasons and rerun command
    Given a change "done" exists with all required artifacts complete
    And tested executable inputs changed after a green receipt
    When the user runs `givn status --change done`
    Then the command exits 0
    And the status reports changed-scenario verification state "stale"
    And stdout contains "Reasons:"
    And stdout contains "delta features changed"
    And stdout contains "givn check tasks --change done"

  @givn.added
  Scenario: Status reports an unreadable changed-scenario verification receipt
    Given a change "done" exists with all required artifacts complete
    And the change has a malformed verification receipt
    When the user runs `givn status --change done`
    Then the command exits 0
    And the status reports changed-scenario verification state "unreadable"
    And stdout contains "Detail:"

  @givn.added
  Scenario: Status reports changed-scenario verification as not applicable for a no-behavior change
    Given a change "maintenance" exists with all required artifacts complete
    And the change declares no behavior change
    When the user runs `givn status --change maintenance`
    Then the command exits 0
    And the status reports changed-scenario verification state "not applicable"
    And stdout contains "Behavior change: none"
    And stdout contains a line "Gates:  none"

  @givn.added
  Scenario: Status reports changed-scenario verification as JSON details
    Given a change "done" exists with all required artifacts complete
    And a green receipt matches the current relevant inputs
    When the user runs `givn status --change done --json`
    Then the command exits 0
    And stdout mentions "\"changed_scenario_verification\":"
    And stdout mentions "\"state\": \"current\""
    And stdout mentions "\"scenarios\": 2"
    And stdout mentions "\"gates\": ["
