@givn.delta @visual-reference-step
Feature: Visual reference step

  @givn.modified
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

  @givn.removed
  Scenario: A TUI visual reference step names the canonical SVG path
    Given  a Givn project

  @givn.added
  Scenario: A TUI visual reference step names the canonical PNG path
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: tui` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default terminal sizes
    When  the user runs `givn check design --change tui-change`
    Then  the command exits 0

  @givn.added
  Scenario: A TUI visual reference step naming an SVG path is refused
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose delta spec contains an @e2e scenario with `Then record visual reference "docs/design/screens/reader/120x40--default.svg"`
    When  the user runs `givn lint --change tui-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/120x40--default.svg"
    And  stderr contains ".png"

  @givn.modified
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
