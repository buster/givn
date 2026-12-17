@givn.delta @rebuild-finding
Feature: Rebuild finding

  @givn.added @wip
  Scenario: Review guidance classifies a rebuild visual difference as a Rebuild finding
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "visual difference"
    And  stdout contains "Rebuild finding"
    And  stdout contains "spec gap"
    And  stdout contains "implementation bug"
    And  stdout contains "e2e test bug"
    And  stdout contains "irrelevant deviation"
