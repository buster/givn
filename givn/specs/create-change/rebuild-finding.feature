@rebuild-finding
Feature: Rebuild finding

  @e2e @rebuild-finding
  Scenario: The review guidance requires one rebuild finding outcome before any fix
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the review guidance for an active change
    Then  the command exits 0
    And  the served review guidance requires exactly one rebuild finding outcome before any fix
    And  the served review guidance names "spec gap", "implementation bug", "e2e test bug", and "irrelevant deviation"
    And  the served review guidance states that only "spec gap" is a gap in the Specification
    And  the terminal transcript is captured for this scenario

  @rebuild-finding
  Scenario: The proposal guidance names the corrective route for each outcome
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the proposal guidance for an active change
    Then  the command exits 0
    And  the served proposal guidance names the record and its outcome for a corrective change
    And  the served proposal guidance sends "implementation bug" back to the agent with no corpus edit
    And  the served proposal guidance carries the corpus or E2E suite edit for "spec gap" and "e2e test bug"
    And  the served proposal guidance records "irrelevant deviation" in the corpus

  @rebuild-finding
  Scenario: A rebuild finding record names the artifact rather than its finder
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the proposal guidance for an active change
    Then  the command exits 0
    And  the served proposal guidance requires the record to name the wrong artifact, not who found it

  @rebuild-finding
  Scenario: An e2e test bug stops the rebuild until the test is corrected
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the review guidance for an active change
    Then  the command exits 0
    And  the served review guidance stops a rebuild on "e2e test bug" and restarts it after the test is corrected
    And  the served review guidance states that the corrected test is a Specification correction, not an exception to the freeze

  @rebuild-finding
  Scenario: Review guidance classifies a rebuild visual difference as a Rebuild finding
    Given  a declared web project with a complete valid visual contract and `ise` effective
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "visual difference"
    And  stdout contains "Rebuild finding"
    And  stdout contains "spec gap"
    And  stdout contains "implementation bug"
    And  stdout contains "e2e test bug"
    And  stdout contains "irrelevant deviation"
