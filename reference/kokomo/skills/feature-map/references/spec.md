# Spezifikation Schritte 6 und 7: Feature Map und Roadmap

Status: Entwurf (MVP-Stufe 1)
Beteiligte: Requirements Engineer (RE, Sparringspartner und Freigeber) + KI-Skill `feature-map`

## 1. Ziel

Aus Prozessmodell, Context Map und Vision entsteht im Dialog eine **agile Produktplanung**:

- **Features** (high level): je ein zusammenhängender Nutzerwert in genau einem Bounded Context.
- **Ausbaustufen** je Feature (iterativ): von der einfachsten Fassung mit Nutzen bis zum vollen Umfang.
- **Releases** (inkrementell): Scheiben über alle Features. `REL-001` ist das MVP, ein durchgängiger Walking Skeleton.
- **Feature Map** analog zum Story Mapping: Backbone (Prozesse) × Releases, in den Zellen die Ausbaustufen.
- **Roadmap:** Ziele, Strategie je Subdomäne, Kriterien, Releases mit Ziel und Lernziel.

Begründung: KI-Agenten im SWE setzen ganze Features um. Damit sie früh lauffähige Software liefern, braucht es einen Schnitt, der schmal und durchgängig beginnt und dann in die Tiefe wächst. Die DDD-Einordnung (Core, Supporting, Generic) steuert, wo eigene Entwicklung lohnt und wo zugekauft oder vereinfacht wird.

**Entscheidung (RE, 2026-11-27): Schritte 6 und 7 in einem Skill.** Features finden und in Stufen und Releases schneiden gehören in einer Feature Map zusammen. Getrennte Skills würden die Map zweimal bauen und den Schnitt des ersten Skills im zweiten wieder aufbrechen. Die Spezifikation (Feature Stories mit BDD-Specs) ist ein eigener Workflowabschnitt mit eigenem Skill (`feature-story`), weil sie pro Release und Stufe in die Tiefe geht und einen anderen Rhythmus hat (Entscheidung RE, 2026-11-29, Feedback Nr. 11).

**Entscheidung (RE, 2026-11-27): Die Ausbaustufe ist die Einheit der Feature Story.** Der Spezifikationsabschnitt erzeugt je Ausbaustufe eine Feature Story mit BDD-Specs. Die Größenregel ("ein KI-Agent setzt es in einem Arbeitsgang um") gilt für die Stufe.

## 2. Scope MVP

In Scope:
- Backbone aus den Prozessen, Ziele mit Visionsverweis
- Features high level mit Schnittregeln und Abdeckungsprüfung
- Strategie je Feature aus der Subdomänen-Art (eigen, eigen einfach, Standardlösung, Übergangslösung)
- Ausbaustufen je Feature mit Umfang, Auslassungen, Abhängigkeiten, Größe, Risiko
- Releases mit Ziel, Lernziel, Inhalt und Reihenfolge, MVP als Walking Skeleton
- Feature Map als Tabelle, Abhängigkeitsgraph als Mermaid
- Neuplanung (Wiedereinstieg in Runde 3 oder 4), Pause/Fortsetzen, Sprachprüfung vor jeder Freigabe

Nicht in Scope (spätere Iterationen):
- Feature Stories, BDD-Szenarien, DoD je Stufe (eigener Spezifikationsabschnitt, Skill `feature-story`)
- Aufwandsschätzung in Tagen, Kapazitätsplanung, Termine, Sprints
- Bewertungsverfahren mit Zahlen (WSJF, Kano, Scoring-Matrix), solange der RE sie nicht verlangt
- Technische Architektur, Make-or-Buy-Bewertung von Produkten (nur Vorschlag und Kundenfrage)
- Automatische Erzeugung von Map und Graph per Skript (der MVP erzeugt sie durch die KI aus den Feature-Dateien)

## 3. Knowledge-DB-Struktur (Ausschnitt für Schritte 6 und 7)

```
knowledge/
  roadmap/
    roadmap.md                  Ziele (GOAL), Strategie, Kriterien, Releases (REL), MVP-Begründung
    feature-map.md              Feature Map, Abhängigkeitsgraph, verworfene Features
  features/
    F-001-<kurzname>/
      F-001-<kurzname>.md       Feature high level mit Ausbaustufen
      (Spezifikation: je Stufe eine Datei F-001.1-<stufenname>.md mit Story und Gherkin-Szenarien)
  open-questions.md
  _state/feature-map.yaml       Dialogzustand
```

**Entscheidung: ein Ordner je Feature.** Der Spezifikationsabschnitt legt je Ausbaustufe eine Story-Datei (Markdown mit Gherkin-Blöcken, Entscheidung RE 2026-11-29) neben die Feature-Datei.

