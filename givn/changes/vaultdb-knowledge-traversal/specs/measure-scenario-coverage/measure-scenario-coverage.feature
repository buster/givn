@givn.delta @measure-scenario-coverage
Feature: Measure scenario coverage

  @givn.added
  Scenario: A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector
    Given a Givn project with script-based coverage commands and the knowledge addon enabled
    And a knowledge coverage corpus
    When the user runs `givn coverage --dry-run --knowledge ST-001`
    Then the command exits 0
    And stdout contains "Knowledge trace: ST-001 -> AC-001"
    And the selected scenarios include "features/booking.feature :: book an appointment"
    And the selected scenarios exclude "features/followup.feature :: plan a follow-up appointment"

  @givn.added
  Scenario Outline: Aliased and section-anchored relation wikilinks resolve to the linked acceptance criteria
    Given a Givn project with script-based coverage commands and the knowledge addon enabled
    And a knowledge coverage corpus
    When the user runs `givn coverage --dry-run --knowledge <record>`
    Then the command exits 0
    And stdout contains "Knowledge trace: <record> -> AC-004"
    And the selected scenarios include "features/followup.feature :: plan a follow-up appointment"
    Examples:
      | record   |
      | ST-003   |
      | RULE-003 |

  @givn.added
  Scenario: A subdomain resolves through the knowledge graph to the acceptance criteria of its bounded context, epic, and story
    Given a Givn project with script-based coverage commands and the knowledge addon enabled
    And a knowledge coverage corpus
    When the user runs `givn coverage --dry-run --knowledge SD-002`
    Then the command exits 0
    And stdout contains "Knowledge trace: SD-002 -> AC-005"
    And the selected scenarios include "features/followup.feature :: confirm the follow-up appointment"
