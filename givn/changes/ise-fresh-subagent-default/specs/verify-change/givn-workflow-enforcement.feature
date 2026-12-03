@givn.delta @givn-workflow-enforcement
Feature: givn-workflow-enforcement

  @givn.modified @wip
  Scenario: Guidance assets stop prescribing subagent orchestration
    When  the guidance assets are scanned for subagent vocabulary
    Then  only the review instruction names a review subagent
    And  the ise instruction names a rebuild subagent for an explicit human request
    And  no other guidance asset names a subagent
    And  no other guidance asset prescribes a separate agent, session, architect, or reviewer to execute a step
