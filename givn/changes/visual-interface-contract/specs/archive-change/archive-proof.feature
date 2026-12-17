@givn.delta @archive-proof
Feature: archive-proof

  @givn.added @wip
  Scenario: Archive refuses a declared visual change whose visual review gate fails
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-fail" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change's review.md contains no visual verdict
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-fail`
    Then  the command exits non-zero
    And  stderr contains "VISUAL-REVIEW"
    And  the change directory still exists under givn/changes/

  @givn.added @wip
  Scenario: Archive accepts a declared visual change with a passing verdict and no approval receipt
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-ready" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has no visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-ready`
    Then  the command exits 0
