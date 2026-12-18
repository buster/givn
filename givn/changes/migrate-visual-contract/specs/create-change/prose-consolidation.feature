@givn.delta @prose-consolidation
Feature: prose-consolidation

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
