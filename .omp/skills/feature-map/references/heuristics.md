# Heuristiken (Schritte 6 und 7)

Nutze diese Heuristiken, um aus dem Eingang Themen für die **Frageschlange** zu bilden. Sortierung nach Wirkung: Core vor Supporting vor Generic, MVP-relevante Themen vor späteren, Abhängigkeitsknoten (viele hängen davon ab) vor Blättern, zuletzt Sammelvorschläge. Im Dialog wird immer nur **eine** Frage gestellt.

## Analyse beim Start

**Quellen**, in dieser Reihenfolge:

1. `context-relationships/CM-*.md`, `subdomains/SD-*.md`, `bounded-contexts/BC-*.md` (Kontexte, Art, Modell, Beziehungen)
2. `processes/PROC-*.md`, `commands/CMD-*.md`, `policies/POL-*.md`, `events/EV-*.md` (Prozesse, Commands, Policies)
3. `vision/` (Ziele, zentrale Funktionen, Nutzen, perspektivische Erweiterungen)
4. `actors/ACT-*.md`, `read-models/RM-*.md`, `rules/RULE-*.md`, `interfaces/IF-*.md`
5. `terms/TERM-*.md`, `questions/Q-*.md` und Entscheidungen (`decisions/DEC-*.md`) der Vorschritte

Je Epic-Kandidat festhalten: Prozess(e), Kontext, Art, Commands/Policies, Regeln, Read Models, Nutzer, Ziele, vermutete Abhängigkeiten.

## Runde 1: Backbone und Ziele

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Nutzerreihenfolge | Nummernreihenfolge der Prozesse weicht vom Erleben des Nutzers ab | "Backbone in Nutzerreihenfolge: PROC-001 → PROC-002 → PROC-004 → PROC-006 → PROC-007. PROC-003 und PROC-010 als Pflege am Rand. Passt das?" |
| Querschnitt | Einrichten, Verwaltung, Konto | als Randspalte vorschlagen, nicht in den Fluss |
| Ziele fehlen | Vision ohne `GOAL`-IDs | Sammelvorschlag: "Ziele aus der Vision: GOAL-001 *Gartenwissen an einem Ort* (1), GOAL-002 *Pflanzzeiten nicht verpassen* (2.2) ... Passt das?" |
| Ziel ohne Prozess | Vision-Ziel, zu dem kein Prozess gehört | "GOAL-004 (3, einfache Bedienung) ist eine Qualität, kein Prozess. Als Kriterium für alle Epics führen? Vorschlag: ja." |
| Erweiterungen | Abschnitt "perspektivisch", "später" in der Vision | einmal fragen: "Die Vision nennt drei Erweiterungen (5.1 bis 5.3). In die Planung als MS-999 *später*, ohne Stories? Vorschlag: ja." |

## Runde 2: Epics schneiden

### Schnittregeln

- Ein Epic liegt in genau **einem** Bounded Context. Abläufe über mehrere Kontexte werden zu mehreren Epics mit Abhängigkeit über die Schnittstelle (`IF`, `CM`).
- Es liefert einem Nutzer (`ACT`) oder dem System einen **erkennbaren Nutzen**, der sich auf ein Ziel beziehen lässt.
- Es ist **allein abnehmbar**, ggf. mit Stub für Nachbarn.
- Es ist ein **fachlicher** Schnitt, kein technischer (keine Epics "Datenbank", "Oberfläche", "Schnittstelle").
- Der **Epic-Titel** benennt den Nutzerwert oder die Fähigkeitsklammer, nie eine Kopie eines `PROC`-, `CMD`- oder `EV`-Titels.
- Größe ist hier zweitrangig: Große Epics werden in Runde 3 in Stories geteilt. Nur teilen, wenn ein Epic mehrere unabhängige Nutzen hat.

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| 1:1 aus Prozess | Prozess liegt in einem Kontext und hat einen Nutzen | Sammelvorschlag: "EP-001 aus PROC-002, EP-002 aus PROC-003 ... Passt das?" |
| Prozess über Kontexte | Prozess mit Events in zwei Kontexten | "PROC-004 läuft durch BC-001 und BC-002. Zwei Epics: EP-004 *Pflanzplan erzeugen* (BC-002) liest Pflanzeninformation von EP-001 (BC-001, IF-003). Passt das?" |
| Mehrere Nutzen | Epic mit Nutzern oder Zielen, die nichts miteinander zu tun haben | "EP-006 dient zwei Zielen mit eigenen Commands. Teilen in ...?" |
| Zu klein | Epic ohne eigenen Nutzen, nur Teil eines anderen Ablaufs | "EP-009 *Aufgabe löschen* hat keinen eigenen Nutzen. Zu EP-008 *Aufgaben bearbeiten*?" |
| Rein automatisch | Policy-Kette ohne Nutzerinteraktion | eigenes Epic mit Nutzer "System", wenn der Nutzen erkennbar ist (z. B. Erinnerung) |
| Generic | Konto, Anmeldung, Benachrichtigung, Zahlung, Ablage | "EP-010 *Anmelden*: Standardlösung integrieren statt bauen? Vorschlag: ja, Epic beschreibt nur die Anbindung." |
| Command ohne Epic | Abdeckungslücke | "CMD-014 gehört zu keinem Epic. Zu EP-005, eigenes Epic oder bewusst ausschließen?" |
| Ziel ohne Epic | Abdeckungslücke | "GOAL-003 hat kein Epic. Fehlt ein Prozess (Befund für Schritt 3) oder ist das Ziel später?" |

