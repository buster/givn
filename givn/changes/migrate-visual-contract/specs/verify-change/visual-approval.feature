@givn.delta @visual-approval
Feature: Visual approval

  @givn.added @visual-approval
  Scenario Outline: A legacy project cannot record a visual approval decision
    Given  a givn project without a `user-interfaces` key
    And  the user starts a change "legacy-change"
    When  the user runs `givn visual <decision> --change legacy-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
    Examples:
      | decision |
      | approve  |
      | reject   |
