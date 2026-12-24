# Vorlagen (Feature Story)

Alle Dateien liegen unter `knowledge/`. Die Beispiele sind neutral und gehören zu keinem Projekt.

## Dialogvorlagen (Stapelfreigabe)

Drei Nachrichtentypen tragen die Freigaben einer Stufe. Spalten kurz halten, damit die Tabelle im Terminal lesbar bleibt. Unter jedem Stapel steht die Tabelle `Bezüge` mit dem Inhalt aller genannten IDs (Dialogregel "IDs immer mit Inhalt"). In den Beispielen unten ist sie nur bei der Entscheidungsvorlage ausgeschrieben.

### Entscheidungsvorlage (Runde 1)

```markdown
F-004.1 · Runde 1 · Entscheidungsvorlage, 6 Positionen (2 ⚑)

| # | Thema | Vorschlag | Grund | ⚑ |
|---|---|---|---|---|
| E1 | Zugang | nur Disponent, nur Aufträge seines Standorts | wie F-001.1 (INV-004) | |
| E2 | Woche | genau eine Kalenderwoche je Plan | RULE-010 | |
| E3 | Ohne Lieferadresse | Auftrag übersprungen, Hinweis am Auftrag | RULE-011 offen | ⚑ |
| E4 | Leerer Plan | Wochenplan mit Hinweis "keine Lieferungen" | wie RM-002 | |
| E5 | Ausfall IF-003 | a) kein Plan, Hinweis · b) Plan aus letztem Stand | nicht geregelt | ⚑ |
| E6 | Out of Scope | Verschieben (F-004.2), Neuberechnung (F-004.3) | Feature-Datei | |

Übernommen: DEF-003, DEF-007, CM-001, TERM-012, TERM-013
Modell: CMD-010 · EV-020 · RM-005 · AGG-003 · IF-003

| ID | Inhalt |
|---|---|
| INV-004 | Disponent sieht nur Aufträge seines Standorts |
| RULE-010 | Ein Lieferplan umfasst genau eine Kalenderwoche |
| RULE-011 | Aufträge ohne Lieferadresse werden nicht eingeplant (offen) |
| RM-002 | Tagesübersicht, zeigt leeren Tag mit Hinweis |
| DEF-003 | Lieferadresse: Text, Pflicht am Auftrag |
| DEF-007 | Kalenderwoche: 1 bis 53 |
| CM-001 | Versand ← Bestellwesen, Customer/Supplier |
| TERM-012 | Lieferplan: geplante Lieferungen einer Woche |
| TERM-013 | Auftrag: Bestellung eines Kunden, im Versand nur lesend |
| CMD-010 | Lieferplan erzeugen |
| EV-020 | Lieferplan erzeugt |
| RM-005 | Wochenplan |
| AGG-003 | Lieferplan |
| IF-003 | Aufträge aus dem Bestellwesen lesen |

Freigeben? `ok` · `ok außer E3` · `E5: b, Rest ok`
```

### Szenarienkatalog (Runde 2)

```markdown
F-004.1 · Runde 2 · Szenarienkatalog, 8 Szenarien (Core)

| SC | Titel | Einheit | prüft | Art | ⚑ |
|---|---|---|---|---|---|
| 01 | Wochenplan enthält alle offenen Aufträge | CMD-010 | RULE-010 | Erfolg | |
| 02 | Auftrag ohne Lieferadresse wird übersprungen | CMD-010 | RULE-011 | Verletzung | ⚑ |
| 03 | Plan für zweite Woche wird abgelehnt | CMD-010 | RULE-010 | Verletzung | |
| 04 | Disponent anderen Standorts sieht keine Aufträge | CMD-010 | INV-004 | Berechtigung | |
| 05 | Wochenplan zeigt Lieferungen je Tag | RM-005 | | Erfolg | |
| 06 | Leerer Wochenplan mit Hinweis | RM-005 | | leer | |
| 07 | Bestellwesen nicht erreichbar, kein Plan | IF-003 | | Fehler | ⚑ |
| 08 | Aufträge werden aus dem Bestellwesen gelesen | IF-003 | | Erfolg | |

Abdeckung: alle Commands, Invarianten, Read Models und Schnittstellen abgedeckt · ergänzt: SC-03 (RULE-010 Verletzung)

Freigeben? `ok` · `ok außer SC-07` · `SC-02 zeigen`
```

