@givn.delta @givn-workflow-enforcement
Feature: givn Workflow Enforcement

  @givn.removed
  Scenario: The new gate follows the additional opt-in while old locked functions keep their baseline
    Given  a Givn project

  @givn.added
  Scenario Outline: A project-wide off leaves the old locked Ise functions inactive
    Given  a project with <project>, a change lock that records <lock>, an active change, and an Ise configuration whose e2e path overlaps its source
    When   the user runs `givn check design` and `givn check tasks`
    Then   `givn check design` exits 0
    And    `givn check design` prints no Ise success
    And    `givn check tasks` <old_boundary>
    And    `givn instructions implement` <implement_result>
    Examples:
      | project     | lock     | old_boundary                              | implement_result |
      | ise disabled | ise true | does not refuse the existing ISE boundary | remains unknown |
      | ise enabled  | ise false | does not refuse the existing ISE boundary | remains unknown |

  @givn.added
  Scenario: A change in an ise-off project prints no Ise success on check design
    Given  a project with ise disabled, a change lock that records ise false, an active change, and an Ise configuration whose e2e path overlaps its source
    When   the user runs `givn check design` and `givn check tasks`
    Then   `givn check design` exits 0
    And    `givn check design` prints no Ise success
    And    `givn check tasks` does not refuse the existing ISE boundary

  @givn.added
  Scenario: Review reports no Ise drift when the project disables the addon
    Given  a project root with givn/ initialised
    When   the project configuration sets addon "ise" to "true"
    When   the user runs `givn new ise-drift`
    When   the project configuration sets addon "ise" to "false"
    And    the user runs `givn check review --change ise-drift`
    Then   stderr does not contain "ise: enabled -> disabled"

  @givn.added
  Scenario: Review keeps another addon's drift while Ise is off
    Given  a project root with givn/ initialised
    When   the project configuration sets addon "ise" to "true"
    When   the user runs `givn new ise-off-coverage-drift`
    When   the project configuration sets addon "ise" to "false"
    When   the project configuration sets addon "coverage" to "false"
    And    the user runs `givn check review --change ise-off-coverage-drift`
    Then   the command exits non-zero
    And    stderr contains "coverage: enabled -> disabled"
    And    stderr does not contain "ise: enabled -> disabled"
