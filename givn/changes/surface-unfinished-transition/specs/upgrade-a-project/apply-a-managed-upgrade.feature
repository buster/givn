@givn.delta @apply-a-managed-upgrade

Feature: Managed upgrade and legacy project migration

  @givn.added
  Scenario: An upgrade names the remaining built-in-core keys and the runner contract
    Given  a clean project whose configuration declares built-in-core addon keys
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the report names each built-in-core key as built-in core and removable
    And  the report names the two-level runner contract and `givn instructions testrunner`

  @givn.added
  Scenario Outline: An upgrade without built-in-core keys adds no transition report
    Given  a clean project whose configuration declares no built-in-core addon keys
    And  the configuration version marker is "<marker>"
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the report carries no manual 1.0 transition section

    Examples:
      | marker |
      | 0.9.20 |
      | 0.7.0  |

  @givn.added
  Scenario: A repeated upgrade still reports the remaining transition work
    Given  a clean project whose configuration declares built-in-core addon keys
    And  the managed files are already current
    When  the consumer runs `givn upgrade`
    Then  the command reports that the managed files are already up to date
    And  the report still names each built-in-core key as built-in core and removable

  @givn.added @e2e @wip
  Scenario Outline: Instructions surface an unfinished 1.0 transition
    Given  a project whose configuration declares built-in-core addon keys
    And  the project has <active changes> active changes
    When  the user invokes `givn instructions`
    Then  the instructions name the built-in-core keys and the removal action
    And  the instructions name the two-level runner contract and `givn instructions testrunner`
    And  the terminal transcript is captured for this scenario

    Examples:
      | active changes |
      | 0              |
      | 2              |

  @givn.added
  Scenario: Instructions stay silent when no built-in-core key remains
    Given  a project whose configuration declares no built-in-core addon keys
    When  the user invokes `givn instructions`
    Then  the instructions carry no manual 1.0 transition advisory

  @givn.added
  Scenario: The machine-readable instructions path carries no transition advisory
    Given  a project whose configuration declares built-in-core addon keys
    When  the user invokes `givn instructions` as machine-readable output
    Then  the machine-readable report carries no manual 1.0 transition advisory
