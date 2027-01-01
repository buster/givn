@givn.delta @rules-policy
Feature: Rules policy

  @givn.added
  Scenario: Versioned rules register Claude Code hooks in the shared settings file
    Given  a project root with givn/ initialised
    And  a givn/config.yaml with rules "versioned"
    And  givn skills targets in givn/config.yaml equal "claude"
    When  the user runs `givn skills sync`
    Then  the command exits 0
    And  the shared Claude settings file registers the attribution and development reporter hooks
    And  the file ".claude/settings.local.json" does not exist

  @givn.added
  Scenario: Local-only rules register Claude Code hooks in the local settings file
    Given  a project root with givn/ initialised
    And  a givn/config.yaml with rules "local-only"
    And  givn skills targets in givn/config.yaml equal "claude"
    When  the user runs `givn skills sync`
    Then  the command exits 0
    And  the local Claude settings file registers the attribution and development reporter hooks
    And  the file ".claude/settings.json" does not exist

  @givn.added @wip @e2e @rules-policy
  Scenario: Consumer synchronizes Claude Code guidance and the shared settings file carries the hook registrations
    Given  a project root with givn/ initialised
    And  a givn/config.yaml with rules "versioned"
    And  givn skills targets in givn/config.yaml equal "claude"
    When  the consumer runs `givn skills sync`
    Then  the command exits 0
    And  the shared Claude settings file registers the attribution and development reporter hooks
    And  the file ".claude/settings.local.json" does not exist
    And  the terminal transcript is captured for this scenario
