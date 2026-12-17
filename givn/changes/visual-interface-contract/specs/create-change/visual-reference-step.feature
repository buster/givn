@givn.delta @visual-reference-step
Feature: Visual reference step

  @givn.added @e2e @wip
  Scenario: Consumer records a visual reference step and validates its canonical path
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    When  the user runs `givn check design --change ref-change`
    Then  the command exits 0

  @givn.added @wip
  Scenario: A visual reference step with a malformed path is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose delta spec contains an @e2e scenario with `Then record visual reference "docs/design/reader-toc.png"`
    When  the user runs `givn lint --change ref-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/reader-toc.png"
    And  stderr contains "docs/design/screens/<screen>/<screen-capture-size>--<state>"

  @givn.added @wip
  Scenario: Two scenarios recording the same canonical path are refused
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose two @e2e scenarios record `docs/design/screens/reader/1920x1080--toc-open.png`
    When  the user runs `givn lint --change ref-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--toc-open.png"

  @givn.added @wip
  Scenario: A visual reference step outside an @e2e scenario is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose regular scenario contains `Then record visual reference "docs/design/screens/reader/1920x1080--default.png"`
    When  the user runs `givn lint --change ref-change`
    Then  the command exits non-zero
    And  stderr contains "@e2e"

  @givn.added @wip
  Scenario: An affected screen state without a visual reference step is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains no visual reference step for `reader` state `toc-open`
    When  the user runs `givn check design --change ref-change`
    Then  the command exits non-zero
    And  stderr contains "reader"
    And  stderr contains "toc-open"

  @givn.added @wip
  Scenario: A visual reference step naming a screen state absent from the design is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains a visual reference step for `reader` state `toc-open` at both default web sizes
    When  the user runs `givn check design --change ref-change`
    Then  the command exits non-zero
    And  stderr contains "reader"
    And  stderr contains "toc-open"

  @givn.added @wip
  Scenario: A fresh declared UI change without a visual reference step is refused
    Given  a declared web project with no durable visual contract artifacts
    And  a change "first-change" whose design declares `Interface: web` and `Screens: plan-form (default)`
    And  the change adds `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/plan-form.md`
    When  the user runs `givn check design --change first-change`
    Then  the command exits non-zero
    And  stderr contains "visual reference step"

  @givn.added @wip
  Scenario: Design and step guidance names the canonical path and evidence location
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "record visual reference"
    And  stdout contains "docs/design/screens/"
    And  stdout contains "evidence/visual/screens/"
    And  the user runs `givn instructions steps --change visual-ui-review`
    And  stdout contains "record visual reference"
    And  stdout contains "evidence/visual/screens/"
