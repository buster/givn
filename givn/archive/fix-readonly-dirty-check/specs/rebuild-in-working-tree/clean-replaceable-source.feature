@givn.delta @clean-replaceable-source

Feature: Clean replaceable source

  @givn.added
  Scenario: Dry run leaves the Git index byte-identical
    Given a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", "src/keys/parser.py", and "src/keys/mod.py"
    And the developer records the Git index and touches "src/keys/parser.py"
    When the user runs "givn ise clean --dry-run"
    Then the command succeeds
    And the clean report prints "Would remove: 2" and "Kept specification: 4"
    And the Git index is unchanged
