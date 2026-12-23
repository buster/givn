# Spezifikation Schritt 5: Context Mapping

Status: Entwurf (MVP-Stufe 1)
Beteiligte: Requirements Engineer (RE, Sparringspartner und Freigeber) + KI-Skill `context-mapping`

## 1. Ziel

Aus den BC-Kandidaten und Schnittstellen des Process Modelling und dem Glossar entsteht im Dialog die **strategische Sicht** auf die Domäne:

- **Bounded Contexts** sind bestätigt (nicht mehr Kandidaten), einschließlich externer Kontexte.
- **Subdomänen** sind als Core, Supporting oder Generic eingeordnet und den Kontexten zugeordnet.
- Jede **Beziehung** zwischen Kontexten hat Richtung (Upstream/Downstream) und Muster.
- Eine **Context Map** (Diagramm plus Tabelle) ist die Landkarte der Knowledge DB.

Begründung: Feature Stories liegen in genau einem Bounded Context (Schritt 6). Ein KI-Agent im SWE muss wissen, wessen Modell an einer Schnittstelle gilt und ob er übersetzen muss. Die Core-Einordnung steuert den MVP-Schnitt in Schritt 7 und die Sorgfalt der BDD-Specs in Schritt 8.

## 2. Scope MVP

In Scope:
- Bestätigung, Änderung oder Verwerfung der BC-Kandidaten, Entscheidung offener Alternativen
- Externe Kontexte für Fremdsysteme
- Subdomänen mit Einordnung und Zuordnung zu Kontexten
- Beziehungen mit Upstream/Downstream und Muster, begründet
- Context Map als Mermaid-Diagramm und Tabelle, eine Kontextdatei je Bounded Context als zusammengeführte Sicht
- Pause/Fortsetzen, Sprachprüfung vor jeder Freigabe

Nicht in Scope (spätere Iterationen):
- Technische Integrationsarchitektur (Protokolle, Messaging, APIs, Services, Deployments)
- Teamtopologie und Organisationsentwurf (nur erfasst, wenn bekannt)
- Core Domain Charts, Bounded Context Canvas in voller Tiefe
- Automatische Diagrammerzeugung per Skript (der MVP erzeugt das Mermaid durch die KI aus der Tabelle)

## 3. Knowledge-DB-Struktur (Ausschnitt für Schritt 5)

```
knowledge/
  context-map.md                Context Map (CM): Diagramm, Beziehungen, externe Kontexte, Teams
  domain/
    subdomains.md               Subdomänen (SD) mit Einordnung
    bounded-contexts/           Bestätigte Bounded Contexts, eine Datei je Kontext
      BC-001-<kurzname>.md      Verantwortung, Subdomäne, Sprache, Modell, Beziehungen
    bc-candidates.md            Eingang, nach Schritt 5 nur noch Verweise
    interfaces.md               Eingang, ergänzt um Spalte "Beziehung (CM)"
  glossary.md                   Eingang, nur lesen
  open-questions.md
  _state/context-mapping.yaml   Dialogzustand
```

**Entscheidung (RE, 2026-11-26): eine Datei je Bounded Context** in `domain/bounded-contexts/`. Ab Schritt 5 sind die Grenzen bestätigt, Umzüge sind selten. Eine Datei je Kontext ist die Einheit, auf die Features (Schritt 6) und Feature Stories (Schritt 8) verweisen, und lässt sich einzeln lesen, reviewen und als Diff verfolgen. Die Kontextdateien lösen `bc-candidates.md` ab. Dort bleibt je Kandidat ein Verweis (`→ bounded-contexts/BC-001-bestellwesen.md`), so wie `definitions.md` nach Schritt 4 auf `TERM` verweist. Die Entscheidungsgeschichte (Alternativen) wandert mit in die Datei. Verworfene Kandidaten bekommen keine Datei. Die Git-Historie bewahrt den alten Stand.

