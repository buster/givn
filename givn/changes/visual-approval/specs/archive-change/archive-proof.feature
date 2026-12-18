@givn.delta @archive-proof
Feature: Archive Proof

  @givn.added
  Scenario: Archive refuses a declared visual change with a required approval policy and no receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed change "visual-approval-missing" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-approval-missing`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"
    And  the change directory still exists under givn/changes/

  @givn.added
  Scenario: Archive refuses a declared visual change with a rejected approval receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed change "visual-approval-rejected" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has a rejected visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-approval-rejected`
    Then  the command exits non-zero
    And  stderr contains "rejected"
    And  the change directory still exists under givn/changes/

  @givn.added
  Scenario Outline: Archive refuses a declared visual change whose approval receipt is stale
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed change "visual-approval-stale" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    And  the visual approval digest input "<path>" changes after approval
    When  the user runs `givn archive --change visual-approval-stale`
    Then  the command exits non-zero
    And  stderr contains "stale"
    And  the change directory still exists under givn/changes/
    Examples:
      | path |
      | docs/design/screens/reader.md |
      | visual-diff.md |

  @givn.added
  Scenario: Archive accepts a declared visual change with a required approved receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed change "visual-approval-ready" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-approval-ready`
    Then  the command exits 0

  @givn.added
  Scenario Outline: Archive resume refuses a declared visual change whose required approval receipt does not hold
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  an unproven declared visual archive candidate "visual-approval-resume" whose required approval receipt is "<state>"
    When  the user runs `givn archive --change visual-approval-resume`
    Then  the command exits non-zero
    And  stderr contains "<error>"
    And  the archive candidate is recorded as unproven
    Examples:
      | state | error |
      | missing | Visual approval receipt |
      | stale | stale |
      | rejected | rejected |

  @givn.added
  Scenario: Archive resume accepts a declared visual change with a required approved receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  an unproven declared visual archive candidate "visual-approval-resume-ok" whose required approval receipt is "approved"
    When  the user runs `givn archive --change visual-approval-resume-ok`
    Then  the command exits 0
