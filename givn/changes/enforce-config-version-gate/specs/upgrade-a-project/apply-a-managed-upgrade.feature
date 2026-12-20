@givn.delta @apply-a-managed-upgrade
Feature: Managed upgrade and legacy project migration

  @givn.added @e2e @wip
  Scenario: A project command refuses an older configuration and directs to upgrade
    Given a checkpointed Givn project whose configuration records Givn version "1.0.0"
    When the user runs `givn status`
    Then the command exits non-zero
    And stderr names configuration version "1.0.0", the installed Givn version, and "givn upgrade"
    And no project files, revisions, or development record changed
    And the terminal transcript is captured for this scenario

  @givn.added
  Scenario: A matching configuration version allows a project command
    Given a checkpointed Givn project whose configuration records the installed Givn version
    When the user runs `givn new demo`
    Then the command exits 0
    And the configuration records the installed Givn version
    And the directory givn/changes/demo/ exists

  @givn.added
  Scenario: A mutating project command refuses an older configuration before creating a change
    Given a checkpointed Givn project whose configuration records Givn version "1.0.0"
    When the user runs `givn new demo`
    Then the command exits non-zero
    And stderr names configuration version "1.0.0", the installed Givn version, and "givn upgrade"
    And no change directory has been created

  @givn.added
  Scenario: Initialization refuses an existing older configuration
    Given a checkpointed Givn project whose configuration records Givn version "1.0.0"
    When the user runs `givn init --agents opencode`
    Then the command exits non-zero
    And stderr names configuration version "1.0.0", the installed Givn version, and "givn upgrade"
    And no project files, revisions, or development record changed

  @givn.added
  Scenario Outline: A newer configuration refuses every project command
    Given a checkpointed Givn project whose configuration records Givn version "99.0.0"
    When the user runs `<command>`
    Then the command exits non-zero
    And stderr names both Givn versions and says the configuration is newer than this binary
    And no project files, revisions, or development record changed

    Examples:
      | command |
      | givn status |
      | givn upgrade |

  @givn.added
  Scenario Outline: A configuration without a readable version marker requires upgrade
    Given a checkpointed Givn project whose configuration version marker is <marker>
    When the user runs `givn status`
    Then the command exits non-zero
    And stderr names the unreadable configuration version marker and "givn upgrade"
    And no project files, revisions, or development record changed

    Examples:
      | marker |
      | absent |
      | incompatible |

  @givn.added
  Scenario: The upgrade command remains available for an older configuration
    Given a checkpointed Givn project whose configuration records Givn version "1.0.0"
    When the user runs `givn upgrade`
    Then the command exits 0
    And the configuration records the installed Givn version
    When the user runs `givn status`
    Then the command exits 0

  @givn.added
  Scenario Outline: Global commands remain available with an older configuration
    Given a checkpointed Givn project whose configuration records Givn version "1.0.0"
    When the user runs `<command>`
    Then the command exits 0
    And stdout is not empty

    Examples:
      | command |
      | givn --help |
      | givn --version |
      | givn completions bash |
