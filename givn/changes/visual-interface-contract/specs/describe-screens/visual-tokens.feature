@givn.delta @visual-tokens
Feature: Visual tokens

  @givn.added @e2e @wip
  Scenario: Consumer validates the design system token set
    Given  a declared web project with a complete valid visual contract
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @givn.added @wip
  Scenario: A declared web or tui project requires a token file
    Given  a declared web project without `docs/design/tokens.json`
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "docs/design/tokens.json"

  @givn.added @wip
  Scenario: A declared web or tui project requires a design system document
    Given  a declared web project without `docs/design/design-system.md`
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "docs/design/design-system.md"

  @givn.added @wip
  Scenario Outline: A malformed token value is refused with a named finding
    Given  a declared web project whose tokens file contains "<defect>" and whose tokens bytes are recorded
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "<named>"
    And  the tokens bytes equal the recorded bytes

    Examples:
      | defect                                   | named               |
      | invalid JSON                             | tokens.json         |
      | a colour value "not-a-color"             | color               |
      | a negative spacing value                 | spacing             |
      | motion without a reduced_motion value    | reduced_motion      |
      | a contrast pair below its threshold      | contrast            |
      | a screen capture size "wide"             | screen_capture_sizes |

  @givn.added @wip
  Scenario: A web token set must declare the default browser viewports
    Given  a declared web project whose tokens declare only the screen capture size "1024x768" for web
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "360x780"
    And  stderr contains "1920x1080"

  @givn.added @wip
  Scenario: A tui token set must declare the default terminal sizes
    Given  a declared tui project whose tokens declare only the screen capture size "80x24" for tui
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "120x40"

  @givn.added @wip
  Scenario: A declared none project requires no token file
    Given  a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @givn.added @wip
  Scenario: A declared cli project requires no token file
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @givn.added @wip
  Scenario: Design guidance names the three durable design artifacts
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "docs/design/tokens.json"
    And  stdout contains "docs/design/design-system.md"
    And  stdout contains "docs/design/screens/"
    And  stdout contains "no manifest"
    And  stdout contains "no handbook"
