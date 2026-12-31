# Spezifikation Schritte 6 und 7: Feature Map und Roadmap

Status: Entwurf (MVP-Stufe 1)
Beteiligte: Requirements Engineer (RE, Sparringspartner und Freigeber) + KI-Skill `feature-map`

## 1. Ziel

Aus Prozessmodell, Context Map und Vision entsteht im Dialog eine **agile Produktplanung**:

- **Epics** (high level, `EP-*`): je ein zusammenhängender Nutzerwert in genau einem Bounded Context; die Workflow- und Skillnamen `feature-map`, Feature Map und Feature Story bleiben.
- **Stories** je Epic (`ST-*`, flach z. B. `ST-001`, iterativ): von der einfachsten Fassung mit Nutzen bis zum vollen Umfang.
- **Milestones** (inkrementell, `MS-*`): Scheiben über alle Epics. `MS-001` ist das MVP, ein durchgängiger Walking Skeleton; der Begriff Release bleibt ausgelieferten Produktversionen vorbehalten.
- **Feature Map** analog zum Story Mapping: Backbone (Prozesse) × Milestones, in den Zellen die Stories.
- **Roadmap:** Ziele, Strategie je Subdomäne, Kriterien, Milestones mit Ziel und Lernziel.

Begründung: KI-Agenten im SWE setzen ganze Epics um. Damit sie früh lauffähige Software liefern, braucht es einen Schnitt, der schmal und durchgängig beginnt und dann in die Tiefe wächst. Die DDD-Einordnung (Core, Supporting, Generic) steuert, wo eigene Entwicklung lohnt und wo zugekauft oder vereinfacht wird.

**Entscheidung (RE, 2026-11-27): Schritte 6 und 7 in einem Skill.** Epics finden und in Stories und Milestones schneiden gehören in einer Feature Map zusammen. Getrennte Skills würden die Map zweimal bauen und den Schnitt des ersten Skills im zweiten wieder aufbrechen. Die Spezifikation (Feature Stories mit BDD-Specs) ist ein eigener Workflowabschnitt mit eigenem Skill (`feature-story`), weil sie pro Milestone und Story in die Tiefe geht und einen anderen Rhythmus hat (Entscheidung RE, 2026-11-29, Feedback Nr. 11).

**Entscheidung (RE, 2026-11-27): Die Story ist die Einheit der Feature Story.** Der Spezifikationsabschnitt erzeugt je Story (`ST-*`, früher Ausbaustufe) eine Feature Story mit BDD-Specs. Die Größenregel ("ein KI-Agent setzt es in einem Arbeitsgang um") gilt für die Story.

## 2. Scope MVP

In Scope:
- Backbone aus den Prozessen, Ziele mit Visionsverweis
- Epics high level mit Schnittregeln und Abdeckungsprüfung
- Strategie je Epic aus der Subdomänen-Art (eigen, eigen einfach, Standardlösung, Übergangslösung)
- Stories je Epic mit Umfang, Auslassungen, Abhängigkeiten, Größe, Risiko
- Milestones mit Ziel, Lernziel, Inhalt und Reihenfolge, MVP als Walking Skeleton
- Feature Map als Tabelle, Abhängigkeitsgraph als Mermaid
- Neuplanung (Wiedereinstieg in Runde 3 oder 4), Pause/Fortsetzen, Sprachprüfung vor jeder Freigabe

Nicht in Scope (spätere Iterationen):
- Feature Stories, BDD-Szenarien/Gherkin, Akzeptanzkriterien, DoD je Story (eigener Spezifikationsabschnitt, Skill `feature-story`)
- Aufwandsschätzung in Tagen, Kapazitätsplanung, Termine, Sprints
- Bewertungsverfahren mit Zahlen (WSJF, Kano, Scoring-Matrix), solange der RE sie nicht verlangt
- Technische Architektur, Make-or-Buy-Bewertung von Produkten (nur Vorschlag und Kundenfrage)
- Automatische Erzeugung von Map und Graph per Skript (der MVP erzeugt sie durch die KI aus den Epic- und Story-Records)

## 3. Knowledge-DB-Struktur (Ausschnitt für Schritte 6 und 7)

```
knowledge/
  goals/GOAL-*.md            Ziele mit Vision-Bezug im Body
  milestones/MS-*.md         Milestones (MS), Ziel und Lernziel, MVP-Begründung
  epics/EP-*.md              Epics high level mit Kontext, Zielen, Strategie, Modell, Abhängigkeiten
  stories/ST-*.md            Stories mit epic, milestone, processes, rules, size und Abhängigkeiten
  questions/Q-*.md
  feedback/FB-*.md           offene Änderungsvorschläge (status: open)
```

