@givn.delta @visual-design-contract
Feature: Visual Design Contract

  @givn.added
  Scenario: Design guidance describes the declared-interface visual contract
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "Visual change: none"
    And  stdout contains "Visual change reason:"
    And  stdout contains "Removed references:"
    And  stdout contains "Screens:"
    And  stdout contains "declared"

  @givn.added
  Scenario: A declared web change omitting the Visual Design Contract is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design omits the Visual Design Contract
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Visual Design Contract"

  @givn.added
  Scenario: A declared web change declaring Interface none is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: none`
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Interface: none"

  @givn.added
  Scenario: A declared tui change naming a mismatched interface is refused
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: web`
    When  the user runs `givn check design --change tui-change`
    Then  the command exits non-zero
    And  stderr contains "Interface"
    And  stderr contains "tui"

  @givn.added
  Scenario: A declared visual change without a Screens line is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: web` without a Screens line
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Screens"

  @givn.added
  Scenario: A declared web change without an Interface line is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares a Visual Design Contract without an Interface line
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Interface"

  @givn.added
  Scenario: A declared web change with an unknown Interface value is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: desktop`
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "not accepted"

  @givn.added
  Scenario Outline: A malformed Screens line is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: web` with the malformed Screens line "<screens>"
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "malformed Screens entry"

    Examples:
      | screens                             |
      | reader                              |
      | reader (default                     |
      | Bad (default)                       |
      | reader (Default)                    |
      | reader (default), vault (default    |

  @givn.added
  Scenario: A trailing comma in a Screens line is accepted
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: web` and `Screens: reader (default),`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    When  the user runs `givn check design --change web-change`
    Then  the command exits 0

  @givn.added
  Scenario: A backend-only declared change records Visual change none with a reason
    Given  a declared web project with a complete valid visual contract
    And  a change "backend-change" whose design records `Visual change: none` with reason "no rendered screen changes"
    When  the user runs `givn check design --change backend-change`
    Then  the command exits 0

  @givn.added
  Scenario: Visual change none without a reason is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "backend-change" whose design records `Visual change: none` without a reason
    When  the user runs `givn check design --change backend-change`
    Then  the command exits non-zero
    And  stderr contains "Visual change reason"

  @givn.added
  Scenario: A fresh declared web project refuses Visual change none while the structure is empty
    Given  a declared web project with no durable visual contract artifacts
    And  a change "first-change" whose design records `Visual change: none` with reason "backend only"
    When  the user runs `givn check design --change first-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/tokens.json"
    And  stderr contains "docs/design/design-system.md"
    And  stderr contains "docs/design/screens/"
    And  stderr contains "visual reference step"

  @givn.added
  Scenario: A project changing from none to web must establish the visual structure on its first UI change
    Given  a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    When  the user edits `givn/config.yaml` to `user-interfaces: [web]`
    And  the user starts a change "first-ui-change" whose design records `Visual change: none` with reason "backend only"
    And  the user runs `givn check design --change first-ui-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/tokens.json"
    And  stderr contains "docs/design/design-system.md"
    And  stderr contains "docs/design/screens/"
    And  stderr contains "visual reference step"

  @givn.added
  Scenario: A fresh declared web change establishes the visual contract structure
    Given  a declared web project with no durable visual contract artifacts
    And  a change "first-change" whose design declares `Interface: web` and `Screens: plan-form (default)`
    And  the change adds `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/plan-form.md`
    And  the change's delta spec contains a visual reference step for `plan-form` state `default` at both default web sizes
    When  the user runs `givn check design --change first-change`
    Then  the command exits 0

  @givn.added
  Scenario: An ISE rebuild never records Visual change none
    Given  a declared web project with a complete valid visual contract
    And  a change "rebuild-change" whose design records a rebuild and `Visual change: none` with reason "rebuild"
    When  the user runs `givn check design --change rebuild-change`
    Then  the command exits non-zero
    And  stderr contains "Visual change"

  @givn.added
  Scenario: A legacy project without a declaration keeps the existing contract behavior
    Given  a givn project without a `user-interfaces` key
    And  a change "legacy-change" whose design declares `Interface: none`
    When  the user runs `givn check design --change legacy-change`
    Then  the command exits 0

  @givn.added
  Scenario: Declared project design guidance shows only the declared visual contract form
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "Interface: web | tui | cli | none"
    And  stdout contains "Screens: reader (default, toc-open), vault (default)"
    And  stdout contains "Removed references:"
    And  stdout contains "Visual change: none"
    And  stdout contains "Visual change reason:"
    And  stdout contains "evidence/visual/screens/"
    And  stdout does not contain "Interface: web | terminal | none"
    And  stdout does not contain "Viewports:"
    And  stdout does not contain "States:"
    And  stdout does not contain "Design system:"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"

  @givn.added
  Scenario: Undeclared project design guidance shows only the legacy visual contract form
    Given  a givn project without a `user-interfaces` key
    When  the user runs `givn instructions design --change legacy-ui-review`
    Then  stdout contains "Interface: web | terminal | none"
    And  stdout contains "Viewports: mobile (360x780), desktop (1920x1080)"
    And  stdout contains "States: empty, loading, error"
    And  stdout contains "Design system: docs/design/design-system.md"
    And  stdout contains "evidence/visual/<scenario-slug>/<viewport>.png"
    And  stdout does not contain "Interface: web | tui | cli | none"
    And  stdout does not contain "Screens:"
    And  stdout does not contain "Removed references:"
    And  stdout does not contain "Visual change: none"
    And  stdout does not contain "evidence/visual/screens/"
    And  stdout does not contain "record visual reference"

  @givn.added
  Scenario: Declared project step and review guidance shows only the declared layout
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions steps --change visual-ui-review`
    Then  stdout contains "record visual reference"
    And  stdout contains "evidence/visual/screens/"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"
    And  stdout does not contain "Viewports:"
    And  stdout does not contain "transcript.txt"
    And  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "evidence/visual/screens/"
    And  stdout contains "visual-diff.md"
    And  stdout contains "no Visual approval receipt"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"
    And  stdout does not contain "contract viewport"

  @givn.added
  Scenario: Undeclared project step and review guidance keeps the legacy layout
    Given  a givn project without a `user-interfaces` key
    When  the user runs `givn instructions steps --change legacy-ui-review`
    Then  stdout contains "evidence/visual/<scenario-slug>/<viewport>.png"
    And  stdout contains "transcript.txt"
    And  stdout contains "final-state"
    And  stdout does not contain "evidence/visual/screens/"
    And  stdout does not contain "record visual reference"
    And  the user runs `givn instructions review --change legacy-ui-review`
    Then  stdout contains "contract viewport"
    And  stdout contains "transcript"
    And  stdout does not contain "evidence/visual/screens/"
    And  stdout does not contain "visual-diff.md"
    And  stdout does not contain "Rebuild finding"

  @givn.added
  Scenario: Declared project specs guidance shows only the declared evidence layout
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions specs --change visual-ui-review`
    Then  stdout contains "evidence/visual/screens/"
    And  stdout contains "record visual reference"
    And  stdout does not contain "evidence/visual/<scenario-slug>"
    And  stdout does not contain "<viewport>--<state>.png"

  @givn.added
  Scenario: Undeclared project specs guidance keeps the legacy evidence layout
    Given  a givn project without a `user-interfaces` key
    When  the user runs `givn instructions specs --change legacy-ui-review`
    Then  stdout contains "evidence/visual/<scenario-slug>/"
    And  stdout contains "<viewport>--<state>.png"
    And  stdout does not contain "evidence/visual/screens/"
    And  stdout does not contain "record visual reference"

  @givn.added
  Scenario: Guidance uses the change's frozen declaration when the project declaration is removed
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    And  a change "locked-change" started from that declaration
    When  the user removes the `user-interfaces` key from `givn/config.yaml`
    And  the user runs `givn instructions design --change locked-change`
    Then  the command exits 0
    And  stdout contains "Screens:"
    And  stdout does not contain "Viewports:"
    And  the user runs `givn instructions design --change later-change`
    Then  stdout contains "Viewports:"
    And  stdout does not contain "Screens:"

  @givn.added
  Scenario Outline: A declared project refuses a legacy Visual Design Contract field
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: web` with the legacy `<field>:` field
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "<field>:"
    And  stderr contains "<correct>"

    Examples:
      | field         | correct                       |
      | Viewports     | Screens:                      |
      | States        | Screens:                      |
      | Design system | docs/design/design-system.md  |

  @givn.added
  Scenario: Change-scoped lint refuses a legacy field in a declared project
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: web` with the legacy `Viewports:` field
    When  the user runs `givn lint --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Viewports:"
    And  stderr contains "Screens:"

  @givn.added
  Scenario: A declared project refuses the legacy Interface terminal form
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: terminal` and `Screens: reader (default)`
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Interface: terminal"
    And  stderr contains "tui"

  @givn.added
  Scenario Outline: An undeclared legacy change reports a migration advisory for declared-only markers
    Given  a givn project without a `user-interfaces` key
    And  a change "legacy-change" whose design contains the declared-only marker "<marker>"
    When  the user runs `givn check design --change legacy-change`
    Then  the command exits 0
    And  stderr contains "givn 1.1.0"
    And  stderr contains "migrate"
    And  stderr contains "<named>"

    Examples:
      | marker                                                                      | named               |
      | - Screens: reader (default)                                                 | Screens:            |
      | - Removed references: docs/design/screens/reader/1920x1080--toc-open.png    | Removed references: |
      | - Visual change: none                                                       | Visual change:      |
      | - Interface: tui                                                            | Interface: tui      |

  @givn.added
  Scenario: Legacy lint reports the migration advisory without changing the exit code
    Given  a givn project without a `user-interfaces` key
    And  a change "legacy-change" whose design contains the declared-only marker "- Screens: reader (default)"
    When  the user runs `givn lint --change legacy-change`
    Then  the command exits 0
    And  stderr contains "givn 1.1.0"
    And  stderr contains "Screens:"

  @givn.added
  Scenario: Project lint reports the migration advisory for an active legacy change
    Given  a givn project without a `user-interfaces` key
    And  a change "legacy-change" whose design contains the declared-only marker "- Screens: reader (default)"
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains "givn 1.1.0"
    And  stderr contains "Screens:"

  @givn.added
  Scenario: Project lint ignores a change with a frozen declaration after the project key is removed
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    And  a change "locked-change" started from that declaration
    When  the user removes the `user-interfaces` key from `givn/config.yaml`
    And  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains "legacy visual path"
    And  stderr does not contain "givn 1.1.0"

  @givn.added
  Scenario: The ejected design template shows only the declared visual contract form
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn eject design:template`
    Then  the command exits 0
    And  the ejected design template contains "Interface: web | tui | cli | none"
    And  the ejected design template contains "Screens:"
    And  the ejected design template contains "Removed references:"
    And  the ejected design template does not contain "Interface: web | terminal | none"
    And  the ejected design template does not contain "Viewports:"
    And  the ejected design template does not contain "States:"
    And  the ejected design template does not contain "Design system:"

  @givn.added
  Scenario: The ejected design template keeps only the legacy visual contract form
    Given  a project root with givn/ initialised
    When  the user runs `givn eject design:template`
    Then  the command exits 0
    And  the ejected design template contains "Interface: web | terminal | none"
    And  the ejected design template contains "Viewports:"
    And  the ejected design template contains "States:"
    And  the ejected design template contains "Design system:"
    And  the ejected design template does not contain "Interface: web | tui | cli | none"
    And  the ejected design template does not contain "Screens:"
    And  the ejected design template does not contain "Removed references:"

  @givn.added
  Scenario: The ejected review template shows only the declared evidence layout
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn eject review:template`
    Then  the command exits 0
    And  the ejected review template contains "evidence/visual/screens/"
    And  the ejected review template contains "visual-diff.md"
    And  the ejected review template does not contain "evidence/visual/<scenario-slug>/"

  @givn.added
  Scenario: The ejected review template keeps only the legacy evidence layout
    Given  a project root with givn/ initialised
    When  the user runs `givn eject review:template`
    Then  the command exits 0
    And  the ejected review template contains "evidence/visual/<scenario-slug>/"
    And  the ejected review template does not contain "evidence/visual/screens/"
    And  the ejected review template does not contain "visual-diff.md"
