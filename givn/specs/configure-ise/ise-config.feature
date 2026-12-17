@ise-config
Feature: ise-config

  @e2e @ise-config
  Scenario: The declared entries are read by the project-health pass
    Given  an ise-enabled project selecting opencode with an Ise configuration naming keep and e2e entries and two source roots
    When  the consumer runs `givn lint`
    Then  the command exits 0
    And  stderr contains no Ise-configuration error
    And  stderr contains the declared-path advisory for the keep entry
    And  the terminal transcript is captured for this scenario

  @ise-config
  Scenario Outline: A malformed Ise configuration is refused by name and left unchanged
    Given  an ise-enabled project selecting opencode whose Ise configuration <mutation> and whose bytes are recorded
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr names <named>
    And  the Ise configuration bytes equal the recorded bytes
    Examples:
      | mutation | named |
      | adds the key "components" | "components" |
      | misspells the key "keep" as "keeep" | "keeep" |
      | repeats the key "e2e" | "e2e" |
      | omits the key "keep" | "keep" |
      | omits the source list | "source" |
      | declares the source root "../other/crates/**" | "../other/crates/**" |
      | declares the keep path "/opt/specs/**" | "/opt/specs/**" |

  @ise-config
  Scenario: An Ise configuration that is not valid YAML is refused by name
    Given  an ise-enabled project selecting opencode whose Ise configuration is not valid YAML
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr names "givn/ise.yaml"

  @ise-config
  Scenario: A key that is not a list is refused by name
    Given  an ise-enabled project selecting opencode whose Ise configuration holds a scalar for the key "keep"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr names "keep"

  @ise-config
  Scenario: An unreadable Ise configuration is refused by name
    Given  an ise-enabled project selecting opencode whose Ise configuration path is a directory
    When  the user runs `givn lint`
    Then  the command exits 1 and names "givn/ise.yaml"

  @ise-config
  Scenario: An unknown key is named before the key it replaces
    Given  an ise-enabled project selecting opencode whose Ise configuration misspells the key "keep" as "keeep"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr names "keeep"
    And  stderr does not report the omitted key "keep"

  @ise-config
  Scenario: A project with ise disabled reads no Ise configuration
    Given  an initialized project selecting opencode with ise disabled and a malformed Ise configuration
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no Ise-configuration finding

  @ise-config
  Scenario: An Ise configuration that names rebuild files under keep is accepted
    Given  an ise-enabled project selecting opencode whose Ise configuration places rebuild files under keep
    When  the consumer runs `givn lint`
    Then  the command exits 0
    And  stderr contains no Ise-configuration error
    And  stderr contains no declared-path advisory for the rebuild files

  @ise-config
  Scenario: A retired key is refused by name and names keep and e2e
    Given  an ise-enabled project selecting opencode whose Ise configuration declares the retired key "behavior"
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr names "behavior"
    And  stderr names "keep"
    And  stderr names "e2e"

  @ise-config
  Scenario: An Ise configuration omitting guidance uses default guidance values
    Given  an ise-enabled project selecting opencode whose Ise configuration omits the guidance section
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no Ise-configuration error

  @ise-config
  Scenario: An Ise configuration with valid guidance settings is accepted
    Given  an ise-enabled project selecting opencode whose Ise configuration sets guidance scope "system", access "working-tree", outcome "adopt", and fresh_subagent true
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no Ise-configuration error

  @ise-config
  Scenario Outline: An invalid or unsupported guidance setting is refused by name and left unchanged
    Given  an ise-enabled project selecting opencode whose Ise configuration <mutation> and whose bytes are recorded
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr names <named>
    And  the Ise configuration bytes equal the recorded bytes
    Examples:
      | mutation | named |
      | sets guidance access to "clean-room" | "clean-room" |
      | sets guidance outcome to "discard" | "discard" |
      | sets guidance scope to "module" | "module" |
      | adds an unknown guidance key "mode" | "mode" |
      | sets guidance fresh_subagent to "yes" | "fresh_subagent" |

  @ise-config
  Scenario: An Ise configuration omitting default rebuild resolves to no rebuild by default
    Given  an ise-enabled project selecting opencode whose Ise configuration omits the default rebuild setting
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no Ise-configuration error

  @ise-config
  Scenario: An Ise configuration with default rebuild enabled is accepted
    Given  an ise-enabled project selecting opencode whose Ise configuration sets guidance default_rebuild to true
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no Ise-configuration error

  @ise-config
  Scenario: A non-boolean default rebuild setting is refused by name and left unchanged
    Given  an ise-enabled project selecting opencode whose Ise configuration sets guidance default_rebuild to "yes" and whose bytes are recorded
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr names "default_rebuild"
    And  the Ise configuration bytes equal the recorded bytes

  @ise-config
  Scenario: The default rebuild setting activates enforcement while ise is effective
    Given  an ise-enabled change whose design has no Ise rebuild decision, whose change lock records ise true, and whose Ise configuration sets default_rebuild true
    When  the user runs `givn check design --change enforced-change`
    Then  the command exits non-zero
    And  stderr contains "Rebuild decision"

  @ise-config
  Scenario Outline: An inactive default rebuild setting leaves check design unchanged
    Given  an ise-enabled change whose design has no Ise rebuild decision, whose change lock records <lock>, and whose Ise configuration <setting>
    When  the user runs `givn check design --change enforced-change`
    Then  the command exits 0
    And  stderr contains no "Rebuild decision"
    Examples:
      | lock | setting |
      | ise false | sets default_rebuild true |
      | ise false | sets default_rebuild false |
      | ise false | omits default_rebuild |
      | ise false | is invalid |
      | ise false | is missing |
      | ise true | sets default_rebuild false |
      | ise true | omits default_rebuild |
      | absent | sets default_rebuild false |
      | absent | omits default_rebuild |

  @ise-config
  Scenario Outline: An ise-off project ignores a leftover configuration
    Given  a change with ise disabled, a change lock that records <lock>, and whose <leftover>
    When  the user runs `givn check design --change enforced-change`
    Then  the command exits 0
    And  stderr contains no "Rebuild decision" and no "ise configuration"
    Examples:
      | lock | leftover |
      | ise true | Ise configuration sets default_rebuild true |
      | ise true | Ise configuration is invalid |
      | ise false | Ise configuration sets default_rebuild true |
      | ise false | Ise configuration is invalid |

  @ise-config
  Scenario: An Ise configuration omitting docs/design is reported while a durable visual contract exists
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration omits `docs/design/**` from `keep:`
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains "ADVISORY"
    And  stderr contains "docs/design/"

  @ise-config
  Scenario: A declared web change is refused while docs/design is not retained in keep
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration omits `docs/design/**` from `keep:`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    When  the user runs `givn check design --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/"

  @ise-config
  Scenario: An Ise configuration retaining docs/design is accepted
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration retains `docs/design/**` in `keep:`
    When  the user runs `givn lint`
    Then  the command exits 0
    And  stderr contains no visual keep finding

  @ise-config
  Scenario: A declared web change is accepted while docs/design is retained in keep
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration retains `docs/design/**` in `keep:`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    When  the user runs `givn check design --change visual-change`
    Then  the command exits 0

  @ise-config
  Scenario: A declared web change is refused while givn/ise.yaml is absent
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration file is absent
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    When  the user runs `givn check design --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/"

  @ise-config
  Scenario: A declared web change is refused while givn/ise.yaml is unreadable
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the Ise configuration is not valid YAML
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    When  the user runs `givn check design --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "docs/design/"

  @ise-config
  Scenario: The Ise scaffold seeds docs/design when the directory holds a contract file
    Given  a project with `ise` disabled and a file at `docs/design/design-system.md`
    When  the user enables the `ise` addon
    Then  the command exits 0
    And  the Ise configuration keeps "docs/design/**"
