@givn.delta @instruction-integrity
Feature: instruction-integrity

  @givn.added
  Scenario: Design guidance requires authoritative external contracts and schema-enforcing test doubles
    Given the served "design" instruction is requested for external contracts
    When the maintainer reads the external-contract guidance
    Then the design guidance requires the external contracts and test doubles section
    And the design guidance requires an authoritative contract source and field mapping
    And the design guidance requires the double shape and validation plus malformed-request coverage
    And the design guidance rejects false-green boundaries and permissive doubles
    And the design guidance requires fragments or discriminators for union and interface types

  @givn.added
  Scenario: Design-review guidance requires a schema-faithful test double
    Given the served "design-review" instruction is requested for external contracts
    When the maintainer reads the external-contract guidance
    Then the design-review guidance requires the external contracts and test doubles branch
    And the design-review guidance requires a schema-faithful double that rejects provider-invalid requests
    And the design-review guidance treats a permissive double or missing contract source as a finding

  @givn.added
  Scenario: Challenge guidance treats a permissive external-service double as a bug class
    Given the served "challenge" instruction is requested for external contracts
    When the maintainer reads the external-contract guidance
    Then the challenge guidance requires fixtures derived from the provider contract
    And the challenge guidance requires the double to reject schema-invalid selections payloads and enum values
    And the challenge guidance requires rejecting direct member selections on union and interface types
    And the challenge guidance treats a permissive external-service double as a bug class

  @givn.added
  Scenario: Review guidance requires external contract conformance
    Given the served "review" instruction is requested for external contracts
    When the maintainer reads the external-contract guidance
    Then the review guidance requires the external contract conformance section
    And the review guidance treats a green suite behind a permissive double as not contract evidence
    And the review guidance requires external adapters and their test doubles to match the documented provider contract at sign-off

  @givn.added
  Scenario: The design template carries the external contracts table
    Given a project root with givn/ initialised
    When the user runs `givn eject design:template`
    Then the command succeeds
    And the ejected design template contains "## External contracts and test doubles (mandatory)"
    And the ejected design template contains "| External boundary | Contract source | Operations and fields | Domain mapping | Test-double enforcement |"
