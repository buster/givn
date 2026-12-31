@givn.delta @check-knowledge-base
Feature: check-knowledge-base

  @givn.modified @check-knowledge-base
  Scenario: A change-implemented story passes when its acceptance criteria have tagged scenarios
    Given  a knowledge-enabled project with a valid knowledge vault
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
    When  the user runs `givn knowledge check`
    Then  the command exits 0
    And  stdout contains "knowledge base valid"

  @givn.added @check-knowledge-base
  Scenario: Planning schema fields on Process, Story, and Decision pass validation
    Given  a knowledge-enabled project with a valid knowledge vault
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
    When  the user runs `givn knowledge check`
    Then  the command exits 0
    And  stdout contains "knowledge base valid"

  @givn.added @check-knowledge-base
  Scenario: A leftover kokomo state directory is rejected
    Given  a knowledge-enabled project with a valid knowledge vault
    And  the path "kokomo/state" is a directory
    When  the user runs `givn knowledge check`
    Then  the command exits non-zero
    And  stdout contains "kokomo/state"

  @givn.added @check-knowledge-base
  Scenario: A change implementing a draft story is rejected
    Given  a knowledge-enabled project with a valid knowledge vault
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
    When  the user runs `givn knowledge check`
    Then  the command exits non-zero
    And  stdout contains "ST-001"
    And  stdout contains "draft"

  @givn.added @check-knowledge-base
  Scenario: A change implementing an approved story with a draft upstream dependency is rejected
    Given  a knowledge-enabled project with a valid knowledge vault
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
    When  the user runs `givn knowledge check`
    Then  the command exits non-zero
    And  stdout contains "ST-002"
    And  stdout contains "draft"

  @givn.added @check-knowledge-base
  Scenario: A cycle in story dependencies is rejected
    Given  a knowledge-enabled project with a valid knowledge vault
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
    When  the user runs `givn knowledge check`
    Then  the command exits non-zero
    And  stdout contains "cycle"
    And  stdout contains "ST-001"
    And  stdout contains "ST-002"

  @givn.added @check-knowledge-base
  Scenario: A reviewed record referencing a deprecated target is rejected
    Given  a knowledge-enabled project with a valid knowledge vault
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
    When  the user runs `givn knowledge check`
    Then  the command exits non-zero
    And  stdout contains "ST-001"
    And  stdout contains "EP-001"
    And  stdout contains "deprecated"

  @givn.added @check-knowledge-base
  Scenario: Duplicate story order within the same milestone is rejected
    Given  a knowledge-enabled project with a valid knowledge vault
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
    When  the user runs `givn knowledge check`
    Then  the command exits non-zero
    And  stdout contains "order"
    And  stdout contains "ST-001"
    And  stdout contains "ST-002"

  @givn.added @check-knowledge-base
  Scenario: A non-integer planning order is rejected
    Given  a knowledge-enabled project with a valid knowledge vault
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
    When  the user runs `givn knowledge check`
    Then  the command exits non-zero
    And  stdout contains "field `order` must be an integer"

  @givn.added @check-knowledge-base
  Scenario: A story dependency list must contain wikilinks
    Given  a knowledge-enabled project with a valid knowledge vault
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
    When  the user runs `givn knowledge check`
    Then  the command exits non-zero
    And  stdout contains "relation field `depends_on` for `Story` contains non-wikilink value `ST-002`"
