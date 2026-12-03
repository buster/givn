@givn.delta @prose-consolidation
Feature: prose-consolidation

  @givn.removed @wip
  Scenario: The served ise sequence starts the rebuild in a fresh context
    Given  a Givn project

  @givn.added @wip
  Scenario: The served ise sequence chooses the default rebuild context
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names a rebuild-context step before the rebuild step
    And  the guidance states that `guidance.fresh_subagent` sets the default rebuild context
    And  the guidance states that `false` rebuilds in the current context
    And  the guidance states that a fresh subagent runs only when the human explicitly requests one
    And  the guidance states that an explicit human request overrides the default without editing `givn/ise.yaml`

  @givn.added @wip
  Scenario: The served ise sequence hands only the Specification to a requested fresh subagent
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance states that a requested fresh subagent receives the change id, the Specification paths, and the test commands
    And  the guidance states that the requested fresh subagent receives neither the deleted code, design notes about the previous implementation, nor the producing conversation
    And  the guidance names `Rebuild execution` value `same context` with a reason when the harness cannot start a requested fresh context

  @givn.removed @wip
  Scenario: The served ise guidance names no subagent for the rebuild
    Given  a Givn project

  @givn.added @wip
  Scenario: The served ise guidance names the rebuild subagent for an explicit request
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names a fresh subagent for an explicit human request
    And  the guidance states that no subagent runs by default when `guidance.fresh_subagent` is false
    And  the guidance names no review subagent
