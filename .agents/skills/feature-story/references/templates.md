# Vorlagen (Feature Story)

Alle Records liegen unter `knowledge/`, der Dialogzustand unter `kokomo/state/`. Die Beispiele sind neutral und gehören zu keinem Projekt. Knowledge-Records tragen `id`, `type`, `title`, `description`, `owner`, `status`, `confidence` und typisierte Relationen als `[[Ziel-ID]]`-Wikilinks.

Die Knowledge-Records heißen `Epic` (`EP-*`), `Story` (`ST-*`, früher Ausbaustufe/Stage), `AcceptanceCriterion` (`AC-*`, früher Scenario) und `Milestone` (`MS-*`, früher Release); der Skill- und Workflowname `feature-story` bleibt, Gherkin-Szenarien (`Scenario:`) bleiben Gherkin-Begriffe.

## Dialogvorlagen (Stapelfreigabe)

Drei Nachrichtentypen tragen die Freigaben einer Story. Spalten kurz halten, damit die Tabelle im Terminal lesbar bleibt. Unter jedem Stapel steht die Tabelle `Bezüge` mit dem Inhalt aller genannten IDs (Dialogregel "IDs immer mit Inhalt"). In den Beispielen unten ist sie nur bei der Entscheidungsvorlage ausgeschrieben.

### Entscheidungsvorlage (Runde 1)

```markdown
ST-003 · Runde 1 · Entscheidungsvorlage, 6 Positionen (2 ⚑)

| # | Thema | Vorschlag | Grund | ⚑ |
|---|---|---|---|---|
| E1 | Zugang | nur Disponent, nur Aufträge seines Standorts | wie ST-001 (INV-004) | |
| E2 | Woche | genau eine Kalenderwoche je Plan | RULE-010 | |
| E3 | Ohne Lieferadresse | Auftrag übersprungen, Hinweis am Auftrag | RULE-011 offen | ⚑ |
| E4 | Leerer Plan | Wochenplan mit Hinweis "keine Lieferungen" | wie RM-002 | |
| E5 | Ausfall IF-003 | a) kein Plan, Hinweis · b) Plan aus letztem Stand | nicht geregelt | ⚑ |
| E6 | Out of Scope | Verschieben (ST-004), Neuberechnung (ST-005) | Epic-/Story-Record | |

Übernommen: TERM-003, TERM-007, CM-001, TERM-012, TERM-013
Modell: CMD-010 · EV-020 · RM-005 · AGG-003 · IF-003

| ID | Inhalt |
|---|---|
| INV-004 | Disponent sieht nur Aufträge seines Standorts |
| RULE-010 | Ein Lieferplan umfasst genau eine Kalenderwoche |
| RULE-011 | Aufträge ohne Lieferadresse werden nicht eingeplant (offen) |
| RM-002 | Tagesübersicht, zeigt leeren Tag mit Hinweis |
| TERM-003 | Lieferadresse: Datenfeld am Term, Text, Pflicht am Auftrag |
| TERM-007 | Kalenderwoche: Datenfeld am Term, 1 bis 53 |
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

### Akzeptanzkriterien-Katalog (Runde 2)

```markdown
ST-003 · Runde 2 · Akzeptanzkriterien-Katalog, 8 AcceptanceCriteria (Core)

| AC | Titel / Akzeptanzintention | Einheit | prüft | Art | ⚑ |
|---|---|---|---|---|---|
| AC-001 | Wochenplan enthält alle offenen Aufträge | CMD-010 | RULE-010 | Erfolg | |
| AC-002 | Auftrag ohne Lieferadresse wird übersprungen | CMD-010 | RULE-011 | Verletzung | ⚑ |
| AC-003 | Plan für zweite Woche wird abgelehnt | CMD-010 | RULE-010 | Verletzung | |
| AC-004 | Disponent anderen Standorts sieht keine Aufträge | CMD-010 | INV-004 | Berechtigung | |
| AC-005 | Wochenplan zeigt Lieferungen je Tag | RM-005 | | Erfolg | |
| AC-006 | Leerer Wochenplan mit Hinweis | RM-005 | | leer | |
| AC-007 | Bestellwesen nicht erreichbar, kein Plan | IF-003 | | Fehler | ⚑ |
| AC-008 | Aufträge werden aus dem Bestellwesen gelesen | IF-003 | | Erfolg | |

Abdeckung: alle Commands, Invarianten, Read Models und Schnittstellen abgedeckt · ergänzt: AC-003 (RULE-010 Verletzung)

