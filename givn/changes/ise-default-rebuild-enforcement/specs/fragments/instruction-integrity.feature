@givn.delta @instruction-integrity
Feature: Instruction reference integrity

  @givn.modified @wip
  Scenario: The ise instruction carries the rebuild execution obligation
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild true
    When  the consumer requests the `ise` instruction
    Then  the served instruction names the default rebuild context under `guidance.fresh_subagent`
    And  the served instruction states that a human request overrides the default without editing the configuration
    And  the served instruction names `Rebuild execution` value `same context` as the fallback
    And  the served instruction names the distinct enforced `Rebuild decision`, `Rebuild targets`, and `Rebuild skip reason` fields
    And  the served instruction states that the enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`
    And  the served instruction names `Rebuild skip confirmed`
    And  the served instruction names `givn check design`, `givn check tasks`, `givn check review`, and `givn archive`
    And  the served instruction still names Specification completeness and the two-layer test boundary

  @givn.added @wip
  Scenario: The ise instruction states the clean and check evidence limits
    Given  an ise-enabled project whose Ise configuration sets guidance default_rebuild true
    When   the user requests the `ise` instruction
    Then   the served instruction states that the evidence proves a non-empty clean at the base revision, a matching removed path for every declared target, and a later frozen-set match
    And    the served instruction states that it does not prove implementation provenance, a rebuild run, a restored old implementation, or passing tests
    And    the served instruction states that the session or subagent record is not proof that the rebuild ran there or that the context was uncontaminated
