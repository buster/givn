@givn.delta @visual-review-gate
Feature: visual-review-gate

  @givn.modified @visual-review-gate @wip
  Scenario: A knowledge-mode visual review resolves a shared persona disposition
    Given  a declared web project with a complete valid visual contract
    And  the project has a valid knowledge vault with the kokomo addon enabled
    And  a shared knowledge persona record "PER-001" exists
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `toc-open` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: PER-001"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0

  @givn.modified @visual-review-gate @wip
  Scenario: A knowledge-mode visual review rejects a persona missing from the knowledge vault
    Given  a declared web project with a complete valid visual contract
    And  the project has a valid knowledge vault with the kokomo addon enabled
    And  a project persona file "PER-999" exists
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `toc-open` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: PER-999"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "knowledge/personas"
    And  stderr contains "PER-999"