Die Feature Map (Backbone × Milestones), der Abhängigkeitsgraph und die Roadmap-Tabellen sind generierte Sichten aus den `Goal`-, `Milestone`-, `Epic`- und `Story`-Records.

**Entscheidung: ein Record je Epic und je Story.** Der Spezifikationsabschnitt ergänzt denselben `Story`-Record (`stories/ST-*.md`) um den Detailinhalt; Gherkin-Szenarien liegen in Givn unter `givn/specs/` und tragen `@AC-*`-Tags, keine zweite Gherkin-Kopie im Vault.

**Schnittstelle zum Spezifikationsabschnitt:** Eingang sind die Epic- und Story-Records (`knowledge/epics/EP-*.md`, `knowledge/stories/ST-*.md` mit `epic`, `milestone`, Reihenfolge, Umfang, Abhängigkeiten) und die Milestone-Records (`knowledge/milestones/MS-*.md`). Die Story bleibt die Einheit.

**Führung:** Die Epic- und Story-Records sind führend für Inhalt, Strategie, Stories, Abhängigkeiten und Milestone je Story. Die Feature Map und der Abhängigkeitsgraph werden daraus erzeugt und nie von Hand gepflegt. Die `Milestone`-Records (`MS-*`) und `Goal`-Records (`GOAL-*`) sind führend für Ziele, Kriterien und Milestone-Definitionen (Ziel, Lernziel).

**IDs:**
- `EP-001` Epic, `ST-001` Story (flach, global eindeutig, fortlaufend; keine Punktnummern, keine Kopplung an die Epic-ID). Eine Story behält ihre ID, auch wenn sie in einen anderen Milestone wandert. Eine neue Story bekommt die nächste freie Nummer, die Reihenfolge steht im Story-Record bzw. der generierten Sicht.
- `MS-001` ist das MVP, danach `MS-002`, `MS-003`. Ein Milestone `MS-999` "später" sammelt Geplantes ohne Termin. Der Begriff Release bleibt ausgelieferten Produktversionen vorbehalten.
- `GOAL-001`, falls die Vision keine Ziel-IDs hat. Jedes Ziel verweist im Body auf den Visionsabschnitt; `Goal.vision` gibt es nicht. `Goal.metric` ist das optionale Erfolgsmaß (Messgröße und Zielwert).

### Felder je Epic

| Feld | Pflicht | Inhalt |
|---|---|---|
| `id`, `type`, `title`, `description` | ja | `EP-*`, `Epic`, Titel als Nutzerwert oder Fähigkeitsklammer (keine Kopie von `PROC`-/`CMD`-/`EV`-Titeln), ein Satz Nutzen in Fachsprache |
| `owner`, `status`, `confidence` | ja | wie alle Records |
| `context` | ja | `[[BC-*]]`-Wikilink |
| `goals` | ja | `GOAL`-IDs oder Begründung "Voraussetzung für EP-xxx" im Body |
| Nutzer | ja | `ACT`-IDs (oder System bei rein automatischen Epics) |
| Bounded Context, Subdomäne, Art | ja | `BC`, `SD`-Record, Core/Supporting/Generic |
| Strategie | ja | eigen · eigen einfach · Standardlösung integrieren · Übergangslösung (je Story möglich) |
| Modell | ja | beteiligte `PROC`, `CMD`, `EV`, `POL`, `RM`, `RULE` (IDs) |
| Stories | ja | Verweise auf `ST-*` (kanonisch über `STORY.epic`) |
| Abhängigkeiten | ja | zu anderen Epics/Stories und Kontexten (`CM`, `IF`) |
| Grobe UX-Hinweise | nein | Screens, Interaktionen in Stichworten |
| Out of Scope, Annahmen | ja | auch "keine" |

### Felder je Story

