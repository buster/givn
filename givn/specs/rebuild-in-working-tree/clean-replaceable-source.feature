@clean-replaceable-source
Feature: Clean replaceable source

  @e2e @clean-replaceable-source
  Scenario: Developer cleans the whole replaceable source from the working tree
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", "src/keys/parser.py", and "src/keys/mod.py"
    When  the user runs "givn ise clean"
    Then  the command succeeds
    And  the clean report prints "Backend: git", "Removed: 2", and "Kept specification: 4"
    And  the working tree holds "givn/specs/demo.feature", "docs/glossary.md", and "tests/e2e/run.py"
    And  the working tree omits "src/keys/parser.py" and "src/keys/mod.py"
    And  the directory "src" does not exist

  @clean-replaceable-source
  Scenario: Single-component clean removes only the named directory's files
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "src/keys/parser.py", "src/keys/mod.py", and "src/tui.py"
    When  the user runs "givn ise clean src/keys"
    Then  the command succeeds
    And  the clean report prints "Removed: 2" and "Kept specification: 3"
    And  the working tree omits "src/keys/parser.py" and "src/keys/mod.py"
    And  the working tree holds "src/tui.py"

  @clean-replaceable-source
  Scenario: Dry run reports the removal count and deletes nothing
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "src/keys/parser.py", and "src/keys/mod.py"
    When  the user runs "givn ise clean --dry-run"
    Then  the command succeeds
    And  the clean report prints "Would remove: 2" and "Kept specification: 3"
    And  stdout does not contain "Removed:"
    And  the working tree holds "src/keys/parser.py" and "src/keys/mod.py"

  @clean-replaceable-source
  Scenario: Clean refuses a dirty checkout and names every dirty path
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", and "src/keys/parser.py"
    And  the developer edits "src/keys/parser.py" in the working tree
    And  the developer adds the untracked file "notes.md"
    When  the user runs "givn ise clean"
    Then  the command exits 1
    And  stderr contains "src/keys/parser.py"
    And  stderr contains "notes.md"
    And  the working tree holds "src/keys/parser.py" and "notes.md"

  @clean-replaceable-source
  Scenario: Clean refuses a Specification path and deletes nothing
    Given  a Git project with ise enabled and an Ise configuration that retains "docs/glossary.md" and replaces "src/**"
    And  the committed revision holds "docs/glossary.md" and "src/one.py"
    When  the user runs "givn ise clean docs/glossary.md"
    Then  the command exits 1
    And  stderr contains "docs/glossary.md"
    And  stderr contains "keep"
    And  the working tree holds "docs/glossary.md" and "src/one.py"

  @clean-replaceable-source
  Scenario: Clean refuses a path outside the replaceable source
    Given  a Git project with ise enabled and an Ise configuration that retains "docs/glossary.md" and replaces "src/**"
    And  the committed revision holds "docs/glossary.md", "docs/reference.md", and "src/one.py"
    When  the user runs "givn ise clean docs/reference.md"
    Then  the command exits 1
    And  stderr contains "docs/reference.md"
    And  stderr contains "src/**"
    And  the working tree holds "docs/reference.md" and "src/one.py"

  @clean-replaceable-source
  Scenario: Clean refuses a project whose End-to-end tests overlap the replaceable source
    Given  a Git project with ise enabled, an Ise configuration that declares "tests/e2e" and replaces "tests/**", and one committed End-to-end test
    When  the user runs "givn ise clean"
    Then  the command exits 1
    And  stderr contains "tests/e2e"
    And  stderr contains "tests/**"
    And  the working tree holds "tests/e2e/case.py" and "tests/unit/one.py"

  @clean-replaceable-source
  Scenario: Clean refuses a missing Ise configuration
    Given  a Git project with ise enabled and no Ise configuration
    And  the committed revision holds "src/one.py"
    When  the user runs "givn ise clean"
    Then  the command exits 1
    And  stderr contains "givn/ise.yaml"
    And  the working tree holds "src/one.py"

  @clean-replaceable-source
  Scenario: Clean refuses while the ise addon is off
    Given  a Git project with an Ise configuration and ise off
    And  the committed revision holds "src/one.py"
    When  the user runs "givn ise clean"
    Then  the command exits 1
    And  stderr contains "ise"
    And  the working tree holds "src/one.py"

  @clean-replaceable-source
  Scenario: Fossil whole-system clean removes the replaceable source
    Given  a Fossil project with ise enabled and an Ise configuration that retains "givn/specs/**", declares "tests/e2e", and replaces "service/**"
    And  the committed revision holds "givn/specs/demo.feature", "service/api/handler.py", and "service/app/model.py"
    When  the user runs "givn ise clean"
    Then  the command succeeds
    And  the clean report prints "Backend: fossil" and "Removed: 2"
    And  the working tree holds "givn/specs/demo.feature"
    And  the working tree omits "service/api/handler.py" and "service/app/model.py"

  @clean-replaceable-source
  Scenario: Clean treats the project root as a replaceable source
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares no End-to-end path, and replaces "."
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", and "src/keys/parser.py"
    When  the user runs "givn ise clean"
    Then  the command succeeds
    And  the clean report prints "Removed: 1" and "Kept specification: 3"
    And  the working tree holds "givn/specs/demo.feature" and "docs/glossary.md"
    And  the working tree omits "src/keys/parser.py"

  @clean-replaceable-source
  Scenario: Clean treats the project root as a retained keep path
    Given  a Git project with ise enabled and an Ise configuration that retains "." and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", and "src/one.py"
    When  the user runs "givn ise clean"
    Then  the command succeeds
    And  the clean report prints "Removed: 0" and "Kept specification: 4"
    And  the working tree holds "givn/specs/demo.feature", "docs/glossary.md", and "src/one.py"

  @clean-replaceable-source
  Scenario: Clean removes several named paths including coupled unit tests
    Given  a Git project with ise enabled and an Ise configuration that retains "docs/glossary.md" and replaces "src/**" and "tests/**"
    And  the committed revision holds "docs/glossary.md", "src/parser/parser.py", "src/tui.py", "tests/parser/test_parser.py", and "tests/other.py"
    When  the user runs "givn ise clean src/parser tests/parser"
    Then  the command succeeds
    And  the clean report prints "Removed: 2" and "Kept specification: 2"
    And  the working tree holds "src/tui.py" and "tests/other.py"
    And  the working tree omits "src/parser/parser.py" and "tests/parser/test_parser.py"

  @clean-replaceable-source
  Scenario: Clean refuses a submodule before deleting any file
    Given  a Git project with ise enabled and an Ise configuration that retains "docs/glossary.md" and replaces "src/**" and "vendor/**"
    And  the committed revision holds "docs/glossary.md" and "src/one.py"
    And  the committed revision records a submodule at "vendor/lib"
    When  the user runs "givn ise clean"
    Then  the command exits 1
    And  stderr contains "vendor/lib"
    And  stderr contains "submodule"
    And  the working tree holds "src/one.py"

  @clean-replaceable-source
  Scenario: Clean refuses an all-empty Ise configuration before deleting any file
    Given  a Git project with ise enabled and an Ise configuration whose keep and e2e entries are empty and replaces "**"
    And  the committed revision holds "src/one.py" and "givn/specs/demo.feature"
    When  the user runs "givn ise clean"
    Then  the command exits 1
    And  stderr contains "declares no keep: or e2e: entry"
    And  the working tree holds "src/one.py"

  @clean-replaceable-source
  Scenario: Fossil single-component clean removes only the named directory's files
    Given  a Fossil project with ise enabled and an Ise configuration that retains "givn/specs/**", declares "tests/e2e", and replaces "service/**"
    And  the committed revision holds "givn/specs/demo.feature", "service/api/handler.py", and "service/app/model.py"
    When  the user runs "givn ise clean service/api"
    Then  the command succeeds
    And  the clean report prints "Backend: fossil", "Removed: 1", and "Kept specification: 2"
    And  the working tree omits "service/api/handler.py"
    And  the working tree holds "service/app/model.py"

  @clean-replaceable-source
  Scenario: Dry run leaves the Git index byte-identical
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", "src/keys/parser.py", and "src/keys/mod.py"
    And  the developer records the Git index and touches "src/keys/parser.py"
    When  the user runs "givn ise clean --dry-run"
    Then  the command succeeds
    And  the clean report prints "Would remove: 2" and "Kept specification: 4"
    And  the Git index is unchanged
