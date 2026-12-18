@givn.delta @screen-reference-promotion
Feature: Screen reference promotion

  @givn.removed
  Scenario: A legacy project archive leaves the legacy evidence layout untouched
    Given  a Givn project

  @givn.added
  Scenario: A legacy project archive is refused before mutation
    Given  a givn project without a `user-interfaces` key
    And  a completed change "legacy-change" with legacy visual evidence
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change legacy-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
    And  the change "legacy-change" remains active
    And  the directory "docs/design/screens" does not contain files from the legacy evidence

  @givn.added
  Scenario: A historical legacy archive stays readable
    Given  a givn project without a `user-interfaces` key
    And  a proven legacy archive change "legacy-history" with legacy visual evidence
    And  the archived legacy evidence bytes are recorded
    When  the user runs `givn status --change legacy-history`
    Then  the command exits 0
    And  stdout contains "Change 'legacy-history': archived"
    And  stdout contains "Archive: proven archive"
    And  the archived legacy evidence bytes are equal to the recorded bytes

  @givn.added
  Scenario: A legacy archive resume is refused before promotion
    Given  a givn project without a `user-interfaces` key
    And  an unproven archive candidate "legacy-change" with legacy visual evidence
    When  the user runs `givn archive --change legacy-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
    And  the archive candidate "legacy-change" remains unproven
    And  the directory "docs/design/screens" does not contain files from the legacy evidence
