@givn.delta @apply-a-managed-upgrade
Feature: apply-a-managed-upgrade

  @givn.modified
  Scenario: An upgrade writes and stages the Ise configuration when ise is effective and it is absent
    Given  a clean Git project with a committed checkpoint and ise effective and no Ise configuration
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  exactly one allowlist-only managed revision exists and no migration change is created
    And  the revision contains the path "givn/ise.yaml"
    And  the Ise configuration names keep, e2e, source, and default guidance
    And  the Ise configuration declares no e2e entry
    And  the Ise configuration declares no source entry
    And  the report names the Ise configuration as written
    And  the Ise configuration keeps exactly 6 paths
    And  the Ise configuration keeps "givn/commands.yaml"
    And  the Ise configuration keeps "givn/config.yaml"
    And  the Ise configuration keeps "docs/glossary.md"
    And  the Ise configuration keeps "docs/domain-model.md"
    And  the Ise configuration keeps "docs/arc42/02-architecture-constraints.md"
    And  the Ise configuration keeps "docs/arc42/03-context-and-scope.md"
