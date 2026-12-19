@givn.delta @visual-review-gate
Feature: Visual Review Gate

  @givn.removed
  Scenario: A terminal screen reference SVG must match the terminal size
    Given  a Givn project

  @givn.added
  Scenario: A terminal screen reference PNG must match the terminal size
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: tui` and `Screens: vault (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `vault` state `default` at both default terminal sizes
    And  the change has a terminal screen reference PNG for `vault` state `default` at the "120x40" size with dimensions 80x24
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change tui-change`
    Then  the command exits non-zero
    And  stderr contains "120x40"

  @givn.modified
  Scenario: A web reference using the SVG extension is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with SVG visual reference steps for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "does not match"
    And  stderr contains "<screen-capture-size>--<state>.png"

  @givn.removed
  Scenario Outline: A terminal screen reference image with invalid SVG content is refused
    Given  a Givn project

    Examples:
      | defect |
      | root is not svg |