**Schnittstelle zum Spezifikationsabschnitt:** Eingang sind `roadmap/feature-map.md` und `features/F-*/F-*.md` mit den Stufen (Release, Reihenfolge, Umfang, Abhängigkeiten). Die Ausbaustufe bleibt die Einheit.

**Führung:** Die Feature-Dateien sind führend für Inhalt, Strategie, Stufen, Abhängigkeiten und Release je Stufe. `feature-map.md` und der Abhängigkeitsgraph werden daraus erzeugt und nie von Hand gepflegt. `roadmap.md` ist führend für Ziele, Kriterien und Release-Definitionen (Ziel, Lernziel).

**IDs:**
- `F-001` Feature, `F-001.1` Ausbaustufe (Nummer innerhalb des Features, fortlaufend). Eine Stufe behält ihre Nummer, auch wenn sie in ein anderes Release wandert. Eine neue Stufe zwischen zwei bestehenden bekommt die nächste freie Nummer, die Reihenfolge steht in der Tabelle.
- `REL-001` ist das MVP, danach `REL-002`, `REL-003`. Ein Release `REL-999` "später" sammelt Geplantes ohne Termin.
- `GOAL-001`, falls die Vision keine Ziel-IDs hat. Jedes Ziel verweist auf den Visionsabschnitt.

### Felder je Feature

| Feld | Pflicht | Inhalt |
|---|---|---|
| Titel, Kurzbeschreibung | ja | ein Satz Nutzen in Fachsprache |
| Nutzer | ja | `ACT`-IDs (oder System bei rein automatischen Features) |
| Ziele | ja | `GOAL`-IDs oder Begründung "Voraussetzung für F-xxx" |
| Bounded Context, Subdomäne, Art | ja | `BC`, `SD`, Core/Supporting/Generic |
| Strategie | ja | eigen · eigen einfach · Standardlösung integrieren · Übergangslösung (je Stufe möglich) |
| Modell | ja | beteiligte `PROC`, `CMD`, `EV`, `POL`, `RM`, `RULE` (IDs) |
| Ausbaustufen | ja | Tabelle, siehe unten |
| Abhängigkeiten | ja | zu anderen Features/Stufen und Kontexten (`CM`, `IF`) |
| Grobe UX-Hinweise | nein | Screens, Interaktionen in Stichworten |
| Out of Scope, Annahmen | ja | auch "keine" |

### Felder je Ausbaustufe

| Feld | Inhalt |
|---|---|
| Stufe | `F-001.1` und Kurzname |
| Nutzen | was der Nutzer nach dieser Stufe kann |
| Umfang | Commands, Regeln, Varianten, Rollen dieser Stufe (IDs, Stichworte) |
| Bewusst ausgelassen | was erst eine spätere Stufe bringt, inkl. Übergangslösung |
| Abhängig von | andere Stufen (eigene oder fremde) |
| Release | `REL`-ID |
| Größe | S / M / L (relativ, L wird geteilt) |
| Risiko | fachlich / extern / technisch / gering, ein Stichwort Begründung |
| Status | draft / reviewed / approved, später `story` (Feature Story vorhanden) |

## 4. Dialogablauf

### Start

1. KI liest `_state/feature-map.yaml` (falls vorhanden), die Artefakte aus Schritt 3 bis 5 und die Vision.
2. Neuer Start: Analyse ohne Fragen, Zusammenfassung in max. 10 Zeilen. Fortsetzung: Runde, Stand, offene Punkte. Neuplanung: was hat sich geändert, Einstieg in die passende Runde.
3. Der RE bestätigt den Start von Runde 1.

### Regeln für alle Runden

Wie in Schritt 3 bis 5: eine Frage pro Nachricht, Rückfragen einzeln und sofort (höchstens 2 je Thema), Frageschlange intern, Steuerkommandos, `Q` mit Annahme bei Kundenfragen, Schreiben erst nach Freigabe, Sammelvorschläge für Risikoarmes.

Zusätzlich: **Jeder Schnitt- und Release-Vorschlag wird begründet** (ein Satz). Ab Runde 3 zeigt die KI vor der Freigabefrage die Feature Map als Tabelle im Chat (jederzeit mit `Map zeigen`), ab Runde 4 den Abhängigkeitsgraph des MVP (jederzeit mit `Graph zeigen`).

### Runden

