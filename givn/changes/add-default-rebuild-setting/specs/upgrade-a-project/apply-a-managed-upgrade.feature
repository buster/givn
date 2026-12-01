@givn.delta @apply-a-managed-upgrade

Feature: Managed upgrade and legacy project migration

  @givn.added
  Scenario: An upgrade backfills the default rebuild setting into an existing guidance block
    Given a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration declaring guidance without default rebuild
    When the consumer runs `givn upgrade`
    Then the command exits successfully and reports the managed upgrade revision
    And the revision contains the path "givn/ise.yaml"
    And the Ise configuration preserves the declared guidance values and adds the default rebuild setting with false
    And the report names the Ise configuration as updated with default guidance

  @givn.modified @apply-a-managed-upgrade
  Scenario: An upgrade preserves an edited Ise configuration
    Given a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration declaring guidance and default rebuild whose bytes are recorded
    When the consumer runs `givn upgrade`
    Then the command exits successfully and reports the managed upgrade revision
    And the revision carries no diff for the path "givn/ise.yaml"
    And the Ise configuration bytes equal the recorded bytes
    And the report names the Ise configuration as project-owned
