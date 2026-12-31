# Workflow-Übersicht und Spezifikation der Schritte 1, 2 und 8

Status: Entwurf (MVP). Schritt 3 steht in [Spezifikation Schritt 3](../skills/process-modelling/references/spec.md), Schritt 4 in [Spezifikation Schritt 4](../skills/ubiquitous-language/references/spec.md), Schritt 5 in [Spezifikation Schritt 5](../skills/context-mapping/references/spec.md), Schritte 6 und 7 in [Spezifikation Schritte 6 und 7](../skills/feature-map/references/spec.md).

## 0. Gemeinsame Prinzipien

- **RE = Sparringspartner und Freigeber.** Die KI schlägt vor, hinterfragt, strukturiert. Der RE gibt frei.
- **Knowledge DB = gemeinsamer vaultdb-Vault `knowledge/`.** Record-Dateien `<ID>-<slug>.md` mit stabilem `id`, `type`, `title`, `description`, `owner`, `status`, `confidence` und typisierten Relationen als `[[Ziel-ID]]`-Wikilinks.
- **Status:** `draft → reviewed → approved → deprecated`.
- **Confidence:** `confirmed` (RE/Kunde bestätigt) oder `assumed` (KI-Vorschlag oder Annahme).
- **Kundenfragen** gehen in `Question`-Records (`knowledge/questions/Q-*.md`) mit Adressat, Annahme und betroffenen Records. Die Arbeit läuft mit Annahme weiter.
- **Dialog statt Dump:** Skills stellen **genau eine Frage pro Nachricht** mit Default-Vorschlag. Rückfragen zu einer Antwort kommen ebenfalls einzeln und sofort (höchstens 2 je Thema, danach Annahme). Die Frageschlange liegt intern im Sitzungskontext; der RE sieht nur Fokus und Fortschritt.
- **IDs immer mit Inhalt (v0.7.1):** Nennt ein Skill IDs aus der Knowledge DB, zeigt er ihren Inhalt mit (Tabelle `Bezüge` mit ID und Inhalt vor der Frage, bei einer ID in Klammern), damit der RE nicht nachschlagen muss.
- **Kein privater Zustand**: laufender Dialog und unbestätigte Entwürfe bleiben im Sitzungskontext; geschrieben wird erst nach RE-Freigabe in `knowledge/`. Pause und Fortsetzen stützen sich auf `givn knowledge status`, `draft`-Records und offene `Feedback`-Einträge (`FB-*`).
- **Sprache:** Mix. Fachbegriffe der Domäne in der Sprache des Kunden (Deutsch), Strukturbegriffe englisch (Event, Command, Policy, Aggregate, Bounded Context, Epic, Story, AcceptanceCriterion, Milestone, Given/When/Then).
- **Traceability:** Vision-Ziel → Epic (`EP-*`) → Story (`ST-*`) → AcceptanceCriterion (`AC-*`) → Command/Event ist über IDs verlinkt; Givn-Gherkin-Szenarien tragen `@AC-*`-Tags.
- **Querschnitt:** Der Domain-Critic und der Consistency-Checker (siehe Abschnitt 9) können nach jedem Schritt aufgerufen werden.
- **Sprachprüfung:** Ab Schritt 4 prüft jeder Skill seinen Entwurf vor der Freigabefrage gegen die `Term`-Records (`knowledge/terms/TERM-*.md`; Sprachwächter, Skill `ubiquitous-language`, Modus B). Neue Skills übernehmen dafür den Abschnitt "Sprachprüfung" wörtlich.

ID-Präfixe: `VIS` Visionselement, `GOAL` Ziel, `PER` Persona, `EV`, `CMD`, `POL`, `RM`, `ACT`, `PROC`, `BC`, `AGG` Aggregate, `IF`, `TERM` Begriff (inklusive Datenfelder und Wertebereiche; `Definition`-Records entfallen), `SD` Subdomain, `CM` Context-Map-Beziehung, `EP` Epic, `ST` Story (flach, z. B. `ST-001`), `MS` Milestone (`MS-001` = MVP; der Begriff Release bleibt ausgelieferten Produktversionen vorbehalten), `AC` AcceptanceCriterion (flat, e.g. `AC-001`), `Q` Question, `DEC` Decision, `EVID` Evidence, `CHG` Change index, `FB` Feedback, `HS` Hotspot. Die Workflow- und Skillnamen `feature-map`, `feature-story`, Feature Map und Feature Story bleiben; die Knowledge-Records heißen `Epic`, `Story`, `AcceptanceCriterion` und `Milestone`.

