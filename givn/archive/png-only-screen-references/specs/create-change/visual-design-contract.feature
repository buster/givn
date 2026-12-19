@givn.delta @visual-design-contract
Feature: Visual Design Contract

  @givn.modified @e2e
  Scenario: Author requests the visual design contract guidance
    Given  a givn project
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "Visual Design Contract"
    And  stdout contains "style-level"
    And  stdout contains "not pixel"
    And  stdout contains "docs/design/"
    And  stdout contains "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "design tokens"
    And  stdout contains "component states"
    And  stdout contains "rendered reference"
    And  stdout does not contain "<ext>"
    And  stdout does not contain ".svg"

  @givn.modified
  Scenario: Declared project design guidance shows only the declared visual contract form
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions design --change visual-ui-review`
    Then  stdout contains "Interface: web | tui | cli | none"
    And  stdout contains "Screens: reader (default, toc-open), vault (default)"
    And  stdout contains "Removed references:"
    And  stdout contains "Visual change: none"
    And  stdout contains "Visual change reason:"
    And  stdout contains "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "evidence/visual/screens/"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout does not contain "<ext>"
    And  stdout does not contain ".svg"
    And  stdout does not contain "Interface: web | terminal | none"
    And  stdout does not contain "Viewports:"
    And  stdout does not contain "States:"
    And  stdout does not contain "Design system:"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"

  @givn.modified
  Scenario: Declared project step and review guidance shows only the declared layout
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions steps --change visual-ui-review`
    Then  stdout contains "record visual reference"
    And  stdout contains "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "evidence/visual/screens/"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout does not contain "<screen-capture-size>--<state>.<ext>"
    And  stdout does not contain ".svg"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"
    And  stdout does not contain "Viewports:"
    And  stdout does not contain "transcript.txt"
    And  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "evidence/visual/screens/"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout does not contain "<ext>"
    And  stdout does not contain ".svg"
    And  stdout contains "visual-diff.md"
    And  stdout contains "no Visual approval receipt"
    And  stdout does not contain "evidence/visual/<scenario-slug>/"
    And  stdout does not contain "contract viewport"

  @givn.modified
  Scenario: Declared project specs guidance shows only the declared evidence layout
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions specs --change visual-ui-review`
    Then  stdout contains "evidence/visual/screens/"
    And  stdout contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
    And  stdout contains "record visual reference"
    And  stdout does not contain "<ext>"
    And  stdout does not contain ".svg"
    And  stdout does not contain "evidence/visual/<scenario-slug>"
    And  stdout does not contain "<viewport>--<state>.png"

  @givn.modified
  Scenario: The ejected design template shows only the declared visual contract form
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn eject design:template`
    Then  the command exits 0
    And  the ejected design template contains "Interface: web | tui | cli | none"
    And  the ejected design template contains "Screens:"
    And  the ejected design template contains "Removed references:"
    And  the ejected design template contains "<screen-capture-size>--<state>.png"
    And  the ejected design template does not contain "<ext>"
    And  the ejected design template does not contain ".svg"
    And  the ejected design template does not contain "Interface: web | terminal | none"
    And  the ejected design template does not contain "Viewports:"
    And  the ejected design template does not contain "States:"
    And  the ejected design template does not contain "Design system:"

  @givn.modified
  Scenario: The ejected review template shows only the declared evidence layout
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn eject review:template`
    Then  the command exits 0
    And  the ejected review template contains "evidence/visual/screens/"
    And  the ejected review template contains "evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png"
    And  the ejected review template contains "visual-diff.md"
    And  the ejected review template does not contain "<ext>"
    And  the ejected review template does not contain ".svg"
    And  the ejected review template does not contain "evidence/visual/<scenario-slug>/"
