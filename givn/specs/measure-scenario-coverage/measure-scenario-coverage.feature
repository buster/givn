@measure-scenario-coverage
Feature: Measure scenario coverage

  @e2e @measure-scenario-coverage
  Scenario: A developer measures coverage for selected scenarios and sees the touched files
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    And  the coverage report covers 31 of 37 valid lines of "src/checkout/pricing.rs" at lines "45-62" and "118-130"
    When  the user runs `givn coverage features/checkout.feature`
    Then  the command exits 0
    And  stdout contains "Selected scenarios (2, level: non-e2e):"
    And  stdout contains "features/checkout.feature :: apply a discount code"
    And  stdout contains "src/checkout/pricing.rs"
    And  the terminal transcript is captured for this scenario

  @measure-scenario-coverage
  Scenario: A feature file path selects only the scenarios in that file
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --dry-run features/checkout.feature`
    Then  the command exits 0
    And  the selected scenarios include "features/checkout.feature :: apply a discount code"
    And  the selected scenarios do not include "features/cart.feature :: add an item"

  @measure-scenario-coverage
  Scenario: A directory path selects the scenarios under it
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --dry-run features`
    Then  the command exits 0
    And  the selected scenarios include "features/cart.feature :: add an item"
    And  the selected scenarios include "features/payment.feature :: pay by card"

  @measure-scenario-coverage
  Scenario Outline: A tag expression selects the scenarios that match its boolean expression
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --dry-run --tags "<expression>"`
    Then  the command exits 0
    And  the selected scenarios include "<selected>"
    And  the scenario "<excluded>" is not selected
    Examples:
      | expression | selected | excluded |
      | @fast and @shop | features/checkout.feature :: apply a discount code | features/cart.feature :: add an item |
      | @fast or @slow | features/checkout.feature :: reject an expired discount code | features/payment.feature :: pay by card |
      | not @shop | features/cart.feature :: add an item | features/checkout.feature :: apply a discount code |
      | (@fast or @slow) and not @shop | features/cart.feature :: add an item | features/payment.feature :: pay by card |

  @measure-scenario-coverage
  Scenario: A feature-level tag applies to every scenario in the feature
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --dry-run --tags "@shop"`
    Then  the command exits 0
    And  the selected scenarios include "features/checkout.feature :: apply a discount code"
    And  the selected scenarios include "features/checkout.feature :: reject an expired discount code"
    And  the selected scenarios exclude "features/cart.feature :: add an item"

  @measure-scenario-coverage
  Scenario Outline: A title selector matches scenario titles case-insensitively by substring
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --dry-run --title "<title>"`
    Then  the command exits 0
    And  the selected scenario titles include "<selected>"
    And  the selected scenario titles exclude "<excluded>"
    Examples:
      | title | selected | excluded |
      | discount | features/checkout.feature :: apply a discount code | features/cart.feature :: add an item |
      | DISCOUNT | features/checkout.feature :: reject an expired discount code | features/cart.feature :: add an item |
      | item | features/cart.feature :: add an item | features/payment.feature :: pay by card |

  @measure-scenario-coverage
  Scenario Outline: Selectors of the same kind combine with OR
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --dry-run <selectors>`
    Then  the command exits 0
    And  the selected scenarios include "<selected>"
    Examples:
      | selectors | selected |
      | features/checkout.feature features/payment.feature | features/payment.feature :: pay by card |
      | --title "apply" --title "remove" | features/cart.feature :: remove an item |

  @measure-scenario-coverage
  Scenario Outline: Selectors of different kinds combine with AND
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --dry-run <selectors>`
    Then  the command exits 0
    And  the selected scenarios include "<selected>"
    And  the selected scenarios exclude "<excluded>"
    Examples:
      | selectors | selected | excluded |
      | features/checkout.feature --tags "@slow" | features/checkout.feature :: reject an expired discount code | features/checkout.feature :: apply a discount code |
      | --tags "@fast" --title "item" | features/cart.feature :: add an item | features/checkout.feature :: apply a discount code |

  @measure-scenario-coverage
  Scenario: A selector without paths searches the configured features path
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus at the configured features path
    When  the user runs `givn coverage --dry-run --tags "@fast"`
    Then  the command exits 0
    And  the selected scenarios include "apply a discount code"
    And  the selected scenarios include "add an item"
    And  the selected scenarios resolve under the configured features path

  @measure-scenario-coverage
  Scenario: A dry run prints the selected scenarios and detected level without running the coverage command
    Given  a Givn project with script-based coverage commands that record every invocation
    And  a scenario coverage corpus
    When  the user runs `givn coverage --dry-run features/checkout.feature`
    Then  the command exits 0
    And  stdout contains "Selected scenarios (2, level: non-e2e):"
    And  the coverage measure command was not invoked

  @measure-scenario-coverage
  Scenario: The filtered feature corpus preserves the feature header, tags, background, and examples
    Given  a Givn project with script-based coverage commands that record the feature corpus they receive
    And  a scenario coverage corpus
    When  the user runs `givn coverage --title "discount" --title "quantity"`
    Then  the measure command received `GIVN_FEATURES` pointing at a temporary feature corpus
    And  the temporary feature corpus keeps the feature header and `@shop` tag of "features/checkout.feature"
    And  the temporary feature corpus keeps the background of "features/checkout.feature"
    And  the temporary feature corpus keeps the scenario outline "set the quantity to <count>" with its examples
    And  the temporary feature corpus omits the scenario "add an item"

  @measure-scenario-coverage
  Scenario Outline: The measure command receives the detected coverage level
    Given  a Givn project with script-based coverage commands that record the coverage environment
    And  a scenario coverage corpus
    When  the user runs `givn coverage <selector>`
    Then  the measure command received `GIVN_COVERAGE_LEVELS` set to "<level>"
    Examples:
      | selector | level |
      | features/checkout.feature | non-e2e |
      | features/payment.feature | e2e |
      | features | both |

  @measure-scenario-coverage
  Scenario Outline: The coverage merge command runs only for a both-level measurement
    Given  a Givn project with script-based coverage commands that record every invocation
    And  a scenario coverage corpus
    When  the user runs `givn coverage <selector>`
    Then  the coverage merge command <outcome>
    Examples:
      | selector | outcome |
      | features/checkout.feature | was not invoked |
      | features/payment.feature | was not invoked |
      | features | was invoked |

  @measure-scenario-coverage
  Scenario: The text report lists each touched file with covered and valid line counts and compact line ranges
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    And  the coverage report covers 31 of 37 valid lines of "src/checkout/pricing.rs" at lines "45-62" and "118-130"
    When  the user runs `givn coverage features/checkout.feature`
    Then  the command exits 0
    And  stdout contains "src/checkout/pricing.rs"
    And  stdout contains "31/37"
    And  stdout contains "L45-62, L118-130"

  @measure-scenario-coverage
  Scenario: Touched files are sorted by covered lines descending
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    And  the coverage report covers 18 of 24 valid lines of "src/checkout/pricing.rs" at lines "45-62"
    And  the coverage report covers 5 of 12 valid lines of "src/checkout/order.rs" at lines "31-35"
    When  the user runs `givn coverage features/checkout.feature`
    Then  stdout lists "src/checkout/pricing.rs" before "src/checkout/order.rs"

  @measure-scenario-coverage
  Scenario: A file with no covered lines is omitted from the text report
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    And  the coverage report covers 0 of 10 valid lines of "src/checkout/legacy.rs"
    When  the user runs `givn coverage features/checkout.feature`
    Then  the command exits 0
    And  stdout does not contain "src/checkout/legacy.rs"

  @measure-scenario-coverage
  Scenario: The JSON report carries the selected scenarios, the level, and per-file coverage
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    And  the coverage report covers 31 of 37 valid lines of "src/checkout/pricing.rs" at lines "45-62" and "118-130"
    When  the user runs `givn coverage --json features/checkout.feature`
    Then  the command exits 0
    And  stdout is valid JSON
    And  the JSON report carries the selected scenarios and the detected coverage level "non-e2e"
    And  the JSON report carries the touched file "src/checkout/pricing.rs" with covered lines "31/37" and the covered line ranges "L45-62, L118-130"

  @measure-scenario-coverage
  Scenario: The measurement leaves the archive coverage files and README.md untouched
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    And  the project has archive coverage files and a README coverage summary
    When  the user runs `givn coverage features/checkout.feature`
    Then  the command exits 0
    And  the archive coverage files and README.md are byte-for-byte unchanged

  @measure-scenario-coverage
  Scenario: A coverage run without a selector is refused
    Given  a Givn project with script-based coverage commands that record every invocation
    And  a scenario coverage corpus
    When  the user runs `givn coverage`
    Then  the command exits non-zero
    And  stderr names the missing selector
    And  the coverage measure command was not invoked

  @measure-scenario-coverage
  Scenario Outline: An invalid tag expression is refused
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --tags "<expression>" features`
    Then  the command exits non-zero
    And  stderr names the invalid tag expression "<expression>"
    Examples:
      | expression |
      | @fast and |
      | @fast @slow |
      | @fast) |
      | @ |
      | @fast $x |
      | (@fast |
      | and @fast |
      |  |

  @measure-scenario-coverage
  Scenario: A path selector that names no feature file is refused
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage features/missing.feature`
    Then  the command exits non-zero
    And  stderr contains "does not exist"
    And  the coverage measure command was not invoked

  @measure-scenario-coverage
  Scenario: A path selector that is not a feature file or directory is refused
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage givn/commands.yaml`
    Then  the command exits non-zero
    And  stderr contains "is not a .feature file or directory"
    And  the coverage measure command was not invoked

  @measure-scenario-coverage
  Scenario: A selector that matches no scenario is refused
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --title "no such scenario" features`
    Then  the command exits non-zero
    And  stderr names the selectors that matched no scenario

  @measure-scenario-coverage
  Scenario: A tag selector that matches no scenario is refused
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --tags "@nomatch" features`
    Then  the command exits non-zero
    And  stderr names the unmatched selector "@nomatch"

  @measure-scenario-coverage
  Scenario: A dry run with JSON output carries the selected scenarios and level
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --dry-run --json features/checkout.feature`
    Then  the command exits 0
    And  stdout is valid JSON
    And  the JSON report carries the selected scenarios and the detected coverage level "non-e2e"
    And  the JSON report omits the touched files
    And  the coverage measure command was not invoked

  @measure-scenario-coverage
  Scenario: Unconfigured coverage commands are refused
    Given  a Givn project with unconfigured coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage features/checkout.feature`
    Then  the command exits non-zero
    And  stderr names the unconfigured coverage commands

  @measure-scenario-coverage
  Scenario: A failing coverage command fails the measurement
    Given  a Givn project whose coverage measure command fails
    And  a scenario coverage corpus
    When  the user runs `givn coverage features/checkout.feature`
    Then  the command exits non-zero
    And  stderr names the failed coverage command

  @measure-scenario-coverage
  Scenario Outline: A missing or invalid Cobertura report fails the measurement
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    And  the coverage command exits successfully but produces <report>
    When  the user runs `givn coverage features/checkout.feature`
    Then  the command exits non-zero
    And  stderr names the invalid coverage output
    Examples:
      | report |
      | no non-e2e Cobertura report |
      | a malformed non-e2e Cobertura report |
      | an empty non-e2e Cobertura report |

  @measure-scenario-coverage
  Scenario: A knowledge selector resolves a story to its linked acceptance criteria scenarios
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge ST-001`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: ST-001 -> AC-001"
    And  the selected scenarios include "features/booking.feature :: book an appointment"
    And  the selected scenarios exclude "features/booking.feature :: confirm a booking"
    And  the selected scenarios exclude "features/cart.feature :: add an item"

  @measure-scenario-coverage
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

  @measure-scenario-coverage
  Scenario: Multiple knowledge selectors combine with OR
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge ST-001 --knowledge AC-002`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: ST-001, AC-002 -> AC-001, AC-002"
    And  the selected scenarios include "features/booking.feature :: book an appointment"
    And  the selected scenarios include "features/booking.feature :: confirm a booking"
    And  the selected scenarios exclude "features/cart.feature :: add an item"

  @measure-scenario-coverage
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

  @measure-scenario-coverage
  Scenario: A dry run with a knowledge selector prints the knowledge trace without running the coverage command
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge ST-001`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: ST-001 -> AC-001"
    And  stdout contains "Selected scenarios (2, level: non-e2e):"
    And  stdout lists "Knowledge trace:" before "Selected scenarios ("
    And  the coverage measure command was not invoked

  @measure-scenario-coverage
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

  @measure-scenario-coverage
  Scenario: The JSON report carries the knowledge trace alongside the selected scenarios
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --json --knowledge ST-001`
    Then  the command exits 0
    And  stdout is valid JSON
    And  the JSON report carries the knowledge record "ST-001" with acceptance criterion "AC-001"
    And  the JSON report carries the selected scenarios and the detected coverage level "non-e2e"

  @measure-scenario-coverage
  Scenario: The JSON report carries the knowledge trace alongside the touched files
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    And  the coverage report covers 31 of 37 valid lines of "src/booking/calendar.rs" at lines "45-62" and "118-130"
    When  the user runs `givn coverage --json --knowledge ST-001`
    Then  the command exits 0
    And  stdout is valid JSON
    And  the JSON report carries the knowledge record "ST-001" with acceptance criterion "AC-001"
    And  the JSON report carries the touched file "src/booking/calendar.rs" with covered lines "31/37" and the covered line ranges "L45-62, L118-130"

  @measure-scenario-coverage
  Scenario: The JSON report omits the knowledge trace when no knowledge selector is used
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --dry-run --json features/checkout.feature`
    Then  the command exits 0
    And  stdout is valid JSON
    And  the JSON report omits the knowledge trace

  @measure-scenario-coverage
  Scenario: A knowledge selector naming an unknown record is refused
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --knowledge ST-999`
    Then  the command exits non-zero
    And  stderr contains "ST-999"
    And  stderr contains "not found"
    And  the coverage measure command was not invoked

  @measure-scenario-coverage
  Scenario: A knowledge record without linked acceptance criteria is refused
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --knowledge TERM-001`
    Then  the command exits non-zero
    And  stderr contains "TERM-001"
    And  stderr contains "no linked acceptance criteria"
    And  the coverage measure command was not invoked

  @measure-scenario-coverage
  Scenario: A knowledge selector whose resolved acceptance criteria match no scenario is refused
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --knowledge AC-003`
    Then  the command exits non-zero
    And  stderr contains "no scenarios matched"
    And  stderr contains "AC-003"
    And  the coverage measure command was not invoked

  @measure-scenario-coverage
  Scenario: A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge ST-001`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: ST-001 -> AC-001"
    And  the selected scenarios include "features/booking.feature :: book an appointment"
    And  the selected scenarios exclude "features/followup.feature :: plan a follow-up appointment"

  @measure-scenario-coverage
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

  @measure-scenario-coverage
  Scenario: A subdomain resolves through the knowledge graph to the acceptance criteria of its bounded context, epic, and story
    Given  a Givn project with script-based coverage commands and the kokomo addon enabled
    And  a knowledge coverage corpus
    When  the user runs `givn coverage --dry-run --knowledge SD-002`
    Then  the command exits 0
    And  stdout contains "Knowledge trace: SD-002 -> AC-005"
    And  the selected scenarios include "features/followup.feature :: confirm the follow-up appointment"

  @measure-scenario-coverage
  Scenario: A knowledge selector is refused when the kokomo addon is disabled
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    When  the user runs `givn coverage --knowledge ST-001`
    Then  the command exits non-zero
    And  stderr contains "kokomo addon is disabled"
    And  the coverage measure command was not invoked

  @measure-scenario-coverage
  Scenario: A Cobertura report with a class without executable lines still lists the other touched files
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    And  the coverage report covers 31 of 37 valid lines of "src/checkout/pricing.rs" at lines "45-62" and "118-130"
    And  the coverage report contains a class "src/checkout/empty.rs" without executable lines
    When  the user runs `givn coverage features/checkout.feature`
    Then  the command exits 0
    And  stdout contains "Selected scenarios (2, level: non-e2e):"
    And  stdout contains "src/checkout/pricing.rs"
    And  stdout contains "31/37"
    And  stdout contains "L45-62, L118-130"
    And  stdout does not contain "src/checkout/empty.rs"

  @measure-scenario-coverage
  Scenario: A Cobertura report without per-file line data is refused
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    And  the coverage report has counters but no per-file line data
    When  the user runs `givn coverage features/checkout.feature`
    Then  the command exits non-zero
    And  stderr names the invalid coverage output