## Runde 3: Strategie und Stories

### Strategie aus der Subdomänen-Art

| Art | Strategie (Default) | Stories | Sorgfalt in der Spezifikation |
|---|---|---|---|
| Core | eigen: selbst bauen, sorgfältig modellieren | meist 2 bis 4, Story 1 früh ins MVP | hoch: alle Invarianten und Varianten |
| Supporting | eigen einfach: selbst bauen, bewusst schlicht | 1 bis 2 | mittel: Happy Path, wichtige Regeln |
| Generic | Standardlösung integrieren (Produkt, Dienst, Bibliothek) | 1 (Anbindung), ggf. 2 (Anpassung) | gering: Integrationsszenarien |
| alle | Übergangslösung für frühe Stories: manuell, fest eingestellt, Stub, Import | nur als Story 1, Ablösung in späterer Story | Gherkin-Szenarien für die Übergangslösung |

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Core mit einer Story | Core-Epic ohne weitere Story | "EP-004 (Core) hat nur eine Story. Liegt dort wirklich der Kernnutzen? Vorschlag: Story 1 Grundplan, Story 2 Varianten, Story 3 Anpassung." |
| Supporting vergoldet | Supporting-Epic mit drei und mehr Stories | "EP-007 (Supporting) hat vier Stories. Reichen zwei? Vorschlag: ..." |
| Generic als Eigenbau | Generic-Epic mit eigener Fachlogik | "EP-010 baut Anmeldung selbst. Bewusst? Vorschlag: Standardlösung, Kunde entscheidet (Q)." |
| Übergangslösung | Nachbar-Epic erst in späterem Milestone, MVP braucht Daten | "EP-001 (Pflanzeninformation) kommt im MVP nur als feste Startliste (Übergangslösung), Pflegen erst in MS-002?" |

### Schnittachsen für Stories

Jede Story baut auf der vorigen auf, liefert Nutzen, ist allein abnehmbar und in einem Arbeitsgang eines KI-Agenten umsetzbar. Geschnitten wird entlang einer dieser Achsen (meist reicht eine je Story):

| Achse | Story 1 | Spätere Stories |
|---|---|---|
| Pfad | Happy Path | Ausnahmen, Fehlerfälle, Korrekturen |
| Regeln | einfache oder feste Regel | volles Regelwerk (`RULE`), Sonderfälle |
| Varianten / Daten | eine Variante, ein Typ | weitere Varianten, Typen, Mengen |
| Automatisierung | Nutzer löst manuell aus | Policy löst automatisch aus |
| Rollen | eine Persona | weitere Rollen, Berechtigungen, Teilen |
| Integration | Stub, manuell, Import | angebundene Schnittstelle |
| Komfort | Grundfunktion | Suche, Filter, Vorschläge, Ansichten |

**Warnsignale:** Story mit mehr als ca. 3 bis 5 Commands, Story mit mehreren Aggregates mit unabhängigen Invarianten, Story ohne erkennbaren Nutzen (technische Schicht), Story, die von einer späteren Story desselben Epics abhängt. **Größe:** S (ein Command, wenige Regeln), M (2 bis 4 Commands oder ein Regelwerk), L (mehr): L wird geteilt.

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Story 1 zu dick | Story 1 enthält Ausnahmen oder Automatisierung | "ST-003 enthält schon die automatische Neuberechnung (POL-006). In Story 2 verschieben, Story 1 berechnet auf Knopfdruck? Vorschlag: ja, kleiner und früher lauffähig." |
| Technischer Schnitt | Story "Datenmodell", "Oberfläche" | umformulieren entlang einer Achse |
| Abhängigkeit über Kontexte | Story braucht Daten aus anderem Kontext | Abhängigkeit zur konkreten Story des anderen Epics eintragen, ggf. Übergangslösung |

## Runde 4: Milestones schneiden

### Kriterien (Default-Vorschlag)

| Kriterium | Frage | Richtung |
|---|---|---|
| Ziel-Beitrag | Wie stark trägt die Story zu einem Ziel bei? | hoch zuerst |
| Risiko und Lernziel | Klärt die Story eine große Unsicherheit (fachlich, Akzeptanz, extern)? | riskant zuerst |
| Abhängigkeit | Hängen andere Stories davon ab? | Voraussetzungen zuerst |
| Aufwand | relative Größe | bei gleichem Wert klein zuerst |
| Core-Anteil | Liegt die Story in einer Core-Subdomäne? | Core zuerst |

