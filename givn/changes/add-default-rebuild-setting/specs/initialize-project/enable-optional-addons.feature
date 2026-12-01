@givn.delta @enable-optional-addons

Feature: enable-optional-addons

  @givn.modified @enable-optional-addons
  Scenario: Enabling ise writes the setting and scaffolds the Ise configuration
    Given an initialized project selecting opencode
    When the user runs `givn addons enable ise`
    Then the command exits 0
    And stdout names "givn/ise.yaml"
    And the active addon settings keep "ise" enabled
    And the file "givn/ise.yaml" exists
    And the Ise configuration names keep, e2e, source, and default guidance
    And the Ise configuration names the default rebuild setting with false
