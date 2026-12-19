@verify-rebuild-visuals
Feature: Verify rebuild visuals

  @e2e @verify-rebuild-visuals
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

  @verify-rebuild-visuals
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

  @verify-rebuild-visuals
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

  @verify-rebuild-visuals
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

  @verify-rebuild-visuals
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

  @verify-rebuild-visuals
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

  @verify-rebuild-visuals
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

  @verify-rebuild-visuals
  Scenario: A rebuild with no fresh evidence is refused
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--default.png"

  @verify-rebuild-visuals
  Scenario: A rebuild with an empty fresh evidence file is refused
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh evidence with the defect "empty" for one canonical reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "is empty"

  @verify-rebuild-visuals
  Scenario: A rebuild with invalid image evidence is refused
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh evidence with the defect "invalid image" for one canonical reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "not a valid PNG image"

  @verify-rebuild-visuals
  Scenario: A rebuild with a malformed extra evidence file is refused
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh evidence with the defect "malformed extra evidence" for one canonical reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "reader/desktop.png"

  @verify-rebuild-visuals
  Scenario: An extra rebuild reference step with no canonical target is refused
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh matching evidence for every canonical screen reference
    And  the rebuild change records an extra visual reference step "docs/design/screens/reader/1920x1080--extra.png"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "reader/1920x1080--extra.png"

  @verify-rebuild-visuals
  Scenario: An unrecognized Rebuild finding outcome is refused
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh evidence that differs from one canonical screen reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md contains "Rebuild finding: mystery"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "Rebuild finding"

  @verify-rebuild-visuals
  Scenario: An adopted rebuild comparison keeps canonical references frozen before archive
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  an adopted rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh matching evidence for every canonical screen reference
    And  the canonical screen reference "docs/design/screens/reader/1920x1080--default.png" bytes are recorded
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/1920x1080--default.png" is unchanged

  @verify-rebuild-visuals
  Scenario: A required approval policy refuses an adopted rebuild review without a receipt
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  an adopted rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh matching evidence for every canonical screen reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"

  @verify-rebuild-visuals
  Scenario: An approved adopted rebuild passes review when approval is required
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  an adopted rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh matching evidence for every canonical screen reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits 0

  @verify-rebuild-visuals
  Scenario: A discarded rebuild review proceeds without an approval receipt when policy is required
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh evidence that differs from one canonical screen reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md contains "Rebuild finding: implementation bug"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits 0
    And  the generated `visual-diff.md` lists every canonical screen reference

  @verify-rebuild-visuals
  Scenario: A TUI rebuild accepts fresh evidence at the declared pixel size
    Given  a declared tui project with a complete valid visual contract and `ise` effective
    And  a TUI rebuild change "visual-rebuild" with canonical screen references
    And  the rebuild change has fresh matching evidence for every canonical screen reference
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-rebuild`
    Then  the command exits 0

  @verify-rebuild-visuals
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
