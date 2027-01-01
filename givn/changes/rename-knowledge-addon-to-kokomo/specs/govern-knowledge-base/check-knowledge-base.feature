@givn.delta @check-knowledge-base
Feature: check-knowledge-base

  @givn.modified @e2e @check-knowledge-base @wip
  Scenario: A valid knowledge vault reports a clean check
    Given  a kokomo-enabled project with a valid knowledge vault
    When  the user runs `givn kokomo check`
    Then  the command exits 0
    And  stdout contains "knowledge base valid"

  @givn.modified @check-knowledge-base
  Scenario: Term and Persona records require the shared owner
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/terms/TERM-001.md" with:
      """
      ---
      id: TERM-001
      type: Term
      title: Termin
      description: Ein Zeitfenster, das eine Kundin für eine Leistung reserviert.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      context: "[[BC-001]]"
      see_also: ["[[TERM-002]]"]
      ---
      Ein Termin ist ein reservierbares Zeitfenster.
      """
    And  a knowledge record at "knowledge/personas/PER-001.md" with:
      """
      ---
      id: PER-001
      type: Persona
      title: Buchungskundin
      description: Kundin, die einen Termin online bucht.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      stakeholder_type: customer
      ---
      Die Buchungskundin bucht Termine.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "owner `kokomo` does not match type `Term` (expected `shared`)"
    And  stdout contains "owner `kokomo` does not match type `Persona` (expected `shared`)"

  @givn.modified @check-knowledge-base
  Scenario: Process records reject legacy command and policy lists
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/processes/PROC-001.md" with:
      """
      ---
      id: PROC-001
      type: Process
      title: Termin buchen
      description: Ablauf von der Terminauswahl bis zur Bestätigung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      context: "[[BC-001]]"
      commands: ["[[CMD-001]]"]
      policies: ["[[POL-001]]"]
      ---
      Der Prozess beschreibt die Buchung eines freien Termins.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "reverse relation field `commands` is not allowed for type `Process`"
    And  stdout contains "reverse relation field `policies` is not allowed for type `Process`"

  @givn.modified @check-knowledge-base
  Scenario: Command and Event records reject a direct context link
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/commands/CMD-001.md" with:
      """
      ---
      id: CMD-001
      type: Command
      title: Termin buchen
      description: Kundin reserviert einen freien Termin.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      actor: "[[ACT-001]]"
      process: "[[PROC-001]]"
      context: "[[BC-001]]"
      produces: ["[[EV-001]]"]
      ---
      Der Befehl wird von der Kundin ausgelöst.
      """
    And  a knowledge record at "knowledge/events/EV-001.md" with:
      """
      ---
      id: EV-001
      type: Event
      title: Termin gebucht
      description: Ein Termin wurde erfolgreich reserviert.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      process: "[[PROC-001]]"
      context: "[[BC-001]]"
      data: ["[[TERM-001]]"]
      ---
      Das Ereignis dokumentiert die erfolgreiche Buchung.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "reverse relation field `context` is not allowed for type `Command`"
    And  stdout contains "reverse relation field `context` is not allowed for type `Event`"

  @givn.modified @check-knowledge-base
  Scenario: Policy records reject a mirrored rule list
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/policies/POL-001.md" with:
      """
      ---
      id: POL-001
      type: Policy
      title: Buchung bestätigen
      description: Nach erfolgreicher Buchung wird eine Bestätigung erzeugt.
      owner: kokomo
      status: reviewed
      confidence: assumed
      process: "[[PROC-001]]"
      trigger: ["[[EV-001]]"]
      result: ["[[CMD-001]]"]
      rules: ["[[RULE-001]]"]
      ---
      Die Policy reagiert auf das Event Termin gebucht.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "reverse relation field `rules` is not allowed for type `Policy`"

  @givn.modified @check-knowledge-base
  Scenario: A draft story with partial acceptance criteria is not blocked
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/rules/RULE-002.md" with:
      """
      ---
      id: RULE-002
      type: Rule
      title: Bestätigung nach Buchung
      description: Jede Buchung erzeugt eine Bestätigung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      context: "[[BC-001]]"
      constrains: ["[[POL-001]]"]
      ---
      Nach einer Buchung wird eine Bestätigung erzeugt.
      """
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
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: ["[[RULE-001]]", "[[RULE-002]]"]
      size: S
      ---
      ## Ziel und Wert

      Die Story umfasst die Buchung eines freien Termins.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits 0
    And  stdout contains "knowledge base valid"

  @givn.modified @check-knowledge-base
  Scenario: A reviewed story with an uncovered planned rule is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/rules/RULE-002.md" with:
      """
      ---
      id: RULE-002
      type: Rule
      title: Bestätigung nach Buchung
      description: Jede Buchung erzeugt eine Bestätigung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      context: "[[BC-001]]"
      constrains: ["[[POL-001]]"]
      ---
      Nach einer Buchung wird eine Bestätigung erzeugt.
      """
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: ["[[RULE-001]]", "[[RULE-002]]"]
      size: S
      ---
      ## Ziel und Wert

      Die Story umfasst die Buchung eines freien Termins.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "RULE-002"

  @givn.modified @check-knowledge-base
  Scenario: A reviewed story keeps its backbone process when acceptance criteria use a read model
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/read-models/RM-001.md" with:
      """
      ---
      id: RM-001
      type: ReadModel
      title: Terminübersicht
      description: Zeigt gebuchte und freie Termine.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      users: ["[[ACT-001]]"]
      source_events: ["[[EV-001]]"]
      ---
      Die Übersicht zeigt gebuchte und freie Termine.
      """
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: []
      size: S
      ---
      ## Ziel und Wert

      Die Story zeigt gebuchte und freie Termine an.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    And  a knowledge record at "knowledge/acceptance-criteria/AC-001.md" with:
      """
      ---
      id: AC-001
      type: AcceptanceCriterion
      title: Terminübersicht wird angezeigt
      description: Die Kundin sieht gebuchte und freie Termine.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      story: "[[ST-001]]"
      verifies: []
      uses: ["[[RM-001]]"]
      ---
      Eine Kundin sieht die Terminübersicht.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits 0
    And  stdout contains "knowledge base valid"

  @givn.modified @check-knowledge-base
  Scenario: A reviewed story missing a derived process is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/processes/PROC-002.md" with:
      """
      ---
      id: PROC-002
      type: Process
      title: Termin bestätigen
      description: Ablauf der Buchungsbestätigung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      context: "[[BC-001]]"
      ---
      Der Prozess bestätigt eine Buchung.
      """
    And  a knowledge record at "knowledge/processes/PROC-003.md" with:
      """
      ---
      id: PROC-003
      type: Process
      title: Buchung benachrichtigen
      description: Ablauf der Buchungsbenachrichtigung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      context: "[[BC-001]]"
      ---
      Der Prozess benachrichtigt über eine Buchung.
      """
    And  a knowledge record at "knowledge/commands/CMD-001.md" with:
      """
      ---
      id: CMD-001
      type: Command
      title: Termin buchen
      description: Kundin reserviert einen freien Termin.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      actor: "[[ACT-001]]"
      process: "[[PROC-002]]"
      produces: ["[[EV-001]]"]
      ---
      Der Befehl wird von der Kundin ausgelöst.
      """
    And  a knowledge record at "knowledge/policies/POL-001.md" with:
      """
      ---
      id: POL-001
      type: Policy
      title: Buchung bestätigen
      description: Nach der Buchung wird eine Bestätigung erzeugt.
      owner: kokomo
      status: reviewed
      confidence: assumed
      process: "[[PROC-003]]"
      trigger: ["[[EV-001]]"]
      result: ["[[CMD-001]]"]
      ---
      Die Policy reagiert auf das Ereignis Termin gebucht.
      """
    And  a knowledge record at "knowledge/acceptance-criteria/AC-001.md" with:
      """
      ---
      id: AC-001
      type: AcceptanceCriterion
      title: Freier Termin wird gebucht
      description: Die Kundin bucht einen freien Termin erfolgreich.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      story: "[[ST-001]]"
      verifies: ["[[RULE-001]]"]
      uses: ["[[CMD-001]]", "[[POL-001]]"]
      ---
      Eine Kundin bucht einen freien Termin.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "PROC-002"
    And  stdout contains "PROC-003"

  @givn.modified @check-knowledge-base
  Scenario: A story body with a wikilink is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: ["[[RULE-001]]"]
      size: S
      ---
      ## Ziel und Wert

      Die Story liefert auf [[GOAL-001]] ein.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "Story body"
    And  stdout contains "wikilink"

  @givn.modified @check-knowledge-base
  Scenario: A story body copying another record's text is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/questions/Q-001.md" with:
      """
      ---
      id: Q-001
      type: Question
      title: Dürfen Kundinnen einen Termin mehrfach verschieben?
      description: Offene Frage zur Verschiebung von Terminen.
      owner: shared
      status: open
      confidence: assumed
      assumption: Mehrfache Verschiebung ist erlaubt.
      answer: Der Kunde darf einen Termin mehrfach verschieben.
      ---
      Die Frage betrifft die Verschiebung von Terminen.
      """
    And  a knowledge record at "knowledge/questions/Q-002.md" with:
      """
      ---
      id: Q-002
      type: Question
      title: Wird der Termin bestätigt?
      description: Kurze offene Frage zur Bestätigung.
      owner: shared
      status: open
      confidence: assumed
      assumption: Kurz
      ---
      Die Frage betrifft die Bestätigung.
      """
    And  a knowledge record at "knowledge/context-relationships/CM-001.md" with:
      """
      ---
      id: CM-001
      type: ContextRelationship
      title: Selbstbeziehung
      description: Interne Beziehung der Terminverwaltung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      upstream: "[[BC-001]]"
      downstream: "[[BC-001]]"
      pattern: conformist
      ---
      Die Terminverwaltung bezieht sich auf sich selbst.
      """
    And  a knowledge record at "knowledge/interfaces/IF-001.md" with:
      """
      ---
      id: IF-001
      type: ContextInterface
      title: Zahlungsstatus melden
      description: Schnittstelle zwischen Terminverwaltung und Zahlungsanbieter.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      relationship: "[[CM-001]]"
      kind: async
      subject: Zahlungsstatus
      ---
      Die Schnittstelle überträgt Zahlungsstatusmeldungen asynchron.
      """
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: ["[[RULE-001]]"]
      size: S
      ---
      ## Ziel und Wert

      Termine reservieren und verwalten

      Mehrfache Verschiebung ist erlaubt.

      Der Kunde darf einen Termin mehrfach verschieben.

      Kurz

      Zahlungsstatus
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "copies"
    And  stdout contains "BC-001"
    And  stdout contains "`Q-001` assumption"
    And  stdout contains "`Q-001` answer"
    And  stdout contains "`IF-001` subject"
    And  stdout does not contain "`Q-002`"

  @givn.modified @check-knowledge-base
  Scenario: An obsolete usecases collection record is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/usecases/UC-001.md" with:
      """
      ---
      id: UC-001
      type: UseCase
      title: Use Case
      description: Alter Indexrecord.
      owner: givn
      status: approved
      confidence: assumed
      ---
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "unknown knowledge collection `usecases`"

  @givn.modified @check-knowledge-base
  Scenario: A change index record rejects a usecases relation list
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/changes/CHG-001.md" with:
      """
      ---
      id: CHG-001
      type: Change
      title: Fixture change
      description: A fixture change record.
      owner: givn
      status: draft
      confidence: assumed
      change_id: fixture-change
      implements: []
      usecases: ["[[UC-001]]"]
      ---
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "unknown frontmatter field `usecases`"

  @givn.modified @check-knowledge-base
  Scenario: Feedback targets are limited to domain records
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/feedback/FB-001.md" with:
      """
      ---
      id: FB-001
      type: Feedback
      title: Vorschlag
      description: Givn schlägt eine Kokomo-Änderung vor.
      owner: givn
      status: open
      confidence: assumed
      targets: ["[[CHG-001]]"]
      proposal: Konkreter Vorschlag.
      ---
      Evidenz und Auswirkung.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "relation `targets` points to `CHG-001` of type `Change`"

  @givn.modified @check-knowledge-base
  Scenario: A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/changes/CHG-001.md" with:
      """
      ---
      id: CHG-001
      type: Change
      title: Fixture change
      description: A fixture change record.
      owner: givn
      status: draft
      confidence: assumed
      change_id: fixture-change
      implements: ["[[ST-001]]"]
      ---
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "AC-001"

  @givn.modified @check-knowledge-base
  Scenario: A change-implemented story passes when its acceptance criteria have tagged scenarios
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/changes/CHG-001.md" with:
      """
      ---
      id: CHG-001
      type: Change
      title: Fixture change
      description: Ein Fixture-Change für den Vault.
      owner: givn
      status: draft
      confidence: assumed
      change_id: fixture-change
      implements: ["[[ST-001]]"]
      ---
      """
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: approved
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
    And  a knowledge record at "knowledge/acceptance-criteria/AC-001.md" with:
      """
      ---
      id: AC-001
      type: AcceptanceCriterion
      title: Freier Termin wird gebucht
      description: Die Kundin bucht einen freien Termin erfolgreich.
      owner: kokomo
      status: approved
      confidence: confirmed
      story: "[[ST-001]]"
      verifies: ["[[RULE-001]]"]
      uses: ["[[CMD-001]]"]
      ---
      Eine Kundin bucht einen freien Termin.
      """
    And  a Gherkin scenario tagged "@AC-001" exists
    When  the user runs `givn kokomo check`
    Then  the command exits 0
    And  stdout contains "knowledge base valid"

  @givn.modified @check-knowledge-base
  Scenario: A Gherkin acceptance tag without an acceptance criterion record is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a Gherkin scenario tagged "@AC-999" exists
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "@AC-999"
    And  stdout contains "no knowledge acceptance criterion record"

  @givn.modified @check-knowledge-base
  Scenario: A term cross-reference to a non-term record is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/terms/TERM-001.md" with:
      """
      ---
      id: TERM-001
      type: Term
      title: Termin
      description: Ein Zeitfenster, das eine Kundin für eine Leistung reserviert.
      owner: shared
      status: reviewed
      confidence: confirmed
      context: "[[BC-001]]"
      see_also: ["[[BC-001]]"]
      ---
      Ein Termin ist ein reservierbares Zeitfenster.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "relation `see_also` points to `BC-001` of type `BoundedContext`"

  @givn.removed
  Scenario: The removed knowledge sync subcommand is refused
    Given  a Givn project

  @givn.added @check-knowledge-base
  Scenario: The removed kokomo sync subcommand is refused
    Given  a kokomo-enabled project with a valid knowledge vault
    When  the user runs `givn kokomo sync`
    Then  the command exits non-zero
    And  stderr contains "sync"

  @givn.modified @check-knowledge-base
  Scenario: Planning schema fields on Process, Story, and Decision pass validation
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/processes/PROC-001.md" with:
      """
      ---
      id: PROC-001
      type: Process
      title: Termin buchen
      description: Ablauf der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      context: "[[BC-001]]"
      trigger: []
      backbone_order: 1
      backbone_role: fluss
      ---
      Der Prozess führt durch die Terminbuchung.
      """
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      epic: "[[EP-001]]"
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: ["[[RULE-001]]"]
      order: 1
      depends_on: ["[[ST-002]]"]
      size: S
      ---
      ## Ziel und Wert

      Die Story umfasst die Buchung eines freien Termins.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    And  a knowledge record at "knowledge/stories/ST-002.md" with:
      """
      ---
      id: ST-002
      type: Story
      title: Terminübersicht anzeigen
      description: Zweite Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      epic: "[[EP-001]]"
      milestone: "[[MS-001]]"
      processes: []
      rules: []
      order: 2
      size: S
      ---
      ## Ziel und Wert

      Die Story zeigt freie und gebuchte Termine an.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    And  a knowledge record at "knowledge/decisions/DEC-001.md" with:
      """
      ---
      id: DEC-001
      type: Decision
      title: Terminverschiebung begrenzen
      description: Entscheidung zur Begrenzung der Terminverschiebung.
      owner: shared
      status: reviewed
      confidence: confirmed
      resolves: []
      context: "[[BC-001]]"
      rationale: Eine Begrenzung verhindert Mehrfachbuchungen.
      options: ["Begrenzen", "Offen lassen"]
      affects: ["[[BC-001]]", "[[ST-001]]"]
      ---
      Die Verschiebung eines Termins wird begrenzt.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits 0
    And  stdout contains "knowledge base valid"

  @givn.modified @check-knowledge-base
  Scenario: A leftover kokomo state directory is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  the path "kokomo/state" is a directory
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "kokomo/state"

  @givn.modified @check-knowledge-base
  Scenario: A change implementing a draft story is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/changes/CHG-001.md" with:
      """
      ---
      id: CHG-001
      type: Change
      title: Fixture change
      description: Ein Fixture-Change für den Vault.
      owner: givn
      status: draft
      confidence: assumed
      change_id: fixture-change
      implements: ["[[ST-001]]"]
      ---
      """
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
    And  a Gherkin scenario tagged "@AC-001" exists
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "ST-001"
    And  stdout contains "draft"

  @givn.modified @check-knowledge-base
  Scenario: A change implementing an approved story with a draft upstream dependency is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/changes/CHG-001.md" with:
      """
      ---
      id: CHG-001
      type: Change
      title: Fixture change
      description: Ein Fixture-Change für den Vault.
      owner: givn
      status: draft
      confidence: assumed
      change_id: fixture-change
      implements: ["[[ST-001]]"]
      ---
      """
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: approved
      confidence: confirmed
      epic: "[[EP-001]]"
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: ["[[RULE-001]]"]
      depends_on: ["[[ST-002]]"]
      size: S
      ---
      ## Ziel und Wert

      Die Story umfasst die Buchung eines freien Termins.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    And  a knowledge record at "knowledge/stories/ST-002.md" with:
      """
      ---
      id: ST-002
      type: Story
      title: Terminübersicht anzeigen
      description: Zweite Story der Terminbuchung.
      owner: kokomo
      status: draft
      confidence: confirmed
      epic: "[[EP-001]]"
      milestone: "[[MS-001]]"
      processes: []
      rules: []
      size: S
      ---
      ## Ziel und Wert

      Die Story zeigt freie und gebuchte Termine an.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    And  a knowledge record at "knowledge/acceptance-criteria/AC-001.md" with:
      """
      ---
      id: AC-001
      type: AcceptanceCriterion
      title: Freier Termin wird gebucht
      description: Die Kundin bucht einen freien Termin erfolgreich.
      owner: kokomo
      status: approved
      confidence: confirmed
      story: "[[ST-001]]"
      verifies: ["[[RULE-001]]"]
      uses: ["[[CMD-001]]"]
      ---
      Eine Kundin bucht einen freien Termin.
      """
    And  a Gherkin scenario tagged "@AC-001" exists
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "ST-002"
    And  stdout contains "draft"

  @givn.modified @check-knowledge-base
  Scenario: A cycle in story dependencies is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      epic: "[[EP-001]]"
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: ["[[RULE-001]]"]
      depends_on: ["[[ST-002]]"]
      size: S
      ---
      ## Ziel und Wert

      Die Story umfasst die Buchung eines freien Termins.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    And  a knowledge record at "knowledge/stories/ST-002.md" with:
      """
      ---
      id: ST-002
      type: Story
      title: Terminübersicht anzeigen
      description: Zweite Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      epic: "[[EP-001]]"
      milestone: "[[MS-001]]"
      processes: []
      rules: []
      depends_on: ["[[ST-001]]"]
      size: S
      ---
      ## Ziel und Wert

      Die Story zeigt freie und gebuchte Termine an.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "cycle"
    And  stdout contains "ST-001"
    And  stdout contains "ST-002"

  @givn.modified @check-knowledge-base
  Scenario: A reviewed record referencing a deprecated target is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/epics/EP-001.md" with:
      """
      ---
      id: EP-001
      type: Epic
      title: Terminbuchung im Alltag
      description: Bündelt die erste Terminbuchungs-Story.
      owner: kokomo
      status: deprecated
      confidence: confirmed
      context: "[[BC-001]]"
      goals: ["[[GOAL-001]]"]
      ---
      Das Epic bündelt die erste Terminbuchungs-Story.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "ST-001"
    And  stdout contains "EP-001"
    And  stdout contains "deprecated"

  @givn.modified @check-knowledge-base
  Scenario: Duplicate story order within the same milestone is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      epic: "[[EP-001]]"
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: ["[[RULE-001]]"]
      order: 1
      size: S
      ---
      ## Ziel und Wert

      Die Story umfasst die Buchung eines freien Termins.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    And  a knowledge record at "knowledge/stories/ST-002.md" with:
      """
      ---
      id: ST-002
      type: Story
      title: Terminübersicht anzeigen
      description: Zweite Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      epic: "[[EP-001]]"
      milestone: "[[MS-001]]"
      processes: []
      rules: []
      order: 1
      size: S
      ---
      ## Ziel und Wert

      Die Story zeigt freie und gebuchte Termine an.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "order"
    And  stdout contains "ST-001"
    And  stdout contains "ST-002"

  @givn.modified @check-knowledge-base
  Scenario: A non-integer planning order is rejected
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      epic: "[[EP-001]]"
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: ["[[RULE-001]]"]
      order: erste
      size: S
      ---
      ## Ziel und Wert

      Die Story umfasst die Buchung eines freien Termins.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "field `order` must be an integer"

  @givn.added @check-knowledge-base
  Scenario: The kokomo command is hidden while the kokomo addon is disabled
    Given  a project root with givn/ initialised
    And  givn addon "kokomo" is "false"
    When  the user runs `givn --help`
    Then  the command exits 0
    And  stdout does not contain "  kokomo "
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stderr contains "unrecognized subcommand 'kokomo'"
    When  the user runs `givn kokomo status`
    Then  the command exits non-zero
    And  stderr contains "unrecognized subcommand 'kokomo'"
    When  the user runs `givn kokomo --help`
    Then  the command exits non-zero
    And  stderr contains "unrecognized subcommand 'kokomo'"

  @givn.modified @check-knowledge-base
  Scenario: A story dependency list must contain wikilinks
    Given  a kokomo-enabled project with a valid knowledge vault
    And  a knowledge record at "knowledge/stories/ST-001.md" with:
      """
      ---
      id: ST-001
      type: Story
      title: Einfache Terminbuchung
      description: Erste Story der Terminbuchung.
      owner: kokomo
      status: reviewed
      confidence: confirmed
      epic: "[[EP-001]]"
      milestone: "[[MS-001]]"
      processes: ["[[PROC-001]]"]
      rules: ["[[RULE-001]]"]
      depends_on: ["ST-002"]
      size: S
      ---
      ## Ziel und Wert

      Die Story umfasst die Buchung eines freien Termins.

      ## Definition of Done

      - Alle Akzeptanzkriterien laufen grün.
      """
    When  the user runs `givn kokomo check`
    Then  the command exits non-zero
    And  stdout contains "relation field `depends_on` for `Story` contains non-wikilink value `ST-002`"
