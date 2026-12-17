@givn.delta @verify-rebuild-visuals
Feature: Verify rebuild visuals

  @givn.added @e2e @wip
  Scenario: Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh matching evidence for every canonical screen reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits 0
    And  the generated `visual-diff.md` lists every canonical screen reference

  @givn.added @wip
  Scenario: A pure rebuild with Behavior change none still requires every canonical reference
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" declaring "Behavior change: none" with canonical screen references
    And  the rebuild change has fresh evidence for one canonical reference but not another
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--default.png"

  @givn.added @wip
  Scenario: An extra fresh rebuild reference with no canonical target is refused
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh evidence for every canonical reference and an extra reference "docs/design/screens/reader/1920x1080--extra.png"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "reader/1920x1080--extra.png"

  @givn.added @wip
  Scenario: A fresh rebuild reference with invalid dimensions is refused
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has a fresh reference for every canonical screen reference and one with mismatched dimensions
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "1920x1080"

  @givn.added @wip
  Scenario: The rebuild visual diff compares every frozen canonical reference
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" declaring "Behavior change: none" with canonical screen references
    And  the rebuild change has fresh matching evidence for every canonical screen reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits 0
    And  the generated `visual-diff.md` contains "docs/design/screens/reader/1920x1080--default.png"
    And  the generated `visual-diff.md` contains "evidence/visual/screens/reader/1920x1080--default.png"

  @givn.added @wip
  Scenario: A differing rebuild reference requires a Rebuild finding outcome
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh evidence that differs from one canonical screen reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md does not contain a `Rebuild finding:` line
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "Rebuild finding"

  @givn.added @wip
  Scenario: A recorded Rebuild finding outcome classifies a differing rebuild reference
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh evidence that differs from one canonical screen reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md contains "Rebuild finding: implementation bug"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits 0
