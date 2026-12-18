@givn.delta @prose-consolidation
Feature: prose-consolidation

  @givn.modified @e2e
  Scenario: Canonical E2E policy is emitted by specs instructions
    Given  a givn project
    When  the user runs `givn instructions specs --change visual-ui-review`
    Then  stdout contains "one E2E evidence scenario per distinct real user action"
    And  stdout does not contain "one `@e2e` scenario per User Interaction Inventory entry"
    And  stdout contains "record visual reference"
    And  stdout contains "evidence/visual/screens/"
    And  stdout contains "docs/design/tokens.json"
    And  stdout does not contain "Samsung S24"
    And  stdout does not contain "final-state screenshot"

  @givn.modified
  Scenario: Canonical policy uses transcripts for terminal interfaces
    Given  a givn project
    When  the user runs `givn instructions specs --change visual-ui-review`
    Then  stdout contains "transcript"
    And  stdout contains "keeps the transcript contract"
    And  stdout contains "API-only"
    And  stdout contains "capabilities are exempt from visual evidence"

  @givn.modified
  Scenario: Canonical policy requires evidence for every declared UI state
    Given  a givn project
    When  the user runs `givn instructions specs --change prose-consolidation`
    Then  stdout contains "affected Screen state"
    And  stdout contains "record visual reference"
    And  stdout contains "<screen-capture-size>--<state>.<ext>"
    And  stdout contains "names the affected screens and"