## 0.1 Givn-Integration: Stand, Planungsfelder, Gates

- **Status:** `givn knowledge status [--json]` leitet Schritte 3 bis 8 aus `knowledge/` ab (nächster Schritt, nächste Story, offene Fragen, offenes Feedback, `draft`-Records) und ist die kanonische Sicht auf den Discovery-Stand.
- **Sitzungskontext:** Laufender Dialog und unbestätigte Entwürfe bleiben in der Session; geschrieben wird erst nach RE-Freigabe in `knowledge/`. Dauerhafte Entscheidungen stehen als `Decision` (`DEC-*`, `affects`), offene Fragen als `Question` (`Q-*`). Offene `Feedback`-Einträge (`FB-*`, `status: open`) klärt der zuständige Skill mit dem RE und setzt `status` auf `resolved` oder `rejected` mit `resolution`.
- **Planungsfelder:** `Process.backbone_order`, `Process.backbone_role` (`fluss`/`rand`), `Story.order` (eindeutig je Milestone), `Story.depends_on` (azyklisch) und `Decision.affects`.
- **Harte Gates in `givn knowledge check`:** `kokomo/state` darf nicht existieren; `givn new` prüft den Vault vor dem Change-Ordner; `Change.implements` verlangt eine `approved`-Story mit mindestens einem `approved`-AcceptanceCriterion und keinen `draft`-/`deprecated`-Vorgängern; `reviewed`/`approved`-Records dürfen nicht auf `deprecated`-Records verweisen; `Story.order` ist je Milestone eindeutig.
- **Inkrementelle Anfragen:** technische Änderung ohne Modelländerung -> `givn-propose`/`givn new`; neue Funktion im bestehenden Modell -> `feature-map` (Neuplanung) -> `feature-story` -> `givn new`; Änderung einer freigegebenen Story -> `feature-story` (Änderungsmodus) -> `givn new`; neue Prozesse, Begriffe oder Grenzen -> beim frühesten betroffenen Skill starten (`process-modelling` inkrementell -> `ubiquitous-language` -> `context-mapping` -> `feature-map` -> `feature-story`); offenes `Feedback` (`FB-*`) -> der zuständige Skill klärt es mit dem RE und setzt `status` auf `resolved` oder `rejected` mit `resolution`.

## 1. Product Vision Workshop → Product Vision

**Typ:** Workshop (Mensch), KI nur in Vor- und Nachbereitung.

**Ziel:** Gemeinsames Verständnis von Zielen, Nutzern, Nutzen und Abgrenzung.

**Input:** Kundenbriefing, vorhandene Dokumente.
**Output:** `knowledge/vision/VIS-*.md` (Workshop-Record aus dem Template `VISION.md`) mit:
- Vision Statement (Zielgruppe, Bedürfnis, Produkt, Nutzen, Differenzierung)
- Ziele (`GOAL-xxx`) mit Erfolgsmaß (`Goal.metric`), soweit bekannt
- Zielgruppen und Personas (`PER-xxx`), grob
- Scope-Grenzen (was ist ausdrücklich nicht Teil)
- Annahmen und Risiken

**KI-Rolle (MVP):**
- Vorbereitung: Fragenkatalog und Workshop-Ablauf aus dem Briefing erzeugen.
- Nachbereitung: RE-Notizen in die Vision-Struktur bringen, Lücken als Fragen markieren.
- Optional: Der bestehende Skill `impact-map` kann Ziele, Akteure und Wirkungen strukturieren.

**Gate:** RE gibt frei, Kunde bestätigt die Vision schriftlich (außerhalb des Workflows).

## 2. ES Workshop (Big Picture) → ES-Modell

**Typ:** Workshop (Mensch), vor Ort mit Klebezetteln, danach Übertragung nach Miro durch den RE.

**Output:** SVG-Export des Big-Picture-Frames aus Miro in `eventstorming/`. Das Big Picture ist die einzige ES-Quelle und eine grobe Skizze mit Lücken, fehlenden Definitionen und Regelwerken. Workshop-Notizen sind optional.

**Ingest:** Nur **SVG** (enthält Sticky-Farbe = Typ, Positionen und Pfeile = Reihenfolge). PDF, CSV und Fotos sind nicht Teil des Workflows. Der Skill aus Schritt 3 wandelt das SVG mit `scripts/svg_to_es.py` in `big-picture.yaml` und prüft die Plausibilität im Dialog.

