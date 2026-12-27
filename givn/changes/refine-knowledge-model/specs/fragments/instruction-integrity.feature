@givn.delta @instruction-integrity
Feature: instruction-integrity

  @givn.modified
  Scenario: Knowledge mode serves and installs only Kokomo discovery guidance
    Given  a Givn project with the knowledge addon enabled and every agent target selected
    When  the author synchronizes the selected guidance through the Givn CLI
    Then  every selected target holds the knowledge skill and every Kokomo discovery skill
    And  no selected target holds the ideation skill
    And  the knowledge-mode served instructions contain no ideation guidance
    And  the knowledge-mode served instructions carry the Kokomo discovery requirements
    And  the knowledge-mode startup guidance names Kokomo discovery and no ideation
    And  requesting the ideation instructions through the Givn CLI is refused with the Kokomo discovery route
    And  the knowledge-mode project hint and proposal scaffold name the knowledge mode
