@givn.delta @screen-descriptions
Feature: Screen descriptions

  @givn.modified
  Scenario: A screen description may not embed another screen's reference
    Given  a declared web project whose screen description "reader" embeds "vault/120x40--default.png"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "vault/120x40--default.png"

  @givn.added
  Scenario: A TUI screen reference uses a PNG image
    Given  a declared tui project with a complete valid visual contract
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual contract finding

  @givn.added
  Scenario: A screen reference using the SVG extension is refused
    Given  a declared web project with a complete valid visual contract
    And  an unembedded canonical reference file "docs/design/screens/reader/1920x1080--default.svg"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--default.svg"
    And  stderr contains ".png"