### Gate-Übersicht (Runde 3)

```markdown
F-004.1 · Runde 3 · Gate

Story: 8 Szenarien, 3 Regeln (1 neu: INV-031), 2 Annahmen gebündelt in Q-034, Sprachprüfung ok (1 Korrektur)
Gate: Abdeckung vollständig · selbsttragend bis auf G1 · keine blocked-Frage

| # | Befund | Vorschlag | ⚑ |
|---|---|---|---|
| G1 | Hinweistext bei fehlender Lieferadresse fehlt | "Lieferadresse fehlt bei Auftrag <Nr>" | ⚑ |
| G2 | SC-05 braucht Beispieldaten für zwei Tage | Montag zwei, Mittwoch eine Lieferung | |

Story freigeben (approved)? `ok` · `ok außer G1` · `Story zeigen`
```

Ohne Befunde entfällt die Tabelle, und die Gate-Übersicht schließt direkt mit der Freigabefrage.

## features/F-<nr>-<kurzname>/F-<nr>.<n>-<stufenname>.md

> **Im integrierten Modus:** Die Story liegt im Body von `knowledge/stages/F-*.md`. Die Abschnitte dieser Vorlage bleiben verbindlich; Gherkin-Blöcke werden nicht in den Vault kopiert, sondern als `SC-*`-Records geführt und von Givn in `givn/specs/` als `.feature` gepflegt. Die Abdeckungstabelle wird aus den Szenario-Records erzeugt.

Eine Datei je Ausbaustufe, im Ordner des Features. Die Story ist führend für Details und Szenarien der Stufe. Umfang, Release, Reihenfolge und Abhängigkeiten stehen in der Feature-Datei und werden hier nicht verändert.

`features/F-004-lieferplan/F-004.1-grundplan.md`:

````markdown
---
id: F-004.1
status: draft            # draft | reviewed | approved | blocked
source: [Spezifikation]
confidence: assumed      # confirmed nur, wenn alle Annahmen bestätigt oder entfallen sind
bc: BC-002
art: core                # core | supporting | generic
release: REL-001
feature: F-004
links: [GOAL-002, ACT-001, PROC-004, CMD-010, RM-005, RULE-010, RULE-011, IF-003, Q-030]
---
# F-004.1 Grundplan

## Ziel und Wert

- **Nutzer:** ACT-001 Disponent
- **Nutzen:** Der Disponent erzeugt auf Knopfdruck einen Wochenplan aus den offenen Aufträgen, statt ihn von Hand zusammenzustellen.
- **Ziel:** GOAL-002 *Liefertermine verlässlich zusagen* (Vision 2.2)
- **Baut auf:** F-001.1 (Aufträge liegen vor)

## Bounded Context und Sprache

- **Kontext:** BC-002 Versand (Subdomäne SD-002, Core)

| TERM | Begriff | Code-Name | Hinweis |
|---|---|---|---|
| TERM-012 | Lieferplan | `deliveryPlan` | |
| TERM-013 | Auftrag | `order` | im BC Versand nur lesend |

## Domänenmodell-Ausschnitt

| ID | Art | Name | Bemerkung |
|---|---|---|---|
| CMD-010 | Command | Lieferplan erzeugen | Auslöser: ACT-001 |
| EV-020 | Event | Lieferplan erzeugt | |
| RM-005 | Read Model | Wochenplan | Inhalt: Lieferungen je Tag |
| AGG-003 | Aggregate | Lieferplan | |

**Felder** (aus F-004 und `definitions.md`):

| Feld | Einheit / Wertebereich | Pflicht | Quelle |
|---|---|---|---|
| Kalenderwoche | 1 bis 53 | ja | DEF-007 |
| Lieferadresse | Text | ja (am Auftrag) | DEF-003 |

**Regeln und Invarianten:**

| ID | Regel | Quelle | Confidence |
|---|---|---|---|
| RULE-010 | Ein Lieferplan umfasst genau eine Kalenderwoche. | rules.md | confirmed |
| RULE-011 | Aufträge ohne Lieferadresse werden nicht eingeplant. | rules.md | assumed (Q-030) |

