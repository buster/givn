# Vorlagen (Schritte 6 und 7)

Alle Records liegen unter `knowledge/`, der Dialogzustand unter `kokomo/state/`. Jeder Record trägt `id`, `type`, `title`, `description`, `owner`, `status`, `confidence` und typisierte Beziehungen als `[[Ziel-ID]]`-Wikilinks. Die Beispiele sind neutral und gehören zu keinem Projekt.

## epics/EP-<nr>-<slug>.md

Ein `Epic`-Record je Epic. Er ist führend für Inhalt, Strategie, Abhängigkeiten und Verweise auf seine Stories. Die kanonische Zugehörigkeit liegt am Story-Record (`STORY.epic`), nicht als `stories`-Feld am Epic.

`epics/EP-004-lieferplan.md`:

```markdown
---
id: EP-004
type: Epic
title: Lieferplanung für Disponenten
description: Der Disponent erhält aus den offenen Aufträgen einen Lieferplan für die Woche.
owner: kokomo
status: reviewed
confidence: confirmed
context: "[[BC-002]]"
goals: ["[[GOAL-002]]"]
---
# EP-004 Lieferplanung für Disponenten

## Kurzbeschreibung

Der Disponent erhält aus den offenen Aufträgen einen Lieferplan für die Woche, statt ihn von Hand zusammenzustellen.

## Nutzer und Ziele

- **Nutzer:** [[ACT-001]] Disponent
- **Ziele:** [[GOAL-002]] *Liefertermine verlässlich zusagen*

## Einordnung

- **Bounded Context:** [[BC-002]] Versand
- **Subdomäne:** [[SD-002]] Versand (`core`)
- **Strategie:** eigen. Begründung: Kernnutzen laut Vision 2.2, komplexes Regelwerk (RULE-010 bis RULE-016).

## Modell

- **Prozesse:** [[PROC-004]]
- **Commands / Policies:** [[CMD-010]] Lieferplan erzeugen, [[CMD-011]] Lieferung verschieben, [[POL-006]] Plan neu berechnen bei Auftragsänderung
- **Events:** [[EV-020]] bis [[EV-024]]
- **Read Models:** [[RM-005]] Wochenplan
- **Regeln:** [[RULE-010]] bis [[RULE-016]]

## Stories

- [[ST-003]] Grundplan ([[MS-001]])
- [[ST-004]] Anpassen ([[MS-002]])
- [[ST-005]] Automatisch ([[MS-999]])

Die kanonische Zugehörigkeit ist `STORY.epic` am Story-Record.

## Abhängigkeiten

- **Epics:** [[EP-001]] (Aufträge, BC-001) über [[IF-003]], [[CM-001]]
- **Übergangslösungen:** keine

## Grobe UX-Hinweise

- Wochenansicht mit Lieferungen je Tag, Knopf "Plan erzeugen"
- Verschieben per Ziehen (ab Story [[ST-004]])

## Out of Scope und Annahmen

- **Out of Scope:** Routenoptimierung (Vision 5.2, später)
- **Annahmen:** Eine Lieferung pro Auftrag (assumed, [[Q-031]])
```

**Generic-Epic (verkürzt):**

```markdown
---
id: EP-010
type: Epic
title: Anmeldung mit Identitätsdienst
description: Nutzer melden sich mit einem bestehenden Konto an.
owner: kokomo
status: draft
confidence: assumed
context: "[[BC-003]]"
goals: []
---
# EP-010 Anmeldung mit Identitätsdienst

- **Strategie:** Standardlösung integrieren (Identitätsdienst). Welche, entscheidet der Kunde ([[Q-032]]).
- **Stories:** [[ST-008]] Anmelden ([[MS-001]])
```

## stories/ST-<nr>-<slug>.md

Ein `Story`-Record je Story. Die Story ist die Einheit der späteren Feature Story; der Skill `feature-story` ergänzt denselben Record um story-eigene Body-Inhalte (Ziel/Wert, UX-Hinweise, Out of Scope/Annahmen, Definition of Done) und schreibt die `AcceptanceCriterion`-Records separat. Der Story-Body enthält keine Wikilinks und kopiert keine Fremdtexte. Gherkin-Szenarien liegen in Givn (`.feature` mit `@AC-*`-Tags), nicht im Vault.

