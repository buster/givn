@givn.delta @serve-extended-rules
Feature: serve-extended-rules

  @givn.added @wip
  Scenario: The retired dev-principles instruction is refused with a pointer to steps
    Given  a Givn project
    When  the user runs `givn instructions dev-principles`
    Then  the command fails
    And  stderr contains "dev-principles"
    And  stderr contains "givn instructions steps"

  @givn.added @wip
  Scenario: The steps instruction requires thoroughness before reduction
    Given  a Givn project with an active change
    When  the author requests the steps instructions through the Givn CLI
    Then  the command exits 0
    And  the served steps instruction requires thinking thoroughly before cutting
    And  the served steps instruction requires taking no shortcuts on effort
    And  the served steps instruction requires keeping only the essential

  @givn.added @wip
  Scenario: The steps instruction carries the folded coding rules
    Given  a Givn project with an active change
    When  the author requests the steps instructions through the Givn CLI
    Then  the command exits 0
    And  the served steps instruction rejects hypothetical providers and registries
    And  the served steps instruction forbids leftover aliases, re-exports, and commented-out scaffolding
    And  the served steps instruction forbids warning suppression or special-casing instead of fixing the cause
    And  the served steps instruction treats code ownership as collaborative

  @givn.added @wip
  Scenario: The architecture-principles instruction weighs effort after the full analysis
    Given  a Givn project
    When  the author requests the architecture-principles instruction through the Givn CLI
    Then  the command exits 0
    And  the served guidance forbids rejecting a sound solution because the refactor costs effort
    And  the served guidance requires cutting unnecessary layers and interfaces after the full analysis

  @givn.added @wip
  Scenario: The review instruction checks for effort shortcuts and removable code or documentation
    Given  a Givn project with an active change
    When  the reviewer requests the review instructions through the Givn CLI
    Then  the command exits 0
    And  the served review instruction requires checking for effort shortcuts
    And  the served review instruction requires checking for code or documentation that can be removed

  @givn.modified @wip
  Scenario: Served development guidance requires modular boundaries from the start
    Given  a project is about to make its first production implementation
    When  the author requests the architecture-principles guidance
    Then  the guidance requires cohesive responsibility modules narrow Component interfaces external adapters separate composition and explicit dependency direction
    And  a narrow module API is acceptable unless isolation or substitution needs an explicit interface
