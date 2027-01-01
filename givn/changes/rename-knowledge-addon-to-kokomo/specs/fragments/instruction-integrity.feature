@givn.delta @instruction-integrity
Feature: instruction-integrity

  @givn.modified @instruction-integrity @wip
  Scenario: Knowledge mode serves and installs only Kokomo discovery guidance
    Given  a Givn project with the kokomo addon enabled and every agent target selected
    When  the author synchronizes the selected guidance through the Givn CLI
    Then  every selected target holds the kokomo skill and every Kokomo discovery skill
    And  no selected target holds the ideation skill
    And  the knowledge-mode served instructions contain no ideation guidance
    And  the knowledge-mode served instructions carry the Kokomo discovery requirements
    And  the knowledge-mode startup guidance names Kokomo discovery and no ideation
    And  requesting the ideation instructions through the Givn CLI is refused with the Kokomo discovery route
    And  the knowledge-mode project hint and proposal scaffold name the knowledge mode

  @givn.modified @instruction-integrity @wip
  Scenario: Ideation mode serves and installs only the legacy ideation guidance
    Given  a Givn project with the kokomo addon disabled and every agent target selected
    When  the author synchronizes the selected guidance through the Givn CLI
    Then  every selected target holds the ideation skill
    And  no selected target holds the kokomo skill or any Kokomo discovery skill
    And  the ideation-mode served instructions contain no Kokomo knowledge guidance
    And  the ideation-mode served instructions carry the ideation discovery requirements
    And  the ideation-mode startup guidance names ideation and no Kokomo discovery
    And  requesting the kokomo instructions through the Givn CLI fails without a knowledge-mode route
    And  the ideation-mode project hint and proposal scaffold name the ideation mode

  @givn.removed
  Scenario: Disabling the knowledge addon restores the ideation skill set
    Given  a Givn project

  @givn.added @instruction-integrity @wip
  Scenario: Disabling the kokomo addon restores the ideation skill set
    Given  a Givn project with the kokomo addon enabled and every agent target selected
    When  the user runs `givn addons disable kokomo`
    Then  every selected target holds the ideation skill
    And  no selected target holds the kokomo skill or any Kokomo discovery skill
