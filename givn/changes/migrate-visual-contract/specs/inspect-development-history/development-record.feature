@givn.delta @development-record
Feature: Development record

  @givn.modified @e2e
  Scenario: Consumer runs a lifecycle step and reads its recorded actions
    Given  a project root with givn/ initialised
    And  a change "demo" exists with artifact "proposal.md"
    When  the user runs `givn status --change demo`
    And  the user runs `givn history --change demo --json`
    Then  the command exits 0
    And  the machine-readable record names the status command for "demo"
    And  the machine-readable record carries a duration for that command
    And  record visual reference "docs/design/screens/development-report/360x780--lifecycle-actions.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--lifecycle-actions.png"

  @givn.modified @e2e
  Scenario: Consumer reads the development record as machine-readable output
    Given  a project root with givn/ initialised
    And  a change "demo" with a recorded history
    When  the user runs `givn history --change demo --json`
    Then  the command exits 0
    And  the output names every recorded entry with its kind, its scope, and its duration
    And  record visual reference "docs/design/screens/development-report/360x780--machine-readable.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--machine-readable.png"
