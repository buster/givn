@givn.delta @visual-diff-report
Feature: Visual diff report

  @givn.modified @e2e @visual-diff-report
  Scenario: Consumer reads the generated visual diff report for an affected screen state
    Given  a declared web project with a complete valid visual contract
    And  a change "diff-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `toc-open` at both default web sizes
    And  the canonical screen reference "docs/design/screens/reader/1920x1080--toc-open.png" exists before the change
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change diff-change`
    Then  the command exits 0
    And  the generated `visual-diff.md` contains "docs/design/screens/reader/1920x1080--toc-open.png"
    And  the generated `visual-diff.md` contains "evidence/visual/screens/reader/1920x1080--toc-open.png"
    And  the generated `visual-diff.md` embeds the before and after screenshots for "docs/design/screens/reader/1920x1080--toc-open.png"

  @givn.added
  Scenario: A new visual reference embeds only its after screenshot
    Given  a declared web project with a complete valid visual contract
    And  a change "diff-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `toc-open` at both default web sizes
    And  the canonical screen reference "docs/design/screens/reader/1920x1080--toc-open.png" does not exist before the change
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change diff-change`
    Then  the command exits 0
    And  the generated `visual-diff.md` embeds only the after screenshot for "docs/design/screens/reader/1920x1080--toc-open.png"

  @givn.added
  Scenario: A removed visual reference embeds only its before screenshot
    Given  a declared web project with a complete valid visual contract
    And  a change "diff-change" whose design declares `Interface: web` and lists removed reference "docs/design/screens/reader/1920x1080--toc-open.png"
    And  the canonical screen reference "docs/design/screens/reader/1920x1080--toc-open.png" exists before the change
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change diff-change`
    Then  the command exits 0
    And  the generated `visual-diff.md` embeds only the before screenshot for "docs/design/screens/reader/1920x1080--toc-open.png"
