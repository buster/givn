@givn.delta @verify-rebuild-visuals
Feature: Verify rebuild visuals

  @givn.added
  Scenario: A TUI rebuild accepts fresh evidence at the declared pixel size
    Given  a declared tui project with a complete valid visual contract and `ise` effective
    And  a TUI rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh matching evidence for every canonical screen reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits 0

  @givn.added
  Scenario: A TUI rebuild refuses fresh evidence at the cell grid pixel count
    Given  a declared tui project with a complete valid visual contract and `ise` effective
    And  a TUI rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh matching evidence for every canonical screen reference
    And  the rebuild change has a fresh terminal reference for `reader` state `default` at the "80x24" size with dimensions 80x24
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "expected 800x480 px for cells 80x24"
    And  stderr contains "got 80x24 px"