Freigeben? `ok` · `ok außer AC-007` · `AC-002 zeigen`
```

Art und ⚑ sind Dialog-/State-Metadaten. Die `AcceptanceCriterion`-Records führen kein `kind` und kein `assumed`; `@assumed` bleibt ein Gherkin-Tag. Der AC-Titel muss nicht mit dem Titel eines Gherkin-Szenarios übereinstimmen; mehrere Gherkin-Szenarien dürfen denselben `@AC-*`-Tag tragen.

### Gate-Übersicht (Runde 3)

```markdown
ST-003 · Runde 3 · Gate

Story: 8 AcceptanceCriteria, 3 Regeln (1 neu: INV-031), 2 Annahmen gebündelt in Q-034, Sprachprüfung ok (1 Korrektur)
Gate: Abdeckung vollständig · selbsttragend bis auf G1 · keine blocked-Frage

| # | Befund | Vorschlag | ⚑ |
|---|---|---|---|
| G1 | Hinweistext bei fehlender Lieferadresse fehlt | "Lieferadresse fehlt bei Auftrag <Nr>" | ⚑ |
| G2 | AC-005 braucht Beispieldaten für zwei Tage | Montag zwei, Mittwoch eine Lieferung | |

Story freigeben (approved)? `ok` · `ok außer G1` · `Story zeigen`
```

Ohne Befunde entfällt die Tabelle, und die Gate-Übersicht schließt direkt mit der Freigabefrage.

## acceptance-criteria/AC-<nr>-<slug>.md

Ein `AcceptanceCriterion`-Record je Akzeptanzkriterium. Die ID ist flach (`AC-*`, z. B. `AC-001`), stabil und nicht an die Story-ID gekoppelt.

`acceptance-criteria/AC-002-auftrag-ohne-lieferadresse.md`:

```markdown
---
id: AC-002
type: AcceptanceCriterion
title: Auftrag ohne Lieferadresse wird übersprungen
description: Ein offener Auftrag ohne Lieferadresse wird beim Erzeugen des Wochenplans nicht eingeplant; der Disponent erhält einen Hinweis.
owner: kokomo
status: approved
confidence: assumed
story: "[[ST-003]]"
verifies: ["[[RULE-011]]"]
uses: ["[[CMD-010]]"]
---
Aufträge ohne Lieferadresse werden beim Erzeugen des Wochenplans übersprungen und mit einem Hinweis am Auftrag gemeldet.
```

- **Kein `kind`, kein `assumed`:** Art und Annahme sind Dialog-/State-Metadaten; Annahmen bleiben als `@assumed` im Gherkin-Szenario markiert.
- **1:n zu Gherkin-Szenarien:** Mehrere Gherkin-Szenarien dürfen denselben `@AC-*`-Tag tragen; der AC-Titel muss nicht mit einem Gherkin-Titel übereinstimmen. Die ausführbaren Gherkin-Szenarien liegen in Givn unter `givn/specs/`; es gibt keine zweite Gherkin-Kopie im Vault.
- **Relationen im AC-Record:** Gherkin trägt nur `@AC-*`; Relations-Tags (`@RULE-*`, `@CMD-*`, `@POL-*`, `@RM-*`, `@IF-*`) sind unzulässig. `verifies` trägt die Rule-IDs, `uses` die Command-, Policy-, ReadModel- und Interface-IDs.

## stories/ST-<nr>-<slug>.md

Ein `Story`-Record je Story. Er ist führend für Details und AcceptanceCriteria-Verweise der Story; Umfang, Milestone, Reihenfolge und Abhängigkeiten stehen aus dem Feature-Map-Step im selben Record und werden hier nicht verändert. Der Story-Body dupliziert weder Akzeptanzintentionen noch eine Abdeckungstabelle und enthält keinen Gherkin-Block.

`stories/ST-003-grundplan.md`:

````markdown
---
id: ST-003
type: Story
title: Grundplan
description: Disponent erzeugt auf Knopfdruck einen Wochenplan aus offenen Aufträgen.
owner: kokomo
status: draft            # draft | reviewed | approved | deprecated
confidence: assumed      # confirmed nur, wenn alle Annahmen bestätigt oder entfallen sind
epic: "[[EP-004]]"
milestone: "[[MS-001]]"
processes: ["[[PROC-004]]"]
rules: ["[[RULE-010]]", "[[RULE-011]]"]
size: M
---
# ST-003 Grundplan

## Ziel und Wert

- **Nutzer:** [[ACT-001]] Disponent
- **Nutzen:** Der Disponent erzeugt auf Knopfdruck einen Wochenplan aus den offenen Aufträgen, statt ihn von Hand zusammenzustellen.
- **Ziel:** [[GOAL-002]] *Liefertermine verlässlich zusagen* (Vision 2.2)
- **Baut auf:** [[ST-001]] (Aufträge liegen vor)

## Bounded Context und Sprache

- **Kontext:** [[BC-002]] Versand (Subdomäne [[SD-002]], Core)

| TERM | Begriff | Code-Name | Hinweis |
|---|---|---|---|
| [[TERM-012]] | Lieferplan | `deliveryPlan` | |
| [[TERM-013]] | Auftrag | `order` | im BC Versand nur lesend |

## Domänenmodell-Ausschnitt

| ID | Art | Name | Bemerkung |
|---|---|---|---|
| [[CMD-010]] | Command | Lieferplan erzeugen | Auslöser: [[ACT-001]] |
| [[EV-020]] | Event | Lieferplan erzeugt | |
| [[RM-005]] | Read Model | Wochenplan | Inhalt: Lieferungen je Tag |
| [[AGG-003]] | Aggregate | Lieferplan | |

**Felder** (aus den `Term`-Records):

| Feld | Einheit / Wertebereich | Pflicht | Quelle |
|---|---|---|---|
| Kalenderwoche | 1 bis 53 | ja | [[TERM-007]] |
| Lieferadresse | Text | ja (am Auftrag) | [[TERM-003]] |

**Regeln und Invarianten:** Die Regeln stehen in den `Rule`-Records (`rules` im Frontmatter); der Story-Body kopiert weder Regeltexte noch die Frontmatter-Wikilinks.

## AcceptanceCriteria

Der Story-Body verlinkt nur die AcceptanceCriteria; Akzeptanzintentionen stehen in den `AC`-Records, und eine Abdeckungstabelle wird hier nicht dupliziert.

- [[AC-001]]
- [[AC-002]]
- [[AC-003]]
- [[AC-004]]
- [[AC-005]]
- [[AC-006]]
- [[AC-007]]
- [[AC-008]]

Die ausführbaren Gherkin-Szenarien liegen in Givn (`.feature`, `givn/specs/`). Jedes Gherkin-Szenario trägt nur seinen `@AC-*`-Tag; mehrere Gherkin-Szenarien dürfen denselben `@AC-*`-Tag tragen, AC- und Gherkin-Titel müssen nicht gleich sein. Die Relationen `verifies` und `uses` stehen allein in den `AcceptanceCriterion`-Records; Relations-Tags im Gherkin sind unzulässig.

## Schnittstellen

| IF | Gegenstelle | Richtung | Beziehung (CM) | Verhalten bei Fehler |
|---|---|---|---|---|
| [[IF-003]] | [[BC-001]] Bestellwesen | lesend (Aufträge) | [[CM-001]] Customer/Supplier | Plan wird nicht erzeugt, Hinweis an den Disponenten ([[AC-007]]) |

## UX-Hinweise

- Wochenansicht mit Lieferungen je Tag, Knopf "Plan erzeugen"
- Fehlende Lieferadresse wird beim betroffenen Auftrag genannt

## Out of Scope und Annahmen

- **Out of Scope (diese Story):** Verschieben von Lieferungen ([[ST-004]]), automatische Neuberechnung ([[ST-005]]), Routenoptimierung
- **Annahmen:** Aufträge ohne Lieferadresse werden übersprungen statt abgelehnt (assumed, [[Q-030]])

## Definition of Done

- [ ] Alle Gherkin-Szenarien der AcceptanceCriteria dieser Story laufen und sind grün.
- [ ] Nichts aus "Out of Scope" ist gebaut.
- [ ] Begriffe und Code-Namen entsprechen den `Term`-Records (siehe Tabelle oben).
- [ ] Annahmen mit `@assumed` sind mit dem RE geklärt oder bewusst akzeptiert.
````

**Hinweis zu Generic-Stories:** Abschnitt "Domänenmodell-Ausschnitt" nennt die Anbindung (Dienst, Daten, die ausgetauscht werden). Die AcceptanceCriteria/Gherkin-Szenarien beschränken sich auf Erfolg, Fehler und Nichtverfügbarkeit der Integration.

**Hinweis zu Übergangslösungen:** Gherkin-Szenarien tragen den Tag `@uebergang` und im Abschnitt "Out of Scope" steht die spätere Ablösung (Story und Milestone).

## Nachtrag: Epic- und Story-Record

Der Skill schreibt in der Freigabe den vollständigen `Story`-Record (`stories/ST-*.md`) und die `AcceptanceCriterion`-Records (`acceptance-criteria/AC-*.md`). Am `Epic`-Record ändert er nichts; die Zugehörigkeit liegt kanonisch als `STORY.epic` am Story-Record (`EPIC.stories` gibt es nicht).

```yaml
# stories/ST-003-grundplan.md (Auszug)
id: ST-003
type: Story
status: approved
epic: "[[EP-004]]"
milestone: "[[MS-001]]"
```

```yaml
# acceptance-criteria/AC-002-auftrag-ohne-lieferadresse.md (Auszug)
id: AC-002
type: AcceptanceCriterion
story: "[[ST-003]]"
verifies: ["[[RULE-011]]"]
uses: ["[[CMD-010]]"]
```

## questions/Q-<nr>-<slug>.md

In `affects` stehen `EP-*`-, `ST-*`- und `AC-*`-IDs, ggf. `RULE-*`. Fragen an den Kunden ohne DDD- und Gherkin-Jargon.

```markdown
---
id: Q-034
type: Question
title: Was soll passieren, wenn bei einem Auftrag die Lieferadresse fehlt?
description: Offene Frage zur Einplanung von Aufträgen ohne Lieferadresse.
owner: shared
status: open
confidence: assumed
addressee: customer
assumption: Auftrag erscheint nicht im Plan, Hinweis an den Disponenten.
affects: ["[[ST-003]]", "[[AC-002]]"]
---
Frage an den Kunden, kurz und ohne DDD-Jargon.
```

## kokomo/state/feature-story.yaml

```yaml
modus: neu                   # neu | aenderung
aktuelle_story: ST-003
runde: 2                     # 1 Entscheidungsvorlage | 2 Akzeptanzkriterien-Katalog | 3 Gate
session_stories: [ST-003]    # in dieser Session bearbeitete Stories (höchstens drei)
stories:
  ST-003: {status: in_arbeit, runde: 2}
  ST-004: {status: offen}
