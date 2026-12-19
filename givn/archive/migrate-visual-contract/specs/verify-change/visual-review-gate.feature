@givn.delta @visual-review-gate
Feature: Visual Review Gate

  @givn.removed
  Scenario: A visual change with complete evidence passes review
    Given  a Givn project

  @givn.removed
  Scenario: A visual change without a visual verdict fails review
    Given  a Givn project

  @givn.removed
  Scenario: A visual change with incomplete evidence fails review
    Given  a Givn project

  @givn.removed
  Scenario: A change without a visual contract is exempt from the visual gate
    Given  a Givn project

  @givn.removed
  Scenario: An unverified visual verdict cannot pass review
    Given  a Givn project

  @givn.removed
  Scenario: A terminal change passes review with a transcript
    Given  a Givn project

  @givn.removed
  Scenario: A change that declares no visual interface is exempt
    Given  a Givn project

  @givn.removed
  Scenario: A web contract without viewports fails review
    Given  a Givn project

  @givn.removed
  Scenario: An empty evidence file fails review
    Given  a Givn project

  @givn.removed
  Scenario: A web contract with missing state evidence fails review
    Given  a Givn project

  @givn.removed
  Scenario: A web contract with complete state evidence passes review
    Given  a Givn project

  @givn.removed
  Scenario: A visual change without a persona disposition fails review
    Given  a Givn project

  @givn.removed
  Scenario: A visual change with a confirmed persona disposition passes review
    Given  a Givn project

  @givn.removed
  Scenario: A visual interface with an empty persona disposition fails review
    Given  a Givn project

  @givn.removed
  Scenario: An empty state screenshot fails review
    Given  a Givn project

  @givn.removed
  Scenario: A deferral without an operator decision fails review
    Given  a Givn project

  @givn.removed
  Scenario: A deferral with an operator decision passes review
    Given  a Givn project

  @givn.removed
  Scenario: A visual change with an unknown persona disposition fails review
    Given  a Givn project

  @givn.removed
  Scenario: A visual change with a reasoned none fails review
    Given  a Givn project

  @givn.removed
  Scenario: A change without a visual interface passes review with a reasoned none
    Given  a Givn project

  @givn.removed
  Scenario: A machine-only CLI records not applicable and passes review
    Given  a Givn project

  @givn.removed
  Scenario: A change that declares the interface none passes with a reasoned none
    Given  a Givn project

  @givn.removed
  Scenario: A legacy project passes review under a required approval policy
    Given  a Givn project

  @givn.modified @e2e @visual-review-gate
  Scenario: A declared visual change with complete screen references passes review
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `toc-open` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0

  @givn.added
  Scenario: An undeclared project is refused by the review gate
    Given  a givn project without a `user-interfaces` key
    And  a change that has passed design-review
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change test-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"

  @givn.added
  Scenario: A legacy project is refused by review under a required approval policy
    Given  a legacy project with a required approval policy and a visual change
    When  the user runs `givn check review --change test-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
