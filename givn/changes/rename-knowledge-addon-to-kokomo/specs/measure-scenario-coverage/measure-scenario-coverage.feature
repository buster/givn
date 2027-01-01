@givn.delta @measure-scenario-coverage
Feature: measure-scenario-coverage

  @givn.modified @measure-scenario-coverage @wip
  Scenario: A knowledge selector resolves a story to its linked acceptance criteria scenarios
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge ST-001`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: ST-001 -> AC-001"
    And  the selected scenarios include "features/booking.feature :: book an appointment"
    And  the selected scenarios exclude "features/booking.feature :: confirm a booking"
    And  the selected scenarios exclude "features/cart.feature :: add an item"

  @givn.modified @measure-scenario-coverage @wip
  Scenario: A knowledge record resolves to its linked acceptance criteria
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge <record>`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: <record> -> <criteria>"
    Examples:
      | record | criteria |
      | AC-001 | AC-001 |
      | AC-002 | AC-002 |
      | ST-001 | AC-001 |
      | ST-002 | AC-002, AC-003 |
      | EP-001 | AC-001 |
      | MS-001 | AC-001 |
      | RULE-001 | AC-001 |
      | RULE-002 | AC-002 |
      | CMD-001 | AC-001 |
      | POL-001 | AC-002 |
      | RM-001 | AC-002 |
      | IF-001 | AC-002 |
      | AGG-001 | AC-001 |
      | PROC-001 | AC-001, AC-002 |
      | BC-001 | AC-001, AC-002 |
      | SD-001 | AC-001, AC-002 |
      | CHG-001 | AC-001 |

  @givn.modified @measure-scenario-coverage @wip
  Scenario: Multiple knowledge selectors combine with OR
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge ST-001 --knowledge AC-002`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: ST-001, AC-002 -> AC-001, AC-002"
    And  the selected scenarios include "features/booking.feature :: book an appointment"
    And  the selected scenarios include "features/booking.feature :: confirm a booking"
    And  the selected scenarios exclude "features/cart.feature :: add an item"

  @givn.modified @measure-scenario-coverage @wip
  Scenario: A knowledge selector combines with another selector kind using AND
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge <record> <selectors>`
    Then  the command exits 0
    And  the selected scenarios include "<selected>"
    And  the selected scenarios exclude "<excluded>"
    Examples:
      | record | selectors | selected | excluded |
      | ST-001 | features/rebooking.feature | features/rebooking.feature :: reschedule an appointment | features/booking.feature :: book an appointment |
      | BC-001 | --tags "@e2e" | features/booking.feature :: confirm a booking | features/booking.feature :: book an appointment |
      | BC-001 | --title "confirm" | features/booking.feature :: confirm a booking | features/booking.feature :: book an appointment |

  @givn.modified @measure-scenario-coverage @wip
  Scenario: A dry run with a knowledge selector prints the knowledge trace without running the coverage command
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge ST-001`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: ST-001 -> AC-001"
    And  stdout contains "Selected scenarios (2, level: non-e2e):"
    And  stdout lists "Knowledge trace:" before "Selected scenarios ("
    And  the coverage measure command was not invoked

  @givn.modified @measure-scenario-coverage @wip
  Scenario: The text report prints the knowledge trace before the selected scenarios and the touched files
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    And  the coverage report covers 31 of 37 valid lines of "src/booking/calendar.rs" at lines "45-62" and "118-130"
    When  the user runs `givn coverage --knowledge ST-001`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: ST-001 -> AC-001"
    And  stdout lists "Knowledge trace:" before "Selected scenarios ("
    And  stdout lists "Selected scenarios (" before "Touched files (covered/valid lines):"
    And  stdout contains "src/booking/calendar.rs"

  @givn.modified @measure-scenario-coverage @wip
  Scenario: The JSON report carries the knowledge trace alongside the selected scenarios
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --json --knowledge ST-001`
    Then  the command exits 0
    And  stdout is valid JSON
    And  the JSON report carries the knowledge record "ST-001" with acceptance criterion "AC-001"
    And  the JSON report carries the selected scenarios and the detected coverage level "non-e2e"

  @givn.modified @measure-scenario-coverage @wip
  Scenario: The JSON report carries the knowledge trace alongside the touched files
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    And  the coverage report covers 31 of 37 valid lines of "src/booking/calendar.rs" at lines "45-62" and "118-130"
    When  the user runs `givn coverage --json --knowledge ST-001`
    Then  the command exits 0
    And  stdout is valid JSON
    And  the JSON report carries the knowledge record "ST-001" with acceptance criterion "AC-001"
    And  the JSON report carries the touched file "src/booking/calendar.rs" with covered lines "31/37" and the covered line ranges "L45-62, L118-130"

  @givn.removed
  Scenario: A knowledge selector is refused when the knowledge addon is disabled
    Given  a Givn project

  @givn.added @measure-scenario-coverage @wip
  Scenario: A knowledge selector is refused when the kokomo addon is disabled
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --knowledge ST-001`
    Then  the command exits non-zero
    And  stderr contains "kokomo addon is disabled"
    And  the coverage measure command was not invoked

  @givn.modified @measure-scenario-coverage @wip
  Scenario: A knowledge selector naming an unknown record is refused
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --knowledge ST-999`
    Then  the command exits non-zero
    And  stderr contains "ST-999"
    And  stderr contains "not found"
    And  the coverage measure command was not invoked

  @givn.modified @measure-scenario-coverage @wip
  Scenario: A knowledge record without linked acceptance criteria is refused
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --knowledge TERM-001`
    Then  the command exits non-zero
    And  stderr contains "TERM-001"
    And  stderr contains "no linked acceptance criteria"
    And  the coverage measure command was not invoked

  @givn.modified @measure-scenario-coverage @wip
  Scenario: A knowledge selector whose resolved acceptance criteria match no scenario is refused
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --knowledge AC-003`
    Then  the command exits non-zero
    And  stderr contains "no scenarios matched"
    And  stderr contains "AC-003"
    And  the coverage measure command was not invoked

  @givn.modified @measure-scenario-coverage @wip
  Scenario: A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge ST-001`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: ST-001 -> AC-001"
    And  the selected scenarios include "features/booking.feature :: book an appointment"
    And  the selected scenarios exclude "features/followup.feature :: plan a follow-up appointment"

  @givn.modified @measure-scenario-coverage @wip
  Scenario: Aliased and section-anchored relation wikilinks resolve to the linked acceptance criteria
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge <record>`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: <record> -> AC-004"
    And  the selected scenarios include "features/followup.feature :: plan a follow-up appointment"
    Examples:
      | record |
      | ST-003 |
      | RULE-003 |

  @givn.modified @measure-scenario-coverage @wip
  Scenario: A subdomain resolves through the knowledge graph to the acceptance criteria of its bounded context, epic, and story
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge SD-002`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: SD-002 -> AC-005"
    And  the selected scenarios include "features/followup.feature :: confirm the follow-up appointment"
