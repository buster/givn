@givn.delta @enable-optional-addons
Feature: enable-optional-addons

  @givn.modified @enable-optional-addons
  Scenario: givn init --no-addons writes an explicit false for every addon including ise
    Given  a project root without a givn/ directory
    When  the user runs `givn init --no-addons --agents opencode`
    Then  the command exits 0
    And  the active addon settings disable exactly "arc42, communication_policy, readme, coverage, domain_modeling, outline, ise, kokomo, clean-trunk"
    And  the file "givn/ise.yaml" does not exist

  @givn.added @enable-optional-addons
  Scenario: The retired knowledge addon key is refused with the kokomo replacement
    Given  an initialized project with scaffolding materialized
    And  the givn config contains the retired key "knowledge"
    When  the user runs `givn addons list`
    Then  the command exits non-zero
    And  stderr names "knowledge" as retired
    And  stderr names "kokomo" as the replacement

  @givn.removed
  Scenario: Enabling the knowledge addon scaffolds the refined vault without a use-case index
    Given  a Givn project

  @givn.added @enable-optional-addons
  Scenario: Enabling the kokomo addon scaffolds the refined vault without a use-case index
    Given  a project root with givn/ initialised
    When  the user runs `givn addons enable kokomo`
    Then  the command exits 0
    And  the file "knowledge/CONVENTIONS.md" exists
    And  the file "knowledge/vaultdb-schema.yaml" exists
    And  the file "knowledge/.templates/PERSONA.md" exists
    And  the file "knowledge/.templates/USECASE.md" does not exist
    And  the directory "knowledge/usecases" does not exist
    And  the directory "knowledge/personas" exists
    And  the directory "knowledge/changes" exists
    And  the directory "knowledge/feedback" exists
