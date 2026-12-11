@require-durable-retained-paths
Feature: Require Durable Retained Paths

  @e2e @require-durable-retained-paths
  Scenario: Consumer archives a change whose declared retained paths survive the move
    Given  a givn project with a completed change "durable-paths" ready to archive
    And  an effective Ise configuration whose keep entry names "givn/archive/durable-paths/design.md"
    When  the user runs `givn archive --change durable-paths`
    Then  the command exits 0
    And  the change directory has been moved to givn/archive/
    And  the archived change contains "design.md"

  @require-durable-retained-paths
  Scenario Outline: Archive is blocked when a declared retained path moves with the change
    Given  a givn project with a completed change "moved-limits" ready to archive
    And  an effective Ise configuration whose keep entry names "<entry>"
    When  the user runs `givn archive --change moved-limits`
    Then  the command exits non-zero
    And  stderr names "<entry>"
    And  stderr names "<moved>"
    And  stderr names "<archived>"
    And  stderr says the archive moves a declared retained path
    And  the change directory still exists under givn/changes/
    And  the change directory has no pending archive receipt
    And  no archive candidate exists for "moved-limits"
    Examples:
      | entry | moved | archived |
      | givn/changes/moved-limits/design.md | givn/changes/moved-limits/design.md | givn/archive/moved-limits/design.md |
      | givn/changes/** | givn/changes/moved-limits | givn/archive/** |

  @require-durable-retained-paths
  Scenario: The refusal reports at most twenty isolated retained paths
    Given  a givn project with a completed change "many-limits" ready to archive
    And  an effective Ise configuration whose keep entry names 21 paths under "givn/changes/many-limits/"
    When  the user runs `givn archive --change many-limits`
    Then  the command exits non-zero
    And  stderr lists 20 declared retained paths
    And  stderr says "+1 more"
    And  the change directory still exists under givn/changes/

  @require-durable-retained-paths
  Scenario: Archive is blocked when the Ise configuration cannot be loaded
    Given  a givn project with a completed change "broken-ise-config" ready to archive
    And  an effective but malformed Ise configuration
    When  the user runs `givn archive --change broken-ise-config`
    Then  the command exits non-zero
    And  stderr names "givn/ise.yaml"
    And  stderr names "unknown key"
    And  the change directory still exists under givn/changes/
    And  no archive candidate exists for "broken-ise-config"

  @require-durable-retained-paths
  Scenario: A retained root that also covers the archive location is unaffected
    Given  a givn project with a completed change "broad-limits" ready to archive
    And  an effective Ise configuration whose keep entry names "givn/**"
    When  the user runs `givn archive --change broad-limits`
    Then  the command exits 0
    And  the change directory has been moved to givn/archive/

  @require-durable-retained-paths
  Scenario: A project with ise off archives without reading the Ise configuration
    Given  a givn project with a completed change "ise-off" ready to archive
    And  an Ise configuration whose keep entry names "givn/changes/ise-off/design.md" while ise is off
    When  the user runs `givn archive --change ise-off`
    Then  the command exits 0
    And  the change directory has been moved to givn/archive/

  @require-durable-retained-paths
  Scenario: Archive is blocked when an ise-effective change has no Ise configuration
    Given  a givn project with a completed change "missing-ise-config" ready to archive
    And  the change enables ise and the Ise configuration is removed
    When  the user runs `givn archive --change missing-ise-config`
    Then  the command exits non-zero
    And  stderr names "givn/ise.yaml"
    And  stderr contains "is absent"
    And  the change directory still exists under givn/changes/
    And  no archive candidate exists for "missing-ise-config"

  @require-durable-retained-paths
  Scenario: Archive is blocked when the declared e2e path overlaps the replaceable source
    Given  a givn project with a completed change "overlap-ise-config" ready to archive
    And  an effective Ise configuration that declares "tests/e2e" and replaces "tests/**"
    When  the user runs `givn archive --change overlap-ise-config`
    Then  the command exits non-zero
    And  stderr names "tests/e2e"
    And  stderr names "tests/**"
    And  stderr contains "overlaps the replaceable source"
    And  the change directory still exists under givn/changes/
    And  no archive candidate exists for "overlap-ise-config"

  @require-durable-retained-paths
  Scenario: A change lock that records ise true does not revive the retained-path guard in an off project
    Given  a givn project with a completed change "ise-off-lock" ready to archive
    And  an Ise configuration whose keep entry names "givn/changes/ise-off-lock/design.md" while ise is off
    And  the change's add-on lock records ise true
    When  the user runs `givn archive --change ise-off-lock`
    Then  the command exits 0
    And  the change directory has been moved to givn/archive/

  @require-durable-retained-paths
  Scenario: Archive reports no Ise drift when the project disables the addon
    Given  a completed change with ise effective and default_rebuild true whose design has no enforced Rebuild decision
    And  the change otherwise passes the archive preflight
    When  the project configuration sets addon "ise" to "false"
    When  the user runs `givn archive --change enforced-change`
    Then  the command exits 0
    And  the change directory has been moved to givn/archive/
    And  stderr does not contain "ise: enabled -> disabled"
    And  stderr does not contain "Rebuild decision"
