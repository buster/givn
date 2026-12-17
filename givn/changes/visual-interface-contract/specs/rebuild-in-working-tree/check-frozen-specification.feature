@givn.delta @check-frozen-specification
Feature: check-frozen-specification

  @givn.added @wip
  Scenario: A retained screen description changed during the rebuild is reported
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a committed base revision retaining `docs/design/**` in `keep:`
    And  the screen description "docs/design/screens/reader.md" is changed after the base revision
    When  the user runs `givn ise check --since HEAD~1`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader.md"

  @givn.added @wip
  Scenario: A retained canonical screen reference missing during the rebuild is reported
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a committed base revision retaining `docs/design/**` in `keep:`
    And  the canonical screen reference "docs/design/screens/reader/1920x1080--default.png" is deleted after the base revision
    When  the user runs `givn ise check --since HEAD~1`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--default.png"
