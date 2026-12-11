@givn.delta @serve-extended-rules
Feature: The served instruction carries the built-in guidance and the project's extension

  @givn.modified
  Scenario: An ise instruction request with the addon off is refused by name
    Given  an initialized project with ise disabled
    When   the user requests the `ise` instruction
    Then   the command exits non-zero
    And    stderr contains "unknown artifact 'ise'"
    And    stderr does not contain "addons enable ise"
    And    the unknown-instruction error does not list "ise" as a known id
    And    no served instruction content is printed

  @givn.added
  Scenario: The command help omits Ise while the project disables the addon
    Given  an initialized project with ise disabled
    When   the user runs `givn --help`
    Then   the command exits 0
    And    stdout does not contain "Remove replaceable source and confirm the frozen Specification"
    And    stdout does not contain "  ise "
    When   the user runs `givn help`
    Then   the command exits 0
    And    stdout does not contain "Remove replaceable source and confirm the frozen Specification"
    When   the user runs `givn help ise`
    Then   the command exits non-zero
    And    stderr contains "unrecognized subcommand 'ise'"
    When   the user runs `givn ise --help`
    Then   the command exits non-zero
    And    stderr contains "unrecognized subcommand 'ise'"
    When   the user runs `givn completions bash`
    Then   the command exits 0
    And    stdout does not contain "ise"
    And    stdout does not contain "__disabled"
    When   the user runs `givn __disabled clean`
    Then   the command exits non-zero
    And    stderr contains "unrecognized subcommand '__disabled'"

  @givn.added
  Scenario: The Ise command remains available while the project enables the addon
    Given  an ise-enabled project
    When   the user runs `givn --help`
    Then   the command exits 0
    And    stdout contains "Remove replaceable source and confirm the frozen Specification"

  @givn.added
  Scenario Outline: An ise-off project serves no Ise-specific rule through the <instruction> instruction
    Given  a project with ise disabled, and an active change whose change lock records ise true
    When   the author requests the "<instruction>" instructions through the Givn CLI
    Then   the command exits 0
    And    the served text does not contain "<absent>"
    Examples:
      | instruction   | absent         |
      | design        | replaces a source root |
      | design-review | `source:` root is replaced |
      | review        | adopted rebuild |
