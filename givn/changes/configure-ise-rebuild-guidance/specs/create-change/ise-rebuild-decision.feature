@givn.delta @ise-rebuild-decision

Feature: ise-rebuild-decision

  @givn.added @wip
  Scenario: The design guidance reflects the configured Ise rebuild guidance
    Given a Givn project with the ise addon enabled and the skills synchronized
    And the Ise configuration sets guidance scope "system", access "working-tree", outcome "adopt", and fresh_subagent true
    When the consumer requests the design guidance for an active change
    Then the command exits 0
    And the served design guidance states the configured rebuild guidance with scope "system", access "working-tree", and outcome "adopt"
    And the served design guidance clarifies that the configured rebuild settings are guidance and not a runtime guarantee
    And the served design guidance includes fresh subagent rebuild guidance