| Feld | Inhalt |
|---|---|
| `id`, `type`, `title`, `description` | `ST-*`, `Story`, Titel, ein Satz Nutzen |
| `epic` | `[[EP-*]]`-Wikilink (kanonische Richtung `STORY.epic`, nicht `EPIC.stories`) |
| `milestone` | `[[MS-*]]`-Wikilink (kanonisch `STORY.milestone`, nicht `MILESTONE.stories`) |
| `order` | optionaler Integer; Reihenfolge innerhalb des Milestones, je Milestone eindeutig |
| `depends_on` | optionale Liste von `[[ST-*]]`-Wikilinks; azyklisch; Voraussetzungen der Story |
| `processes`, `rules`, `size` | beteiligte Modell-IDs; Größe S / M / L (relativ, L wird geteilt). `rules`/`processes` sind die Planungsrelationen aus `feature-map`; nach der Feature Story prüft `givn knowledge check` sie gegen `AC.verifies`/`AC.uses` |
| Nutzen | was der Nutzer nach dieser Story kann |
| Umfang | Commands, Regeln, Varianten, Rollen dieser Story (IDs, Stichworte) |
| Bewusst ausgelassen | was erst eine spätere Story bringt, inkl. Übergangslösung |
| Abhängig von | andere Stories (eigene oder fremde) |
| Risiko | fachlich / extern / technisch / gering, ein Stichwort Begründung |
| Status | draft / reviewed / approved / deprecated |

### Felder je Process (Planungsanteil)

| Feld | Pflicht | Inhalt |
|---|---|---|
| `backbone_order` | nein | Integer; Position im Backbone in Nutzerreihenfolge |
| `backbone_role` | nein | `fluss` oder `rand`; Hauptfluss oder Querschnitts-/Pflegeprozess |

## 4. Dialogablauf

### Start

1. KI liest den Stand aus `givn knowledge status`, die Planungs- und Modell-Records (`EP`, `ST`, `MS`, `GOAL`, `CM`, `SD`, `BC`, `IF`, `TERM`, `PROC`, `CMD`, `POL`, `EV`, `RM`, `RULE`, `ACT`) mit `vaultdb --vault knowledge ...` und die Vision.
2. Offene `Feedback`-Einträge (`knowledge/feedback/FB-*.md`, `status: open`) zu Prozess-, Epic-, Story- oder Milestone-Records klärt die KI mit dem RE und setzt sie nach Freigabe auf `resolved` oder `rejected` mit `resolution`.
3. Neues Modell: Analyse ohne Fragen, Zusammenfassung in max. 10 Zeilen. Fortsetzung: KI nennt Schrittstatus, `draft`-Records und offene Themen aus dem Sitzungskontext. Neuplanung: was hat sich geändert, Einstieg in die passende Runde; betroffene `Story`- und `AcceptanceCriterion`-Records gehen nach Freigabe auf `status: draft`.
4. Der RE bestätigt den Start von Runde 1.

### Regeln für alle Runden

Wie in Schritt 3 bis 5: eine Frage pro Nachricht, Rückfragen einzeln und sofort (höchstens 2 je Thema), Frageschlange intern, Steuerkommandos, `Q` mit Annahme bei Kundenfragen, Schreiben erst nach Freigabe, Sammelvorschläge für Risikoarmes.

Zusätzlich: **Jeder Schnitt- und Milestone-Vorschlag wird begründet** (ein Satz). Ab Runde 3 zeigt die KI vor der Freigabefrage die Feature Map als Tabelle im Chat (jederzeit mit `Map zeigen`), ab Runde 4 den Abhängigkeitsgraph des MVP (jederzeit mit `Graph zeigen`).

### Runden

| Runde | Fokus | Output | Typische Prüfung durch die KI |
|---|---|---|---|
| 1 Backbone und Ziele | Prozesse in Nutzerreihenfolge, Ziele, Erweiterungen | `Process.backbone_order`/`backbone_role`, `GOAL`-Records | Prozess ohne Kontext, Ziel ohne Prozess, Erweiterung ohne Modell |
| 2 Epics schneiden | Epics je Prozess und Kontext | `epics/EP-*.md` (ohne Stories) | Schnittregeln, Epic-Titel als Nutzerwert, Prozess über mehrere Kontexte, Commands ohne Epic, Ziele ohne Epic |
| 3 Strategie und Stories | Strategie aus Subdomänen-Art, Stories je Epic | `Story`-Records (`stories/ST-*.md`) | Core mit nur einer Story, Supporting mit vielen Stories, Generic als Eigenbau, Story ohne Nutzen, Story der Größe L |
| 4 Milestones schneiden | Kriterien, MVP, weitere Milestones, Reihenfolge | Milestones (Entwurf im Sitzungskontext; nach Freigabe `milestones/MS-*.md`), Map-Entwurf | Walking Skeleton durchgängig, Abhängigkeiten vollständig, Core im MVP, Milestone ohne Ziel |
| 5 Verankern | Roadmap, Feature Map, Graph, Abdeckung | Freigegebene `Goal`-, `Milestone`-, `Epic`- und `Story`-Records | Map und Graph = Epic-/Story-Records, DoD |

