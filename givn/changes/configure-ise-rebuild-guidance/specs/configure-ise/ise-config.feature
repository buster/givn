@givn.delta @ise-config

Feature: ise-config

  @givn.added
  Scenario: An Ise configuration omitting guidance uses default guidance values
    Given an ise-enabled project selecting opencode whose Ise configuration omits the guidance section
    When the user runs `givn lint`
    Then the command exits 0
    And stderr contains no Ise-configuration error

  @givn.added
  Scenario: An Ise configuration with valid guidance settings is accepted
    Given an ise-enabled project selecting opencode whose Ise configuration sets guidance scope "system", access "working-tree", outcome "adopt", and fresh_subagent true
    When the user runs `givn lint`
    Then the command exits 0
    And stderr contains no Ise-configuration error

  @givn.added
  Scenario Outline: An invalid or unsupported guidance setting is refused by name and left unchanged
    Given an ise-enabled project selecting opencode whose Ise configuration <mutation> and whose bytes are recorded
    When the user runs `givn lint`
    Then the command exits non-zero
    And stderr names <named>
    And the Ise configuration bytes equal the recorded bytes
    Examples:
      | mutation | named |
      | sets guidance access to "clean-room" | "clean-room" |
      | sets guidance outcome to "discard" | "discard" |
      | sets guidance scope to "module" | "module" |
      | adds an unknown guidance key "mode" | "mode" |
      | sets guidance fresh_subagent to "yes" | "fresh_subagent" |
