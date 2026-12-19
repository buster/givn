@givn.delta @visual-design-contract
Feature: Visual Design Contract

  @givn.removed
  Scenario: A legacy project without a declaration keeps the existing contract behavior
    Given  a givn project without a `user-interfaces` key

  @givn.removed
  Scenario: Undeclared project design guidance shows only the legacy visual contract form
    Given  a givn project without a `user-interfaces` key

  @givn.removed
  Scenario: Undeclared project step and review guidance keeps the legacy layout
    Given  a givn project without a `user-interfaces` key

  @givn.removed
  Scenario: Undeclared project specs guidance keeps the legacy evidence layout
    Given  a givn project without a `user-interfaces` key

  @givn.removed
  Scenario: An undeclared legacy change reports a migration advisory for declared-only markers
    Given  a givn project without a `user-interfaces` key

  @givn.removed
  Scenario: Legacy lint reports the migration advisory without changing the exit code
    Given  a givn project without a `user-interfaces` key

  @givn.removed
  Scenario: Project lint reports the migration advisory for an active legacy change
    Given  a givn project without a `user-interfaces` key

  @givn.removed
  Scenario: Project lint ignores a change with a frozen declaration after the project key is removed
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`

  @givn.removed
  Scenario: The ejected design template keeps only the legacy visual contract form
    Given  a project root with givn/ initialised

  @givn.removed
  Scenario: The ejected review template keeps only the legacy evidence layout
    Given  a project root with givn/ initialised

  @givn.modified @visual-design-contract
  Scenario: The design template carries the state, breakpoint, and accessibility lines
    Given  a project root with givn/ initialised
    When  the user runs `givn eject design:template`
    Then  the command succeeds
    And  the ejected design template contains "Screens:"
    And  the ejected design template contains "Breakpoints"
    And  the ejected design template contains "Accessibility"
    And  the ejected design template does not contain "States:"

  @givn.modified @visual-design-contract
  Scenario: Guidance uses the change's frozen declaration when the project declaration is removed
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    And  a change "locked-change" started from that declaration
    When  the user removes the `user-interfaces` key from `givn/config.yaml`
    And  the user runs `givn instructions design --change locked-change`
    Then  the command exits 0
    And  stdout contains "Screens:"
    And  stdout does not contain "Viewports:"
    And  the user runs `givn instructions design --change later-change`
    Then  stdout contains "Screens:"
    And  stdout contains "user-interfaces"
    And  stdout does not contain "Viewports:"

  @givn.added
  Scenario: An undeclared project is refused by the design check
    Given  a givn project without a `user-interfaces` key
    And  a change "legacy-change" whose design declares `Interface: none`
    When  the user runs `givn check design --change legacy-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"

  @givn.added
  Scenario: Undeclared project design guidance serves the declared form and names the missing declaration
    Given  a givn project without a `user-interfaces` key
    When  the user runs `givn instructions design --change legacy-ui-review`
    Then  stdout contains "Interface: web | tui | cli | none"
    And  stdout contains "Screens:"
    And  stdout contains "record visual reference"
    And  stdout contains "user-interfaces"
    And  stdout contains "legacy visual path is rejected in Givn 1.1.0"
    And  stdout does not contain "Interface: web | terminal | none"
    And  stdout does not contain "Viewports:"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"

  @givn.added
  Scenario: Undeclared project step and review guidance serves the declared layout and names the missing declaration
    Given  a givn project without a `user-interfaces` key
    When  the user runs `givn instructions steps --change legacy-ui-review`
    Then  stdout contains "record visual reference"
    And  stdout contains "evidence/visual/screens/"
    And  stdout contains "legacy visual path is rejected in Givn 1.1.0"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"
    And  the user runs `givn instructions review --change legacy-ui-review`
    Then  stdout contains "evidence/visual/screens/"
    And  stdout contains "visual-diff.md"
    And  stdout contains "legacy visual path is rejected in Givn 1.1.0"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"

  @givn.added
  Scenario: Undeclared project specs guidance serves the declared evidence layout and names the missing declaration
    Given  a givn project without a `user-interfaces` key
    When  the user runs `givn instructions specs --change legacy-ui-review`
    Then  stdout contains "evidence/visual/screens/"
    And  stdout contains "record visual reference"
    And  stdout contains "legacy visual path is rejected in Givn 1.1.0"
    And  stdout does not contain "evidence/visual/<scenario-slug>"

  @givn.added
  Scenario: Project lint refuses an undeclared project even when a change carries a frozen declaration
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    And  a change "locked-change" started from that declaration
    When  the user removes the `user-interfaces` key from `givn/config.yaml`
    And  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"

  @givn.added
  Scenario: The ejected design template always carries the declared visual contract form
    Given  a project root with givn/ initialised
    When  the user runs `givn eject design:template`
    Then  the command exits 0
    And  the ejected design template contains "Interface: web | tui | cli | none"
    And  the ejected design template contains "Screens:"
    And  the ejected design template does not contain "Viewports:"
    And  the ejected design template does not contain "evidence/visual/<scenario-slug>/"

  @givn.added
  Scenario: The ejected review template always carries the declared evidence layout
    Given  a project root with givn/ initialised
    When  the user runs `givn eject review:template`
    Then  the command exits 0
    And  the ejected review template contains "evidence/visual/screens/"
    And  the ejected review template contains "visual-diff.md"
    And  the ejected review template does not contain "evidence/visual/<scenario-slug>/"
