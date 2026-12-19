@givn.delta @visual-tokens
Feature: Visual tokens

  @givn.added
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

  @givn.added
  Scenario: A tui token set declares each cell grid with its PNG pixel size
    Given  a declared tui project with a complete valid visual contract
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @givn.added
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
