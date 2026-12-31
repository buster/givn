# Spezifikation Schritt 5: Context Mapping

Status: Entwurf (MVP-Stufe 1)
Beteiligte: Requirements Engineer (RE, Sparringspartner und Freigeber) + KI-Skill `context-mapping`

## 1. Ziel

Aus den BC-Kandidaten und Schnittstellen des Process Modelling und den `Term`-Records entsteht im Dialog die **strategische Sicht** auf die Domäne:

- **Bounded Contexts** sind bestätigt (nicht mehr Kandidaten), einschließlich externer Kontexte.
- **Subdomänen** sind als Core, Supporting oder Generic eingeordnet und den Kontexten zugeordnet.
- Jede **Beziehung** zwischen Kontexten hat Richtung (Upstream/Downstream) und Muster.
- Eine **Context Map** (Diagramm plus Tabelle) ist die Landkarte der Knowledge DB.

Begründung: Epics liegen in genau einem Bounded Context (Schritt 6), Stories erben ihn. Ein KI-Agent im SWE muss wissen, wessen Modell an einer Schnittstelle gilt und ob er übersetzen muss. Die Core-Einordnung steuert den MVP-Schnitt in Schritt 7 und die Sorgfalt der BDD-Specs in Schritt 8.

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
  context-relationships/CM-*.md   ContextRelationship (CM): upstream, downstream, pattern
  subdomains/SD-*.md              Subdomain (SD) mit kind: core|supporting|generic
  bounded-contexts/BC-*.md        BoundedContext je Kontext mit kind: internal|external
  interfaces/IF-*.md              ContextInterface mit relationship → CM
  terms/TERM-*.md                 Begriffe (Eingang, nur lesen)
  questions/Q-*.md               offene Fragen
  decisions/DEC-*.md              Entscheidungen (shared)
  evidence/EVID-*.md              Belege (shared)
  feedback/FB-*.md                offene Änderungsvorschläge (status: open)
