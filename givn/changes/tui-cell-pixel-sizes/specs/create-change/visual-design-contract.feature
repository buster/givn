@givn.delta @visual-design-contract
Feature: Visual Design Contract

  @givn.modified
  Scenario: The ejected design template shows only the declared visual contract form
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn eject design:template`
    Then  the command exits 0
    And  the ejected design template contains "Interface: web | tui | cli | none"
    And  the ejected design template contains "Screens:"
    And  the ejected design template contains "Removed references:"
    And  the ejected design template contains "<screen-capture-size>--<state>.png"
    And  the ejected design template contains "cells"
    And  the ejected design template contains "pixels"
    And  the ejected design template contains "800x480"
    And  the ejected design template does not contain "<ext>"
    And  the ejected design template does not contain ".svg"
    And  the ejected design template does not contain "Interface: web | terminal | none"
    And  the ejected design template does not contain "Viewports:"
    And  the ejected design template does not contain "States:"
    And  the ejected design template does not contain "Design system:"
