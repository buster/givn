@givn.delta @apply-a-managed-upgrade

Feature: Managed upgrade and legacy project migration

  @givn.modified @apply-a-managed-upgrade @wip
  Scenario: An upgrade writes and stages the Ise configuration when ise is effective and it is absent
    Given a clean Git project with a committed checkpoint and ise effective and no Ise configuration
    When the consumer runs `givn upgrade`
    Then the command exits successfully and reports the managed upgrade revision
    And exactly one allowlist-only managed revision exists and no migration change is created
    And the revision contains the path "givn/ise.yaml"
    And the Ise configuration names keep, e2e, source, and default guidance
    And the report names the Ise configuration as written

  @givn.added @wip
  Scenario: An upgrade backfills default guidance into an existing Ise configuration without guidance
    Given a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration without guidance
    When the consumer runs `givn upgrade`
    Then the command exits successfully and reports the managed upgrade revision
    And the revision contains the path "givn/ise.yaml"
    And the Ise configuration preserves the edited keep, e2e, and source entries and adds default guidance with comments
    And the report names the Ise configuration as updated with default guidance

  @givn.modified @apply-a-managed-upgrade @wip
  Scenario: Repeating an upgrade after the Ise configuration scaffold creates no second revision
    Given a clean Git project with a committed checkpoint and ise effective and an upgrade-written Ise configuration with default guidance
    When the consumer runs `givn upgrade`
    Then the command reports the project is current
    And no second managed revision is created
    And the Ise configuration bytes are unchanged

  @givn.modified @apply-a-managed-upgrade @wip
  Scenario: An upgrade preserves an edited Ise configuration
    Given a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration declaring guidance whose bytes are recorded
    When the consumer runs `givn upgrade`
    Then the command exits successfully and reports the managed upgrade revision
    And the revision carries no diff for the path "givn/ise.yaml"
    And the Ise configuration bytes equal the recorded bytes
    And the report names the Ise configuration as project-owned
