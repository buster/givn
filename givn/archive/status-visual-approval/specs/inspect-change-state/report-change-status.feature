@givn.delta @report-change-status
Feature: report-change-status

  @givn.added
  Scenario Outline: Status reports the effective visual approval policy
    Given a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    And the project sets `visual-approval: <policy>` in `givn/config.yaml`
    When the user runs <command>
    Then the command exits 0
    And stdout contains "<expected>"
    Examples:
      | policy | command | expected |
      | required | `givn status` | Visual approval: required |
      | optional | `givn status` | Visual approval: optional |
      | required | `givn status --json` | "visual_approval": "required" |
      | optional | `givn status --json` | "visual_approval": "optional" |

  @givn.added
  Scenario: Status reports optional approval when the configuration file is absent
    Given a givn project with a givn directory but no configuration file
    When the user runs `givn status`
    Then the command exits 0
    And stdout contains "Visual approval: optional"

  @givn.added
  Scenario Outline: Status reports the frozen visual approval policy for an active change
    Given a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    And the project sets `visual-approval: required` in `givn/config.yaml`
    And the user starts a change "locked-change"
    When the user changes the visual approval policy to `optional`
    And the user runs <command>
    Then the command exits 0
    And stdout contains "<expected>"
    Examples:
      | command | expected |
      | `givn status --change locked-change` | Visual approval: required |
      | `givn status --change locked-change --json` | "visual_approval": "required" |

  @givn.added
  Scenario Outline: Status reports the effective visual approval policy in the active change list
    Given a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    And the project sets `visual-approval: required` in `givn/config.yaml`
    And a change "first-change" exists with artifact "proposal.md"
    And a change "second-change" exists with artifact "proposal.md"
    When the user runs <command>
    Then the command exits 0
    And stdout contains "<expected>"
    Examples:
      | command | expected |
      | `givn status` | Visual approval: required |
      | `givn status --json` | "visual_approval": "required" |

  @givn.added
  Scenario Outline: Status reports the effective visual approval policy for a single active change
    Given a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    And the project sets `visual-approval: required` in `givn/config.yaml`
    And a change "only-change" exists with artifact "proposal.md"
    When the user runs <command>
    Then the command exits 0
    And stdout contains "<expected>"
    Examples:
      | command | expected |
      | `givn status` | Visual approval: required |
      | `givn status --json` | "visual_approval": "required" |

  @givn.added
  Scenario Outline: Status reports the effective visual approval policy for an archived change
    Given a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    And a change "old" has a proven archive with a matching archive receipt
    When the user runs <command>
    Then the command exits 0
    And stdout contains "<expected>"
    Examples:
      | command | expected |
      | `givn status --change old` | Visual approval: optional |
      | `givn status --change old --json` | "visual_approval": "optional" |
