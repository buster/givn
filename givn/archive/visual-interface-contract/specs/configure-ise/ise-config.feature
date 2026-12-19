@givn.delta @ise-config
Feature: ise-config

  @givn.added
  Scenario: An Ise configuration omitting docs/design is reported while a durable visual contract exists
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration omits `docs/design/**` from `keep:`
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains "ADVISORY"
    And  stderr contains "docs/design/"

  @givn.added
  Scenario: A declared web change is refused while docs/design is not retained in keep
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration omits `docs/design/**` from `keep:`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    When  the user runs `givn check design --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/"

  @givn.added
  Scenario: An Ise configuration retaining docs/design is accepted
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration retains `docs/design/**` in `keep:`
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual keep finding

  @givn.added
  Scenario: A declared web change is accepted while docs/design is retained in keep
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration retains `docs/design/**` in `keep:`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    When  the user runs `givn check design --change visual-change`
    Then  the command exits 0

  @givn.added
  Scenario: A declared web change is refused while givn/ise.yaml is absent
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration file is absent
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    When  the user runs `givn check design --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/"

  @givn.added
  Scenario: A declared web change is refused while givn/ise.yaml is unreadable
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration is not valid YAML
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    When  the user runs `givn check design --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/"

  @givn.added
  Scenario: The Ise scaffold seeds docs/design when the directory holds a contract file
    Given  a project with `ise` disabled and a file at `docs/design/design-system.md`
    When  the user enables the `ise` addon
    Then  the command exits 0
    And  the Ise configuration keeps "docs/design/**"
