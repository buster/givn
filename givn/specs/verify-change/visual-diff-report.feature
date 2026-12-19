@visual-diff-report
Feature: Visual diff report

  @e2e @visual-diff-report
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

  @visual-diff-report
  Scenario: The visual diff report lists a new reference with no canonical before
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
    And  the generated `visual-diff.md` marks "docs/design/screens/reader/1920x1080--toc-open.png" as new

  @visual-diff-report
  Scenario: The visual diff report lists a removed reference
    Given  a declared web project with a complete valid visual contract
    And  a change "diff-change" whose design declares `Interface: web` and lists removed reference "docs/design/screens/reader/1920x1080--toc-open.png"
    And  the canonical screen reference "docs/design/screens/reader/1920x1080--toc-open.png" exists before the change
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change diff-change`
    Then  the command exits 0
    And  the generated `visual-diff.md` marks "docs/design/screens/reader/1920x1080--toc-open.png" as removed

  @visual-diff-report
  Scenario: The visual diff report is generated fresh on each review check
    Given  a declared web project with a complete valid visual contract
    And  a change "diff-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    And  the change carries a stale hand-written "visual-diff.md" containing "STALE MARKER"
    When  the user runs `givn check review --change diff-change`
    Then  the command exits 0
    And  the generated `visual-diff.md` does not contain "STALE MARKER"
    And  the generated `visual-diff.md` contains "docs/design/screens/reader/1920x1080--default.png"

  @visual-diff-report
  Scenario: A removed reference listed in the change must be a canonical existing reference
    Given  a declared web project with a complete valid visual contract
    And  a change "diff-change" whose design lists removed reference "docs/design/screens/reader/1920x1080--missing.png"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change diff-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--missing.png"

  @visual-diff-report
  Scenario: An unlisted removed canonical reference is refused as an orphan
    Given  a declared web project with a complete valid visual contract
    And  a change "diff-change" whose screen description drops `reader/1920x1080--toc-open.png` without listing it as removed
    And  the canonical screen reference "docs/design/screens/reader/1920x1080--toc-open.png" still exists
    When  the user runs `givn lint --change diff-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--toc-open.png"

  @visual-diff-report
  Scenario: Change-scoped lint refuses a removed reference that is still embedded
    Given  a declared web project with a complete valid visual contract
    And  a change "diff-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's design lists removed reference "docs/design/screens/reader/1920x1080--default.png"
    When  the user runs `givn lint --change diff-change`
    Then  the command exits non-zero
    And  stderr contains "still embedded"

  @visual-diff-report
  Scenario: Change-scoped lint refuses a removed reference that is not canonical
    Given  a declared web project with a complete valid visual contract
    And  a change "diff-change" whose design lists removed reference "docs/design/reader.png"
    When  the user runs `givn lint --change diff-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/reader.png"

  @visual-diff-report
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

  @visual-diff-report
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
