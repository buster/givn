@givn.delta @measure-coverage-per-project
Feature: Measure coverage per project

  @givn.added
  Scenario Outline: The repository coverage script measures only the requested coverage level
    Given the repository coverage script
    When the script runs with `GIVN_COVERAGE_LEVELS` set to "<level>"
    Then the script measures only the <level> test level

    Examples:
      | level |
      | non-e2e |
      | e2e |

  @givn.added
  Scenario: The repository coverage script measures both coverage levels by default
    Given the repository coverage script
    When the script runs without `GIVN_COVERAGE_LEVELS`
    Then the script measures the non-e2e and e2e test levels
