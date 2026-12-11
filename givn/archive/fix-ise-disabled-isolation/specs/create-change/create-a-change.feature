@givn.delta @create-a-change
Feature: create-a-change

  @givn.added
  Scenario: A change created in an ise-off project records no ise lock key
    Given  a project root with givn/ initialised
    When   the user runs `givn new off-lock`
    Then   the file "givn/changes/off-lock/config-lock.yaml" does not contain "ise"

  @givn.added
  Scenario: A change created while ise is on records the ise lock key
    Given  a project root with givn/ initialised
    When   the project configuration sets addon "ise" to "true"
    When   the user runs `givn new on-lock`
    Then   the file "givn/changes/on-lock/config-lock.yaml" contains "ise: true"

  @givn.added
  Scenario: A change created before a later enable stays opted out and reports no drift
    Given  a project root with givn/ initialised
    When   the user runs `givn new opt-out`
    When   the project configuration sets addon "ise" to "true"
    And    the user runs `givn check review --change opt-out`
    Then   stderr does not contain "ise: disabled -> enabled"
    When   the user runs `givn check design --change opt-out`
    Then   the command exits 0
    And    stdout does not contain "ise rebuild decision passed"
