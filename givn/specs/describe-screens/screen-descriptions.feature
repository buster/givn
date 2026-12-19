@screen-descriptions
Feature: Screen descriptions

  @e2e @screen-descriptions
  Scenario: Consumer validates the screen description and embedded references
    Given  a declared web project with a complete valid visual contract
    And  the screen description "reader" embeds "reader/360x780--default.png" and "reader/1920x1080--default.png"
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @screen-descriptions
  Scenario Outline: A screen description missing a required section is refused
    Given  a declared web project whose screen description "reader" omits the section "<section>"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "reader"
    And  stderr contains "<section>"
    Examples:
      | section |
      | Hierarchy |
      | Layout |
      | Overlays |
      | Focus and keymap |
      | Motion |
      | References |

  @screen-descriptions
  Scenario: A screen description with no embedded reference is refused
    Given  a declared web project whose screen description "reader" has sections but embeds no reference
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "reader"

  @screen-descriptions
  Scenario: A dead link in a screen description is refused
    Given  a declared web project whose screen description "reader" embeds "reader/1920x1080--default.png" which does not exist
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "reader/1920x1080--default.png"

  @screen-descriptions
  Scenario: An unembedded canonical reference file is refused as an orphan
    Given  a declared web project with a complete valid visual contract
    And  an unembedded canonical reference file "docs/design/screens/reader/1920x1080--toc-open.png"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--toc-open.png"

  @screen-descriptions
  Scenario: A screen reference with a malformed file name is refused
    Given  a declared web project whose screen reference file is "docs/design/screens/reader/desktop.png"
    And  the screen description "reader" embeds "reader/desktop.png"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "desktop.png"

  @screen-descriptions
  Scenario: A screen description may not embed another screen's reference
    Given  a declared web project whose screen description "reader" embeds "vault/120x40--default.png"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "vault/120x40--default.png"

  @screen-descriptions
  Scenario: A declared web or tui project requires at least one screen description
    Given  a declared web project without any screen description
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/"

  @screen-descriptions
  Scenario: A screen reference using an undeclared screen capture size is refused
    Given  a declared web project whose screen description "reader" embeds the undeclared screen capture size "1024x768"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "1024x768"

  @screen-descriptions
  Scenario: A screen description with an unterminated reference link is refused
    Given  a declared web project whose screen description "reader" has an unterminated reference link
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "reader"

  @screen-descriptions
  Scenario Outline: An extra file under docs/design is refused
    Given  a declared web project with a complete valid visual contract
    And  an extra file "<path>"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "<path>"
    Examples:
      | path |
      | docs/design/manifest.yaml |
      | docs/design/screens/notes.txt |
      | docs/design/screens/Bad/1920x1080--default.png |
      | docs/design/screens/reader/nested/1920x1080--default.png |

  @screen-descriptions
  Scenario: Review guidance requires interaction assertions and keeps video optional
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "keymap"
    And  stdout contains "focus"
    And  stdout contains "overlay"
    And  stdout contains "reduced motion"
    And  stdout contains "optional"
    And  stdout contains "not required"

  @screen-descriptions
  Scenario: A TUI screen reference uses a PNG image
    Given  a declared tui project with a complete valid visual contract
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @screen-descriptions
  Scenario: A screen reference using the SVG extension is refused
    Given  a declared web project with a complete valid visual contract
    And  an unembedded canonical reference file "docs/design/screens/reader/1920x1080--default.svg"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--default.svg"
    And  stderr contains ".png"

  @screen-descriptions
  Scenario: A screen reference without a visible description is refused
    Given  a declared web project whose screen description "reader" embeds a reference without a description
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "reader/360x780--default.png"
    And  stderr contains "description"

  @screen-descriptions
  Scenario: Design guidance requires a short description for each screen reference
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  the command exits 0
    And  stdout contains "short visible description"
    And  stdout contains "same line"
