@givn.delta @serve-extended-rules
Feature: serve-extended-rules

  @givn.modified @wip
  Scenario: The ise instruction reflects configured rebuild guidance and fresh subagent setting
    Given  an ise-enabled project whose Ise configuration sets guidance scope "system", access "working-tree", outcome "adopt", and fresh_subagent true
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states the configured rebuild guidance with scope "system", access "working-tree", and outcome "adopt"
    And  the served instruction clarifies that the configured rebuild settings are guidance and not a runtime guarantee
    And  the served instruction includes fresh subagent rebuild guidance
    And  the served instruction states that fresh subagents are the default rebuild context

  @givn.removed @wip
  Scenario: The ise instruction omits fresh subagent guidance when fresh_subagent is false
    Given  a Givn project

  @givn.added @wip
  Scenario: The ise instruction states the same-context default and the explicit request override when fresh_subagent is false
    Given  an ise-enabled project whose Ise configuration sets guidance scope "component", access "working-tree", outcome "adopt", and fresh_subagent false
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states the configured rebuild guidance with scope "component", access "working-tree", and outcome "adopt"
    And  the served instruction states that the current context is the default rebuild context
    And  the served instruction states that a fresh subagent runs only on explicit human request
    And  the served instruction states that the explicit request never changes the configuration

  @givn.added @wip
  Scenario: The ise instruction states that a human request overrides a fresh-subagent default
    Given  an ise-enabled project whose Ise configuration sets guidance scope "system", access "working-tree", outcome "adopt", and fresh_subagent true
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states that a human request for a same-context rebuild overrides the fresh-subagent default
    And  the served instruction states that the override never changes the configuration

  @givn.added @wip
  Scenario: The steps instruction states the same-context default when fresh_subagent is false
    Given  an ise-enabled project with an active change whose Ise configuration sets fresh_subagent false
    When  the author requests the steps instructions through the Givn CLI
    Then  the command exits 0
    And  the served text states that the current context is the default rebuild context
    And  the served text states that a fresh subagent runs only on explicit human request
