@givn.delta @serve-extended-rules

Feature: The served instruction carries the built-in guidance and the project's extension

  @givn.added @wip
  Scenario: The ise instruction reflects configured rebuild guidance and fresh subagent setting
    Given an ise-enabled project whose Ise configuration sets guidance scope "system", access "working-tree", outcome "adopt", and fresh_subagent true
    When the user requests the `ise` instruction
    Then the command exits 0
    And the served instruction states the configured rebuild guidance with scope "system", access "working-tree", and outcome "adopt"
    And the served instruction clarifies that the configured rebuild settings are guidance and not a runtime guarantee
    And the served instruction includes fresh subagent rebuild guidance

  @givn.added @wip
  Scenario: The ise instruction omits fresh subagent guidance when fresh_subagent is false
    Given an ise-enabled project whose Ise configuration sets guidance scope "component", access "working-tree", outcome "adopt", and fresh_subagent false
    When the user requests the `ise` instruction
    Then the command exits 0
    And the served instruction states the configured rebuild guidance with scope "component", access "working-tree", and outcome "adopt"
    And the served instruction does not include fresh subagent rebuild guidance

  @givn.added @wip
  Scenario: The steps instruction includes fresh subagent rebuild guidance when fresh_subagent is true
    Given an ise-enabled project with an active change whose Ise configuration sets fresh_subagent true
    When the author requests the steps instructions through the Givn CLI
    Then the command exits 0
    And the served text includes fresh subagent rebuild guidance

  @givn.added @wip
  Scenario: A malformed Ise configuration warns on stderr and falls back to default guidance when serving instructions
    Given an ise-enabled project with a malformed Ise configuration
    When the user requests the `ise` instruction
    Then the command exits 0
    And stderr warns about the malformed Ise configuration
    And the served instruction states the configured rebuild guidance with scope "component", access "working-tree", and outcome "adopt"
