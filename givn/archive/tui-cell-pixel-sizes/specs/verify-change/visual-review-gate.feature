@givn.delta @visual-review-gate
Feature: Visual Review Gate

  @givn.modified
  Scenario: A terminal screen reference PNG must match the terminal size
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: tui` and `Screens: vault (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `vault` state `default` at both default terminal sizes
    And  the change has a terminal screen reference PNG for `vault` state `default` at the "80x24" size with dimensions 80x24
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change tui-change`
    Then  the command exits non-zero
    And  stderr contains "expected 800x480 px for cells 80x24"
    And  stderr contains "got 80x24 px"

  @givn.added
  Scenario: A terminal screenshot with the declared pixel size passes review
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: tui` and `Screens: vault (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `vault` state `default` at both default terminal sizes
    And  the change has valid terminal screen reference evidence for `vault` state `default` at both default terminal sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change tui-change`
    Then  the command exits 0
