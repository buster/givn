@givn.delta @user-interface-declaration
Feature: User interface declaration

  @givn.added @e2e @wip
  Scenario: Consumer declares user interfaces and the visual contract gates become active
    Given  a givn project with a change "web-change" whose design omits the Visual Design Contract
    When  the user declares `user-interfaces: [web]` in `givn/config.yaml`
    And  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Visual Design Contract"

  @givn.added @wip
  Scenario: A single interface value is accepted and reported
    Given  a givn project declaring `user-interfaces: tui` in `givn/config.yaml`
    When  the user runs `givn status`
    Then  the command exits 0
    And  stdout contains "User interfaces: tui"

  @givn.added @wip
  Scenario: A hybrid interface list activates both contracts
    Given  a givn project declaring `user-interfaces: [cli, web]` in `givn/config.yaml`
    And  a change "hybrid-change" whose design omits the Visual Design Contract
    When  the user runs `givn check design --change hybrid-change`
    Then  the command exits non-zero
    And  stderr contains "Visual Design Contract"

  @givn.added @wip
  Scenario: The change lock records the declaration from change start
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user starts a change "frozen-change"
    Then  the change lock for "frozen-change" records `user-interfaces: [web]`

  @givn.added @wip
  Scenario: A mid-change declaration edit does not change the frozen change declaration
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    And  a change "locked-change" started from that declaration
    When  the user edits `givn/config.yaml` to `user-interfaces: [tui]`
    And  the user runs `givn status --change locked-change`
    Then  the command exits 0
    And  stdout contains "User interfaces: web"

  @givn.added @wip
  Scenario: A declaration edit applies to the next change
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    And  a change "earlier-change" started from that declaration
    When  the user edits `givn/config.yaml` to `user-interfaces: [tui]`
    And  the user starts a change "later-change"
    And  the user runs `givn status --change later-change`
    Then  the command exits 0
    And  stdout contains "User interfaces: tui"

  @givn.added @wip
  Scenario Outline: An invalid declaration is refused without rewriting configuration
    Given  a givn project whose `givn/config.yaml` declaration is "<declaration>" and whose bytes are recorded
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr names "<named>"
    And  the `givn/config.yaml` bytes equal the recorded bytes

    Examples:
      | declaration              | named           |
      | user-interfaces: []      | user-interfaces |
      | user-interfaces: web app | web app         |
      | user-interfaces: [web, none] | none        |
      | user-interfaces: [web, web] | web          |
      | user-interfaces:         | user-interfaces |
      | interfaces: [web]        | interfaces      |

  @givn.added @wip
  Scenario: A project without a declaration reports the legacy path with an advisory
    Given  a givn project without a `user-interfaces` key in `givn/config.yaml`
    When  the user runs `givn status`
    Then  the command exits 0
    And  stdout contains "User interfaces: legacy"
    And  stderr contains "no user interface declaration"

  @givn.added @wip
  Scenario: The legacy advisory from lint does not change the exit code
    Given  a givn project without a `user-interfaces` key and a clean feature
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains "legacy visual path"

  @givn.added @wip
  Scenario: The none declaration keeps the project exempt
    Given  a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    And  a change "exempt-change" whose design omits the Visual Design Contract
    When  the user runs `givn check design --change exempt-change`
    Then  the command exits 0

  @givn.added @wip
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