**Später:** KI-Unterstützung im Workshop (Live-Rückfragen, Lückenerkennung).

## 3. Analyse, Anreicherung, Verfeinerung

Siehe [Spezifikation Schritt 3](../skills/process-modelling/references/spec.md). Prototyp: Skill `process-modelling`.

## 4. Definition of Ubiquitous Language → `Term`-Records

Siehe [Spezifikation Schritt 4](../skills/ubiquitous-language/references/spec.md). Skill: `ubiquitous-language` mit zwei Modi. Modus B gilt, sobald `givn knowledge status` Schritt 4 als `done` meldet (alle `Term`-Records `reviewed` oder `approved`), sonst Modus A.

- **Modus A Definieren (Schritt 4):** Begriffsernte aus Schritt 3 und Vision, Konflikte (Synonyme, Homonyme, unscharfe Begriffe), Definitionen, Code-Namen, Rückschreiben in die Artefakte. Output: `Term`-Records (`knowledge/terms/TERM-*.md`, Kontext je Begriff, Homonyme als getrennte Einträge). Ab dann sind die `Term`-Records führend für Begriffe, Definitionen sowie Datenfelder und Wertebereiche; `Definition`-Records entfallen.
- **Modus B Sprachwächter (ab Schritt 4, querschnittlich):** Jeder Skill prüft seinen Entwurf vor der Freigabefrage gegen die `Term`-Records (`references/language-check.md`). Eindeutiges (verbotene Synonyme, Schreibvarianten, Umbenennungen) wird selbständig korrigiert und protokolliert, Konflikte und Unsicherheiten führen zu Rückfragen.

**Gate:** Jeder Fachbegriff in Events/Commands/Read Models hat einen `Term`-Record oder eine bewusste Ausnahme. Konflikte sind entschieden oder als `Q` erfasst.

**Rückkopplung:** Neue Konflikte können BC-Grenzen aus Schritt 3 ändern. Betroffene Artefakte gehen auf `draft`.

## 5. Context Mapping → Context Map

Siehe [Spezifikation Schritt 5](../skills/context-mapping/references/spec.md). Skill: `context-mapping` mit 4 Runden. Im Änderungsmodus werden nur betroffene Grenzen, Subdomänen oder Beziehungen geändert; betroffene nachgelagerte Records gehen auf `draft`.

- **Runde 1 Kontexte bestätigen:** BC-Kandidaten werden Bounded Contexts, offene Alternativen werden entschieden, Fremdsysteme werden externe Kontexte.
- **Runde 2 Subdomänen:** Einordnung Core / Supporting / Generic mit Begründung (Differenzierung, Komplexität, als Standard erhältlich), Zuordnung zu den Kontexten.
- **Runde 3 Beziehungen und Muster:** je Kontextpaar Upstream/Downstream (wessen Modell gilt, nicht wer aufruft) und Muster (Partnership, Shared Kernel, Customer/Supplier, Conformist, Anti-Corruption Layer, Open Host Service, Published Language, Separate Ways). Muster, die von unbekannten Teambeziehungen abhängen, bleiben Annahme.
- **Runde 4 Verankern:** `ContextRelationship`-Records (`knowledge/context-relationships/CM-*.md`; Mermaid-Diagramm und Beziehungstabelle werden daraus erzeugt), `Subdomain`-Records (`knowledge/subdomains/SD-*.md`, `kind: core|supporting|generic`), ein `BoundedContext`-Record je Kontext (`knowledge/bounded-contexts/BC-*.md`, `kind: internal|external`) und `ContextInterface`-Records (`knowledge/interfaces/IF-*.md`) mit `relationship: [[CM-*]]` statt `from`/`to`.

**Gate:** Jeder BC ist einer Subdomäne zugeordnet. Jede Schnittstelle hat eine Beziehung mit Muster. Core-Subdomänen sind benannt (Input für die Roadmap). Die generierte Context-Map-Sicht stimmt mit den `CM`-Records überein, Sprachprüfung ohne offene Befunde.

**Rückkopplung:** Grenzänderungen in Runde 1 setzen betroffene Artefakte aus Schritt 3 auf `draft`. Term-Kontexte werden über die Sprachprüfung angepasst.

## 6. Extract Epics und 7. Roadmap / Planning → Feature Map und Roadmap

