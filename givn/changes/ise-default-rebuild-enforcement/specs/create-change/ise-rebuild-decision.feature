@givn.delta @ise-rebuild-decision
Feature: ise-rebuild-decision

  @givn.modified @e2e @wip
  Scenario: The design guidance requires one Ise rebuild decision for a rebuilding change
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild true
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance requires exactly one Ise rebuild decision as a `Decides D` entry
    And  the served design guidance names "Rebuild scope", "Rebuild access", and "Rebuild outcome"
    And  the served design guidance records "component" or "system", "working-tree" or "clean-room", and "adopt" or "discard"
    And  the served design guidance requires the affected consumers, the persisted state, and the rebuild boundary
    And  the served design guidance requires a `Rebuild decision` value of `rebuild` or `skip`
    And  the served design guidance states that the enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`
    And  the served design guidance names `Rebuild targets`, `Rebuild execution`, and `Rebuild skip reason`
    And  the served design guidance names "givn ise clean" and "givn ise check --since"
    And  the terminal transcript is captured for this scenario

  @givn.modified @wip
  Scenario: The design guidance reflects the configured Ise rebuild guidance
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance scope "system", access "working-tree", outcome "adopt", fresh_subagent true, and default_rebuild true
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance states the configured rebuild guidance with scope "system", access "working-tree", and outcome "adopt"
    And  the served design guidance states that the three rebuild axes are guidance and that the default rebuild setting is enforced when true
    And  the served design guidance includes fresh subagent rebuild guidance

  @givn.added @wip
  Scenario: The design guidance requires rebuild targets under source
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild true and source "src/**"
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance requires a non-empty `Rebuild targets` list
    And  the served design guidance states that every target is a project-relative path under a configured `source:` entry
    And  the served design guidance states that a target matched by `keep:` or `e2e:` is refused

  @givn.added @wip
  Scenario: The design guidance requires the rebuild execution value
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild true and fresh_subagent true
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance requires `Rebuild execution: fresh context` when `fresh_subagent` is true
    And  the served design guidance requires `Rebuild execution: same context` when `fresh_subagent` is false
    And  the served design guidance states that an explicit human request may record the other context with a reason

  @givn.added @wip
  Scenario: The design guidance requires a non-empty rebuild skip reason
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild true
    When  the consumer requests the design guidance for an active change
    Then  the command exits 0
    And  the served design guidance requires `Rebuild skip reason` to be non-empty when `Rebuild decision` is `skip`
    And  the served design guidance states that the skip is confirmed in design-review and review
    And  the served design guidance names `Rebuild skip confirmed`

  @givn.added @wip
  Scenario: The design-review guidance requires the reviewed skip confirmation
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild true
    When  the consumer requests the design-review guidance
    Then  the command exits 0
    And  the served design-review guidance keeps a skip without `Rebuild skip confirmed` a finding
    And  the served design-review guidance requires the confirmation to match the recorded skip reason

  @givn.added @wip
  Scenario: The review guidance requires fresh-context proof for an enforced fresh rebuild
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild true
    When  the consumer requests the review guidance
    Then  the command exits 0
    And  the served review guidance requires `Rebuild execution: fresh context` in review.md when `fresh_subagent` is true
    And  the served review guidance requires a session or subagent reference that matches the change event log
    And  the served review guidance keeps a fresh-context claim without that reference a finding
