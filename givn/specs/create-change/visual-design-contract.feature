Feature: Visual Design Contract

  @e2e @visual-design-contract
  Scenario: Author requests the visual design contract guidance
    Given  a givn project
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "Visual Design Contract"
    And  stdout contains "style-level"
    And  stdout contains "not pixel"
    And  stdout contains "docs/design/"
    And  stdout contains "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "design tokens"
    And  stdout contains "component states"
    And  stdout contains "rendered reference"
    And  stdout does not contain "<ext>"
    And  stdout does not contain ".svg"

  Scenario: Design guidance names the default viewports
    Given  a givn project
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "Samsung S24"
    And  stdout contains "360x780"
    And  stdout contains "Full HD"
    And  stdout contains "1920x1080"

  Scenario: Design guidance keeps improvements inside the style
    Given  a givn project
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "improvement"
    And  stdout contains "updates the contract"

  @e2e
  Scenario: Synchronized guidance defines the contract approval and capture mechanics
    Given  a givn project with all agent skill targets enabled
    When  the user runs `givn skills sync`
    Then  the generated givn-design-review guidance directs the reviewer to the design-review instruction
    And  the served design-review instruction contains "Visual Design Contract"
    And  the served design-review instruction contains "propose"
    And  the served design-review instruction contains "user approves"
    And  the served design-review instruction contains "rendered options"
    And  the generated givn-steps guidance directs the step writer to the steps instruction
    And  the served steps instruction contains "evidence/visual"
    And  the served steps instruction contains "final-state"
    And  the served steps instruction contains "animations are frozen"
    And  the served steps instruction contains "reports/"

  Scenario: Design-review guidance requires an approved contract
    Given  a givn project
    When  the user runs `givn instructions design-review --change visual-ui-review`
    Then  stdout contains "Visual Design Contract"
    And  stdout contains "propose"
    And  stdout contains "user approves"
    And  stdout contains "rendered options"

  Scenario: The design template carries the visual contract section
    Given  a project root with givn/ initialised
    When  the user runs `givn eject design:template`
    Then  the command succeeds
    And  the ejected design template contains "Visual Design Contract"
    And  the ejected design template contains "Interface:"

  Scenario: Design guidance classifies a browser-rendered screen as a Web UI
    Given  a givn project
    When  the user runs `givn instructions design --change visual-design-contract`
    Then  stdout contains "renders HTML, CSS, or JavaScript in a browser"
    And  stdout contains "even when it needs only a page request"
    And  stdout contains "no controls"

  Scenario: Design guidance names the default browser driver
    Given  a givn project
    When  the user runs `givn instructions design --change visual-design-contract`
    Then  stdout contains "default browser driver"
    And  stdout contains "Playwright"
    And  stdout contains "does not pin"

  Scenario: Design guidance requires breakpoints and accessibility
    Given  a givn project
    When  the user runs `givn instructions design --change visual-design-contract`
    Then  stdout contains "Breakpoints"
    And  stdout contains "contrast"
    And  stdout contains "keyboard focus"
    And  stdout contains "how each is verified"

  Scenario: Design guidance requires a driver for every Web UI matrix row
    Given  a givn project
    When  the user runs `givn instructions design --change visual-design-contract`
    Then  stdout contains "is a Web UI row"
    And  stdout contains "needs a browser driver"

  Scenario: Design guidance names the user-visible persona boundary
    Given  a givn project
    When  the user runs `givn instructions design --change visual-design-contract`
    Then  stdout contains "user-visible"
    And  stdout contains "CLI text"
    And  stdout contains "reason"

  Scenario: Design-review guidance tests the opposite interface classification
    Given  a givn project
    When  the user runs `givn instructions design-review --change visual-design-contract`
    Then  stdout contains "opposite classification"
    And  stdout contains "rendered in a browser"
    And  stdout contains "must say why"

  Scenario: Design-review guidance records the persona review
    Given  a givn project
    When  the user runs `givn instructions design-review --change visual-design-contract`
    Then  stdout contains "per persona"
    And  stdout contains "relevance and evidence"
    And  stdout contains "Interface: none"
    And  stdout contains "exempt"

  Scenario: Design-review guidance requires an operator question before a deferral
    Given  a givn project
    When  the user runs `givn instructions design-review --change visual-design-contract`
    Then  stdout contains "operator question"
    And  stdout contains "mandatory check"
    And  stdout contains "do not sign off"

  Scenario: Proposal guidance scopes confirmed personas to visual contracts
    Given  a givn project
    When  the user runs `givn instructions proposal --change visual-design-contract`
    Then  stdout contains "user or CLI text output"
    And  stdout contains "Interface: none"
    And  stdout contains "at least one confirmed Persona"

  @visual-design-contract
  Scenario: The design template carries the state, breakpoint, and accessibility lines
    Given  a project root with givn/ initialised
    When  the user runs `givn eject design:template`
    Then  the command succeeds
    And  the ejected design template contains "Screens:"
    And  the ejected design template contains "Breakpoints"
    And  the ejected design template contains "Accessibility"
    And  the ejected design template does not contain "States:"

  Scenario: The proposal template carries the persona confirmation line
    Given  a project root with givn/ initialised
    When  the user runs `givn eject proposal:template`
    Then  the command succeeds
    And  the ejected proposal template contains "Confirmed Personas"
    And  the ejected proposal template contains "operator confirmation"

  Scenario: The review template carries the persona review and deferral markers
    Given  a project root with givn/ initialised
    When  the user runs `givn eject review:template`
    Then  the command succeeds
    And  the ejected review template contains "PERSONAS:"
    And  the ejected review template contains "DEFERRAL:"
    And  the ejected review template contains "OPERATOR-DECISION:"

  Scenario: The design-review template carries the persona review table
    Given  a project root with givn/ initialised
    When  the user runs `givn eject design-review:template`
    Then  the command succeeds
    And  the ejected design-review template contains "persona"
    And  the ejected design-review template contains "Relevance"
    And  the ejected design-review template contains "Evidence"

  Scenario: Synchronized authoring guidance carries the classification, driver, and persona rules
    Given  a givn project with all agent skill targets enabled and an active change
    When  the user runs `givn skills sync`
    Then  the served design instruction contains "renders HTML, CSS, or JavaScript in a browser"
    And  the served design instruction contains "default browser driver"
    And  the served design-review instruction contains "opposite classification"
    And  the served proposal instruction contains "at least one confirmed Persona"

  @visual-design-contract
  Scenario: Design guidance describes the declared-interface visual contract
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "Visual change: none"
    And  stdout contains "Visual change reason:"
    And  stdout contains "Removed references:"
    And  stdout contains "Screens:"
    And  stdout contains "declared"

  @visual-design-contract
  Scenario: A declared web change omitting the Visual Design Contract is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design omits the Visual Design Contract
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Visual Design Contract"

  @visual-design-contract
  Scenario: A declared web change declaring Interface none is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: none`
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Interface: none"

  @visual-design-contract
  Scenario: A declared tui change naming a mismatched interface is refused
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: web`
    When  the user runs `givn check design --change tui-change`
    Then  the command exits non-zero
    And  stderr contains "Interface"
    And  stderr contains "tui"

  @visual-design-contract
  Scenario: A declared visual change without a Screens line is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: web` without a Screens line
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Screens"

  @visual-design-contract
  Scenario: A declared web change without an Interface line is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares a Visual Design Contract without an Interface line
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Interface"

  @visual-design-contract
  Scenario: A declared web change with an unknown Interface value is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: desktop`
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "not accepted"

  @visual-design-contract
  Scenario Outline: A malformed Screens line is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: web` with the malformed Screens line "<screens>"
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "malformed Screens entry"
    Examples:
      | screens |
      | reader |
      | reader (default |
      | Bad (default) |
      | reader (Default) |
      | reader (default), vault (default |

  @visual-design-contract
  Scenario: A trailing comma in a Screens line is accepted
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: web` and `Screens: reader (default),`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    When  the user runs `givn check design --change web-change`
    Then  the command exits 0

  @visual-design-contract
  Scenario: A backend-only declared change records Visual change none with a reason
    Given  a declared web project with a complete valid visual contract
    And  a change "backend-change" whose design records `Visual change: none` with reason "no rendered screen changes"
    When  the user runs `givn check design --change backend-change`
    Then  the command exits 0

  @visual-design-contract
  Scenario: Visual change none without a reason is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "backend-change" whose design records `Visual change: none` without a reason
    When  the user runs `givn check design --change backend-change`
    Then  the command exits non-zero
    And  stderr contains "Visual change reason"

  @visual-design-contract
  Scenario: A fresh declared web project refuses Visual change none while the structure is empty
    Given  a declared web project with no durable visual contract artifacts
    And  a change "first-change" whose design records `Visual change: none` with reason "backend only"
    When  the user runs `givn check design --change first-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/tokens.json"
    And  stderr contains "docs/design/design-system.md"
    And  stderr contains "docs/design/screens/"
    And  stderr contains "visual reference step"

  @visual-design-contract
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

  @visual-design-contract
  Scenario: A fresh declared web change establishes the visual contract structure
    Given  a declared web project with no durable visual contract artifacts
    And  a change "first-change" whose design declares `Interface: web` and `Screens: plan-form (default)`
    And  the change adds `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/plan-form.md`
    And  the change's delta spec contains a visual reference step for `plan-form` state `default` at both default web sizes
    When  the user runs `givn check design --change first-change`
    Then  the command exits 0

  @visual-design-contract
  Scenario: An ISE rebuild never records Visual change none
    Given  a declared web project with a complete valid visual contract
    And  a change "rebuild-change" whose design records a rebuild and `Visual change: none` with reason "rebuild"
    When  the user runs `givn check design --change rebuild-change`
    Then  the command exits non-zero
    And  stderr contains "Visual change"

  @visual-design-contract
  Scenario: Declared project design guidance shows only the declared visual contract form
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "Interface: web | tui | cli | none"
    And  stdout contains "Screens: reader (default, toc-open), vault (default)"
    And  stdout contains "Removed references:"
    And  stdout contains "Visual change: none"
    And  stdout contains "Visual change reason:"
    And  stdout contains "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "evidence/visual/screens/"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout does not contain "<ext>"
    And  stdout does not contain ".svg"
    And  stdout does not contain "Interface: web | terminal | none"
    And  stdout does not contain "Viewports:"
    And  stdout does not contain "States:"
    And  stdout does not contain "Design system:"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"

  @visual-design-contract
  Scenario: Declared project step and review guidance shows only the declared layout
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions steps --change visual-ui-review`
    Then  stdout contains "record visual reference"
    And  stdout contains "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "evidence/visual/screens/"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout does not contain "<screen-capture-size>--<state>.<ext>"
    And  stdout does not contain ".svg"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"
    And  stdout does not contain "Viewports:"
    And  stdout does not contain "transcript.txt"
    And  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "evidence/visual/screens/"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout does not contain "<ext>"
    And  stdout does not contain ".svg"
    And  stdout contains "visual-diff.md"
    And  stdout contains "no Visual approval receipt"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"
    And  stdout does not contain "contract viewport"

  @visual-design-contract
  Scenario: Declared project specs guidance shows only the declared evidence layout
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions specs --change visual-ui-review`
    Then  stdout contains "evidence/visual/screens/"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "record visual reference"
    And  stdout does not contain "<ext>"
    And  stdout does not contain ".svg"
    And  stdout does not contain "evidence/visual/<scenario-slug>"
    And  stdout does not contain "<viewport>--<state>.png"

  @visual-design-contract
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

  @visual-design-contract
  Scenario Outline: A declared project refuses a legacy Visual Design Contract field
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: web` with the legacy `<field>:` field
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "<field>:"
    And  stderr contains "<correct>"
    Examples:
      | field | correct |
      | Viewports | Screens: |
      | States | Screens: |
      | Design system | docs/design/design-system.md |

  @visual-design-contract
  Scenario: Change-scoped lint refuses a legacy field in a declared project
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: web` with the legacy `Viewports:` field
    When  the user runs `givn lint --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Viewports:"
    And  stderr contains "Screens:"

  @visual-design-contract
  Scenario: A declared project refuses the legacy Interface terminal form
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: terminal` and `Screens: reader (default)`
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Interface: terminal"
    And  stderr contains "tui"

  @visual-design-contract
  Scenario: The ejected design template shows only the declared visual contract form
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn eject design:template`
    Then  the command exits 0
    And  the ejected design template contains "Interface: web | tui | cli | none"
    And  the ejected design template contains "Screens:"
    And  the ejected design template contains "Removed references:"
    And  the ejected design template contains "<screen-capture-size>--<state>.png"
    And  the ejected design template contains "cells"
    And  the ejected design template contains "pixels"
    And  the ejected design template contains "800x480"
    And  the ejected design template does not contain "<ext>"
    And  the ejected design template does not contain ".svg"
    And  the ejected design template does not contain "Interface: web | terminal | none"
    And  the ejected design template does not contain "Viewports:"
    And  the ejected design template does not contain "States:"
    And  the ejected design template does not contain "Design system:"

  @visual-design-contract
  Scenario: The ejected review template shows only the declared evidence layout
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn eject review:template`
    Then  the command exits 0
    And  the ejected review template contains "evidence/visual/screens/"
    And  the ejected review template contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  the ejected review template contains "visual-diff.md"
    And  the ejected review template does not contain "<ext>"
    And  the ejected review template does not contain ".svg"
    And  the ejected review template does not contain "evidence/visual/<scenario-slug>/"

  @visual-design-contract
  Scenario: An undeclared project is refused by the design check
    Given  a givn project without a `user-interfaces` key
    And  a change "legacy-change" whose design declares `Interface: none`
    When  the user runs `givn check design --change legacy-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"

  @visual-design-contract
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

  @visual-design-contract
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

  @visual-design-contract
  Scenario: Undeclared project specs guidance serves the declared evidence layout and names the missing declaration
    Given  a givn project without a `user-interfaces` key
    When  the user runs `givn instructions specs --change legacy-ui-review`
    Then  stdout contains "evidence/visual/screens/"
    And  stdout contains "record visual reference"
    And  stdout contains "legacy visual path is rejected in Givn 1.1.0"
    And  stdout does not contain "evidence/visual/<scenario-slug>"

  @visual-design-contract
  Scenario: Project lint refuses an undeclared project even when a change carries a frozen declaration
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    And  a change "locked-change" started from that declaration
    When  the user removes the `user-interfaces` key from `givn/config.yaml`
    And  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"

  @visual-design-contract
  Scenario: The ejected design template always carries the declared visual contract form
    Given  a project root with givn/ initialised
    When  the user runs `givn eject design:template`
    Then  the command exits 0
    And  the ejected design template contains "Interface: web | tui | cli | none"
    And  the ejected design template contains "Screens:"
    And  the ejected design template does not contain "Viewports:"
    And  the ejected design template does not contain "evidence/visual/<scenario-slug>/"

  @visual-design-contract
  Scenario: The ejected review template always carries the declared evidence layout
    Given  a project root with givn/ initialised
    When  the user runs `givn eject review:template`
    Then  the command exits 0
    And  the ejected review template contains "evidence/visual/screens/"
    And  the ejected review template contains "visual-diff.md"
    And  the ejected review template does not contain "evidence/visual/<scenario-slug>/"
