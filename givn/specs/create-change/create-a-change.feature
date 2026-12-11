Feature: create-a-change

  Scenario: Valid multi-word kebab-case id creates the change scaffold
    Given a project root with givn/ initialised
    And no existing change named "add-user-auth"
    When the user runs `givn new add-user-auth`
    Then the command exits 0
    And the directory givn/changes/add-user-auth/ exists
    And the file givn/changes/add-user-auth/proposal.md exists
    And stdout contains a line "Created change 'add-user-auth'"
    And stdout contains the absolute path to givn/changes/add-user-auth/proposal.md
    And stdout contains a line beginning with "Next:"
    And stdout mentions "givn instructions proposal --change add-user-auth"

  Scenario: Single-word id is accepted
    Given a project root with givn/ initialised
    When the user runs `givn new feature`
    Then the command exits 0
    And the directory givn/changes/feature/ exists
    And the file givn/changes/feature/proposal.md exists

  Scenario: Id containing digits is accepted
    Given a project root with givn/ initialised
    When the user runs `givn new fix-123`
    Then the command exits 0
    And the directory givn/changes/fix-123/ exists

  Scenario: Empty id is rejected
    Given a project root with givn/ initialised
    When the user runs `givn new ""`
    Then the command exits 1
    And stderr contains "change id must not be empty"
    And no change directory has been created

  Scenario: Id with uppercase letters is rejected
    Given a project root with givn/ initialised
    When the user runs `givn new HasUppercase`
    Then the command exits non-zero
    And stderr contains "kebab-case"
    And no directory givn/changes/HasUppercase/ has been created

  Scenario: Id with underscores is rejected
    Given a project root with givn/ initialised
    When the user runs `givn new has_underscores`
    Then the command exits non-zero
    And stderr contains "kebab-case"
    And no directory givn/changes/has_underscores/ has been created

  Scenario: Id with spaces is rejected
    Given a project root with givn/ initialised
    When the user runs `givn new "has spaces"`
    Then the command exits non-zero
    And stderr contains "kebab-case"

  Scenario: Id with non-ASCII letters is rejected
    Given a project root with givn/ initialised
    When the user runs `givn new café`
    Then the command exits non-zero
    And stderr contains "kebab-case"

  Scenario: Id with a dot is rejected
    Given a project root with givn/ initialised
    When the user runs `givn new a.b`
    Then the command exits non-zero
    And stderr contains "kebab-case"

  Scenario: Id ending with a hyphen is rejected
    Given a project root with givn/ initialised
    When the user runs `givn new foo-`
    Then the command exits non-zero
    And stderr contains "must not start or end with a hyphen"

  Scenario: Id beginning with a hyphen is rejected by argument parsing
    Given a project root with givn/ initialised
    When the user runs `givn new -foo`
    Then the command exits with the argument-parsing exit code 2
    And stderr mentions an unexpected argument
    And no change directory has been created

  Scenario: Id beginning with a hyphen passed after the argument separator is rejected by validation
    Given a project root with givn/ initialised
    When the user runs `givn new -- -foo`
    Then the command exits non-zero
    And stderr contains "must not start or end with a hyphen"

  Scenario: Uninitialised project is rejected
    Given a project root without a givn/ directory
    When the user runs `givn new some-change`
    Then the command exits non-zero
    And stderr contains "givn/ not found"
    And stderr mentions running init first
    And no change directory has been created

  Scenario: Already-existing change is rejected
    Given a project root with givn/ initialised
    And an existing change named "dup-change"
    When the user runs `givn new dup-change`
    Then the command exits non-zero
    And stderr contains "already exists"
    And stderr contains the absolute path to givn/changes/dup-change

  Scenario: Only proposal.md and the add-on lock are created in the change directory
    Given a project root with givn/ initialised
    When the user runs `givn new only-proposal`
    Then the command exits 0
    And the change directory givn/changes/only-proposal/ contains exactly the files proposal.md and config-lock.yaml
    And no subdirectory named specs/ exists inside givn/changes/only-proposal/

  Scenario: proposal.md content equals the built-in template verbatim
    Given a project root with givn/ initialised
    When the user runs `givn new template-check`
    Then the command exits 0
    And the file givn/changes/template-check/proposal.md equals the built-in proposal template byte for byte
    And the proposal.md heading contains the literal text "{{CHANGE_ID}}"

  Scenario: Project override at givn/artifacts/proposal/proposal.md is used instead of the built-in template
    Given a project root with givn/ initialised
    And a project override file at givn/artifacts/proposal/proposal.md with custom content
    When the user runs `givn new with-override`
    Then the command exits 0
    And the file givn/changes/with-override/proposal.md equals the project override content byte for byte
    And the file givn/changes/with-override/proposal.md does not contain "{{CHANGE_ID}}"

  @create-a-change
  Scenario: A change created in an ise-off project records no ise lock key
    Given  a project root with givn/ initialised
    When  the user runs `givn new off-lock`
    Then  the file "givn/changes/off-lock/config-lock.yaml" does not contain "ise"

  @create-a-change
  Scenario: A change created while ise is on records the ise lock key
    Given  a project root with givn/ initialised
    When  the project configuration sets addon "ise" to "true"
    When  the user runs `givn new on-lock`
    Then  the file "givn/changes/on-lock/config-lock.yaml" contains "ise: true"

  @create-a-change
  Scenario: A change created before a later enable stays opted out and reports no drift
    Given  a project root with givn/ initialised
    When  the user runs `givn new opt-out`
    When  the project configuration sets addon "ise" to "true"
    And  the user runs `givn check review --change opt-out`
    Then  stderr does not contain "ise: disabled -> enabled"
    When  the user runs `givn check design --change opt-out`
    Then  the command exits 0
    And  stdout does not contain "ise rebuild decision passed"