**Dateinamen:** ID plus Kurzname in Kleinbuchstaben, Umlaute ausgeschrieben (`BC-002-saisonplanung.md`). Verweise laufen über die ID. Bei Umbenennung eines Kontexts wird die Datei umbenannt, die ID bleibt. Beim Teilen entsteht eine neue Datei mit neuer ID. Beim Zusammenlegen geht eine Datei in der anderen auf, die ID wird in `bc-candidates.md` als `aufgegangen in` geführt. Die Übersicht aller Kontexte steht als Tabelle in `context-map.md`.

**Entscheidung `context-map.md` auf oberster Ebene:** Die Context Map ist kontextübergreifend und Einstieg in die Knowledge DB, wie das Glossar.

**Führung:** Ab Schritt 5 sind die Kontextdateien führend für Grenzen, Verantwortung und Sprache je Kontext, `context-map.md` für Beziehungen, `subdomains.md` für die Einordnung. `interfaces.md` bleibt führend für Gegenstand und Art der Schnittstellen und verweist auf `CM`.

ID-Präfixe neu: `SD` Subdomäne, `CM` Beziehung. `BC`-IDs bleiben stabil. Externe Kontexte bekommen ebenfalls eine `BC`-ID mit Kennzeichen `extern`.

### Felder je Beziehung (CM)

| Feld | Pflicht | Inhalt |
|---|---|---|
| Upstream, Downstream | ja | `BC`-IDs mit Namen. Bei Partnership und Shared Kernel: beide gleichrangig, Richtung `↔` |
| Muster Upstream | ja, falls zutreffend | Open Host Service, Published Language, Supplier |
| Muster Downstream | ja, falls zutreffend | Conformist, Anti-Corruption Layer, Customer |
| Beidseitiges Muster | statt der beiden oben | Partnership, Shared Kernel, Separate Ways |
| Schnittstellen | ja (außer Separate Ways) | `IF`-IDs |
| Begründung | ja | ein bis zwei Sätze, aus den Prüffragen |
| Grundlage Team | ja | bekannt / angenommen / unbekannt |
| Quelle, Status, Confidence | ja | wie alle Artefakte |

## 4. Dialogablauf

### Start

1. KI liest `_state/context-mapping.yaml` (falls vorhanden), die Artefakte aus Schritt 3 und 4 und die Vision.
2. Neuer Start: Analyse ohne Fragen, Zusammenfassung in max. 10 Zeilen. Fortsetzung: Runde, Stand, offene Punkte.
3. Der RE bestätigt den Start von Runde 1.

### Regeln für alle Runden

Wie in Schritt 3 und 4: eine Frage pro Nachricht, Rückfragen einzeln und sofort (höchstens 2 je Thema), Frageschlange intern, Steuerkommandos, `Q` mit Annahme bei Kundenfragen, Schreiben erst nach Freigabe, Sammelvorschläge für Risikoarmes.

Zusätzlich: **Jeder Vorschlag wird begründet** (ein Satz), weil Einordnung und Muster Abwägungen sind. Ab Runde 3 zeigt die KI den Entwurf vor der Freigabefrage als Mermaid-Diagramm im Chat (auf Wunsch jederzeit mit `Karte zeigen`).

### Runden

| Runde | Fokus | Output | Typische Prüfung durch die KI |
|---|---|---|---|
| 1 Kontexte bestätigen | Kandidaten bestätigen, Alternativen entscheiden, externe Kontexte, Zuständigkeit | Kontextliste in `_state/` | Offene Alternativen, Homonyme über Grenzen, Kontext ohne eigene Sprache, zu großer oder zu kleiner Kontext |
| 2 Subdomänen | Zerlegung des Problemraums, Einordnung, Zuordnung zu Kontexten | `subdomains.md` | Differenzierung laut Vision, Komplexität der Regeln, Standard erhältlich, 1:1-Zuordnung |
| 3 Beziehungen und Muster | Richtung, Einfluss, Stabilität, Übersetzung, Muster je Paar | `CM` in `_state/`, Diagrammentwurf | Aufrufrichtung ≠ Upstream, gegenseitige Abhängigkeit, Core als Conformist, externe Modelle ohne ACL |
| 4 Verankern | Context Map, Kontextdateien, `interfaces.md`, Abdeckung | Freigegebene Artefakte | Jede `IF` hat `CM`, Diagramm = Tabelle, jeder BC hat SD |

