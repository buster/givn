# Vorlagen (Feature Story)

Alle Records liegen unter `knowledge/`; der laufende Dialog bleibt im Sitzungskontext. Die Beispiele sind neutral und gehören zu keinem Projekt. Knowledge-Records tragen `id`, `type`, `title`, `description`, `owner`, `status`, `confidence` und typisierte Relationen als `[[Ziel-ID]]`-Wikilinks.

## Planungsfelder

| Record | Feld | Inhalt |
|---|---|---|
| `Process` | `backbone_order` | Integer, Position im Backbone (Nutzerreihenfolge) |
| `Process` | `backbone_role` | `fluss` oder `rand` |
| `Story` | `order` | Integer, eindeutig je Milestone |
| `Story` | `depends_on` | Liste von `[[ST-*]]`-Wikilinks, azyklisch |
| `Decision` | `affects` | Liste der geänderten Kokomo- und Shared-Records |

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

Ein `Story`-Record je Story. Er ist führend für Details und AcceptanceCriteria-Verweise der Story; Umfang, Milestone, Reihenfolge und Abhängigkeiten stehen aus dem Feature-Map-Step im selben Record und werden hier nicht verändert. Der Story-Body trägt nur story-eigene Inhalte (Ziel und Wert, UX-Hinweise, Out of Scope und Annahmen, Definition of Done); er enthält keine Wikilinks, keine kopierten Fremdtexte, weder Akzeptanzintentionen noch eine Abdeckungstabelle und keinen Gherkin-Block. Kontext, Modell, AcceptanceCriteria und Schnittstellen liegen in ihren Records und werden über IDs gelesen.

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
order: 1
depends_on: ["[[ST-001]]"]
processes: ["[[PROC-004]]"]
rules: ["[[RULE-010]]", "[[RULE-011]]"]
size: M
---
# ST-003 Grundplan

## Ziel und Wert

- **Nutzer:** Der Disponent erzeugt auf Knopfdruck einen Wochenplan aus den offenen Aufträgen, statt ihn von Hand zusammenzustellen.
- **Ziel:** Liefertermine verlässlich zusagen.

## UX-Hinweise

- Wochenansicht mit Lieferungen je Tag, Knopf "Plan erzeugen"
- Fehlende Lieferadresse wird beim betroffenen Auftrag genannt

## Out of Scope und Annahmen

- **Out of Scope (diese Story):** Verschieben von Lieferungen, automatische Neuberechnung, Routenoptimierung
- **Annahmen:** Aufträge ohne Lieferadresse werden übersprungen statt abgelehnt.

## Definition of Done

- [ ] Alle Gherkin-Szenarien der AcceptanceCriteria dieser Story laufen und sind grün.
- [ ] Nichts aus "Out of Scope" ist gebaut.
- [ ] Begriffe und Code-Namen entsprechen den `Term`-Records.
- [ ] Annahmen mit `@assumed` sind mit dem RE geklärt oder bewusst akzeptiert.

````

**Hinweis zu Generic-Stories:** Die Modell- und Schnittstellenbezüge stehen in den verknüpften Records (`IF`, `CM`, `CMD`, `EV`); der Story-Body enthält nur die story-eigenen Inhalte. Die AcceptanceCriteria/Gherkin-Szenarien beschränken sich auf Erfolg, Fehler und Nichtverfügbarkeit der Integration.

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

## decisions/DEC-<nr>-<slug>.md (Auszug)

```markdown
---
id: DEC-003
type: Decision
title: Aufträge ohne Lieferadresse werden übersprungen
resolves: ["[[Q-034]]"]
affects: ["[[ST-003]]", "[[AC-002]]", "[[RULE-011]]"]
---
Begründung, verworfene Alternative und Folgen für die betroffenen Records.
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

## Dialogzustand (Sitzungskontext)

Der laufende Dialog (aktuelle Frage, Stapel, Frageschlange, Positionen, Ausnahmen, unbestätigte Entwürfe, Prüfprotokoll) bleibt im Sitzungskontext und wird nicht als Datei gespeichert. Geschrieben wird erst nach Freigabe des RE in `knowledge/`:

- `Story`- und `AcceptanceCriterion`-Records (`stories/ST-*.md`, `acceptance-criteria/AC-*.md`),
- dauerhafte Entscheidungen als `Decision`-Records (`decisions/DEC-*.md`, `affects` nennt die geänderten Records),
- offene Fragen als `Question`-Records (`questions/Q-*.md`),
- offene Änderungsvorschläge als `Feedback`-Records (`feedback/FB-*.md`, `status: open`); nach der Klärung setzt der Skill `status` auf `resolved` oder `rejected` und trägt `resolution` ein.

Die Wiederaufnahme liest `givn knowledge status`, `draft`-Records und offene `Feedback`-Einträge mit `vaultdb`. Die nächste Story ergibt sich aus `givn knowledge status` (`Story.order` und `Story.depends_on`, ohne `MS-999`). Im Änderungsmodus setzt der Skill die betroffene `Story` und die betroffenen `AcceptanceCriterion`-Records nach Bestätigung des Änderungsumfangs auf `status: draft`.