`stories/ST-003-grundplan.md`:

```markdown
---
id: ST-003
type: Story
title: Grundplan
description: Disponent erzeugt auf Knopfdruck einen Wochenplan aus offenen Aufträgen.
owner: kokomo
status: reviewed
confidence: assumed
epic: "[[EP-004]]"
milestone: "[[MS-001]]"
processes: ["[[PROC-004]]"]
rules: ["[[RULE-010]]", "[[RULE-011]]"]
size: M
---
# ST-003 Grundplan

## Nutzen

Disponent erzeugt auf Knopfdruck einen Wochenplan aus offenen Aufträgen.

## Umfang

CMD-010, RULE-010, RULE-011, RM-005

## Bewusst ausgelassen

Verschieben, automatische Neuberechnung, Sonderfahrten

## Abhängigkeiten

- **Abhängig von:** ST-001 (Import der Aufträge)

## Risiko

fachlich: Regelwerk unvollständig ([[Q-030]])
```

**Strategie je Story:** Weicht eine Story von der Strategie des Epics ab (typisch: Übergangslösung in Story 1), steht das im Umfang mit `(Ü)` und unter "Bewusst ausgelassen" die spätere Ablösung.

**Stories im Überblick (generierte Sicht, nicht führend):**

| Story | Epic | Milestone | Nutzen | Umfang | Bewusst ausgelassen | Abhängig von | Größe | Risiko | Status |
|---|---|---|---|---|---|---|---|---|---|
| ST-003 Grundplan | EP-004 | MS-001 | Disponent erzeugt auf Knopfdruck einen Wochenplan aus offenen Aufträgen | CMD-010, RULE-010, RULE-011, RM-005 | Verschieben, automatische Neuberechnung, Sonderfahrten | ST-001 | M | fachlich: Regelwerk unvollständig (Q-030) | reviewed |
| ST-004 Anpassen | EP-004 | MS-002 | Disponent verschiebt Lieferungen, der Plan prüft die Regeln | CMD-011, RULE-012 bis RULE-014 | automatische Neuberechnung | ST-003 | M | gering | draft |
| ST-005 Automatisch | EP-004 | MS-999 | Plan rechnet bei Auftragsänderung selbst neu | POL-006, RULE-015, RULE-016 | – | ST-004, ST-009 | S | gering | draft |

## goals/GOAL-<nr>-<slug>.md

Ziele liegen als eigene `Goal`-Records vor. `Goal.vision` gibt es nicht; der Visionsbezug steht im Body.

```markdown
---
id: GOAL-002
type: Goal
title: Liefertermine verlässlich zusagen
description: Liefertermine werden zuverlässig zugesagt und eingehalten.
owner: kokomo
status: reviewed
confidence: confirmed
metric: Liefertreue mindestens 98 %
---
# GOAL-002 Liefertermine verlässlich zusagen

- **Vision:** Abschnitt 2.2
- **Erfolgsmaß:** Liefertreue mindestens 98 % (`metric`); ohne Beleg `assumed` und als `Q` erfasst.
```

## milestones/MS-<nr>-<slug>.md

`Release` ist ausgelieferten Produktversionen vorbehalten. Roadmap-Inkremente heißen `Milestone` (`MS-*`).

`milestones/MS-001-mvp.md`:

