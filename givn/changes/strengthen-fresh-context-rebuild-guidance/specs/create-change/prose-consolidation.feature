@givn.delta @prose-consolidation

Feature: prose-consolidation

  @givn.added
  Scenario: The served ise sequence starts the rebuild in a fresh context
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names a fresh-context step before the rebuild step
    And  the guidance states that the fresh context receives the change id, the Specification paths, and the test commands
    And  the guidance states that the fresh context receives neither the deleted code, design notes about the previous implementation, nor the producing conversation
    And  the guidance names `Rebuild execution` value `same context` with a reason when the harness cannot start a fresh context

  @givn.added
  Scenario: The served ise guidance names no subagent for the rebuild
    Given  a Givn project with ise effective
    When  the author reads the served ise guidance
    Then  the guidance names no subagent
    And  the guidance names the fresh context as the place the rebuild runs
