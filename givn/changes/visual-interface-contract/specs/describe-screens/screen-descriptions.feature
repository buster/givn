@givn.delta @screen-descriptions
Feature: Screen descriptions

  @givn.added @e2e @wip
  Scenario: Consumer validates the screen description and embedded references
    Given  a declared web project with a complete valid visual contract
    And  the screen description "reader" embeds "reader/360x780--default.png" and "reader/1920x1080--default.png"
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @givn.added @wip
  Scenario Outline: A screen description missing a required section is refused
    Given  a declared web project whose screen description "reader" omits the section "<section>"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "reader"
    And  stderr contains "<section>"

    Examples:
      | section          |
      | Hierarchy        |
      | Layout           |
      | Overlays         |
      | Focus and keymap |
      | Motion           |
      | References       |

  @givn.added @wip
  Scenario: A screen description with no embedded reference is refused
    Given  a declared web project whose screen description "reader" has sections but embeds no reference
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "reader"

  @givn.added @wip
  Scenario: A dead link in a screen description is refused
    Given  a declared web project whose screen description "reader" embeds "reader/1920x1080--default.png" which does not exist
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "reader/1920x1080--default.png"

  @givn.added @wip
  Scenario: An unembedded canonical reference file is refused as an orphan
    Given  a declared web project with a complete valid visual contract
    And  an unembedded canonical reference file "docs/design/screens/reader/1920x1080--toc-open.png"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--toc-open.png"

  @givn.added @wip
  Scenario: A screen reference with a malformed file name is refused
    Given  a declared web project whose screen reference file is "docs/design/screens/reader/desktop.png"
    And  the screen description "reader" embeds "reader/desktop.png"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "desktop.png"

  @givn.added @wip
  Scenario: A screen description may not embed another screen's reference
    Given  a declared web project whose screen description "reader" embeds "vault/120x40--default.svg"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "vault/120x40--default.svg"

  @givn.added @wip
  Scenario: An extra file under docs/design is refused
    Given  a declared web project with a complete valid visual contract
    And  an extra file "docs/design/manifest.yaml"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "docs/design/manifest.yaml"

  @givn.added @wip
  Scenario: Review guidance requires interaction assertions and keeps video optional
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "keymap"
    And  stdout contains "focus"
    And  stdout contains "overlay"
    And  stdout contains "reduced motion"
    And  stdout contains "optional"
    And  stdout contains "not required"
