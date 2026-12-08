@givn.delta @prose-consolidation
Feature: prose-consolidation

  @givn.added @wip
  Scenario: The served ise sequence states the default-rebuild enforcement
    Given  an ise-enabled project with default_rebuild true
    When   the author reads the served ise guidance
    Then   the guidance states that a new change records a `Rebuild decision`
    And    the guidance states that a rebuild requires `givn ise clean` and a downstream `givn ise check --since`
    And    the guidance states that a skip requires matching `Rebuild skip confirmed` records in design-review and review
    And    the guidance states that `default_rebuild: false` leaves the guidance advisory
