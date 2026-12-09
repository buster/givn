@givn.delta @refresh-generated-guidance
Feature: refresh-generated-guidance

  @givn.added @wip
  Scenario: Synchronization removes a recognizable generated dev-principles skill
    Given  an initialized addon-free project selecting opencode
    And  a recognizable generated dev-principles skill at ".opencode/skills/givn-dev-principles/SKILL.md"
    When  the user runs `givn skills sync`
    Then  the directory ".opencode/skills/givn-dev-principles" does not exist

  @givn.added @wip
  Scenario: Synchronization preserves a custom dev-principles skill and reports a manual transition
    Given  an initialized addon-free project selecting opencode
    And  a custom dev-principles skill at ".opencode/skills/givn-dev-principles/SKILL.md" with content "# Custom dev principles"
    When  the user runs `givn skills sync`
    Then  the file ".opencode/skills/givn-dev-principles/SKILL.md" contains "# Custom dev principles"
    And  stdout contains "manual transition"
    And  stdout contains "givn-dev-principles"
    And  stdout contains "givn-steps"
