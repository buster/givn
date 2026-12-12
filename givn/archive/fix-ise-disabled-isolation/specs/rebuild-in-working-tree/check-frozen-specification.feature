@givn.delta @check-frozen-specification
Feature: Check frozen specification

  @givn.modified
  Scenario: Check refuses while the ise addon is off
    Given  a Git project with an Ise configuration and ise off
    And    the committed revision holds "src/one.py"
    When   the developer checks the Specification since the base revision
    Then   the command exits 2
    And    stderr contains "unrecognized subcommand 'ise'"
