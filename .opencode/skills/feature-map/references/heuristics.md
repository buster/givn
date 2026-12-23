# Heuristiken (Schritte 6 und 7)

Nutze diese Heuristiken, um aus dem Eingang Themen für die **Frageschlange** zu bilden. Sortierung nach Wirkung: Core vor Supporting vor Generic, MVP-relevante Themen vor späteren, Abhängigkeitsknoten (viele hängen davon ab) vor Blättern, zuletzt Sammelvorschläge. Im Dialog wird immer nur **eine** Frage gestellt.

## Analyse beim Start

**Quellen**, in dieser Reihenfolge:

1. `context-map.md`, `domain/subdomains.md`, `domain/bounded-contexts/BC-*.md` (Kontexte, Art, Modell, Beziehungen)
2. `domain/process-model.md` (Prozesse, Commands, Policies)
3. `vision/` (Ziele, zentrale Funktionen, Nutzen, perspektivische Erweiterungen)
4. `domain/actors.md`, `domain/read-models.md`, `domain/rules.md`, `domain/interfaces.md`
5. `glossary.md`, `open-questions.md` und Entscheidungen in `_state/` der Vorschritte

Je Feature-Kandidat festhalten: Prozess(e), Kontext, Art, Commands/Policies, Regeln, Read Models, Nutzer, Ziele, vermutete Abhängigkeiten.

## Runde 1: Backbone und Ziele

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Nutzerreihenfolge | Nummernreihenfolge der Prozesse weicht vom Erleben des Nutzers ab | "Backbone in Nutzerreihenfolge: PROC-001 → PROC-002 → PROC-004 → PROC-006 → PROC-007. PROC-003 und PROC-010 als Pflege am Rand. Passt das?" |
| Querschnitt | Einrichten, Verwaltung, Konto | als Randspalte vorschlagen, nicht in den Fluss |
| Ziele fehlen | Vision ohne `GOAL`-IDs | Sammelvorschlag: "Ziele aus der Vision: GOAL-001 *Gartenwissen an einem Ort* (1), GOAL-002 *Pflanzzeiten nicht verpassen* (2.2) ... Passt das?" |
| Ziel ohne Prozess | Vision-Ziel, zu dem kein Prozess gehört | "GOAL-004 (3, einfache Bedienung) ist eine Qualität, kein Prozess. Als Kriterium für alle Features führen? Vorschlag: ja." |
| Erweiterungen | Abschnitt "perspektivisch", "später" in der Vision | einmal fragen: "Die Vision nennt drei Erweiterungen (5.1 bis 5.3). In die Planung als REL-999 *später*, ohne Ausbaustufen? Vorschlag: ja." |

## Runde 2: Features schneiden

### Schnittregeln

- Ein Feature liegt in genau **einem** Bounded Context. Abläufe über mehrere Kontexte werden zu mehreren Features mit Abhängigkeit über die Schnittstelle (`IF`, `CM`).
- Es liefert einem Nutzer (`ACT`) oder dem System einen **erkennbaren Nutzen**, der sich auf ein Ziel beziehen lässt.
- Es ist **allein abnehmbar**, ggf. mit Stub für Nachbarn.
- Es ist ein **fachlicher** Schnitt, kein technischer (keine Features "Datenbank", "Oberfläche", "Schnittstelle").
- Größe ist hier zweitrangig: Große Features werden in Runde 3 in Stufen geteilt. Nur teilen, wenn ein Feature mehrere unabhängige Nutzen hat.

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| 1:1 aus Prozess | Prozess liegt in einem Kontext und hat einen Nutzen | Sammelvorschlag: "F-001 aus PROC-002, F-002 aus PROC-003 ... Passt das?" |
| Prozess über Kontexte | Prozess mit Events in zwei Kontexten | "PROC-004 läuft durch BC-001 und BC-002. Zwei Features: F-004 *Pflanzplan erzeugen* (BC-002) liest Pflanzeninformation von F-001 (BC-001, IF-003). Passt das?" |
| Mehrere Nutzen | Feature mit Nutzern oder Zielen, die nichts miteinander zu tun haben | "F-006 dient zwei Zielen mit eigenen Commands. Teilen in ...?" |
| Zu klein | Feature ohne eigenen Nutzen, nur Teil eines anderen Ablaufs | "F-009 *Aufgabe löschen* hat keinen eigenen Nutzen. Zu F-008 *Aufgaben bearbeiten*?" |
| Rein automatisch | Policy-Kette ohne Nutzerinteraktion | eigenes Feature mit Nutzer "System", wenn der Nutzen erkennbar ist (z. B. Erinnerung) |
| Generic | Konto, Anmeldung, Benachrichtigung, Zahlung, Ablage | "F-010 *Anmelden*: Standardlösung integrieren statt bauen? Vorschlag: ja, Feature beschreibt nur die Anbindung." |
| Command ohne Feature | Abdeckungslücke | "CMD-014 gehört zu keinem Feature. Zu F-005, eigenes Feature oder bewusst ausschließen?" |
| Ziel ohne Feature | Abdeckungslücke | "GOAL-003 hat kein Feature. Fehlt ein Prozess (Befund für Schritt 3) oder ist das Ziel später?" |

