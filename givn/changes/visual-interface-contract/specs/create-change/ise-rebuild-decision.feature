@givn.delta @ise-rebuild-decision
Feature: ise-rebuild-decision

  @givn.added @wip
  Scenario: A declared web or tui rebuild carries the Visual Design Contract
    Given  a declared web project with a complete valid visual contract
    And  a change "rebuild-change" whose design records a rebuild and omits the Visual Design Contract
    When  the user runs `givn check design --change rebuild-change`
    Then  the command exits non-zero
    And  stderr contains "Visual Design Contract"

  @givn.added @wip
  Scenario: Design guidance states the rebuild visual verification obligation
    Given  a declared web project with a complete valid visual contract and `ise` effective
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "visual verification obligation"
    And  stdout contains "every canonical"
    And  stdout contains "Behavior change: none"
