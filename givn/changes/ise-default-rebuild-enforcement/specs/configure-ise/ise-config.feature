@givn.delta @ise-config
Feature: Ise configuration

  @givn.added @wip
  Scenario: The default rebuild setting activates enforcement while ise is effective
    Given  an ise-enabled change whose design has no Ise rebuild decision, whose change lock records ise true, and whose Ise configuration sets default_rebuild true
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild decision"

  @givn.added @wip
  Scenario Outline: An inactive default rebuild setting leaves check design unchanged
    Given  an ise-enabled change whose design has no Ise rebuild decision, whose change lock records <lock>, and whose Ise configuration <setting>
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits 0
    And    stderr contains no "Rebuild decision"

    Examples:
      | lock | setting |
      | ise false | sets default_rebuild true |
      | ise false | sets default_rebuild false |
      | ise false | omits default_rebuild |
      | ise false | is invalid |
      | ise false | is missing |
      | ise true | sets default_rebuild false |
      | ise true | omits default_rebuild |
      | absent | sets default_rebuild false |
      | absent | omits default_rebuild |

  @givn.added @wip
  Scenario Outline: An ise-off project ignores a leftover configuration
    Given  a change with ise disabled, a change lock that records <lock>, and whose <leftover>
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits 0
    And    stderr contains no "Rebuild decision" and no "ise configuration"

    Examples:
      | lock | leftover |
      | ise true | Ise configuration sets default_rebuild true |
      | ise true | Ise configuration is invalid |
      | ise false | Ise configuration sets default_rebuild true |
      | ise false | Ise configuration is invalid |