Der RE gewichtet. Ohne Angabe gilt die Reihenfolge der Tabelle. Keine Punktwerte, außer der RE will sie.

### MVP-Regeln

- **Walking Skeleton:** ein durchgängiger Nutzerfluss über das Backbone, vom ersten Schritt bis zum ersten Nutzen. Spalten, die für den Fluss nicht nötig sind, bleiben im MVP leer.
- Mindestens Story 1 eines **Core-Epics**: Das MVP soll das Unterscheidende zeigen, nicht nur Verwaltung.
- **Abhängigkeitsvollständig:** jede MVP-Story hängt nur von MVP-Stories oder Übergangslösungen ab.
- Supporting und Generic nur so weit, wie der Fluss sie braucht, gern als Übergangslösung.
- Ein **Lernziel**: Was soll das MVP beweisen (z. B. "Nutzer verstehen den erzeugten Pflanzplan")?

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Lücke im Fluss | Backbone-Spalte im Fluss ohne MVP-Story | "Ohne ST-006 (Kalender ansehen) sieht der Nutzer den Plan nicht. In MS-001? Vorschlag: ja." |
| Was bricht | Story soll aus dem MVP | Folgen nennen: "Ohne ST-009 fehlen ST-003 die Pflanzen. Übergangslösung (Startliste) oder drinlassen?" |
| Kein Core | MVP nur Supporting/Generic | "Das MVP enthält keine Core-Story. Damit lernen wir nichts über den Kernnutzen. ST-003 aufnehmen?" |
| MVP zu groß | mehr als ca. ein Drittel aller Stories oder viele Stories M | "MS-001 hat 14 Stories. Welche Spalte kann vorerst manuell laufen?" |
| Milestone ohne Ziel | Milestone ist nur Restmenge | "Was soll MS-003 erreichen oder beweisen? Vorschlag: ..." |
| Rückwärtsabhängigkeit | Story hängt von späterem Milestone ab | sofort als Einzelfrage, Story verschieben oder Abhängigkeit auflösen |

## Runde 5: Verankern

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Abdeckung Commands | `CMD`/`POL` ohne Story und nicht ausgeschlossen | "CMD-021 ist keiner Story zugeordnet. Zu ST-011?" |
| Map vs. Records | Zelle in der Map weicht von Epic-/Story-Records ab | selbst korrigieren aus den Epic-/Story-Records (führend), im Bericht nennen |
| Graph vs. Records | Kante fehlt oder zu viel | selbst korrigieren aus den Epic-/Story-Records, im Bericht nennen |
| Befunde Vorschritte | fehlende Commands, Regeln, Kontexte | Übersicht mit Verweis auf den Schritt, `Q` bei Bedarf |

## Formulierungsregeln

- **Eine Nachricht, eine Frage, ein Thema.** Risikoarmes als Sammelvorschlag mit einer Bestätigungsfrage.
- Den Default-Vorschlag so formulieren, dass "ok" reicht, mit Begründung in einem Satz. Optionen höchstens 3.
- Fundstellen nennen (IDs), damit der RE ohne Nachschlagen antworten kann.
- Planungsbegriffe beim ersten Vorkommen in einem Halbsatz erklären ("Walking Skeleton, also: der schmalste Weg, der einmal komplett durchläuft").
- Keine DDD- oder Planungsbegriffe in Fragen, die an den Kunden weitergegeben werden ("Was muss die erste Version mindestens können, damit Sie sie ausprobieren würden?").
- Fragen, die sich aus vorhandenen Artefakten oder früheren Entscheidungen beantworten lassen, nicht stellen.

## Darstellung

**Feature Map (Tabelle):** Spalten = Backbone-Prozesse in Nutzerreihenfolge, darüber eine Kopfzeile mit dem Bounded Context. Zeilen = Milestones (`MS-001` oben, `MS-999` unten). Zellen = Stories (`ST-003 Grundplan`), mehrere durch `<br>` getrennt. Core-Stories **fett**, Übergangslösungen mit `(Ü)`, Annahmen mit `(a)`. Bei mehr als ca. 8 Spalten: eine Tabelle je Bounded Context plus eine Übersicht nur mit Epic-IDs.

**Abhängigkeitsgraph (Mermaid):**

- `flowchart LR`, ein Knoten je Story: `ST003["ST-003 Grundplan"]`, gruppiert per `subgraph` nach Milestone.
- Kante von der Voraussetzung zur abhängigen Story (`ST009 --> ST003`).
- Klassen: `core` (kräftig), `supporting` (normal), `generic` (blass), `uebergang` (gestrichelt). Farben neutral, in hellem und dunklem Theme lesbar.
- Im Rundenabschluss nur den MVP-Graph zeigen, in der generierten Feature-Map-Sicht den Gesamtgraph.
- Graph und Map werden aus den Epic- und Story-Records erzeugt und nie von Hand gepflegt.
