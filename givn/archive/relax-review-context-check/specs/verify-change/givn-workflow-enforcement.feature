@givn.delta @givn-workflow-enforcement
Feature: givn Workflow Enforcement

  @givn.removed
  Scenario: An independent review whose reviewer is the author is refused
    Given  a givn project

  @givn.removed
  Scenario: Design review and final review share one independent context
    Given  a givn project

  @givn.added
  Scenario: Independent review accepts a reviewer context matching the author
    Given  a givn project with a change that has passed design-review
    And  the change's proposal records review kind "independent"
    And  the change's design-review records review kind "independent" by author "agent" in reviewer context "agent"
    And  the change's review records review kind "independent" by author "agent" in reviewer context "agent"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change test-change`
    Then  the command exits 0

  @givn.added
  Scenario: Design review and final review may record different reviewer contexts
    Given  a givn project with a change that has passed design-review
    And  the change's proposal records review kind "independent"
    And  the change's design-review records review kind "independent" by author "agent" in reviewer context "reviewer-one"
    And  the change's review records review kind "independent" by author "agent" in reviewer context "reviewer-two"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change test-change`
    Then  the command exits 0

  @givn.added
  Scenario: Recorded self-review accepts a reviewer context that differs from the author
    Given  a givn project with a change that has passed design-review
    And  the change's proposal records review kind "self-review"
    And  the change's design-review records review kind "self-review" by author "agent" in reviewer context "agent"
    And  the change's review records review kind "self-review" by author "agent" in reviewer context "reviewer-one"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change test-change`
    Then  the command exits 0

  @givn.added
  Scenario: A design review recording self-review while the final review records independent is refused
    Given  a givn project with a change that has passed design-review
    And  the change's proposal records review kind "independent"
    And  the change's design-review records review kind "self-review" by author "agent" in reviewer context "agent"
    And  the change's review records review kind "independent" by author "agent" in reviewer context "reviewer-one"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change test-change`
    Then  the command exits non-zero
    And  stderr contains "Review kind"

  @givn.added
  Scenario: A design review recording independent while the final review records self-review is refused
    Given  a givn project with a change that has passed design-review
    And  the change's proposal records review kind "self-review"
    And  the change's design-review records review kind "independent" by author "agent" in reviewer context "reviewer-one"
    And  the change's review records review kind "self-review" by author "agent" in reviewer context "agent"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change test-change`
    Then  the command exits non-zero
    And  stderr contains "Review kind"

  @givn.modified
  Scenario: The review instruction carries the one-context policy
    Given  a givn project
    When  the developer reads the review instruction
    Then  the review instruction says the default is `Review kind: self-review`
    And  the review instruction permits exactly one fresh context for a major change
    And  the review instruction says one context covers design review and final review when it can be reused
    And  the review instruction permits a recorded replacement context when the first context cannot be resumed
    And  the review instruction says the reviewer must not be the author
    And  the review instruction does not say the reviewer context must differ from the author

  @givn.added
  Scenario: The design-review instruction carries the one-context policy
    Given  a givn project
    When  the developer reads the design-review instruction
    Then  the design-review instruction says one context performs the final review when it can be reused
    And  the design-review instruction permits a recorded replacement context
    And  the design-review instruction says the gate compares the recorded review kinds
