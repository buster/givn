@givn.delta @enable-optional-addons
Feature: enable-optional-addons

  @givn.modified
  Scenario: givn init --no-addons writes an explicit false for every addon including ise
    Given  a project root without a givn/ directory
    When   the user runs `givn init --no-addons --agents opencode`
    Then   the command exits 0
    And    the active addon settings disable exactly "arc42, communication_policy, readme, coverage, domain_modeling, outline, ise, clean-trunk"
    And    the file "givn/ise.yaml" does not exist

  @givn.removed
  Scenario: givn init writes the six default-on addons and omits ise
    Given  a Givn project

  @givn.added
  Scenario: givn init writes the seven default-on addons and omits ise
    Given  a project root without a givn/ directory
    When   the user runs `givn init --agents opencode`
    Then   the command exits 0
    And    givn/config.yaml contains the line "  arc42: true"
    And    givn/config.yaml contains the line "  outline: true"
    And    givn/config.yaml contains the line "  clean-trunk: true"
    And    givn/config.yaml does not contain the line "  ise:"
    And    the file "givn/ise.yaml" does not exist

  @givn.modified @e2e
  Scenario: A consumer lists addons and each declared default is reported
    Given  a project root without a givn/ directory
    When   the consumer runs `givn init --agents opencode`
    And    the consumer runs `givn addons list`
    Then   the command exits 0
    And    stdout contains "[disabled]  ise"
    And    stdout contains "[enabled ]  outline"
    And    stdout contains "[enabled ]  clean-trunk"
    And    stdout contains "each omitted key resolves that addon's declared default"
    And    the terminal transcript is captured for this scenario

  @givn.modified
  Scenario: a partial addons block resolves each omitted addon to its declared default
    Given  an initialized project whose only explicit addon setting disables outline
    When   the user synchronizes skills and lists addons
    Then   outline is disabled in listing, guidance, artifacts, and addon execution
    And    the listing reports ise as disabled
    And    omitted default-on addons including arc42, communication_policy, and clean-trunk use the same enabled defaults everywhere

  @givn.added
  Scenario: clean-trunk can be disabled without changing another addon
    Given  an initialized project
    When   the user runs `givn addons disable clean-trunk`
    Then   the command exits 0
    And    the active addon settings keep "clean-trunk" disabled
    And    the active addon settings keep "outline" enabled