```markdown
---
id: MS-001
type: Milestone
title: MVP
description: Erste durchgängige Lieferplanung vom Auftrag bis zum Wochenplan.
owner: kokomo
status: reviewed
confidence: assumed
goals: ["[[GOAL-001]]", "[[GOAL-002]]"]
---
# MS-001 MVP

- **Ziel:** Ein Disponent plant eine Woche vom erfassten Auftrag bis zum Lieferplan.
- **Lernziel:** Verstehen Disponenten den erzeugten Plan und vertrauen sie ihm?
- **Walking Skeleton:** [[PROC-001]] → [[PROC-002]] → [[PROC-004]] → [[PROC-006]]
- **Inhalt:** [[ST-008]], [[ST-001]], [[ST-003]], [[ST-006]] (Reihenfolge siehe Feature Map)
- **Übergangslösungen:** Aufträge per Import statt Erfassungsmaske ([[ST-001]] (Ü))
- **Bewusst ausgelassen:** Verschieben ([[ST-004]]), Benachrichtigungen ([[ST-010]]), Auswertungen ([[EP-009]])
- **Risiken:** Regelwerk der Lieferplanung unvollständig ([[Q-030]])
```

Weitere Milestones: `MS-002` (Anpassen im Alltag), `MS-999` "Später" (Vision-Erweiterungen 5.1 bis 5.3 ohne Stories).

## Feature Map und Roadmap (generierte Sichten)

Feature Map und Roadmap werden aus den `GOAL`-, `MS`-, `EP`- und `ST`-Records erzeugt und nie von Hand gepflegt. Bei Abweichung gelten die Records.

### Feature Map (Tabelle)

````markdown
| | BC-003 Benutzerkonto | BC-001 Bestellwesen | BC-002 Versand | BC-002 Versand |
|---|---|---|---|---|
| **Backbone** | PROC-001 Anmelden | PROC-002 Auftrag erfassen | PROC-004 Lieferplan erzeugen | PROC-006 Plan ansehen |
| **MS-001 MVP** | ST-008 Anmelden | ST-001 Import (Ü) | **ST-003 Grundplan** | **ST-006 Wochenansicht** |
| **MS-002** | | ST-002 Erfassungsmaske | **ST-004 Anpassen** | |
| **MS-999 später** | | | **ST-005 Automatisch** | ST-007 Export (a) |
````

Spalten: Backbone (Prozesse in Nutzerreihenfolge, gruppiert nach Bounded Context). Zeilen: Milestones. Zellen: Stories. **Fett** = Core, (Ü) = Übergangslösung, (a) = Annahme.

### Epics (Tabelle)

| ID | Epic | BC | Art | Strategie | Stories | Status |
|---|---|---|---|---|---|---|
| EP-001 | Aufträge erfassen | BC-001 | Supporting | eigen einfach | 2 | reviewed |
| EP-004 | Lieferplanung für Disponenten | BC-002 | Core | eigen | 3 | reviewed |
| EP-010 | Anmeldung mit Identitätsdienst | BC-003 | Generic | Standardlösung | 1 | draft |

### Abhängigkeiten (Mermaid)

```mermaid
flowchart LR
  subgraph MS001["MS-001 MVP"]
    ST008["ST-008 Anmelden"]:::generic
    ST001["ST-001 Import (Ü)"]:::uebergang
    ST003["ST-003 Grundplan"]:::core
    ST006["ST-006 Wochenansicht"]:::core
  end
  subgraph MS002["MS-002"]
    ST002["ST-002 Erfassungsmaske"]:::supporting
    ST004["ST-004 Anpassen"]:::core
  end
  ST001 --> ST003
  ST003 --> ST006
  ST003 --> ST004
  ST001 --> ST002

  classDef core stroke-width:3px
  classDef supporting stroke-width:1px
  classDef generic stroke-width:1px,opacity:0.7
  classDef uebergang stroke-dasharray:5 5
```

### Roadmap (generierte Tabellen)

#### Ziele

| ID | Ziel | Vision | Status / Confidence |
|---|---|---|---|
| GOAL-001 | Aufträge an einem Ort erfassen | 2.1 | reviewed / confirmed |
| GOAL-002 | Liefertermine verlässlich zusagen | 2.2 | reviewed / confirmed |
| GOAL-003 | Einfache Bedienung (gilt für alle Epics) | 3 | reviewed / assumed |

#### Strategie je Subdomäne