Beide Schritte laufen in einem Skill (`feature-map`, Entscheidung RE 2026-11-27). Vollständige Spezifikation: [Spezifikation Schritte 6 und 7](../skills/feature-map/references/spec.md).

**Kurzfassung:**
- **Epics** high level (`EP-*`), je ein Nutzerwert in genau einem Bounded Context, mit Strategie aus der Subdomänen-Art: Core selbst bauen und vertiefen, Supporting einfach halten, Generic zukaufen oder integrieren, für frühe Stories Übergangslösung möglich.
- **Stories** je Epic (`ST-*`, flache IDs z. B. `ST-001`, iterativ) und **Milestones** über alle Epics (`MS-001` = MVP, inkrementell). Der Begriff Release bleibt ausgelieferten Produktversionen vorbehalten.
- **Feature Map** analog zum Story Mapping: Backbone (Prozesse in Nutzerreihenfolge) × Milestones. Das MVP ist ein durchgängiger Walking Skeleton mit mindestens einer Core-Story.
- **Die Story ist die Einheit der Feature Story** im nachfolgenden Spezifikationsabschnitt (Schritt 8, eigener Skill). Die Größenregel (ein KI-Agent setzt sie in einem Arbeitsgang um) gilt für die Story.
- Artefakte: `Epic`-Records (`knowledge/epics/EP-*.md`), `Story`-Records (`knowledge/stories/ST-*.md`, mit `epic: [[EP-*]]` und `milestone: [[MS-*]]`), `Milestone`-Records (`knowledge/milestones/MS-*.md`), `Goal`-Records (`knowledge/goals/GOAL-*.md`); die Feature Map ist eine generierte Sicht.

## 8. BDD → ACs → Story-Beschreibung (low level)

**Skill:** `feature-story` (v0.7.0), Spezifikation siehe [Spezifikation Feature Story](../skills/feature-story/references/spec.md). Eigener Workflowabschnitt nach der Discovery-Phase (Schritte 1 bis 7), startet in einer neuen Session. Läuft je Milestone, **je Session eine Story** (bei leichter Session bis zu drei) in der Reihenfolge der Feature Map, in 3 Runden mit **Stapelfreigabe**: Entscheidungsvorlage (Lücken und Detail), Akzeptanzkriterien-Katalog, Gate und Freigabe. Der RE gibt jede Runde pauschal oder mit Ausnahmen frei (`ok außer E4`), nur Weichenstellungen werden einzeln gefragt. Die nächste Story ergibt sich aus `givn knowledge status` (`Story.order`, `Story.depends_on`, ohne `MS-999`). Im Änderungsmodus setzt der Skill betroffene `Story`- und `AcceptanceCriterion`-Records auf `draft`.

**Ziel:** Selbsttragende Feature Story mit BDD-Specs **je Story** (`ST-*`, früher Ausbaustufe), die ein KI-Agent im SWE ohne Rückfragen umsetzen kann.

**Input:** Epic und Story aus der Feature Map (`EP-*`, `ST-*`), Prozessmodell, `Term`-Records, Context Map, Read Models.

**Output:** je Story ein `Story`-Record (`knowledge/stories/ST-*.md`) mit story-eigenen Body-Inhalten (keine Wikilinks, keine kopierten Fremdtexte) und Akzeptanzkriterien (`AcceptanceCriterion`, `knowledge/acceptance-criteria/AC-*.md`):
1. **Ziel und Wert** (Rückbezug auf Vision)
2. **UX-Hinweise**
3. **Out of Scope, offene Annahmen**
4. **Definition of Done**

Bounded Context und Sprache, Domänenmodell-Ausschnitt, AcceptanceCriteria und Schnittstellen liegen in ihren verknüpften Records (`BC`, `SD`, `TERM`, `CMD`, `EV`, `POL`, `RM`, `RULE`, `AC`, `IF`, `CM`) und werden über IDs gelesen. **Akzeptanzkriterien** (`AC-*`, flache IDs, z. B. `AC-001`) sind eigene Records als Akzeptanzintention; die ausführbaren **Gherkin-Szenarien** liegen in Givn unter `givn/specs/`, tragen nur `@AC-*`-Tags und dürfen mehrere denselben AC-Tag tragen; AC-Titel müssen nicht mit Gherkin-Titeln übereinstimmen. Relations-Tags (`@RULE-*`, `@CMD-*`, `@POL-*`, `@RM-*`, `@IF-*`) sind unzulässig; `AC.verifies` und `AC.uses` sind die alleinige Quelle der Modellrelationen. Es gibt keine zweite Gherkin-Kopie im Vault; Abdeckung wird nur für Stories verlangt, die ein `Change` über `implements` referenziert.