**Rückwirkung auf Schritt 3 und 4:** Eine Grenzänderung in Runde 1 betrifft Events, Regeln, Read Models, Schnittstellen und Glossarkontexte. Die KI nennt die Folgen als Übersicht und lässt die Änderung einzeln bestätigen. Nach Freigabe gehen die betroffenen Artefakte auf `draft`. Glossarkontexte ändert die Sprachprüfung (Befund F, Begriff im fremden Kontext) bzw. der Skill `ubiquitous-language`, nicht `context-mapping`.

## 5. Fragenkatalog und Heuristiken

Siehe `heuristics.md`. Kernfragen je Beziehung:

1. **Wessen Modell gilt?** Wer definiert die Begriffe und Daten, die über die Schnittstelle gehen?
2. **Einfluss:** Kann der Downstream Änderungen beim Upstream erwirken (gleiches Team, abgestimmte Planung, Fremdanbieter)?
3. **Stabilität:** Ändert sich das Modell des Upstream oft? Ist es ein Fremd- oder Altsystem?
4. **Übersetzung:** Passt das Modell des Upstream zur Sprache des Downstream, oder muss übersetzt werden?
5. **Abnehmer:** Hat der Upstream mehrere Abnehmer, für die sich eine veröffentlichte Schnittstelle lohnt?

## 6. Pause, Fortsetzen, Blockaden

- Zustand in `_state/context-mapping.yaml`: Runde, Frageschlange, Kontextliste, Subdomänen- und Beziehungsentwürfe, Entscheidungen.
- Fortsetzen meldet Runde, offene Themen und wartende Kundenfragen.
- Offene Kundenfragen (häufig zu Teams, Fremdsystemen, Zukaufbarkeit) blockieren die Runde nicht, wenn eine Annahme vorliegt. Betroffene `CM` oder `SD` behalten `confidence: assumed`.

## 7. Definition of Done für Schritt 5

- Jeder BC-Kandidat ist bestätigt, geändert oder verworfen. Offene Alternativen sind entschieden.
- Jeder Bounded Context ist genau einer Subdomäne zugeordnet oder die Abweichung ist begründet. Mindestens eine Core-Subdomäne ist benannt.
- Jede Schnittstelle gehört zu einer Beziehung `CM` mit Richtung und Muster.
- Jedes Fremdsystem ist ein externer Kontext mit Beziehung.
- Gegenseitige Abhängigkeiten sind bewusst entschieden.
- Muster auf Basis unbekannter Teambeziehungen sind `assumed`, bei Bedarf mit `Q`.
- Diagramm und Beziehungstabelle stimmen überein.
- Sprachprüfung ohne offene Befunde.
- Der RE hat Context Map, Subdomänen und Bounded Contexts freigegeben (`reviewed` oder `approved`).

## 8. Offene Punkte (beim Test klären)

1. Sind die Teamfragen in der Vorphase sinnvoll, oder sollte Schritt 5 organisatorische Muster ganz weglassen und nur Modellabhängigkeiten zeigen?
2. Reichen die Felder der Kontextdatei als Eingang für Schritt 6 und 8, oder fehlt etwas (z. B. Invarianten je Aggregate, UX-Bereiche)?
3. Ist Mermaid in der Arbeitsumgebung des RE und des Kunden ohne Installation lesbar (VS Code, Git-Hoster, Miro)?
4. Braucht es für kleine Projekte (wenige Kontexte, ein Team) eine verkürzte Fassung mit zwei Runden?
5. Soll die Subdomänen-Einordnung mit dem Kunden abgestimmt werden (Folgetermin), weil sie die Roadmap steuert?