## Szenarien

### CMD-010 Lieferplan erzeugen

```gherkin
Feature: Lieferplan erzeugen (F-004.1)

  @SC-004.1-01 @CMD-010
  Scenario: Wochenplan aus offenen Aufträgen
    Given es gibt drei offene Aufträge mit Lieferadresse
    When der Disponent den Lieferplan für Kalenderwoche 12 erzeugt
    Then enthält der Wochenplan alle drei Aufträge
    And der Wochenplan ist dem Disponenten sichtbar

  @SC-004.1-02 @CMD-010 @RULE-011 @assumed
  Scenario: Auftrag ohne Lieferadresse wird nicht eingeplant
    Given es gibt einen offenen Auftrag ohne Lieferadresse
    When der Disponent den Lieferplan für Kalenderwoche 12 erzeugt
    Then wird der Auftrag nicht eingeplant
    And der Disponent erhält den Hinweis, dass die Lieferadresse fehlt
```

### RM-005 Wochenplan

```gherkin
  @SC-004.1-03 @RM-005
  Scenario: Leerer Wochenplan
    Given es gibt keine offenen Aufträge
    When der Disponent den Wochenplan öffnet
    Then sieht er den Hinweis, dass keine Lieferungen geplant sind
```

## Schnittstellen

| IF | Gegenstelle | Richtung | Beziehung (CM) | Verhalten bei Fehler |
|---|---|---|---|---|
| IF-003 | BC-001 Bestellwesen | lesend (Aufträge) | CM-001 Customer/Supplier | Plan wird nicht erzeugt, Hinweis an den Disponenten (SC-004.1-07) |

## UX-Hinweise

- Wochenansicht mit Lieferungen je Tag, Knopf "Plan erzeugen"
- Fehlende Lieferadresse wird beim betroffenen Auftrag genannt

## Out of Scope und Annahmen

- **Out of Scope (diese Stufe):** Verschieben von Lieferungen (F-004.2), automatische Neuberechnung (F-004.3), Routenoptimierung
- **Annahmen:** Aufträge ohne Lieferadresse werden übersprungen statt abgelehnt (assumed, Q-030)

## Definition of Done

- [ ] Alle Szenarien dieser Datei laufen und sind grün.
- [ ] Nichts aus "Out of Scope" ist gebaut.
- [ ] Begriffe und Code-Namen entsprechen dem Glossar (siehe Tabelle oben).
- [ ] Annahmen mit `@assumed` sind mit dem RE geklärt oder bewusst akzeptiert.

## Abdeckung

Erzeugt aus den Szenarien, nie von Hand gepflegt.

| Element | Szenarien | Hinweis |
|---|---|---|
| CMD-010 | SC-004.1-01, SC-004.1-02 | |
| RULE-010 | SC-004.1-01 | |
| RULE-011 | SC-004.1-02 | assumed |
| RM-005 | SC-004.1-03 | |
| IF-003 | SC-004.1-07 | |
````

**Hinweis zu Generic-Stufen:** Abschnitt "Domänenmodell-Ausschnitt" nennt die Anbindung (Dienst, Daten, die ausgetauscht werden). Die Szenarien beschränken sich auf Erfolg, Fehler und Nichtverfügbarkeit der Integration.

**Hinweis zu Übergangslösungen:** Szenarien tragen den Tag `@uebergang` und im Abschnitt "Out of Scope" steht die spätere Ablösung (Stufe und Release).

## features/F-<nr>-<kurzname>/F-<nr>-<kurzname>.md (Nachführung)

Beim Freigeben einer Story führt der Skill in der Feature-Datei **nur** zwei Stellen nach:

```yaml
stufen:
  F-004.1: {release: REL-001, reihenfolge: 3, groesse: M, status: reviewed, story: approved}
```

```markdown
## Feature Stories

| Stufe | Story | Status |
|---|---|---|
| F-004.1 | [F-004.1-grundplan.md](F-004.1-grundplan.md) | approved |
```

## open-questions.md

