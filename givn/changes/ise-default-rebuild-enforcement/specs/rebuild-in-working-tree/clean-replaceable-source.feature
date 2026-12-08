@givn.delta @clean-replaceable-source
Feature: Clean replaceable source

  @givn.added
  Scenario: Clean and check runs are recorded as change evidence
    Given  a Git project with ise enabled, recording enabled, and an active change whose change lock records ise true and whose Ise configuration sets default_rebuild true
    And    the committed revision holds "givn/specs/demo.feature", "tests/e2e/run.py", and "src/parser.py"
    When   the developer runs "givn ise clean src" and then checks the Specification since the base revision
    Then   the change event log contains a Givn-source successful "ise clean" command entry scoped to the change
    And    the change event log contains a Givn-source "ise clean" step entry with declared target "src", a matching removed path under "src", and a positive removed count
    And    the change event log contains a Givn-source "ise check" step entry after the clean with the same base revision and both sets at match
    And    the change event log pairs each targeted entry with its command entry
    And    the change event log binds the check evidence to the clean declared targets
    And    the change-instance token matches both step entries

  @givn.added
  Scenario: A dry-run clean records no evidence entry
    Given  a Git project with ise enabled, recording enabled, and an active change whose change lock records ise true and whose Ise configuration sets default_rebuild true
    And    the committed revision holds "givn/specs/demo.feature", "tests/e2e/run.py", and "src/parser.py"
    When   the developer runs "givn ise clean --dry-run src"
    Then   the change event log contains a Givn-source command entry for the dry run
    And    the change event log contains no "ise clean" step entry

  @givn.added
  Scenario: A clean for an absent target records no removed path
    Given  a Git project with ise enabled, recording enabled, and an active change whose change lock records ise true and whose Ise configuration sets default_rebuild true
    And    the committed revision holds "givn/specs/demo.feature", "tests/e2e/run.py", and "src/parser.py"
    When   the developer runs "givn ise clean src/missing"
    Then   the change event log contains a Givn-source "ise clean" step entry with declared target "src/missing", no removed path, and removed count 0

  @givn.added
  Scenario Outline: An ise-off clean refuses without recording evidence
    Given  a Git project with ise disabled, a change lock that records <lock>, and an active change whose Ise configuration <setting>
    And    the committed revision holds "givn/specs/demo.feature", "tests/e2e/run.py", and "src/parser.py"
    When   the developer runs "givn ise clean src"
    Then   the command exits non-zero
    And    the change event log contains no targeted `ise clean` evidence entry
    And    the change event log contains no "ise clean" step entry
    And    no change-instance token file is created

    Examples:
      | lock | setting |
      | ise true | sets default_rebuild true |
      | ise true | is invalid |
      | ise false | sets default_rebuild true |
      | ise false | is invalid |

  @givn.added
  Scenario Outline: An active-addon inactive-opt-in clean records only the command entry
    Given  a Git project with ise enabled, recording enabled, a change lock that records <lock>, and an active change whose Ise configuration <setting>
    And    the committed revision holds "givn/specs/demo.feature", "tests/e2e/run.py", and "src/parser.py"
    When   the developer runs "givn ise clean src" and then checks the Specification since the base revision
    Then   the change event log contains the existing command entries
    And    the change event log contains no "ise clean" or "ise check" step entry
    And    no change-instance token file is created

    Examples:
      | lock | setting |
      | ise false | sets default_rebuild true |
      | ise true | sets default_rebuild false |
      | ise true | omits default_rebuild |

  @givn.added
  Scenario: An active opt-in with recording off writes no evidence
    Given  a Git project with ise enabled, recording off, and an active change whose change lock records ise true and whose Ise configuration sets default_rebuild true
    And    the committed revision holds "givn/specs/demo.feature", "tests/e2e/run.py", and "src/parser.py"
    When   the developer runs "givn ise clean src" and then checks the Specification since the base revision
    Then   the change event log contains no command entry and no "ise clean" or "ise check" step entry
    And    no change-instance token file is created

  @givn.added
  Scenario: An invalid configuration keeps the existing clean error
    Given  a Git project with ise enabled, a change lock that records ise true, and an invalid Ise configuration
    When   the developer runs "givn ise clean src"
    Then   the command exits non-zero
    And    stderr names the Ise configuration and the loader's reason
    And    stdout contains no "Removed:" line
