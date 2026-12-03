@givn.delta @ise-rebuild-decision
Feature: ise-rebuild-decision

  @givn.removed @wip
  Scenario: The design guidance records the rebuild execution mode when a fresh context is required
    Given  a Givn project

  @givn.added @wip
  Scenario: The design guidance records the rebuild execution mode for every rebuild
    Given  a Givn project with the ise addon enabled, the skills synchronized, and the Ise configuration setting guidance fresh_subagent false
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance requires a `Rebuild execution` value of `fresh context` or `same context` with a reason when a requested fresh context cannot start
    And  the served design guidance states that `Rebuild execution` is not a rebuild axis
    And  the served design guidance states that `Rebuild execution` follows the configured rebuild-context default unless the human requests otherwise

  @givn.added @wip
  Scenario: The design guidance lets an explicit human request override the fresh-subagent default
    Given  a Givn project with the ise addon enabled, the skills synchronized, and the Ise configuration setting guidance fresh_subagent false
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance states that a human request overrides the default rebuild context
    And  the served design guidance states that the override never changes the configuration

  @givn.modified @wip
  Scenario: The design-review guidance keeps a missing rebuild execution value a finding
    Given  a Givn project with the ise addon enabled and the skills synchronized
    When  the consumer requests the design-review guidance
    Then  the command exits 0
    And  the served design-review guidance keeps a rebuilding change without a `Rebuild execution` value a finding
    And  the served design-review guidance keeps an edit to the configured fresh-context default for a one-off request a finding
