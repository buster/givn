@givn.delta @enable-optional-addons
Feature: enable-optional-addons

  @givn.added
  Scenario: Enabling the knowledge addon scaffolds the refined vault without a use-case index
    Given  a project root with givn/ initialised
    When  the user runs `givn addons enable knowledge`
    Then  the command exits 0
    And  the file "knowledge/CONVENTIONS.md" exists
    And  the file "knowledge/vaultdb-schema.yaml" exists
    And  the file "knowledge/.templates/PERSONA.md" exists
    And  the file "knowledge/.templates/USECASE.md" does not exist
    And  the directory "knowledge/usecases" does not exist
    And  the directory "knowledge/personas" exists
    And  the directory "knowledge/changes" exists
    And  the directory "knowledge/feedback" exists
