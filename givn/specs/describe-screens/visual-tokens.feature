@visual-tokens
Feature: Visual tokens

  @e2e @visual-tokens
  Scenario: Consumer validates the design system token set
    Given  a declared web project with a complete valid visual contract
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @visual-tokens
  Scenario: A declared web or tui project requires a token file
    Given  a declared web project without `docs/design/tokens.json`
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "docs/design/tokens.json"

  @visual-tokens
  Scenario: A declared web or tui project requires a design system document
    Given  a declared web project without `docs/design/design-system.md`
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "docs/design/design-system.md"

  @visual-tokens
  Scenario Outline: A malformed token value is refused with a named finding
    Given  a declared web project whose tokens file contains "<defect>" and whose tokens bytes are recorded
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "<named>"
    And  the tokens bytes equal the recorded bytes
    Examples:
      | defect | named |
      | invalid JSON | tokens.json |
      | a top-level JSON array | must contain a JSON object |
      | a colour value "not-a-color" | color |
      | a five-digit colour value | must be a CSS hex color |
      | a non-hex colour value | must be a CSS hex color |
      | a colour object that is a string | token key 'color' must be an object |
      | no color key | 'color' is required |
      | a spacing value that is not an array | token key 'spacing' must be an array |
      | a negative spacing value | spacing |
      | a typography value that is not an array | token key 'typography' must be an array |
      | a zero typography value | values must be positive numbers |
      | motion without a reduced_motion value | reduced_motion' is required |
      | no motion key | reduced_motion' is required |
      | an empty reduced_motion value | must be a non-empty string |
      | a contrast value that is not an array | token key 'contrast' must be an array |
      | a contrast entry that is not an object | entries must be objects |
      | a contrast entry missing fields | require 'foreground' |
      | a non-positive contrast minimum | minimum must be positive |
      | an unknown contrast foreground role | unknown color role 'ghost' |
      | an unknown contrast background role | unknown color role 'ghost' |
      | a contrast pair below its threshold | contrast |
      | a screen_capture_sizes value that is not an object | must be an object keyed by web |
      | an unknown screen capture interface | unknown interface key 'desktop' |
      | a web screen capture size that is not an array | entry for web must be an array |
      | a numeric screen capture size | screen_capture_sizes |
      | a screen capture size "wide" | screen_capture_sizes |
      | a screen capture size "0x24" | screen_capture_sizes |
      | a screen capture size "x24" | screen_capture_sizes |
      | a screen capture size "024x24" | screen_capture_sizes |

  @visual-tokens
  Scenario: A web token set must declare the default browser viewports
    Given  a declared web project whose tokens declare only the screen capture size "1024x768" for web
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "360x780"
    And  stderr contains "1920x1080"

  @visual-tokens
  Scenario: A tui token set must declare the default terminal sizes
    Given  a declared tui project whose tokens declare only the screen capture size "80x24" for tui
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "120x40"

  @visual-tokens
  Scenario: A declared none project requires no token file
    Given  a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @visual-tokens
  Scenario: A declared cli project requires no token file
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @visual-tokens
  Scenario: A declared web project with no docs/design directory fails lint naming each artifact
    Given  a declared web project with no durable visual contract artifacts
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "docs/design/tokens.json"
    And  stderr contains "docs/design/design-system.md"
    And  stderr contains "docs/design/screens/"

  @visual-tokens
  Scenario: Design guidance names the three durable design artifacts
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "docs/design/tokens.json"
    And  stdout contains "docs/design/design-system.md"
    And  stdout contains "docs/design/screens/"
    And  stdout contains "no manifest"
    And  stdout contains "no handbook"

  @visual-tokens
  Scenario Outline: A malformed TUI screen capture size is refused with a named finding
    Given  a declared tui project whose tokens file contains "<defect>" and whose tokens bytes are recorded
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "<named>"
    And  the tokens bytes equal the recorded bytes
    Examples:
      | defect | named |
      | a tui screen capture size that is a string | must be an object |
      | a tui screen capture size missing pixels | pixels |
      | a tui screen capture size missing cells | cells |
      | a tui screen capture size with invalid cells "80wide" | cells |
      | a tui screen capture size with zero pixels | pixels |
      | a tui screen capture size with an unknown field | unknown |

  @visual-tokens
  Scenario: A tui token set declares each cell grid with its PNG pixel size
    Given  a declared tui project with a complete valid visual contract
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @visual-tokens
  Scenario: Visual guidance distinguishes terminal cells from PNG pixels
    Given  a givn project declaring `user-interfaces: [tui]` in `givn/config.yaml`
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "cells"
    And  stdout contains "pixels"
    And  stdout contains "800x480"
    And  the user runs `givn instructions specs --change visual-ui-review`
    Then  stdout contains "cells"
    And  stdout contains "pixels"
    And  stdout contains "800x480"
    And  the user runs `givn instructions steps --change visual-ui-review`
    Then  stdout contains "cells"
    And  stdout contains "pixels"
    And  stdout contains "800x480"
    And  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "cells"
    And  stdout contains "pixels"
    And  stdout contains "800x480"