```

**Entscheidung (RE, 2026-11-26): ein Record je Bounded Context** in `bounded-contexts/BC-*.md`. Ab Schritt 5 sind die Grenzen bestätigt, Umzüge sind selten. Ein Record je Kontext ist die Einheit, auf die Epics (Schritt 6) und Stories (Schritt 8) verweisen, und lässt sich einzeln lesen, reviewen und als Diff verfolgen. Die Kontext-Records lösen `bc-candidates.md` ab; die Entscheidungsgeschichte (Alternativen) steht im Record. Verworfene Kandidaten bekommen keinen aktiven Record, sondern `status: deprecated` mit Begründung im Body. Die Git-Historie bewahrt den alten Stand.

**Dateinamen:** `<ID>-<kurzname>.md` mit Kurzname in Kleinbuchstaben, Umlaute ausgeschrieben (`BC-002-saisonplanung.md`). Verweise laufen über die ID. Bei Umbenennung eines Kontexts wird die Datei umbenannt, die ID bleibt. Beim Teilen entsteht eine neue Datei mit neuer ID. Beim Zusammenlegen geht ein Record im anderen auf; der verworfene Record bleibt mit `status: deprecated` und dem Vermerk `aufgegangen in` im Body erhalten. Die Übersicht aller Kontexte wird als Tabelle aus den `BC`-Records erzeugt.

**Entscheidung Context Map als generierte Sicht:** Die Context Map (Mermaid-Diagramm und Tabelle) ist kontextübergreifend und Einstieg in die Knowledge DB. Sie wird aus den `CM`-Records erzeugt und ist kein eigener Vault-Record.

**Führung:** Ab Schritt 5 sind die `BoundedContext`-Records (`bounded-contexts/BC-*.md`) führend für Grenzen, Verantwortung und Sprache je Kontext, die `ContextRelationship`-Records (`context-relationships/CM-*.md`) für Beziehungen und `Subdomain`-Records (`subdomains/SD-*.md`) für die Einordnung. `ContextInterface`-Records (`interfaces/IF-*.md`) bleiben führend für Gegenstand und Art der Schnittstellen und verweisen mit `relationship: "[[CM-*]]"` auf ihre Beziehung; sie führen kein `from`/`to`. `CM`-Records führen kein `interfaces`-Feld.

ID-Präfixe: `SD` Subdomäne, `CM` Beziehung, `BC` Bounded Context, `IF` Schnittstelle. `BC`-IDs bleiben stabil. Externe Kontexte bekommen ebenfalls eine `BC`-ID ab `BC-090` mit `kind: external`.

### Felder je Beziehung (CM)

| Feld | Pflicht | Inhalt |
|---|---|---|
| `upstream`, `downstream` | ja | `[[BC-*]]`-Wikilinks. Bei Partnership und Shared Kernel: beide gleichrangig, Richtung `↔` |
| `pattern` | ja | Ein Wert aus dem Enum: `partnership`, `shared_kernel`, `customer_supplier`, `conformist`, `anticorruption_layer`, `open_host_service`, `published_language`, `separate_ways`. Ein primäres Muster je Beziehung; die Begründung nennt Kombinationen wie Open Host Service mit Published Language. |
| Begründung | ja | ein bis zwei Sätze, aus den Prüffragen (Body) |
| Grundlage Team | ja | bekannt / angenommen / unbekannt (Body) |
| Status, Confidence | ja | wie alle Records |

`ContextRelationship` (`CM-*`) hat kein `interfaces`-Feld. Die Schnittstellen einer Beziehung sind die `ContextInterface`-Records (`IF-*`), deren `relationship` auf die `CM`-ID verweist (für Separate Ways gibt es keine `IF`). `IF` führt kein `from`/`to`.

## 4. Dialogablauf

### Start

1. KI liest den Stand aus `givn knowledge status`, die `BC`-, `SD`-, `CM`-, `IF`- und `Term`-Records sowie die Artefakte aus Schritt 3 und die Vision mit `vaultdb --vault knowledge ...`.
2. Offene `Feedback`-Einträge (`knowledge/feedback/FB-*.md`, `status: open`) zu ihren Record-Typen klärt die KI mit dem RE und setzt sie nach Freigabe auf `resolved` oder `rejected` mit `resolution`.
3. Neues Modell: Analyse ohne Fragen, Zusammenfassung in max. 10 Zeilen. Fortsetzung: KI nennt Schrittstatus, `draft`-Records und offene Themen aus dem Sitzungskontext.
4. Der RE bestätigt den Start von Runde 1.

### Änderungsmodus

Existiert bereits eine Context Map und ändert der RE Grenzen, Subdomänen oder Beziehungen, startet der Skill im Änderungsmodus: Er liest `givn knowledge status`, die vorhandenen `BC`-, `SD`-, `CM`- und `IF`-Records und offene `Feedback`-Einträge und bearbeitet nur die betroffenen Runden und Themen. Nach Freigabe setzt er betroffene nachgelagerte Records (Modell-Records aus Schritt 3 sowie verknüpfte `Epic`-, `Story`- und `AcceptanceCriterion`-Records) auf `status: draft` und nennt die Folgen.

### Regeln für alle Runden

Wie in Schritt 3 und 4: eine Frage pro Nachricht, Rückfragen einzeln und sofort (höchstens 2 je Thema), Frageschlange intern, Steuerkommandos, `Q` mit Annahme bei Kundenfragen, Schreiben erst nach Freigabe, Sammelvorschläge für Risikoarmes.

Zusätzlich: **Jeder Vorschlag wird begründet** (ein Satz), weil Einordnung und Muster Abwägungen sind. Ab Runde 3 zeigt die KI den Entwurf vor der Freigabefrage als Mermaid-Diagramm im Chat (auf Wunsch jederzeit mit `Karte zeigen`).

### Runden

| Runde | Fokus | Output | Typische Prüfung durch die KI |
|---|---|---|---|
| 1 Kontexte bestätigen | Kandidaten bestätigen, Alternativen entscheiden, externe Kontexte, Zuständigkeit | Kontextliste (Entwurf im Sitzungskontext; nach Freigabe `bounded-contexts/BC-*.md`) | Offene Alternativen, Homonyme über Grenzen, Kontext ohne eigene Sprache, zu großer oder zu kleiner Kontext |
| 2 Subdomänen | Zerlegung des Problemraums, Einordnung, Zuordnung zu Kontexten | `subdomains/SD-*.md` | Differenzierung laut Vision, Komplexität der Regeln, Standard erhältlich, 1:1-Zuordnung |
| 3 Beziehungen und Muster | Richtung, Einfluss, Stabilität, Übersetzung, Muster je Paar | `CM` (Entwurf im Sitzungskontext; nach Freigabe `context-relationships/CM-*.md`), Diagrammentwurf | Aufrufrichtung ≠ Upstream, gegenseitige Abhängigkeit, Core als Conformist, externe Modelle ohne ACL |
| 4 Verankern | `CM`- und BC-Records, `IF.relationship`, Abdeckung | Freigegebene Records | Jede `IF` hat `relationship` auf eine `CM`, generierte Sicht = `CM`-Records, jeder BC hat `SD` |

**Rückwirkung auf Schritt 3 und 4:** Eine Grenzänderung in Runde 1 betrifft Events, Regeln, Read Models, Schnittstellen und Term-Kontexte. Die KI nennt die Folgen als Übersicht und lässt die Änderung einzeln bestätigen. Nach Freigabe gehen die betroffenen Artefakte auf `draft`. Term-Kontexte ändert die Sprachprüfung (Befund F, Begriff im fremden Kontext) bzw. der Skill `ubiquitous-language`, nicht `context-mapping`.

## 5. Fragenkatalog und Heuristiken

Siehe `heuristics.md`. Kernfragen je Beziehung:

1. **Wessen Modell gilt?** Wer definiert die Begriffe und Daten, die über die Schnittstelle gehen?
2. **Einfluss:** Kann der Downstream Änderungen beim Upstream erwirken (gleiches Team, abgestimmte Planung, Fremdanbieter)?
3. **Stabilität:** Ändert sich das Modell des Upstream oft? Ist es ein Fremd- oder Altsystem?
4. **Übersetzung:** Passt das Modell des Upstream zur Sprache des Downstream, oder muss übersetzt werden?
5. **Abnehmer:** Hat der Upstream mehrere Abnehmer, für die sich eine veröffentlichte Schnittstelle lohnt?

## 6. Pause, Fortsetzen, Blockaden

- Laufender Dialog (aktuelle Frage, Frageschlange, Kontextliste, Subdomänen- und Beziehungsentwürfe, unbestätigte Änderungen) bleibt im Sitzungskontext. Wiederaufnahme über `givn knowledge status`, `draft`-Records und offene `Feedback`-Einträge; Entscheidungen als `Decision` (`DEC-*`, `affects`), offene Fragen als `Question` (`Q-*`).
- Fortsetzen meldet Schrittstatus, offene Themen und wartende Kundenfragen.
- Offene Kundenfragen (häufig zu Teams, Fremdsystemen, Zukaufbarkeit) blockieren die Runde nicht, wenn eine Annahme vorliegt. Betroffene `CM` oder `SD` behalten `confidence: assumed`.

## 7. Definition of Done für Schritt 5

- Jeder BC-Kandidat ist bestätigt, geändert oder verworfen. Offene Alternativen sind entschieden.
- Jeder Bounded Context ist genau einer Subdomäne zugeordnet oder die Abweichung ist begründet: interne Kontexte tragen `subdomain`, externe Kontexte nicht. Mindestens eine Core-Subdomäne ist benannt.
- Jede `IF` hat `relationship` auf eine `CM`; jede `CM` hat Richtung und ein `pattern` aus dem Enum.
- Jedes Fremdsystem ist ein externer Kontext mit Beziehung.
- Gegenseitige Abhängigkeiten sind bewusst entschieden.
- Muster auf Basis unbekannter Teambeziehungen sind `assumed`, bei Bedarf mit `Q`.
- Die generierte Context-Map-Sicht (Diagramm und Beziehungstabelle) stimmt mit den `CM`-Records überein.
- Sprachprüfung ohne offene Befunde gegen die `Term`-Records.
- Der RE hat Context Map, Subdomänen und Bounded Contexts freigegeben (`reviewed` oder `approved`).

## 8. Offene Punkte (beim Test klären)

1. Sind die Teamfragen in der Vorphase sinnvoll, oder sollte Schritt 5 organisatorische Muster ganz weglassen und nur Modellabhängigkeiten zeigen?
2. Reichen die Felder der Kontextdatei als Eingang für Schritt 6 und 8, oder fehlt etwas (z. B. Invarianten je Aggregate, UX-Bereiche)?
3. Ist Mermaid in der Arbeitsumgebung des RE und des Kunden ohne Installation lesbar (VS Code, Git-Hoster, Miro)?
4. Braucht es für kleine Projekte (wenige Kontexte, ein Team) eine verkürzte Fassung mit zwei Runden?
5. Soll die Subdomänen-Einordnung mit dem Kunden abgestimmt werden (Folgetermin), weil sie die Roadmap steuert?
