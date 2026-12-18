@visual-reference-step
Feature: Visual reference step

  @e2e @visual-reference-step
  Scenario: Consumer records a visual reference step and validates its canonical path
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    When  the user runs `givn check design --change ref-change`
    Then  the command exits 0

  @visual-reference-step
  Scenario Outline: A visual reference step with a malformed path is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose delta spec contains an @e2e scenario with `Then record visual reference "<path>"`
    When  the user runs `givn lint --change ref-change`
    Then  the command exits non-zero
    And  stderr contains "<path>"
    And  stderr contains "docs/design/screens/"
    Examples:
      | path |
      | docs/design/reader-toc.png |
      | docs/design/screens/reader/1920x1080--default |
      | docs/design/screens/reader/1920x1080--default.gif |
      | docs/design/screens/reader/1920x1080--default.svg |
      | docs/design/screens/reader/1920x1080-default.png |
      | docs/design/screens/reader/wide--default.png |
      | docs/design/screens/reader/1920x1080--Default.png |
      | docs/design/screens/Bad/1920x1080--default.png |
      | docs/design/screens/reader/sub/1920x1080--default.png |
      | docs/design/screens/reader |
      | docs/design/screens/ |

  @visual-reference-step
  Scenario: Two scenarios recording the same canonical path are refused
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose two @e2e scenarios record `docs/design/screens/reader/1920x1080--toc-open.png`
    When  the user runs `givn lint --change ref-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--toc-open.png"

  @visual-reference-step
  Scenario: A visual reference step outside an @e2e scenario is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose regular scenario contains `Then record visual reference "docs/design/screens/reader/1920x1080--default.png"`
    When  the user runs `givn lint --change ref-change`
    Then  the command exits non-zero
    And  stderr contains "@e2e"

  @visual-reference-step
  Scenario: An affected screen state without a visual reference step is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains no visual reference step for `reader` state `toc-open`
    When  the user runs `givn check design --change ref-change`
    Then  the command exits non-zero
    And  stderr contains "reader"
    And  stderr contains "toc-open"

  @visual-reference-step
  Scenario: An affected screen without a screen description is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose design declares `Interface: web` and `Screens: vault (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `vault` state `default` at both default web sizes
    When  the user runs `givn check design --change ref-change`
    Then  the command exits non-zero
    And  stderr contains "no screen description"

  @visual-reference-step
  Scenario: Visual change none requires a visual reference step in the durable structure
    Given  a declared web project with no durable visual contract artifacts
    And  a change "first-change" whose design records `Visual change: none` with reason "backend only"
    And  the change adds `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/plan-form.md`
    When  the user runs `givn check design --change first-change`
    Then  the command exits non-zero
    And  stderr contains "visual reference step"

  @visual-reference-step
  Scenario: A visual reference step naming a screen state absent from the design is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "ref-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains a visual reference step for `reader` state `toc-open` at both default web sizes
    When  the user runs `givn check design --change ref-change`
    Then  the command exits non-zero
    And  stderr contains "reader"
    And  stderr contains "toc-open"

  @visual-reference-step
  Scenario: A fresh declared UI change without a visual reference step is refused
    Given  a declared web project with no durable visual contract artifacts
    And  a change "first-change" whose design declares `Interface: web` and `Screens: plan-form (default)`
    And  the change adds `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/plan-form.md`
    When  the user runs `givn check design --change first-change`
    Then  the command exits non-zero
    And  stderr contains "visual reference step"

  @visual-reference-step
  Scenario: Design and step guidance names the canonical path and evidence location
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "record visual reference"
    And  stdout contains "docs/design/screens/"
    And  stdout contains "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "evidence/visual/screens/"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout does not contain "<ext>"
    And  stdout does not contain ".svg"
    And  the user runs `givn instructions steps --change visual-ui-review`
    Then  stdout contains "record visual reference"
    And  stdout contains "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "evidence/visual/screens/"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout does not contain "<screen-capture-size>--<state>.<ext>"
    And  stdout does not contain ".svg"

  @visual-reference-step
  Scenario: A TUI visual reference step names the canonical PNG path
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: tui` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default terminal sizes
    When  the user runs `givn check design --change tui-change`
    Then  the command exits 0

  @visual-reference-step
  Scenario: A TUI visual reference step naming an SVG path is refused
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose delta spec contains an @e2e scenario with `Then record visual reference "docs/design/screens/reader/120x40--default.svg"`
    When  the user runs `givn lint --change tui-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/120x40--default.svg"
    And  stderr contains ".png"
