@givn.delta @screen-reference-promotion
Feature: Screen reference promotion

  @givn.modified
  Scenario: Archive promotes a TUI screen reference
    Given  a declared tui project with a complete valid visual contract
    And  a completed change "visual-tui" whose design declares `Interface: tui` and `Screens: reader (default)`
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-tui`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/120x40--default.png" exists
