@givn.delta @visual-review-gate
Feature: Visual review gate

  @givn.added
  Scenario: A required approval policy refuses review with only an agent PASS
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"
    And  stderr contains "missing"

  @givn.added
  Scenario: A declared visual change with an approved receipt passes review when required
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0

  @givn.added
  Scenario: A rejected approval receipt refuses review
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has a rejected visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "rejected"

  @givn.added
  Scenario Outline: A stale approval receipt refuses review after a visual contract Markdown file changes
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    And  the visual approval digest input "<path>" changes after approval
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "stale"
    Examples:
      | path |
      | docs/design/design-system.md |
      | docs/design/screens/reader.md |

  @givn.added
  Scenario: An approval receipt with an unsupported digest version is refused
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    And  the visual approval receipt digest version is changed to 2
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "digest version"

  @givn.added
  Scenario: A malformed approval receipt refuses review
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    And  the visual approval receipt is malformed
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"

  @givn.added
  Scenario Outline: An approval receipt with an unsupported or mismatched field is refused
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    And  the change has an approved visual approval receipt
    And  the visual approval receipt field "<field>" is <value>
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "<error>"

    Examples:
      | field | value | error |
      | schema | 2 | schema |
      | change | "other-change" | belongs to change |
      | digest_algorithm | "md5" | digest algorithm |
      | request_id | "" | missing request id |
      | timestamp | null | Visual approval receipt |

  @givn.added
  Scenario: An unreadable approval receipt refuses review
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    And  the change has an approved visual approval receipt
    And  the visual approval receipt is not readable
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"

  @givn.added
  Scenario: A declared web change with a non-visual contract interface is refused without an approval finding
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: none` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Interface"
    And  stderr does not contain "Visual approval receipt"

  @givn.added
  Scenario: A project without the visual approval policy key requires no approval receipt
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0

  @givn.added
  Scenario: An explicit optional approval policy requires no approval receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: optional` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0

  @givn.added
  Scenario: A backend-only declared change requires no approval receipt under a required policy
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "backend-change" whose design records `Visual change: none` with reason "no rendered screen changes"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change backend-change`
    Then  the command exits 0

  @givn.added
  Scenario: A declared none project passes review under a required approval policy
    Given  a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "none-change" whose design omits the Visual Design Contract
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change none-change`
    Then  the command exits 0

  @givn.added
  Scenario: A declared cli change passes review under a required approval policy
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "cli-change" whose design declares `Interface: cli`
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change has a captured transcript for "Consumer runs the export command"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change cli-change`
    Then  the command exits 0

  @givn.added
  Scenario: A legacy project passes review under a required approval policy
    Given  a legacy project with a required approval policy and a visual change
    When  the user runs `givn check review --change test-change`
    Then  the command exits 0
