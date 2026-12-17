@check-frozen-specification
Feature: Check frozen specification

  @e2e @check-frozen-specification
  Scenario: Verifier confirms the Specification stayed frozen during the rebuild
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", and "src/one.py"
    And  the developer rebuilds the replaceable source in the working tree
    When  the developer checks the Specification since the base revision
    Then  the command succeeds
    And  stdout contains "Specification: match"
    And  stdout contains "Retained files (keep): match"
    And  stdout contains "End-to-end tests (e2e): match"

  @e2e @check-frozen-specification
  Scenario: A component check reports a sibling source change as outside scope
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", "src/keys/parser.py", and "src/tui.py"
    And  the developer edits "src/keys/parser.py" in the working tree
    And  the developer edits "src/tui.py" in the working tree
    When  the developer checks the Specification since the base revision for "src/keys"
    Then  the command succeeds
    And  stdout contains "Specification: match"
    And  stdout contains "Retained files (keep): match"
    And  stdout contains "End-to-end tests (e2e): match"
    And  stdout contains "Changed outside scope: 1"
    And  stdout contains "- src/tui.py"

  @check-frozen-specification
  Scenario: A component check reports a committed sibling source change as outside scope
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", "src/keys/parser.py", and "src/tui.py"
    And  the developer edits "src/keys/parser.py" in the working tree
    And  the developer edits "src/tui.py" in the working tree
    And  the developer commits the working tree
    When  the developer checks the Specification since the base revision for "src/keys"
    Then  the command succeeds
    And  stdout contains "Specification: match"
    And  stdout contains "Retained files (keep): match"
    And  stdout contains "End-to-end tests (e2e): match"
    And  stdout contains "Changed outside scope: 1"
    And  stdout contains "- src/tui.py"

  @check-frozen-specification
  Scenario: A whole-system check reports a change outside the source roots
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", "src/one.py", and "README.md"
    And  the developer edits "README.md" in the working tree
    When  the developer checks the Specification since the base revision
    Then  the command succeeds
    And  stdout contains "Specification: match"
    And  stdout contains "Retained files (keep): match"
    And  stdout contains "End-to-end tests (e2e): match"
    And  stdout contains "Changed outside scope: 1"
    And  stdout contains "- README.md"

  @check-frozen-specification
  Scenario: Outside-scope changes do not hide Specification drift
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", "src/one.py", and "README.md"
    And  the developer edits "docs/glossary.md" in the working tree
    And  the developer edits "README.md" in the working tree
    When  the developer checks the Specification since the base revision
    Then  the command exits 1
    And  stdout contains "Specification: 1 changed"
    And  stdout contains "Retained files (keep): 1 changed"
    And  stdout contains "Changed outside scope: 1"

  @check-frozen-specification
  Scenario: Fossil check reports a change outside the component scope
    Given  a Fossil project with ise enabled and an Ise configuration that retains "givn/specs/**", declares "tests/e2e", and replaces "service/**"
    And  the committed revision holds "givn/specs/demo.feature", "tests/e2e/run.py", "service/api/handler.py", and "service/app/model.py"
    And  the developer edits "service/app/model.py" in the working tree
    When  the developer checks the Specification since the base revision for "service/api"
    Then  the command succeeds
    And  stdout contains "Specification: match"
    And  stdout contains "Retained files (keep): match"
    And  stdout contains "End-to-end tests (e2e): match"
    And  stdout contains "Changed outside scope: 1"
    And  stdout contains "- service/app/model.py"

  @check-frozen-specification
  Scenario: Fossil check reports a committed change outside the component scope
    Given  a Fossil project with ise enabled and an Ise configuration that retains "givn/specs/**", declares "tests/e2e", and replaces "service/**"
    And  the committed revision holds "givn/specs/demo.feature", "tests/e2e/run.py", "service/api/handler.py", and "service/app/model.py"
    And  the developer edits "service/app/model.py" in the working tree
    And  the developer commits the working tree
    When  the developer checks the Specification since the base revision for "service/api"
    Then  the command succeeds
    And  stdout contains "Specification: match"
    And  stdout contains "Retained files (keep): match"
    And  stdout contains "End-to-end tests (e2e): match"
    And  stdout contains "Changed outside scope: 1"
    And  stdout contains "- service/app/model.py"

  @check-frozen-specification
  Scenario: Check reports a changed Specification file
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", and "src/one.py"
    And  the developer edits "docs/glossary.md" in the working tree
    When  the developer checks the Specification since the base revision
    Then  the command exits 1
    And  stdout contains "Specification: 1 changed"
    And  stdout contains "Retained files (keep): 1 changed"
    And  stdout contains "- docs/glossary.md"
    And  stdout contains "End-to-end tests (e2e): match"

  @check-frozen-specification
  Scenario: Check reports a Specification file deleted from the working tree
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", and "src/one.py"
    And  the developer deletes "docs/glossary.md" from the working tree
    When  the developer checks the Specification since the base revision
    Then  the command exits 1
    And  stdout contains "Specification: 1 missing"
    And  stdout contains "Retained files (keep): 1 missing"
    And  stdout contains "- docs/glossary.md"

  @check-frozen-specification
  Scenario: Check reports a newly added Specification file
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", and "src/one.py"
    And  the developer adds "givn/specs/extra.feature" in the working tree
    When  the developer checks the Specification since the base revision
    Then  the command exits 1
    And  stdout contains "Specification: 1 added"
    And  stdout contains "Retained files (keep): 1 added"
    And  stdout contains "+ givn/specs/extra.feature"
    And  stdout contains "End-to-end tests (e2e): match"

  @check-frozen-specification
  Scenario: Check reports a changed End-to-end test
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", and "src/one.py"
    And  the developer edits "tests/e2e/run.py" in the working tree
    When  the developer checks the Specification since the base revision
    Then  the command exits 1
    And  stdout contains "Specification: 1 changed"
    And  stdout contains "Retained files (keep): match"
    And  stdout contains "End-to-end tests (e2e): 1 changed"
    And  stdout contains "- tests/e2e/run.py"

  @check-frozen-specification
  Scenario: Check refuses an unknown revision
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and "docs/glossary.md", declares "tests/e2e", and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", and "src/one.py"
    When  the user runs "givn ise check --since 0000000000000000000000000000000000000000"
    Then  the command exits 1
    And  stderr contains "0000000000000000000000000000000000000000"
    And  stderr contains "does not exist"

  @check-frozen-specification
  Scenario: Fossil check confirms the frozen Specification
    Given  a Fossil project with ise enabled and an Ise configuration that retains "givn/specs/**", declares "tests/e2e", and replaces "service/**"
    And  the committed revision holds "givn/specs/demo.feature", "tests/e2e/run.py", and "service/api/handler.py"
    And  the developer rebuilds the replaceable source in the working tree
    When  the developer checks the Specification since the base revision
    Then  the command succeeds
    And  stdout contains "Specification: match"
    And  stdout contains "Retained files (keep): match"
    And  stdout contains "End-to-end tests (e2e): match"

  @check-frozen-specification
  Scenario: Fossil check accepts HEAD as the base revision
    Given  a Fossil project with ise enabled and an Ise configuration that retains "givn/specs/**", declares "tests/e2e", and replaces "service/**"
    And  the committed revision holds "givn/specs/demo.feature", "tests/e2e/run.py", and "service/api/handler.py"
    When  the developer checks the Specification since revision "HEAD"
    Then  the command succeeds
    And  stdout contains "Specification: match"
    And  stdout contains "Retained files (keep): match"
    And  stdout contains "End-to-end tests (e2e): match"

  @check-frozen-specification
  Scenario: Check refuses while the ise addon is off
    Given  a Git project with an Ise configuration and ise off
    And  the committed revision holds "src/one.py"
    When  the developer checks the Specification since the base revision
    Then  the command exits 2
    And  stderr contains "unrecognized subcommand 'ise'"

  @check-frozen-specification
  Scenario: Check treats the project root as the whole End-to-end test set
    Given  a Git project with ise enabled and an Ise configuration that retains "givn/specs/**" and declares "." as End-to-end, and replaces "src/**"
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", and "src/one.py"
    And  the developer edits "docs/glossary.md" in the working tree
    When  the developer checks the Specification since the base revision
    Then  the command exits 1
    And  stdout contains "End-to-end tests (e2e): 1 changed"
    And  stdout contains "- docs/glossary.md"

  @check-frozen-specification
  Scenario: An invalid base configuration keeps the existing check error
    Given  a Git project with ise enabled and an invalid Ise configuration committed at the base revision
    And  the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", and "src/one.py"
    When  the developer checks the Specification since the base revision
    Then  the command exits non-zero
    And  stderr names the Ise configuration and the base revision
    And  stdout contains no "Specification: match" line

  @check-frozen-specification
  Scenario: A retained screen description changed during the rebuild is reported
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a committed base revision retaining `docs/design/**` in `keep:`
    And  the screen description "docs/design/screens/reader.md" is changed after the base revision
    When  the user runs `givn ise check --since HEAD~1`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader.md"

  @check-frozen-specification
  Scenario: A retained canonical screen reference missing during the rebuild is reported
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a committed base revision retaining `docs/design/**` in `keep:`
    And  the canonical screen reference "docs/design/screens/reader/1920x1080--default.png" is deleted after the base revision
    When  the user runs `givn ise check --since HEAD~1`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--default.png"