## Runde 3: Strategie und Ausbaustufen

### Strategie aus der Subdomänen-Art

| Art | Strategie (Default) | Stufen | Sorgfalt in der Spezifikation |
|---|---|---|---|
| Core | eigen: selbst bauen, sorgfältig modellieren | meist 2 bis 4, Stufe 1 früh ins MVP | hoch: alle Invarianten und Varianten |
| Supporting | eigen einfach: selbst bauen, bewusst schlicht | 1 bis 2 | mittel: Happy Path, wichtige Regeln |
| Generic | Standardlösung integrieren (Produkt, Dienst, Bibliothek) | 1 (Anbindung), ggf. 2 (Anpassung) | gering: Integrationsszenarien |
| alle | Übergangslösung für frühe Stufen: manuell, fest eingestellt, Stub, Import | nur als Stufe 1, Ablösung in späterer Stufe | Szenarien für die Übergangslösung |

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Core mit einer Stufe | Core-Feature ohne Ausbau | "F-004 (Core) hat nur eine Stufe. Liegt dort wirklich der Kernnutzen? Vorschlag: Stufe 1 Grundplan, Stufe 2 Varianten, Stufe 3 Anpassung." |
| Supporting vergoldet | Supporting-Feature mit drei und mehr Stufen | "F-007 (Supporting) hat vier Stufen. Reichen zwei? Vorschlag: ..." |
| Generic als Eigenbau | Generic-Feature mit eigener Fachlogik | "F-010 baut Anmeldung selbst. Bewusst? Vorschlag: Standardlösung, Kunde entscheidet (Q)." |
| Übergangslösung | Nachbar-Feature erst in späterem Release, MVP braucht Daten | "F-001 (Pflanzeninformation) kommt im MVP nur als feste Startliste (Übergangslösung), Pflegen erst in REL-002?" |

### Schnittachsen für Ausbaustufen

Jede Stufe baut auf der vorigen auf, liefert Nutzen, ist allein abnehmbar und in einem Arbeitsgang eines KI-Agenten umsetzbar. Geschnitten wird entlang einer dieser Achsen (meist reicht eine je Stufe):

| Achse | Stufe 1 | Spätere Stufen |
|---|---|---|
| Pfad | Happy Path | Ausnahmen, Fehlerfälle, Korrekturen |
| Regeln | einfache oder feste Regel | volles Regelwerk (`RULE`), Sonderfälle |
| Varianten / Daten | eine Variante, ein Typ | weitere Varianten, Typen, Mengen |
| Automatisierung | Nutzer löst manuell aus | Policy löst automatisch aus |
| Rollen | eine Persona | weitere Rollen, Berechtigungen, Teilen |
| Integration | Stub, manuell, Import | angebundene Schnittstelle |
| Komfort | Grundfunktion | Suche, Filter, Vorschläge, Ansichten |

**Warnsignale:** Stufe mit mehr als ca. 3 bis 5 Commands, Stufe mit mehreren Aggregates mit unabhängigen Invarianten, Stufe ohne erkennbaren Nutzen (technische Schicht), Stufe, die von einer späteren Stufe desselben Features abhängt. **Größe:** S (ein Command, wenige Regeln), M (2 bis 4 Commands oder ein Regelwerk), L (mehr): L wird geteilt.

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Stufe 1 zu dick | Stufe 1 enthält Ausnahmen oder Automatisierung | "F-004.1 enthält schon die automatische Neuberechnung (POL-006). In Stufe 2 verschieben, Stufe 1 berechnet auf Knopfdruck? Vorschlag: ja, kleiner und früher lauffähig." |
| Technischer Schnitt | Stufe "Datenmodell", "Oberfläche" | umformulieren entlang einer Achse |
| Abhängigkeit über Kontexte | Stufe braucht Daten aus anderem Kontext | Abhängigkeit zur konkreten Stufe des anderen Features eintragen, ggf. Übergangslösung |

## Runde 4: Releases schneiden

### Kriterien (Default-Vorschlag)

| Kriterium | Frage | Richtung |
|---|---|---|
| Ziel-Beitrag | Wie stark trägt die Stufe zu einem Ziel bei? | hoch zuerst |
| Risiko und Lernziel | Klärt die Stufe eine große Unsicherheit (fachlich, Akzeptanz, extern)? | riskant zuerst |
| Abhängigkeit | Hängen andere Stufen davon ab? | Voraussetzungen zuerst |
| Aufwand | relative Größe | bei gleichem Wert klein zuerst |
| Core-Anteil | Liegt die Stufe in einer Core-Subdomäne? | Core zuerst |

