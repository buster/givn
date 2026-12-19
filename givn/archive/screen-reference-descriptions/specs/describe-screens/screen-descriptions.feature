@givn.delta @screen-descriptions
Feature: Screen descriptions

  @givn.added
  Scenario: A screen reference without a visible description is refused
    Given a declared web project whose screen description "reader" embeds a reference without a description
    When the user runs `givn lint`
    Then the command exits non-zero
    And stderr contains "reader/360x780--default.png"
    And stderr contains "description"

  @givn.added
  Scenario: Design guidance requires a short description for each screen reference
    Given a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When the user runs `givn instructions design --change visual-ui-review`
    Then the command exits 0
    And stdout contains "short visible description"
    And stdout contains "same line"
