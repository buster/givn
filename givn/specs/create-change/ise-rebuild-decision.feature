@ise-rebuild-decision
Feature: ise-rebuild-decision

  @e2e @ise-rebuild-decision
  Scenario: The design guidance requires one Ise rebuild decision for a rebuilding change
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance requires exactly one Ise rebuild decision as a `Decides D` entry
    And  the served design guidance names "Rebuild scope", "Rebuild access", and "Rebuild outcome"
    And  the served design guidance records "component" or "system", "working-tree" or "clean-room", and "adopt" or "discard"
    And  the served design guidance requires the affected consumers, the persisted state, and the rebuild boundary
    And  the terminal transcript is captured for this scenario

  @ise-rebuild-decision
  Scenario: The design-review guidance keeps a rebuilding change with a missing rebuild axis a finding
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the design-review guidance
    Then  the command exits 0
    And  the served design-review guidance keeps a rebuilding change with a missing rebuild axis a finding
    And  the served design-review guidance keeps an unresolved Ise rebuild decision a finding

  @ise-rebuild-decision
  Scenario: The design guidance names the working-tree rebuild practice
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance states that a single-component rebuild with `Rebuild access: working-tree` and `Rebuild outcome: adopt` follows the working-tree sequence
    And  the served design guidance names the `ise` instruction as the owner of that sequence

  @ise-rebuild-decision
  Scenario: The design guidance records no rebuild axis for a change that does not rebuild
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance states that a change that does not rebuild records no Ise rebuild decision

  @ise-rebuild-decision
  Scenario: The design guidance reflects the configured Ise rebuild guidance
    Given  a Givn project with the ise addon enabled and the skills synchronized
    And  the Ise configuration sets guidance scope "system", access "working-tree", outcome "adopt", and fresh_subagent true
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance states the configured rebuild guidance with scope "system", access "working-tree", and outcome "adopt"
    And  the served design guidance clarifies that the configured rebuild settings are guidance and not a runtime guarantee
    And  the served design guidance includes fresh subagent rebuild guidance

  @ise-rebuild-decision
  Scenario: The design guidance states that a new change rebuilds only when it explicitly triggers one
    Given  a Givn project with the ise addon enabled and the skills synchronized
    And  the Ise configuration leaves the default rebuild setting at false
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance states that a new change rebuilds only when it explicitly records a rebuild decision

  @ise-rebuild-decision
  Scenario: The design-review guidance keeps a missing rebuild execution value a finding
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the design-review guidance
    Then  the command exits 0
    And  the served design-review guidance keeps a rebuilding change without a `Rebuild execution` value a finding
    And  the served design-review guidance keeps an edit to the configured fresh-context default for a one-off request a finding

  @ise-rebuild-decision
  Scenario: The review guidance keeps a fresh-context claim without a start task a finding
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the review guidance
    Then  the command exits 0
    And  the served review guidance keeps a `Rebuild execution` claim of `fresh context` without a fresh-context start task a finding

  @ise-rebuild-decision
  Scenario: The design guidance records the rebuild execution mode for every rebuild
    Given  a Givn project with the ise addon enabled, the skills synchronized, and the Ise configuration setting guidance fresh_subagent false
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance requires a `Rebuild execution` value of `fresh context` or `same context` with a reason when a requested fresh context cannot start
    And  the served design guidance states that `Rebuild execution` is not a rebuild axis
    And  the served design guidance states that `Rebuild execution` follows the configured rebuild-context default unless the human requests otherwise

  @ise-rebuild-decision
  Scenario: The design guidance lets an explicit human request override the fresh-subagent default
    Given  a Givn project with the ise addon enabled, the skills synchronized, and the Ise configuration setting guidance fresh_subagent false
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance states that a human request overrides the default rebuild context
    And  the served design guidance states that the override never changes the configuration