| Subdomäne | Art | Strategie | Konsequenz für die Planung |
|---|---|---|---|
| SD-002 Versand | Core | eigen | früh ins MVP, mehrere Stories, höchste Sorgfalt in der Spezifikation |
| SD-001 Bestellwesen | Supporting | eigen einfach | so viel wie der Fluss braucht, wenige Stories |
| SD-003 Benutzerkonto | Generic | Standardlösung | Anbindung im MVP, Auswahl durch den Kunden (Q-032) |

#### Kriterien

Reihenfolge nach Gewicht (RE, Runde 4): 1. Ziel-Beitrag, 2. Risiko und Lernziel, 3. Abhängigkeit, 4. Aufwand. Core-Anteil als Tiebreaker.

#### Ausgeschlossen

| Command / Policy | Grund | Entscheidung |
|---|---|---|
| CMD-030 Archivieren | kein Ziel, Vision nennt es nicht | RE Runde 2 |

#### Verworfen

| ID | Epic | Grund |
|---|---|---|
| EP-007 | Aufträge löschen | aufgegangen in EP-001; `status: deprecated` (Runde 2) |

## questions/Q-<nr>-<slug>.md

```markdown
---
id: Q-032
type: Question
title: Gibt es einen Anmeldedienst, den Sie schon nutzen?
description: Offene Frage zur Standardlösung für EP-010.
owner: shared
status: open
confidence: assumed
addressee: customer
assumption: Ja, vorhandener Firmendienst.
affects: ["[[EP-010]]", "[[ST-008]]"]
---
Frage an den Kunden, ohne DDD- und Planungsjargon.
```

## kokomo/state/feature-map.yaml

```yaml
schritt6: in_arbeit          # in_arbeit | abgeschlossen
schritt7: offen
modus: neu                   # neu | neuplanung
runde: 3
rundenstatus:
  1: reviewed
  2: reviewed
  3: in_arbeit
  4: offen
  5: offen
aktuelle_frage:
  thema: "Stories EP-004"
  anlass: [EP-004, CMD-010, POL-006]
  nachfragen_gestellt: 1     # höchstens 2 je Thema
frageschlange:               # intern, nach Wirkung sortiert, nicht dem RE zeigen
  - {thema: "Stories EP-006", anlass: [EP-006], art: core}
  - {thema: "Supporting-Epics mit einer Story", anlass: [EP-001, EP-008], art: sammelvorschlag}
backbone:                    # Ergebnis Runde 1, Nutzerreihenfolge
  - {proc: PROC-001, bc: BC-003, rolle: rand}
  - {proc: PROC-002, bc: BC-001, rolle: fluss}
  - {proc: PROC-004, bc: BC-002, rolle: fluss}
ziele:
  - {goal: GOAL-001, text: "Aufträge an einem Ort erfassen", visionsabschnitt: "2.1", confidence: confirmed}
erweiterungen: {aufnehmen: true, milestone: MS-999, mit_stories: false}
epics:                       # Entwurf (nach Freigabe in epics/)
  - id: EP-004
    titel: Lieferplanung für Disponenten
    bc: BC-002
    art: core
    strategie: eigen
    stories:
      - {id: ST-003, name: Grundplan, umfang: [CMD-010, RULE-010], abhaengig: [ST-001], groesse: M}
kriterien: [ziel, risiko_lernziel, abhaengigkeit, aufwand]   # Runde 4, nach Gewicht
milestones:                  # Entwurf Runde 4
  - {id: MS-001, name: MVP, ziel: "...", lernziel: "...", stories: [ST-008, ST-001, ST-003]}
ausgeschlossen:
  - {id: CMD-030, grund: "kein Ziel"}
befunde_vorschritte:         # fehlende Commands, Regeln, Kontexte
  - {befund: "Regel für Sonderfahrten fehlt", schritt: 3, q: Q-030}
offene_fragen: [Q-030, Q-032]
entscheidungen:
  - datum: 2026-11-27
    runde: 2
    entscheidung: "PROC-004 wird in EP-001 (BC-001) und EP-004 (BC-002) geteilt"
    bezug: [EP-001, EP-004]
zwischenstand: |
  Freitext: aktuelle Zusammenfassung, noch nicht geschriebene Änderungen
```
