@givn.delta @require-durable-retained-paths
Feature: Require Durable Retained Paths

  @givn.added
  Scenario: A change lock that records ise true does not revive the retained-path guard in an off project
    Given  a givn project with a completed change "ise-off-lock" ready to archive
    And    an Ise configuration whose keep entry names "givn/changes/ise-off-lock/design.md" while ise is off
    And    the change's add-on lock records ise true
    When   the user runs `givn archive --change ise-off-lock`
    Then   the command exits 0
    And    the change directory has been moved to givn/archive/

  @givn.added
  Scenario: Archive reports no Ise drift when the project disables the addon
    Given  a completed change with ise effective and default_rebuild true whose design has no enforced Rebuild decision
    And    the change otherwise passes the archive preflight
    When   the project configuration sets addon "ise" to "false"
    When   the user runs `givn archive --change enforced-change`
    Then   the command exits 0
    And    the change directory has been moved to givn/archive/
    And    stderr does not contain "ise: enabled -> disabled"
    And    stderr does not contain "Rebuild decision"