aktuelle_frage:              # offene Weiche, Ausnahme oder Stapel
  art: ausnahme              # weiche | ausnahme | stapel
  thema: "AC-007 Ausfall Bestellwesen"
  anlass: [IF-003, AC-007]
  nachfragen_gestellt: 0     # höchstens 2 je Weiche oder Ausnahme
frageschlange:               # intern, nicht dem RE zeigen
  weichen: []
  ausnahmen: [AC-007]        # vom RE mit "außer" herausgegriffen, noch offen
vorlage:                     # Entscheidungsvorlage der Story (E-Nummern gelten nur in der Story)
  - {nr: E3, thema: "Ohne Lieferadresse", vorschlag: "übersprungen, Hinweis", flag: true, status: angenommen, q: Q-034}
  - {nr: E5, thema: "Ausfall IF-003", vorschlag: "a) kein Plan, Hinweis", flag: true, status: geaendert, ergebnis: "b) Plan aus letztem Stand", q: Q-034}
luecken:                     # Ergebnis Lückeninventur und Entscheidungen (aus Vorlage und Weichen)
  - {luecke: "Regel für Auftrag ohne Lieferadresse", entscheidung: "übersprungen, Hinweis", q: Q-034, confidence: assumed}
acceptance_criteria:         # Katalog: art/assumed sind Dialog-/State-Metadaten, keine AC-Record-Felder
  - {id: AC-001, titel: "Wochenplan enthält alle offenen Aufträge", ziel: [CMD-010, RULE-010], art: erfolg, status: angenommen}
  - {id: AC-007, titel: "Bestellwesen nicht erreichbar, kein Plan", ziel: [IF-003], art: fehler, assumed: true, status: ausnahme}
