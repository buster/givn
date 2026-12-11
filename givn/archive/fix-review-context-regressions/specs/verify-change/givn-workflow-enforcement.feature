@givn.delta @givn-workflow-enforcement
Feature: givn Workflow Enforcement

  @givn.added
  Scenario: A self-review proposal refuses an independent final review
    Given  a givn project with a change that has passed design-review
    And  the change's proposal records review kind "self-review"
    And  the change's design-review records review kind "self-review" by author "agent" in reviewer context "agent"
    And  the change's review records review kind "independent" by author "agent" in reviewer context "reviewer-one"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change test-change`
    Then  the command exits non-zero
    And  stderr contains "record the requested kind in the proposal"

  @givn.added
  Scenario: A legacy proposal refuses an independent final review with a self-review design review
    Given  a givn project with a change that has passed design-review
    And  the change's proposal records no review kind
    And  the change's design-review records review kind "self-review" by author "agent" in reviewer context "agent"
    And  the change's review records review kind "independent" by author "agent" in reviewer context "reviewer-one"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change test-change`
    Then  the command exits non-zero
    And  stderr contains "one review context for an independent review"

  @givn.added
  Scenario: A spaced and mixed-case self-review spelling is accepted
    Given  a givn project with a change that has passed design-review
    And  the change's proposal records review kind "Self Review"
    And  the change's design-review records review kind "Self Review" by author "agent" in reviewer context "agent"
    And  the change's review records review kind "Self Review" by author "agent" in reviewer context "agent"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change test-change`
    Then  the command exits 0
