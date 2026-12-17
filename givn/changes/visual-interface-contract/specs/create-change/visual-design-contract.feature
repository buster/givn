@givn.delta @visual-design-contract
Feature: Visual Design Contract

  @givn.added @wip
  Scenario: Design guidance describes the declared-interface visual contract
    Given  a givn project
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "Visual change: none"
    And  stdout contains "Visual change reason:"
    And  stdout contains "Removed references:"
    And  stdout contains "Screens:"
    And  stdout contains "declared"

  @givn.added @wip
  Scenario: A declared web change omitting the Visual Design Contract is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design omits the Visual Design Contract
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Visual Design Contract"

  @givn.added @wip
  Scenario: A declared web change declaring Interface none is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: none`
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Interface: none"

  @givn.added @wip
  Scenario: A declared tui change naming a mismatched interface is refused
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: web`
    When  the user runs `givn check design --change tui-change`
    Then  the command exits non-zero
    And  stderr contains "Interface"
    And  stderr contains "tui"

  @givn.added @wip
  Scenario: A declared visual change without a Screens line is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "web-change" whose design declares `Interface: web` without a Screens line
    When  the user runs `givn check design --change web-change`
    Then  the command exits non-zero
    And  stderr contains "Screens"

  @givn.added @wip
  Scenario: A backend-only declared change records Visual change none with a reason
    Given  a declared web project with a complete valid visual contract
    And  a change "backend-change" whose design records `Visual change: none` with reason "no rendered screen changes"
    When  the user runs `givn check design --change backend-change`
    Then  the command exits 0

  @givn.added @wip
  Scenario: Visual change none without a reason is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "backend-change" whose design records `Visual change: none` without a reason
    When  the user runs `givn check design --change backend-change`
    Then  the command exits non-zero
    And  stderr contains "Visual change reason"

  @givn.added @wip
  Scenario: A fresh declared web project refuses Visual change none while the structure is empty
    Given  a declared web project with no durable visual contract artifacts
    And  a change "first-change" whose design records `Visual change: none` with reason "backend only"
    When  the user runs `givn check design --change first-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/tokens.json"
    And  stderr contains "docs/design/design-system.md"
    And  stderr contains "docs/design/screens/"
    And  stderr contains "visual reference step"

  @givn.added @wip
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

  @givn.added @wip
  Scenario: A fresh declared web change establishes the visual contract structure
    Given  a declared web project with no durable visual contract artifacts
    And  a change "first-change" whose design declares `Interface: web` and `Screens: plan-form (default)`
    And  the change adds `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/plan-form.md`
    And  the change's delta spec contains a visual reference step for `plan-form` state `default` at both default web sizes
    When  the user runs `givn check design --change first-change`
    Then  the command exits 0

  @givn.added @wip
  Scenario: An ISE rebuild never records Visual change none
    Given  a declared web project with a complete valid visual contract
    And  a change "rebuild-change" whose design records a rebuild and `Visual change: none` with reason "rebuild"
    When  the user runs `givn check design --change rebuild-change`
    Then  the command exits non-zero
    And  stderr contains "Visual change"

  @givn.added @wip
  Scenario: A legacy project without a declaration keeps the existing contract behavior
    Given  a givn project without a `user-interfaces` key
    And  a change "legacy-change" whose design declares `Interface: none`
    When  the user runs `givn check design --change legacy-change`
    Then  the command exits 0