Wie in den Vorschritten. In `Betrifft` stehen `F-xxx.n`, `SC`-IDs, ggf. `RULE`. Fragen an den Kunden ohne DDD- und Gherkin-Jargon.

```markdown
| Q-034 | Was soll passieren, wenn bei einem Auftrag die Lieferadresse fehlt: soll der Auftrag trotzdem im Plan erscheinen? | Kunde | Auftrag erscheint nicht, Hinweis an den Disponenten | F-004.1, SC-004.1-02 | offen | |
```

## _state/feature-story.yaml

```yaml
modus: neu                   # neu | aenderung
aktuelle_stufe: F-004.1
runde: 2                     # 1 Entscheidungsvorlage | 2 Szenarienkatalog | 3 Gate
session_stufen: [F-004.1]    # in dieser Session bearbeitete Stufen (höchstens drei)
stufen:
  F-004.1: {status: in_arbeit, runde: 2}
  F-004.2: {status: offen}
aktuelle_frage:              # offene Weiche, Ausnahme oder Stapel
  art: ausnahme              # weiche | ausnahme | stapel
  thema: "SC-07 Ausfall Bestellwesen"
  anlass: [IF-003, SC-004.1-07]
  nachfragen_gestellt: 0     # höchstens 2 je Weiche oder Ausnahme
frageschlange:               # intern, nicht dem RE zeigen
  weichen: []
  ausnahmen: [SC-004.1-07]   # vom RE mit "außer" herausgegriffen, noch offen
vorlage:                     # Entscheidungsvorlage der Stufe (E-Nummern gelten nur in der Stufe)
  - {nr: E3, thema: "Ohne Lieferadresse", vorschlag: "übersprungen, Hinweis", flag: true, status: angenommen, q: Q-034}
  - {nr: E5, thema: "Ausfall IF-003", vorschlag: "a) kein Plan, Hinweis", flag: true, status: geaendert, ergebnis: "b) Plan aus letztem Stand", q: Q-034}
luecken:                     # Ergebnis Lückeninventur und Entscheidungen (aus Vorlage und Weichen)
  - {luecke: "Regel für Auftrag ohne Lieferadresse", entscheidung: "übersprungen, Hinweis", q: Q-034, confidence: assumed}
szenarien:                   # Katalog (Gherkin steht nach Runde 3 im Entwurf)
  - {id: SC-004.1-01, titel: "Wochenplan enthält alle offenen Aufträge", ziel: [CMD-010, RULE-010], art: erfolg, status: angenommen}
  - {id: SC-004.1-07, titel: "Bestellwesen nicht erreichbar, kein Plan", ziel: [IF-003], art: fehler, assumed: true, status: ausnahme}
gate_befunde: []             # G-Nummern der Gate-Übersicht mit Status
abdeckung_luecken: []        # Commands, Policies, Invarianten ohne Szenario
befunde_feature_map: []      # z. B. {stufe: F-004.1, befund: "trägt zwei Nutzen", status: gemeldet}
offene_fragen: [Q-034]
entscheidungen:
  - datum: 2026-11-30
    runde: 1
    entscheidung: "Aufträge ohne Lieferadresse werden übersprungen (E3, Stapel angenommen)"
    bezug: [F-004.1, RULE-011]
sprachpruefungen:            # jede Prüfung, auch ohne Befund
  - {datum: 2026-11-30, stufe: F-004.1, runde: 1, dateien: [_state/entwurf-F-004.1.md], korrekturen: 0, fragen: 0, ergebnis: ok}
uebergabe:                   # trägt die Wiederaufnahme in einer neuen Session allein
  naechste_stufe: F-004.2
  einstiegssatz: "Starte feature-story für F-004.2."
  stand: "F-004.1 freigegeben (approved), 14 Szenarien, Q-034 offen mit Annahme."
  hinweise:                  # Entscheidungen und Eigenheiten, die die nächste Stufe braucht
    - "Aufträge ohne Lieferadresse werden übersprungen, nicht abgelehnt (Q-034, assumed)."
    - "Hinweistexte sprechen den Disponenten mit Sie an."
  offene_punkte: [Q-034]
zwischenstand: |
  Freitext: aktuelle Zusammenfassung, noch nicht geschriebene Änderungen
```