gherkin: []                  # Gherkin-Szenarien liegen in Givn; im State nur Verweise auf @AC-*-Tags/Titel
gate_befunde: []             # G-Nummern der Gate-Übersicht mit Status
abdeckung_luecken: []        # Commands, Policies, Invarianten ohne AC/Szenario
befunde_feature_map: []      # z. B. {story: ST-003, befund: "trägt zwei Nutzen", status: gemeldet}
offene_fragen: [Q-034]
entscheidungen:
  - datum: 2026-11-30
    runde: 1
    entscheidung: "Aufträge ohne Lieferadresse werden übersprungen (E3, Stapel angenommen)"
    bezug: [ST-003, RULE-011]
sprachpruefungen:            # jede Prüfung, auch ohne Befund
  - {datum: 2026-11-30, story: ST-003, runde: 1, dateien: [kokomo/state/entwurf-ST-003.md], korrekturen: 0, fragen: 0, ergebnis: ok}
uebergabe:                   # trägt die Wiederaufnahme in einer neuen Session allein
  naechste_story: ST-004
  einstiegssatz: "Starte feature-story für ST-004."
  stand: "ST-003 freigegeben (approved), 14 AcceptanceCriteria, Q-034 offen mit Annahme."
  hinweise:                  # Entscheidungen und Eigenheiten, die die nächste Story braucht
    - "Aufträge ohne Lieferadresse werden übersprungen, nicht abgelehnt (Q-034, assumed)."
    - "Hinweistexte sprechen den Disponenten mit Sie an."
  offene_punkte: [Q-034]
zwischenstand: |
  Freitext: aktuelle Zusammenfassung, noch nicht geschriebene Änderungen
```