| Runde | Fokus | Output | Typische Prüfung durch die KI |
|---|---|---|---|
| 1 Backbone und Ziele | Prozesse in Nutzerreihenfolge, Ziele, Erweiterungen | Backbone, `GOAL` in `_state/` | Prozess ohne Kontext, Ziel ohne Prozess, Erweiterung ohne Modell |
| 2 Features schneiden | Features je Prozess und Kontext | Feature-Dateien (ohne Stufen) | Schnittregeln, Prozess über mehrere Kontexte, Commands ohne Feature, Ziele ohne Feature |
| 3 Strategie und Ausbaustufen | Strategie aus Subdomänen-Art, Stufen je Feature | Feature-Dateien mit Stufen | Core mit nur einer Stufe, Supporting mit vielen Stufen, Generic als Eigenbau, Stufe ohne Nutzen, Stufe der Größe L |
| 4 Releases schneiden | Kriterien, MVP, weitere Releases, Reihenfolge | Releases in `_state/`, Map-Entwurf | Walking Skeleton durchgängig, Abhängigkeiten vollständig, Core im MVP, Release ohne Ziel |
| 5 Verankern | Roadmap, Feature Map, Graph, Abdeckung | Freigegebene Artefakte | Map und Graph = Feature-Dateien, DoD |

**Rückwirkung auf Schritt 3 bis 5:** Fehlt beim Schneiden ein Command, eine Regel oder ein Read Model, oder passt ein Feature in keinen Kontext, ist das ein Befund für den jeweiligen Schritt. Die KI nennt ihn, legt bei Bedarf einen `Q` an und arbeitet mit Annahme weiter. Sie ändert Artefakte der Vorschritte nicht selbst.

**Rückwirkung auf die Spezifikation:** Bei einer Neuplanung können Stufen mit vorhandener Feature Story betroffen sein (Umfang geändert, Release verschoben, geteilt). Die KI nennt die betroffenen Stories. Deren Status geht nach Freigabe auf `draft`.

## 5. Kernfragen

1. **Nutzerfluss:** In welcher Reihenfolge erlebt der Nutzer die Prozesse? Was ist der kürzeste Weg zum ersten Nutzen?
2. **Schnitt:** Liefert das Feature einen erkennbaren Nutzen in genau einem Kontext und ist es allein abnehmbar?
3. **Strategie:** Unterscheidet uns das (Core), brauchen wir es speziell (Supporting) oder gibt es das fertig (Generic)?
4. **Stufe 1:** Was ist die einfachste Fassung, mit der ein Nutzer schon etwas erreicht? Was darf vorerst manuell oder vereinfacht sein?
5. **Release:** Was wollen wir mit diesem Release lernen oder beweisen? Was bricht, wenn eine Stufe fehlt?

Details und Signale: `heuristics.md`.

## 6. Pause, Fortsetzen, Blockaden

- Zustand in `_state/feature-map.yaml`: Runde, Frageschlange, Backbone, Ziele, Feature- und Stufenentwürfe, Kriterien, Releases, Entscheidungen.
- Fortsetzen meldet Runde, offene Themen und wartende Kundenfragen.
- Offene Kundenfragen (häufig zu Zukauf, Prioritäten, Release-Zielen) blockieren die Runde nicht, wenn eine Annahme vorliegt. Betroffene Features und Releases behalten `confidence: assumed`.

## 7. Definition of Done für Schritte 6 und 7

- Jeder relevante Command und jede Policy ist einer Ausbaustufe zugeordnet oder bewusst ausgeschlossen.
- Jedes Ziel hat mindestens ein Feature, Features ohne Ziel sind begründet.
- Jedes Feature liegt in genau einem Bounded Context und hat Nutzer, Nutzen, Strategie und mindestens eine Stufe.
- Jede Stufe hat Release, Größe und Abhängigkeiten, keine Stufe hat Größe L.
- Das MVP ist ein durchgängiger Walking Skeleton, enthält mindestens eine Core-Stufe und ist abhängigkeitsvollständig.
- Keine Stufe hängt von einer Stufe in einem späteren Release ab.
- Jedes Release hat Ziel und Lernziel, bewusste Auslassungen des MVP sind festgehalten.
- Feature Map und Abhängigkeitsgraph stimmen mit den Feature-Dateien überein.
- Sprachprüfung ohne offene Befunde.
- Der RE hat Roadmap, Feature Map und Features freigegeben (`reviewed` oder `approved`), bei Bedarf nach Abstimmung mit dem Kunden.

## 8. Offene Punkte (beim Test klären)

1. Ist das Backbone aus Prozessen richtig, oder lesen RE und Kunde die Map besser entlang von Nutzeraktivitäten (wie beim Story Mapping)?
2. Passen die Schnittregeln und die Warnsignale für die Stufengröße (ca. 3 bis 5 Commands)?
3. Reicht S/M/L als Größe, oder braucht die Release-Planung mehr?
4. Wie viele Releases plant man sinnvoll in der Vorphase (MVP plus zwei, Rest in "später")?
5. Ist die Feature Map als Markdown-Tabelle bei vielen Prozessen lesbar, oder braucht es eine Darstellung je Kontext bzw. den Export nach Miro?
6. Soll die Roadmap mit dem Kunden in einem Folgetermin abgestimmt werden, bevor die Spezifikation beginnt?