**Ableitung von AcceptanceCriteria und Gherkin-Szenarien (Systematik):**
- Pro Command: Happy Path, Verletzung je Invariante, Berechtigung, Pflichtfelder
- Pro Policy: Auslöser, Ergebnis, Fehlerfall
- Pro Read Model: Inhalt, leerer Zustand, Berechtigung
- Pro Schnittstelle: Erfolg, Fehler, Nichtverfügbarkeit
- Szenarien nutzen nur `Term`-Begriffe. Keine Implementierungsdetails.
- Sorgfalt nach Subdomänen-Art: Core alle Invarianten und Varianten, Supporting Happy Path und wichtige Regeln, Generic Integrationsszenarien.

**Dialog:** KI erzeugt Akzeptanzkriterien- und Szenarienvorschlag, markiert Annahmen. RE reviewt, die KI prüft Abdeckung gegen Commands, Policies und Invarianten.

**Gate (Feature Story ready):**
- Jede Invariante und jeder Command hat mindestens ein Akzeptanzkriterium bzw. Gherkin-Szenario.
- Alle Begriffe stammen aus den `Term`-Records (Sprachprüfung ohne offene Befunde).
- Keine offenen `Q` mit Status `blocked` für diese Story (oder ausdrücklich als Annahme akzeptiert).
- Der RE hat `approved` gesetzt.

## 9. Querschnittliche Agenten

- **Domain-Critic:** Adversarialer Reviewer. Sucht Widersprüche, Lücken, Sprachkonflikte, versteckte Annahmen, zu große BCs. Gibt Findings mit Verweis auf Artefakt-IDs.
- **Sprachwächter:** Teil des Skills `ubiquitous-language` (Modus B), bereits umgesetzt. Prüft Begriffe gegen die `Term`-Records, korrigiert Eindeutiges, fragt bei Konflikten.
- **Consistency-Checker:** Prüft Links, IDs, Status und Abdeckung (Event → Epic, Command → AcceptanceCriterion). Die Sprache prüft der Sprachwächter. Meldet Artefakte, die von `draft`/`blocked` Vorgängern abhängen.
- **Workshop-Facilitator:** Erzeugt Fragenlisten für den Kunden aus den `Question`-Records (`knowledge/questions/Q-*.md`) und Workshop-Ablaufpläne für Schritt 1 und für Folgetermine.

Im MVP werden diese als Prompt-Vorlagen in den Skills geführt und später zu eigenen Agenten ausgebaut.

## 10. Umsetzungsplan für Skills (MVP)

| Priorität | Skill | Schritt | Status |
|---|---|---|---|
| 1 | `process-modelling` | 3 | Prototyp vorhanden |
| 2 | `ubiquitous-language` | 4 + Sprachwächter | Prototyp vorhanden |
| 3 | `context-mapping` | 5 | Prototyp vorhanden |
| 4 | `feature-map` | 6 + 7 | Prototyp vorhanden |
| 5 | `feature-story` | 8 | Prototyp vorhanden |
| 6 | `vision-synthesis` | 1 | offen |
| 7 | Domain-Critic, Consistency-Checker | Querschnitt | offen |

Reihenfolge: Wir bauen die Skills in der Reihenfolge, in der wir sie mit dem Beispielprojekt durchlaufen. Schritt 3 ist zuerst fertig, damit der Test beginnen kann.

## 11. Offene Punkte (beim Test klären)

- Genauigkeit des SVG-Skripts gegen weitere Boards (Wortumbruch, Bereichszuordnung)
- Ablage der Gherkin-Szenarien: entschieden (Givn `.feature`-Dateien mit `@AC-*`-Tags, keine zweite Kopie im Vault); offen bleiben Konsumenten und Exportfragen
- Größenregeln für Stories: Passen die Warnsignale in der Praxis?
- Braucht Runde 5 (BC-Grenzen) einen Folge-Workshop mit dem Kunden?
- Wie viel UX gehört in die Feature Story (Skizzen, Wireframes, nur Text)?
- Wie viel Template-Struktur vertragen die Dateien, bevor sie dem RE zu schwer werden?
