@user-interface-declaration
Feature: User interface declaration

  @e2e @user-interface-declaration
  Scenario: Consumer declares user interfaces and the visual contract gates become active
    Given  a givn project with a change "web-change" whose design omits the Visual Design Contract
    When  the user declares `user-interfaces: [web]` in `givn/config.yaml`
    And  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Visual Design Contract"

  @user-interface-declaration
  Scenario: A single interface value is accepted and reported
    Given  a givn project declaring `user-interfaces: tui` in `givn/config.yaml`
    When  the user runs `givn status`
    Then  the command exits 0
    And  stdout contains "User interfaces: tui"

  @user-interface-declaration
  Scenario: A hybrid interface list activates both contracts
    Given  a givn project declaring `user-interfaces: [cli, web]` in `givn/config.yaml`
    And  a change "hybrid-change" whose design omits the Visual Design Contract
    When  the user runs `givn check design --change hybrid-change`
    Then  the command exits non-zero
    And  stderr contains "Visual Design Contract"

  @user-interface-declaration
  Scenario: The change lock records the declaration from change start
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user starts a change "frozen-change"
    Then  the change lock for "frozen-change" records `user-interfaces: [web]`

  @user-interface-declaration
  Scenario: A mid-change declaration edit does not change the frozen change declaration
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    And  a change "locked-change" started from that declaration
    When  the user edits `givn/config.yaml` to `user-interfaces: [tui]`
    And  the user runs `givn status --change locked-change`
    Then  the command exits 0
    And  stdout contains "User interfaces: web"

  @user-interface-declaration
  Scenario: A declaration edit applies to the next change
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    And  a change "earlier-change" started from that declaration
    When  the user edits `givn/config.yaml` to `user-interfaces: [tui]`
    And  the user starts a change "later-change"
    And  the user runs `givn status --change later-change`
    Then  the command exits 0
    And  stdout contains "User interfaces: tui"

  @user-interface-declaration
  Scenario Outline: An invalid declaration is refused without rewriting configuration
    Given  a givn project whose `givn/config.yaml` declaration is "<declaration>" and whose bytes are recorded
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr names "<named>"
    And  the `givn/config.yaml` bytes equal the recorded bytes
    Examples:
      | declaration | named |
      | user-interfaces: [] | user-interfaces |
      | user-interfaces: web app | web app |
      | user-interfaces: [web, none] | none |
      | user-interfaces: [web, web] | web |
      | user-interfaces: | user-interfaces |
      | user-interfaces: [''] | empty value |
      | user-interfaces: [web, {tui: true}] | scalar values |
      | user-interfaces: {web: true} | scalar or a list |
      | interfaces: [web] | interfaces |

  @user-interface-declaration
  Scenario: A project without a declaration reports the legacy path with an advisory
    Given  a givn project without a `user-interfaces` key in `givn/config.yaml`
    When  the user runs `givn status`
    Then  the command exits 0
    And  stdout contains "User interfaces: legacy"
    And  stderr contains "no user interface declaration"

  @user-interface-declaration
  Scenario: The none declaration keeps the project exempt
    Given  a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    And  a change "exempt-change" whose design omits the Visual Design Contract
    When  the user runs `givn check design --change exempt-change`
    Then  the command exits 0

  @user-interface-declaration
  Scenario: The cli declaration keeps the transcript contract
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    And  a change "cli-change" whose design declares `Interface: cli`
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change has a captured transcript for "Consumer runs the export command"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change cli-change`
    Then  the command exits 0

  @user-interface-declaration
  Scenario: A cli declaration passes check design with a cli contract
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    And  a change "cli-change" whose design declares `Interface: cli`
    When  the user runs `givn check design --change cli-change`
    Then  the command exits 0

  @user-interface-declaration
  Scenario: A hybrid cli change passes check design with the cli transcript contract
    Given  a givn project declaring `user-interfaces: [cli, web]` in `givn/config.yaml`
    And  a change "cli-change" whose design declares `Interface: cli`
    When  the user runs `givn check design --change cli-change`
    Then  the command exits 0

  @user-interface-declaration
  Scenario: A cli declaration without a visual contract passes review
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    And  a change "cli-change" whose design omits the Visual Design Contract
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change cli-change`
    Then  the command exits 0

  @user-interface-declaration
  Scenario: A cli change recording Visual change none passes review
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    And  a change "cli-change" whose design records `Visual change: none` with reason "no screen changes"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change cli-change`
    Then  the command exits 0

  @user-interface-declaration
  Scenario: A cli change with an invalid contract is refused
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    And  a change "cli-change" whose design declares `Interface: web` with the legacy `Viewports:` field
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change cli-change`
    Then  the command exits non-zero
    And  stderr contains "Viewports:"

  @user-interface-declaration
  Scenario: A cli change without its transcript is refused
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    And  a change "cli-change" whose design declares `Interface: cli`
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change cli-change`
    Then  the command exits non-zero
    And  stderr contains "transcript"

  @user-interface-declaration
  Scenario: A cli change still requires the visual verdict
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    And  a change "cli-change" whose design declares `Interface: cli`
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change has a captured transcript for "Consumer runs the export command"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change cli-change`
    Then  the command exits non-zero
    And  stderr contains "visual verdict"

  @user-interface-declaration
  Scenario: A cli change requires a confirmed Persona
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    And  a change "cli-change" whose design declares `Interface: cli`
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change has a captured transcript for "Consumer runs the export command"
    And  the change's review.md declares the persona disposition "none"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change cli-change`
    Then  the command exits non-zero
    And  stderr contains "confirmed Persona"

  @user-interface-declaration
  Scenario: A hybrid cli change uses the transcript contract
    Given  a declared web project with a complete valid visual contract declaring `user-interfaces: [cli, web]`
    And  a change "cli-change" whose design declares `Interface: cli`
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change has a captured transcript for "Consumer runs the export command"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change cli-change`
    Then  the command exits 0

  @user-interface-declaration
  Scenario: Status without givn/config.yaml reports the legacy path
    Given  a givn project with a givn directory but no configuration file
    When  the user runs `givn status`
    Then  the command exits 0
    And  stdout contains "User interfaces: legacy"
    And  stderr contains "no user interface declaration"

  @user-interface-declaration
  Scenario: Status json reports declared interfaces with multiple active changes
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user starts a change "first-change"
    And  the user starts a change "second-change"
    And  the user runs `givn status --json`
    Then  the command exits 0
    And  stdout contains "first-change"
    And  stdout contains "second-change"

  @user-interface-declaration
  Scenario: Project lint refuses an undeclared legacy project
    Given  a givn project without a `user-interfaces` key in `givn/config.yaml` and a clean feature
    And  the `givn/config.yaml` bytes are recorded
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
    And  the `givn/config.yaml` bytes equal the recorded bytes

  @user-interface-declaration
  Scenario: Change-scoped lint refuses an undeclared legacy project
    Given  a givn project without a `user-interfaces` key in `givn/config.yaml`
    And  a change "legacy-change" whose design declares `Interface: none`
    And  the `givn/config.yaml` bytes are recorded
    When  the user runs `givn lint --change legacy-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
    And  the `givn/config.yaml` bytes equal the recorded bytes

  @user-interface-declaration
  Scenario: Status reports the rejected legacy path and a prepared visual migration change
    Given  a givn project without a `user-interfaces` key in `givn/config.yaml`
    And  a prepared visual migration change "migrate-visual-contract-1-1-0"
    And  an existing change named "other-change"
    When  the user runs `givn status`
    Then  the command exits 0
    And  stdout contains "User interfaces: legacy"
    And  stderr contains "no user interface declaration"
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "migrate-visual-contract-1-1-0"
