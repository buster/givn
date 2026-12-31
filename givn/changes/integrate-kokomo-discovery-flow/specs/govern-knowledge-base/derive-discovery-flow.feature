@givn.delta @derive-discovery-flow
Feature: derive-discovery-flow

  @e2e @givn.added @wip @derive-discovery-flow
  Scenario: Discovery status reports step progress and next story from the knowledge vault
    Given  a knowledge-enabled project with a valid knowledge vault
    When  the user runs `givn knowledge status`
    Then  the command exits 0
    And  stdout contains "process-modelling"
    And  stdout contains "feature-story"
    And  stdout contains "ST-001"
    And  stdout contains "FB-001"

  @givn.added @wip @derive-discovery-flow
  Scenario: Knowledge status is refused when the knowledge addon is disabled
    Given  a Givn project with the knowledge addon disabled and every agent target selected
    When  the user runs `givn knowledge status`
    Then  the command exits non-zero
    And  stderr contains "knowledge addon is disabled"

  @givn.added @wip @derive-discovery-flow
  Scenario: Instructions in knowledge mode guide to the earliest incomplete discovery step
    Given  a knowledge-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/terms/TERM-002.md" with:
      """
      ---
      id: TERM-002
      type: Term
      title: Buchung
      description: Die Reservierung eines Termins.
      owner: shared
      status: draft
      confidence: confirmed
      context: "[[BC-001]]"
      see_also: ["[[TERM-001]]"]
      ---
      Eine Buchung reserviert einen Termin.
      """
    When  the user runs `givn instructions`
    Then  the command exits 0
    And  stdout contains "ubiquitous-language"
    And  stdout contains "TERM-002"

  @givn.added @wip @derive-discovery-flow
  Scenario: Instructions in knowledge mode surface open feedback and draft records for incremental feature requests
    Given  a knowledge-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: draft
      confidence: confirmed
      epic: "[[EP-001]]"
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: ["[[RULE-001]]"]
      size: S
      ---
      ## Ziel und Wert

      Die Story umfasst die Buchung eines freien Termins.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    When  the user runs `givn instructions`
    Then  the command exits 0
    And  stdout contains "FB-001"
    And  stdout contains "ST-001"
    And  stdout contains "draft"

  @givn.added @wip @derive-discovery-flow
  Scenario: Status in knowledge mode reports discovery progress without leaking into ideation mode
    Given  a knowledge-enabled project with a valid knowledge vault
    When  the user runs `givn status`
    Then  the command exits 0
    And  stdout contains "Discovery"
    And  stdout contains "ST-001"
    When  the user runs `givn addons disable knowledge`
    And  the user runs `givn status`
    Then  the command exits 0
    And  stdout does not contain "Discovery"
    And  stdout does not contain "ST-001"

  @givn.added @wip @derive-discovery-flow
  Scenario: Creating a change in knowledge mode refuses an invalid knowledge vault
    Given  a knowledge-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/terms/TERM-003.md" with:
      """
      ---
      id: TERM-003
      type: Term
      title: Stornierung
      description: Rücknahme einer Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      context: "[[BC-001]]"
      ---
      Die Stornierung nimmt eine Buchung zurück.
      """
    When  the user runs `givn new discovery-change`
    Then  the command exits non-zero
    And  stdout contains "TERM-003"
    And  stderr contains "knowledge check failed"
    And  the directory "givn/changes/discovery-change" does not exist

  @givn.added @derive-discovery-flow
  Scenario: Enabling the knowledge addon does not create a kokomo state directory
    Given  an initialized project
    When  the user runs `givn addons enable knowledge`
    Then  the command exits 0
    And  the directory "kokomo/state" does not exist
