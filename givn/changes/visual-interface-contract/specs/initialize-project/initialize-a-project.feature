@givn.delta @initialize-a-project
Feature: initialize-a-project

  @givn.added
  Scenario: Init records the declared user interfaces with the user-interfaces flag
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode --user-interfaces web`
    Then  the command exits 0
    And  givn config declares the user interfaces `web`
    And  stdout contains "docs/design/tokens.json"
    And  stdout contains "docs/design/design-system.md"
    And  stdout contains "docs/design/screens/"

  @givn.added
  Scenario: Interactive init asks for user interfaces and records the answer
    Given  a project root without a givn/ directory
    When  the user runs `givn init` and answers the agent prompt with "opencode" and the interface prompt with "web, cli"
    Then  the command exits 0
    And  givn config declares the user interfaces `cli, web`

  @givn.added
  Scenario: Init leaves the declaration unset when no interface is chosen
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode`
    Then  the command exits 0
    And  the file "givn/config.yaml" has no `user-interfaces` key
    When  the user runs `givn status`
    Then  stdout contains "User interfaces: legacy"
    And  stderr contains "no user interface declaration"

  @givn.added
  Scenario: Interactive init leaves the declaration unset on a blank interface answer
    Given  a project root without a givn/ directory
    When  the user runs `givn init` and answers the agent prompt with "opencode" and the interface prompt with ""
    Then  the command exits 0
    And  the file "givn/config.yaml" has no `user-interfaces` key

  @givn.added
  Scenario: Init declares none and keeps the project exempt
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode --user-interfaces none`
    Then  the command exits 0
    And  givn config declares the user interfaces `none`
    And  stdout does not contain "docs/design/tokens.json"

  @givn.added
  Scenario: Init refuses an invalid user interface declaration without writing configuration
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode --user-interfaces "web app"`
    Then  the command exits non-zero
    And  stderr names "web app"
    And  no file "givn/config.yaml" exists

  @givn.added
  Scenario: Init refuses an empty user interface declaration by name
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode --user-interfaces ""`
    Then  the command exits non-zero
    And  stderr contains "user-interfaces"
    And  no file "givn/config.yaml" exists

  @givn.added
  Scenario: Init does not scaffold tokens or screen descriptions
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode --user-interfaces web`
    Then  the command exits 0
    And  no file "docs/design/tokens.json" exists
    And  no directory "docs/design/screens" exists
