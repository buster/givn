@givn.delta @ise-config

Feature: ise-config

  @givn.added
  Scenario: An Ise configuration omitting default rebuild resolves to no rebuild by default
    Given an ise-enabled project selecting opencode whose Ise configuration omits the default rebuild setting
    When the user runs `givn lint`
    Then the command exits 0
    And stderr contains no Ise-configuration error

  @givn.added
  Scenario: An Ise configuration with default rebuild enabled is accepted
    Given an ise-enabled project selecting opencode whose Ise configuration sets guidance default_rebuild to true
    When the user runs `givn lint`
    Then the command exits 0
    And stderr contains no Ise-configuration error

  @givn.added
  Scenario: A non-boolean default rebuild setting is refused by name and left unchanged
    Given an ise-enabled project selecting opencode whose Ise configuration sets guidance default_rebuild to "yes" and whose bytes are recorded
    When the user runs `givn lint`
    Then the command exits non-zero
    And stderr names "default_rebuild"
    And the Ise configuration bytes equal the recorded bytes
