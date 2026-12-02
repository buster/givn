@givn.delta @instruction-integrity

Feature: Instruction and skill guidance remains complete and machine-readable

  @givn.added
  Scenario: The ise instruction carries the rebuild execution obligation
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the served instruction names the fresh-context rebuild step
    And  the served instruction names `Rebuild execution` value `same context` as the fallback
    And  the served instruction still names Specification completeness and the two-layer test boundary
