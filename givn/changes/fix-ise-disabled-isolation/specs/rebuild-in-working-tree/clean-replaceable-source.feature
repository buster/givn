@givn.delta @clean-replaceable-source
Feature: Clean replaceable source

  @givn.modified
  Scenario: Clean refuses while the ise addon is off
    Given  a Git project with an Ise configuration and ise off
    And    the committed revision holds "src/one.py"
    When   the user runs "givn ise clean"
    Then   the command exits 2
    And    stderr contains "unrecognized subcommand 'ise'"
    And    the working tree holds "src/one.py"
