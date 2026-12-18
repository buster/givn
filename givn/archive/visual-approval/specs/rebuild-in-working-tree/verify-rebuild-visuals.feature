@givn.delta @verify-rebuild-visuals
Feature: Verify rebuild visuals

  @givn.added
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

  @givn.added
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

  @givn.added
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

  @givn.added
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
