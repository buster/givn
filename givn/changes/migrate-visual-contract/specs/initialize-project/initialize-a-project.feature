@givn.delta @initialize-a-project
Feature: Initialize a project

  @givn.added
  Scenario: Init warns when no user interface declaration is chosen
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode`
    Then  the command exits 0
    And  the file "givn/config.yaml" has no `user-interfaces` key
    And  stdout contains "legacy visual path is rejected in Givn 1.1.0"
    And  stdout contains "user-interfaces"
