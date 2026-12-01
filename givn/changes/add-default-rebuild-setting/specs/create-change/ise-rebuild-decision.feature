@givn.delta @ise-rebuild-decision

Feature: ise-rebuild-decision

  @givn.added
  Scenario: The design guidance states that a new change rebuilds only when it explicitly triggers one
    Given a Givn project with the ise addon enabled and the skills synchronized
    And the Ise configuration leaves the default rebuild setting at false
    When the consumer requests the design guidance for an active change
    Then the command exits 0
    And the served design guidance states that a new change rebuilds only when it explicitly records a rebuild decision
