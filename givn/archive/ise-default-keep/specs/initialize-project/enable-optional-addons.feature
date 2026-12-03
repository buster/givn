@givn.delta @enable-optional-addons
Feature: enable-optional-addons

  @givn.modified
  Scenario: Enabling ise writes the setting and scaffolds the Ise configuration
    Given  an initialized project selecting opencode
    When  the user runs `givn addons enable ise`
    Then  the command exits 0
    And  stdout names "givn/ise.yaml"
    And  the active addon settings keep "ise" enabled
    And  the file "givn/ise.yaml" exists
    And  the Ise configuration names keep, e2e, source, and default guidance
    And  the Ise configuration declares no e2e entry
    And  the Ise configuration declares no source entry
    And  the Ise configuration names the default rebuild setting with false
    And  the Ise configuration keeps exactly 6 paths
    And  the Ise configuration keeps "givn/commands.yaml"
    And  the Ise configuration keeps "givn/config.yaml"
    And  the Ise configuration keeps "docs/glossary.md"
    And  the Ise configuration keeps "docs/domain-model.md"
    And  the Ise configuration keeps "docs/arc42/02-architecture-constraints.md"
    And  the Ise configuration keeps "docs/arc42/03-context-and-scope.md"

  @givn.added
  Scenario: Enabling ise seeds the durable Specification paths that exist
    Given  an initialized project selecting opencode holding behavior specifications, personas, reference documentation, and a design system
    When  the user runs `givn addons enable ise`
    Then  the command exits 0
    And  the Ise configuration keeps exactly 10 paths
    And  the Ise configuration keeps "givn/specs/**"
    And  the Ise configuration keeps "givn/personas/**"
    And  the Ise configuration keeps "givn/commands.yaml"
    And  the Ise configuration keeps "givn/config.yaml"
    And  the Ise configuration keeps "docs/glossary.md"
    And  the Ise configuration keeps "docs/domain-model.md"
    And  the Ise configuration keeps "docs/reference.md"
    And  the Ise configuration keeps "docs/arc42/02-architecture-constraints.md"
    And  the Ise configuration keeps "docs/arc42/03-context-and-scope.md"
    And  the Ise configuration keeps "docs/design/**"
    And  the Ise configuration declares no e2e entry
    And  the Ise configuration declares no source entry

  @givn.added
  Scenario: Enabling ise seeds neither an absent path nor a generated or historical path
    Given  an initialized project selecting opencode holding generated integrations, change artifacts, archived changes, trials, ideation records, and documentation screenshots
    When  the user runs `givn addons enable ise`
    Then  the command exits 0
    And  the Ise configuration does not keep "givn/specs/**"
    And  the Ise configuration does not keep "givn/personas/**"
    And  the Ise configuration does not keep "docs/reference.md"
    And  the Ise configuration does not keep "docs/design/**"
    And  the Ise configuration does not keep ".claude/**"
    And  the Ise configuration does not keep "givn/changes/**"
    And  the Ise configuration does not keep "givn/archive/**"
    And  the Ise configuration does not keep "givn/trials/**"
    And  the Ise configuration does not keep "givn/ideation/**"
    And  the Ise configuration does not keep "docs/screenshots/**"
    And  the Ise configuration declares no e2e entry
    And  the Ise configuration declares no source entry
