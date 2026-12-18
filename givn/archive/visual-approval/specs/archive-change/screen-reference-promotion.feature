@givn.delta @screen-reference-promotion
Feature: Screen reference promotion

  @givn.removed
  Scenario: Archive keeps canonical references frozen for an ISE rebuild
    Given  a Givn project

  @givn.added
  Scenario: Archive promotes an adopted ISE rebuild's fresh references
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a completed rebuild change "visual-rebuild" with canonical references and fresh differing rebuild evidence
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md contains "Rebuild finding: implementation bug"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-rebuild`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/1920x1080--default.png" equals the change visual evidence
    And  the archived change keeps the fresh rebuild evidence

  @givn.added
  Scenario: Archive promotes an approved adopted ISE rebuild behind a required approval receipt
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed rebuild change "visual-rebuild-approved" with canonical references and fresh differing rebuild evidence
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md contains "Rebuild finding: implementation bug"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-rebuild-approved`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/1920x1080--default.png" equals the change visual evidence
    And  the archived change keeps the fresh rebuild evidence

  @givn.added
  Scenario: Archive refuses an adopted ISE rebuild without the required approval receipt
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed rebuild change "visual-rebuild-unapproved" with canonical references and fresh differing rebuild evidence
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md contains "Rebuild finding: implementation bug"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-rebuild-unapproved`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"
    And  the change directory still exists under givn/changes/

  @givn.added
  Scenario: Archive leaves canonical references unchanged for a discarded ISE rebuild
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed rebuild change "visual-rebuild-discard" with a discarded outcome and fresh differing rebuild evidence
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md contains "Rebuild finding: implementation bug"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-rebuild-discard`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/1920x1080--default.png" is unchanged
    And  the archived change keeps the fresh rebuild evidence
