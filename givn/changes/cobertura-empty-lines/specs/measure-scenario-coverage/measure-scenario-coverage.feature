@givn.delta @measure-scenario-coverage
Feature: Measure scenario coverage

  @givn.added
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

  @givn.added
  Scenario: A Cobertura report without per-file line data is refused
    Given  a Givn project with script-based coverage commands
    And  a scenario coverage corpus
    And  the coverage report has counters but no per-file line data
    When  the user runs `givn coverage features/checkout.feature`
    Then  the command exits non-zero
    And  stderr names the invalid coverage output
