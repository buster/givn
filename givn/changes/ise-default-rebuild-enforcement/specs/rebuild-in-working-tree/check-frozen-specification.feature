@givn.delta @check-frozen-specification
Feature: Check frozen specification

  @givn.added @wip
  Scenario: An invalid base configuration keeps the existing check error
    Given  a Git project with ise enabled and an invalid Ise configuration committed at the base revision
    And    the committed revision holds "givn/specs/demo.feature", "docs/glossary.md", "tests/e2e/run.py", and "src/one.py"
    When   the developer checks the Specification since the base revision
    Then   the command exits non-zero
    And    stderr names the Ise configuration and the base revision
    And    stdout contains no "Specification: match" line
