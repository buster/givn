Feature: Measure coverage per project

  @e2e @measure-coverage-per-project
  Scenario: An initialized project documents reusable test and coverage scripts
    Given  a fresh givn project
    When  the user runs `givn init --agents opencode`
    Then  givn/commands.yaml contains `measure_command: "./measure-coverage.sh"`
    And  givn/commands.yaml contains `merge_command: "./merge-coverages.sh"`
    And  the README documents the configured runner and coverage scripts
    And  the terminal transcript is captured for this scenario

  @e2e
  Scenario: Archiving publishes line and branch badges from the merged report
    Given a givn project with script-based coverage commands
    And a completed change "merged-coverage" with all required artifacts
    When the user archives the change
    Then the archive succeeds
    And the merged Cobertura report contains line coverage `95/100` and branch coverage `19/20`
    And the README places line and branch badges directly below its title
    And the README coverage summary contains line coverage `95% (95/100)` and branch coverage `95% (19/20)`
    And the README coverage summary links the merged report and names the configured scripts

  Scenario: A failed coverage merge leaves the archive candidate unproven
    Given  a givn project with a failing coverage merge command
    And  a completed change "merge-failure" with all required artifacts
    When  the user archives the change
    Then  the archive fails because coverage merging failed
    And  the archive at givn/archive/merge-failure/ is unproven

  @measure-coverage-per-project
  Scenario Outline: The repository coverage script measures only the requested coverage level
    Given  the repository coverage script
    When  the script runs with `GIVN_COVERAGE_LEVELS` set to "<level>"
    Then  the script measures only the <level> test level
    Examples:
      | level |
      | non-e2e |
      | e2e |

  @measure-coverage-per-project
  Scenario: The repository coverage script measures both coverage levels by default
    Given  the repository coverage script
    When  the script runs without `GIVN_COVERAGE_LEVELS`
    Then  the script measures the non-e2e and e2e test levels
