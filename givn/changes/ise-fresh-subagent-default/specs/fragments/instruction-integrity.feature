@givn.delta @instruction-integrity
Feature: instruction-integrity

  @givn.modified @wip
  Scenario: The ise instruction carries the rebuild execution obligation
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the `ise` instruction
    Then  the served instruction names the default rebuild context under `guidance.fresh_subagent`
    And  the served instruction states that a human request overrides the default without editing the configuration
    And  the served instruction names `Rebuild execution` value `same context` as the fallback
    And  the served instruction still names Specification completeness and the two-layer test boundary
