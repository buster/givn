@givn.delta @serve-extended-rules

Feature: The served instruction carries the built-in guidance and the project's extension

  @givn.added
  Scenario: The ise instruction tells a change without an explicit trigger not to rebuild by default
    Given an ise-enabled project whose Ise configuration sets guidance default_rebuild false
    When the user requests the `ise` instruction
    Then the command exits 0
    And the served instruction states that a new change rebuilds only when it explicitly records a rebuild decision
    And the served instruction does not state that new changes rebuild by default

  @givn.added
  Scenario: The ise instruction states that new changes rebuild by default when default rebuild is true
    Given an ise-enabled project whose Ise configuration sets guidance default_rebuild true
    When the user requests the `ise` instruction
    Then the command exits 0
    And the served instruction states that a new change is expected to rebuild by default
