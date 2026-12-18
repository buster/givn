@givn.delta @agent-activity-reporting
Feature: Agent activity reporting

  @givn.modified @e2e @agent-activity-reporting
  Scenario Outline: Consumer installs the agent reporter and its reported activity lands in the record
    Given  an initialized project with the installed "<target>" reporter
    And  a change "demo" exists with artifact "proposal.md"
    When  the installed reporter reports a completed tool call, a subagent, and a question wait
    And  the consumer runs `givn history --change demo --json`
    Then  the command exits 0 and the machine-readable record names the reported activity
    And  the reporter describes the record as best-effort rather than complete
    And  local recording paths are gitignored and absent from tracked files and repository history
    And  the terminal transcript is captured for this scenario
    And  record visual reference "docs/design/screens/development-report/360x780--reported-activity.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--reported-activity.png"
    Examples:
      | target |
      | omp |
      | opencode |
      | claude |
      | maki |
