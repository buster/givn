@givn.delta @user-interface-declaration
Feature: User interface declaration

  @givn.removed
  Scenario: The legacy advisory from lint does not change the exit code
    Given  a Givn project

  @givn.added
  Scenario: Project lint refuses an undeclared legacy project
    Given  a givn project without a `user-interfaces` key in `givn/config.yaml` and a clean feature
    And  the `givn/config.yaml` bytes are recorded
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
    And  the `givn/config.yaml` bytes equal the recorded bytes

  @givn.added
  Scenario: Change-scoped lint refuses an undeclared legacy project
    Given  a givn project without a `user-interfaces` key in `givn/config.yaml`
    And  a change "legacy-change" whose design declares `Interface: none`
    And  the `givn/config.yaml` bytes are recorded
    When  the user runs `givn lint --change legacy-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
    And  the `givn/config.yaml` bytes equal the recorded bytes

  @givn.added
  Scenario: Status reports the rejected legacy path and a prepared visual migration change
    Given  a givn project without a `user-interfaces` key in `givn/config.yaml`
    And  a prepared visual migration change "migrate-visual-contract-1-1-0"
    And  an existing change named "other-change"
    When  the user runs `givn status`
    Then  the command exits 0
    And  stdout contains "User interfaces: legacy"
    And  stderr contains "no user interface declaration"
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "migrate-visual-contract-1-1-0"