**Rückwirkung auf Schritt 3 bis 5:** Fehlt beim Schneiden ein Command, eine Regel oder ein Read Model, oder passt ein Epic in keinen Kontext, ist das ein Befund für den jeweiligen Schritt. Die KI nennt ihn, legt bei Bedarf einen `Q` an und arbeitet mit Annahme weiter. Sie ändert Artefakte der Vorschritte nicht selbst.

**Rückwirkung auf die Spezifikation:** Bei einer Neuplanung können Stories mit vorhandener Feature Story betroffen sein (Umfang geändert, Milestone verschoben, geteilt). Die KI nennt die betroffenen Stories. Deren Status geht nach Freigabe auf `draft`.

## 5. Kernfragen

1. **Nutzerfluss:** In welcher Reihenfolge erlebt der Nutzer die Prozesse? Was ist der kürzeste Weg zum ersten Nutzen?
2. **Schnitt:** Liefert das Epic einen erkennbaren Nutzen in genau einem Kontext und ist es allein abnehmbar?
3. **Strategie:** Unterscheidet uns das (Core), brauchen wir es speziell (Supporting) oder gibt es das fertig (Generic)?
4. **Story 1:** Was ist die einfachste Fassung, mit der ein Nutzer schon etwas erreicht? Was darf vorerst manuell oder vereinfacht sein?
5. **Milestone:** Was wollen wir mit diesem Milestone lernen oder beweisen? Was bricht, wenn eine Story fehlt?

Details und Signale: `heuristics.md`.

## 6. Pause, Fortsetzen, Blockaden

- Laufender Dialog (aktuelle Frage, Frageschlange, Backbone, Ziele, Epic- und Story-Entwürfe, Kriterien, Milestones, unbestätigte Änderungen) bleibt im Sitzungskontext. Wiederaufnahme über `givn knowledge status`, `draft`-Records und offene `Feedback`-Einträge; Entscheidungen als `Decision` (`DEC-*`, `affects`), offene Fragen als `Question` (`Q-*`).
- Fortsetzen meldet Schrittstatus, offene Themen und wartende Kundenfragen.
- Offene Kundenfragen (häufig zu Zukauf, Prioritäten, Milestone-Zielen) blockieren die Runde nicht, wenn eine Annahme vorliegt. Betroffene Epics und Milestones behalten `confidence: assumed`.

## 7. Definition of Done für Schritte 6 und 7

- Jeder relevante Command und jede Policy ist einer Story zugeordnet oder bewusst ausgeschlossen.
- Jedes Ziel hat mindestens ein Epic, Epics ohne Ziel sind begründet.
- Jedes Epic liegt in genau einem Bounded Context und hat Nutzer, Nutzen, Strategie und mindestens eine Story.
- Jede Story hat `epic`, `milestone`, Größe und Abhängigkeiten, keine Story hat Größe L.
- Das MVP (`MS-001`) ist ein durchgängiger Walking Skeleton, enthält mindestens eine Core-Story und ist abhängigkeitsvollständig.
- Keine Story hängt von einer Story in einem späteren Milestone ab.
- Jeder Milestone hat Ziel und Lernziel, bewusste Auslassungen des MVP sind festgehalten.
- Feature Map und Abhängigkeitsgraph stimmen mit den Epic- und Story-Records überein.
- Sprachprüfung ohne offene Befunde.
- Der RE hat Roadmap, Feature Map, Epics, Stories und Milestones freigegeben (`reviewed` oder `approved`), bei Bedarf nach Abstimmung mit dem Kunden.

## 8. Offene Punkte (beim Test klären)

1. Ist das Backbone aus Prozessen richtig, oder lesen RE und Kunde die Map besser entlang von Nutzeraktivitäten (wie beim Story Mapping)?
2. Passen die Schnittregeln und die Warnsignale für die Story-Größe (ca. 3 bis 5 Commands)?
3. Reicht S/M/L als Größe, oder braucht die Milestone-Planung mehr?
4. Wie viele Milestones plant man sinnvoll in der Vorphase (MVP plus zwei, Rest in "später")?
5. Ist die Feature Map als Markdown-Tabelle bei vielen Prozessen lesbar, oder braucht es eine Darstellung je Kontext bzw. den Export nach Miro?
6. Soll die Roadmap mit dem Kunden in einem Folgetermin abgestimmt werden, bevor die Spezifikation beginnt?