Der RE gewichtet. Ohne Angabe gilt die Reihenfolge der Tabelle. Keine Punktwerte, außer der RE will sie.

### MVP-Regeln

- **Walking Skeleton:** ein durchgängiger Nutzerfluss über das Backbone, vom ersten Schritt bis zum ersten Nutzen. Spalten, die für den Fluss nicht nötig sind, bleiben im MVP leer.
- Mindestens Stufe 1 eines **Core-Features**: Das MVP soll das Unterscheidende zeigen, nicht nur Verwaltung.
- **Abhängigkeitsvollständig:** jede MVP-Stufe hängt nur von MVP-Stufen oder Übergangslösungen ab.
- Supporting und Generic nur so weit, wie der Fluss sie braucht, gern als Übergangslösung.
- Ein **Lernziel**: Was soll das MVP beweisen (z. B. "Nutzer verstehen den erzeugten Pflanzplan")?

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Lücke im Fluss | Backbone-Spalte im Fluss ohne MVP-Stufe | "Ohne F-006.1 (Kalender ansehen) sieht der Nutzer den Plan nicht. In REL-001? Vorschlag: ja." |
| Was bricht | Stufe soll aus dem MVP | Folgen nennen: "Ohne F-002.1 fehlen F-004.1 die Pflanzen. Übergangslösung (Startliste) oder drinlassen?" |
| Kein Core | MVP nur Supporting/Generic | "Das MVP enthält kein Core-Feature. Damit lernen wir nichts über den Kernnutzen. F-004.1 aufnehmen?" |
| MVP zu groß | mehr als ca. ein Drittel aller Stufen oder viele Stufen M | "REL-001 hat 14 Stufen. Welche Spalte kann vorerst manuell laufen?" |
| Release ohne Ziel | Release ist nur Restmenge | "Was soll REL-003 erreichen oder beweisen? Vorschlag: ..." |
| Rückwärtsabhängigkeit | Stufe hängt von späterem Release ab | sofort als Einzelfrage, Stufe verschieben oder Abhängigkeit auflösen |

## Runde 5: Verankern

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Abdeckung Commands | `CMD`/`POL` ohne Stufe und nicht ausgeschlossen | "CMD-021 ist keiner Stufe zugeordnet. Zu F-008.2?" |
| Map vs. Dateien | Zelle in der Map weicht von Feature-Datei ab | selbst korrigieren aus den Feature-Dateien (führend), im Bericht nennen |
| Graph vs. Dateien | Kante fehlt oder zu viel | selbst korrigieren aus den Feature-Dateien, im Bericht nennen |
| Befunde Vorschritte | fehlende Commands, Regeln, Kontexte | Übersicht mit Verweis auf den Schritt, `Q` bei Bedarf |

## Formulierungsregeln

- **Eine Nachricht, eine Frage, ein Thema.** Risikoarmes als Sammelvorschlag mit einer Bestätigungsfrage.
- Den Default-Vorschlag so formulieren, dass "ok" reicht, mit Begründung in einem Satz. Optionen höchstens 3.
- Fundstellen nennen (IDs), damit der RE ohne Nachschlagen antworten kann.
- Planungsbegriffe beim ersten Vorkommen in einem Halbsatz erklären ("Walking Skeleton, also: der schmalste Weg, der einmal komplett durchläuft").
- Keine DDD- oder Planungsbegriffe in Fragen, die an den Kunden weitergegeben werden ("Was muss die erste Version mindestens können, damit Sie sie ausprobieren würden?").
- Fragen, die sich aus vorhandenen Artefakten oder früheren Entscheidungen beantworten lassen, nicht stellen.

## Darstellung

**Feature Map (Tabelle):** Spalten = Backbone-Prozesse in Nutzerreihenfolge, darüber eine Kopfzeile mit dem Bounded Context. Zeilen = Releases (`REL-001` oben, `REL-999` unten). Zellen = Stufen (`F-004.1 Grundplan`), mehrere durch `<br>` getrennt. Core-Stufen **fett**, Übergangslösungen mit `(Ü)`, Annahmen mit `(a)`. Bei mehr als ca. 8 Spalten: eine Tabelle je Bounded Context plus eine Übersicht nur mit Feature-IDs.

**Abhängigkeitsgraph (Mermaid):**

- `flowchart LR`, ein Knoten je Stufe: `F004_1["F-004.1 Grundplan"]`, gruppiert per `subgraph` nach Release.
- Kante von der Voraussetzung zur abhängigen Stufe (`F002_1 --> F004_1`).
- Klassen: `core` (kräftig), `supporting` (normal), `generic` (blass), `uebergang` (gestrichelt). Farben neutral, in hellem und dunklem Theme lesbar.
- Im Rundenabschluss nur den MVP-Graph zeigen, in `feature-map.md` den Gesamtgraph.
- Graph und Map werden aus den Feature-Dateien erzeugt und nie von Hand gepflegt.
