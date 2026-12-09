@givn.delta @initialize-a-project
Feature: initialize-a-project

  @givn.added
  Scenario: First initialization places the startup block directly below the leading heading
    Given  a project root without a givn/ directory whose AGENTS.md opens with the heading "# Sample Project" followed by project notes
    When  the user runs `givn init --agents opencode`
    Then  the managed project startup block appears directly below the leading heading
    And  the project notes follow the startup block

  @givn.added
  Scenario: First initialization places the startup block at the top without a leading heading
    Given  a project root without a givn/ directory whose AGENTS.md holds project notes without a level-one heading
    When  the user runs `givn init --agents opencode`
    Then  the managed project startup block appears at the top of AGENTS.md
    And  the project notes follow the startup block

  @givn.added
  Scenario: Refreshing an existing startup block keeps its position and surrounding instructions
    Given  an initialized project whose AGENTS.md carries an outdated managed startup block after a hand-written architecture note
    And  a hand-written review note follows the managed startup block
    When  the user runs `givn skills sync`
    Then  the managed startup block content is refreshed
    And  the architecture note remains above the managed startup block
    And  the review note remains below the managed startup block
    And  both notes remain byte-for-byte unchanged

  @givn.added
  Scenario: The managed startup block opens with the perfection quote and the three thoroughness rules
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode`
    Then  the managed startup block states directly after its introduction "Perfection is achieved, not when there is nothing more to add, but when there is nothing left to take away."
    And  the managed startup block states the rule "think thoroughly before cutting"
    And  the managed startup block states the rule "take no shortcuts on effort"
    And  the managed startup block states the rule "keep only the essential"
