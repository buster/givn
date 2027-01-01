Feature: Rules policy

  Scenario: A fresh project resolves the rules policy to local-only
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode`
    Then  the command exits 0
    And  the file "givn/config.yaml" contains "rules: local-only"
    And  stdout contains "rules: local-only"

  Scenario: An explicit versioned policy is preserved and named
    Given  a committed project root with givn/ initialised
    And  a givn/config.yaml with rules "versioned"
    When  the user runs `givn skills sync`
    Then  the command exits 0
    And  stdout contains "rules: versioned"
    And  the tracked ignore block does not contain ".opencode/skills/givn-propose/SKILL.md"

  Scenario: An unrecognized rules value warns and continues as local-only
    Given  a committed project root with givn/ initialised
    And  a givn/config.yaml with rules "localonly"
    When  the user runs `givn skills sync`
    Then  the command exits 0
    And  stderr contains "unrecognized rules policy"
    And  stdout contains "rules: local-only"

  @rules-policy
  Scenario: Versioned rules register Claude Code hooks in the shared settings file
    Given  a project root with givn/ initialised
    And  a givn/config.yaml with rules "versioned"
    And  givn skills targets in givn/config.yaml equal "claude"
    When  the user runs `givn skills sync`
    Then  the command exits 0
    And  the shared Claude settings file registers the attribution and development reporter hooks
    And  the file ".claude/settings.local.json" does not exist

  @rules-policy
  Scenario: Local-only rules register Claude Code hooks in the local settings file
    Given  a project root with givn/ initialised
    And  a givn/config.yaml with rules "local-only"
    And  givn skills targets in givn/config.yaml equal "claude"
    When  the user runs `givn skills sync`
    Then  the command exits 0
    And  the local Claude settings file registers the attribution and development reporter hooks
    And  the file ".claude/settings.json" does not exist

  @e2e @rules-policy
  Scenario: Consumer synchronizes Claude Code guidance and the shared settings file carries the hook registrations
    Given  a project root with givn/ initialised
    And  a givn/config.yaml with rules "versioned"
    And  givn skills targets in givn/config.yaml equal "claude"
    When  the consumer runs `givn skills sync`
    Then  the command exits 0
    And  the shared Claude settings file registers the attribution and development reporter hooks
    And  the file ".claude/settings.local.json" does not exist
    And  the terminal transcript is captured for this scenario
