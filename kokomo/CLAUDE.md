# CLAUDE.md – DDD Discovery Workflow (Workflow-Repo)

Dieses Repo enthält den **wiederverwendbaren, KI-unterstützten Workflow für die Vorphase der Softwareentwicklung**: Aus Product Vision und Event Storming entstehen nach Domain-Driven Design **Feature Stories mit BDD-Specs** und eine wachsende **Knowledge DB**.

Es enthält **keine Projekt- oder Kundendaten**. Die liegen in den Projekt-Repos (derzeit `../projects/<name>/`). Der Workflow ist ein **MVP** und wird anhand von Beispielprojekten getestet und verfeinert.

## Struktur

```
workflow/
  CLAUDE.md            diese Datei (Kontext und Entscheidungen)
  VERSION, CHANGELOG.md
  docs/                Übersichts-Spezifikation (Schritte 1 bis 8, Querschnitt)
  skills/<skill>/      Skills (SKILL.md + references/ inkl. spec.md, heuristics, templates)
  project-template/    Gerüst für neue Projekte (CLAUDE.md, knowledge/, workflow-feedback.md)
  scripts/new-project.ps1   legt ein Projekt an und verlinkt die Skills per Junction
```

Skills bringen alles mit, was sie zur Laufzeit brauchen (`references/` im eigenen Ordner). Sie verweisen nie auf `docs/`.

## Projekt und Workflow: Trennung und Weiterentwicklung

- Projekte binden die Skills per **Junction** (`<projekt>/.claude/skills` → `workflow/skills`) ein. Keine Kopien.
- Projektdaten (`knowledge/`, `workflow-feedback.md`) liegen ausschließlich im Projekt.
- **Verbesserungen aus Projektläufen:** Standard ist, sie in `<projekt>/workflow-feedback.md` zu erfassen und später im Workflow-Repo einzuarbeiten. Direktes Ändern von Skills während eines Laufs nur auf ausdrückliche Anweisung des RE, weil die Änderung alle Projekte betrifft.
- **Versionierung:** `VERSION` und `CHANGELOG.md` pflegen. Bei Änderungen an Dateistruktur oder Vorlagen einen Migrationshinweis in den Changelog schreiben. Jedes Projekt hält die Workflow-Version fest, mit der es gestartet wurde.
- **Später:** Sobald der MVP optimiert ist, werden Workflow und Projekte in getrennte Git-Repos überführt. Der Workflow wird dann als Claude-Code-Plugin gebaut.

### Feedback einarbeiten (Ablauf im Workflow-Repo)

1. `workflow-feedback.md` der Projekte lesen, offene Einträge sichten und mit dem RE priorisieren.
2. Skills, Heuristiken, Vorlagen, Spezifikation anpassen.
3. `VERSION` erhöhen, `CHANGELOG.md` ergänzen (mit Migrationshinweis, falls nötig).
4. Einträge in den Projekten als umgesetzt markieren.

## Versionskontrolle

- **Zwei Arten von Git-Repos:** `workflow/` hat seit 2026-12-18 einen Remote (`origin` = https://github.com/SarahRoehe/Kokomo, Branch `main`), damit Kollegen mitarbeiten können. `projects/<name>/` bleiben **lokal ohne Remote**, weil sie Kundendaten enthalten. Ein Projekt-Remote nur auf ausdrückliche Entscheidung des RE. Beide liegen zusätzlich im (leeren) Home-Repo `C:\Users\roehe`, das sie ignoriert.
- **Zusammenarbeit im Workflow-Repo:** Änderungen über Feature-Branches und Pull Requests, kein direktes Arbeiten auf `main`. Wer `VERSION` erhöht, setzt auch den Tag und pusht ihn (`git push --tags`). Einrichtung für Kollegen: `README.md`.
- **Workflow-Repo:** Ein Commit pro sinnvoller Änderung. Zu jeder Version in `VERSION` ein Git-Tag (`v0.1.0`), damit ein Projektlauf mit dem damaligen Workflow-Stand nachvollziehbar bleibt.
- **Projekt-Repo:** Ein Commit nach jeder vom RE freigegebenen Runde (Knowledge DB als Markdown ist als Diff lesbar). Projekt-Repos ignorieren `.claude/` (Junction und `settings.json` sind maschinenspezifisch und werden von `new-project.ps1` erzeugt).
- **Commit-Format:** Conventional Commits ohne Beads-ID, solange Beads nicht initialisiert ist (z. B. `docs: Runde 2 Akteure freigegeben`).
- **Risiko:** `.git`-Ordner in OneDrive können beim Synchronisieren Probleme machen (nicht getestet). Das Workflow-Repo ist inzwischen auf GitHub gesichert. Kollegen klonen außerhalb von OneDrive. Die Projekt-Repos sind weiterhin nur lokal und damit nicht gesichert.

## Rollen

- **Nutzer = Requirements Engineer (RE)** bei adesso. Er begleitet die Workshops, macht das fachliche Design und schrieb bisher User Stories für Entwickler.
- **Die KI ist Sparringspartner des RE**, nicht Generator. Sie stellt gezielte Rückfragen, schlägt Annahmen vor, strukturiert. **Der RE entscheidet und gibt frei.**
- Fragen, die nur der Kunde beantworten kann, leitet der RE weiter. Sie landen in `knowledge/open-questions.md` mit Annahme, die Arbeit läuft weiter.

## Ziel

Statt kleinteiliger User Stories entstehen **Feature Stories mit BDD-Specs**, weil KI-Agenten im SWE ganze Features umsetzen können. Eine Feature Story muss deshalb **selbsttragend** sein (Ziel, BC und Sprache, Domänenmodell-Ausschnitt, Szenarien, Schnittstellen, UX-Hinweise, Out of Scope, DoD).

**Scope:** Der Workflow endet bei freigegebenen Feature Stories mit BDD-Specs. Fragen von Architekt und Entwicklern im nachfolgenden SWE-Prozess sowie Rückkopplung aus dem SWE sind **bewusst nicht Teil** des MVP. Die Knowledge DB soll aber so strukturiert sein, dass man sie später anschließen kann.

## Workflow-Schritte (Konzeptbild: grün = Prozess, blau = Artefakt)

| # | Schritt | Beteiligte | Artefakt |
|---|---|---|---|
| 1 | Product Vision Workshop | Mensch | Product Vision |
| 2 | ES Workshop (Big Picture) | Mensch | ES Model |
| 3 | Analyse, Anreicherung, Verfeinerung (+ Process Modelling) | Mensch + KI | BCs, Prozesse, Interfaces, Daten, Domänenwissen |
| 4 | Ubiquitous Language | Mensch + KI | Glossar |
| 5 | Context Mapping | Mensch + KI | Context Map (Landkarte der Knowledge DB) |
| 6 | Extract Features | Mensch + KI | Feature Description (high level) |
| 7 | Roadmap / Prio / Planning | Mensch + KI | Roadmap, MVP-Plan, Feature Map |
| 8 | BDD → ACs | KI (mit RE-Review) | Feature Description (low level, BDD-Specs) |

## Getroffene Entscheidungen

- **Knowledge DB:** Markdown/YAML im Git-Repo, stabile IDs, Frontmatter (`status`, `confidence`, `source`, `links`). Details: `docs/spec-workflow-overview.md`.
- **Dialogform:** Skills führen interaktiv durch Runden. Zustand liegt in `kokomo/state/<skill>.yaml`, nicht im Chat (in der Givn-Integration unter `kokomo/state/`). Pause und Fortsetzen sind vorgesehen.
- **Sprache:** Mix. Fachbegriffe der Domäne auf Deutsch (Kundensprache), Strukturbegriffe englisch (Event, Command, Policy, Aggregate, Bounded Context, Feature, Given/When/Then).
- **ES-Workshop-Realität:** Vor Ort mit Klebezetteln, **keine Aufzeichnung, kein Transkript**. Der RE überträgt das Ergebnis nach Miro. Es gibt **nur das Big Picture** als ES-Quelle (keine Workshop-Notizen erwartet). Es ist eine grobe Skizze mit Lücken, fehlenden Definitionen und Regelwerken, die im Process Modelling ausspezifiziert werden.
- **Miro-Export (entschieden, v0.2.0):** Ausschließlich **SVG** (Frame exportieren). Es enthält Füllfarbe (Typ), Koordinaten und Pfeile. PDF und CSV liefern das nicht (im Test verglichen), Fotos sind nicht lesbar. Alle drei sind nicht Teil des Workflows.
- **Reihenfolge der Events:** aus den Pfeilen im SVG (`next`). Positionsnummern (`#010`) sind verworfen.
- **Sticky-Schema:** Farbe = Typ (orange Event, gelb User, rosa externes System, grün Daten, grau Notiz/Überschrift). Die Legende des Boards wird vom Skript erkannt.
- **SVG-Werkzeug:** `skills/process-modelling/scripts/svg_to_es.py` (Python, nur Standardbibliothek, Aufruf mit `python -I`). Liegt im Skill statt in `workflow/scripts/`, damit der Skill alles mitbringt. Bekannte Grenzen: Wortumbruch mitten im Wort, Bereichszuordnung per Heuristik.
- **Dialogform (v0.2.0):** Genau **eine Frage pro Nachricht**. Rückfragen zu Antworten einzeln und sofort, höchstens 2 je Thema, danach Annahme plus `Q`. Frageschlange intern in `_state/`, der RE sieht nur Fortschritt.
- **IDs immer mit Inhalt (v0.7.1, Wunsch RE 2026-12-06):** In jeder Nachricht aller Skills stehen genannte IDs (EV, CMD, RULE, DEF, Q usw.) mit Inhalt, als Tabelle `Bezüge` vor der Frage (bei einer ID in Klammern). Inhalt aus der Knowledge DB gelesen, höchstens etwa 12 Wörter. Ausgenommen sind IDs, deren Inhalt in der Nachricht schon steht, und Positionsnummern (`E1`, `G1`, `K-1`).
- **Spätere Iteration:** KI schon im Event-Storming-Workshop beteiligen (Live-Rückfragen, Lückenerkennung). Nicht jetzt bauen.
- **MVP von Schritt 3:** Aus dem Big Picture entsteht das Process Modelling durch Rückfragen der KI an den RE (5 Runden: Verstehen und Lückeninventur, Akteure/Auslöser, Commands/Policies/Regelwerke, Read Models/Daten/Definitionen, Cluster/Grenzen). Neue Artefakte `rules.md` und `definitions.md` ersetzen `domain-knowledge.md`.
- **Einbindung der Skills:** Junction pro Projekt (nicht global), erzeugt durch `scripts/new-project.ps1`. Plugin erst nach dem MVP.
- **Ubiquitous Language (v0.3.0):** Skill `ubiquitous-language` mit zwei Modi. *Definieren* (Schritt 4, 4 Runden: Ernte, Konflikte, Definitionen, Verankern) und *Prüfen* (Sprachwächter, querschnittlich ab Schritt 4). Ein Glossar `knowledge/glossary.md` mit Kontextfeld statt Dateien je BC, Homonyme als getrennte Einträge. Das Glossar ist führend für Begriffe, `definitions.md` behält nur Datenfelder.
- **Sprachwächter:** Selbständige Korrektur nur, wenn Vorzugsbegriff im Kontext eindeutig, mindestens `reviewed`, reine Wortersetzung und nicht in geschütztem Bereich (Vision, SVG, Zitate, Kundenantworten, IDs). Sonst Rückfrage. Korrekturen werden protokolliert (`K-<nr>`) und sind umkehrbar. Prüfprotokoll: `skills/ubiquitous-language/references/language-check.md`. Skills dürfen auf diese Datei eines anderen Skills verweisen (alle Skills liegen in derselben Junction).
- **Context Mapping (v0.4.0):** Skill `context-mapping`, 4 Runden (Kontexte bestätigen, Subdomänen, Beziehungen und Muster, Verankern). **Eine Datei je Bounded Context** (`domain/bounded-contexts/BC-<nr>-<kurzname>.md`, Entscheidung RE) löst `bc-candidates.md` ab. Anders als beim Glossar, weil die Grenzen ab Schritt 5 bestätigt sind und Features und Feature Stories auf einen Kontext verweisen. Verweise über die ID, Übersicht als Tabelle in `context-map.md`. `context-map.md` liegt auf oberster Ebene, die Beziehungstabelle (`CM`) ist führend, das Mermaid-Diagramm wird daraus erzeugt. Upstream = wessen Modell gilt, nicht wer aufruft. Teamabhängige Muster bleiben `assumed`, solange die Organisation unbekannt ist. Externe Kontexte ab `BC-090`.
- **Feature Map und Roadmap (v0.5.0):** Schritte 6 und 7 in **einem** Skill `feature-map` (Entscheidung RE), weil Features finden und in Stufen und Releases schneiden in einer Feature Map zusammengehören. 5 Runden (Backbone und Ziele, Features schneiden, Strategie und Ausbaustufen, Releases schneiden, Verankern). Agil: Features wachsen in **Ausbaustufen** (`F-001.1`, iterativ), Releases sind Scheiben über alle Features (`REL-001` = MVP als Walking Skeleton, inkrementell). Feature Map = Backbone (Prozesse in Nutzerreihenfolge) × Releases. Strategie aus der Subdomänen-Art: Core eigen und tief, Supporting eigen einfach, Generic Standardlösung, Übergangslösung für frühe Stufen. Ein Ordner je Feature (`features/F-<nr>-<kurzname>/`), damit Schritt 8 die Stories daneben ablegen kann. Feature-Dateien sind führend, Map und Graph werden erzeugt. Ziele bekommen `GOAL`-IDs in `roadmap/roadmap.md`, solange die Vision keine hat.
- **Einheit der Feature Story (entschieden):** die **Ausbaustufe**, nicht das ganze Feature. Die Größenregel gilt für die Stufe.
- **Schritt 8 als eigener Skill `feature-story`:** je Release, Stufe für Stufe: detaillieren, Gherkin-Szenarien, Gate. Detaillieren und BDD gehören zusammen, weil Szenarien Lücken im Detail aufdecken.
- **BDD-Format:** **Gherkin** (entschieden). Ablage: **Markdown mit Gherkin-Blöcken**, eine Datei je Ausbaustufe im Ordner des Features (entschieden 2026-11-29). Ein Export nach `.feature` bleibt später möglich.
- **Spezifikationsabschnitt (v0.6.0):** Schritte 1 bis 7 bilden die Discovery-Phase, `feature-story` ist ein eigener Abschnitt mit eigener Session. Schnittstelle: `roadmap/feature-map.md` und `features/F-*/F-*.md`. Je Session eine Stufe, Übergabenotiz in `_state/feature-story.yaml`.
- **Stapelfreigabe in `feature-story` (v0.7.0, Entscheidung RE 2026-12-06):** Empfehlungen gebündelt als Entscheidungsvorlage, Szenarienkatalog und Gate-Übersicht, Freigabe mit `ok` oder `ok außer E4`, Ausnahmen danach einzeln. Weichenstellungen weiterhin einzeln vorab, ⚑ markiert Annahmen ohne Grundlage. 3 Runden statt 4, je Session bis zu drei Stufen. Grund: Im ersten Lauf wurden fast alle Empfehlungen einzeln bestätigt, und der Kunde hat alle Annahmen bestätigt. Die übrigen Skills bleiben bei Einzelfragen, bis sich der Stapel bewährt.
- **Ordnerstruktur:** `DDD Discovery Workflow/` enthält `workflow/` (Workflow-Repo) und `projects/<name>/` (Projekt-Repos, auch mehrere Beispielprojekte für die Optimierung). Nach der MVP-Optimierung werden beide in getrennte Git-Repos überführt.
- **Schritte 1 und 2** laufen ohne Skill: Der RE legt Product Vision und Big-Picture-ES (Miro-Übertragung) selbst im Projekt ab (`knowledge/vision/`, `knowledge/eventstorming/`). Format ist frei, `process-modelling` normiert den Eingang im Dialog.

## Bekannte Risiken und technische Hinweise

- Der Ordner liegt in **OneDrive**. Junctions können dort bei der Synchronisierung Probleme machen (nicht getestet). Bei Ärger außerhalb von OneDrive verschieben, spätestens mit dem Umzug in Git-Repos.
- `new-project.ps1` läuft unter Windows PowerShell 5.1. Textdateien werden als UTF-8 ohne BOM geschrieben. `Get-Content` ohne `-Encoding UTF8` zeigt Umlaute in 5.1 verzerrt an, die Dateien sind aber korrekt.
- Die Skills über die Junction wurden vom System als Skill erkannt (`process-modelling`, bestätigt aus einer Session in `workflow/` heraus). Ob die Erkennung auch in einer frischen Session direkt im Projektordner klappt, zeigt der erste Testlauf.

## Noch offen (beim Test klären)

- Genauigkeit des SVG-Skripts gegen weitere Boards
- Ist Frage für Frage mit Rückfragen (v0.2.0) für den RE angenehm?
- Ablage der Gherkin-Szenarien: entschieden (Markdown mit Gherkin-Blöcken). Offen: Braucht es einen maschinellen Export nach `.feature`, und wer konsumiert die Specs im SWE?
- Größenregeln für Ausbaustufen (Schnittachsen, Warnsignale)
- Sprachwächter: Korrigiert er zu viel oder zu wenig selbständig? Stören Sprachfragen den Fluss anderer Skills?
- Braucht Runde 5 (BC-Grenzen) einen Folge-Workshop mit dem Kunden?
- Umfang der UX-Inhalte in der Feature Story
- Eigenes Format für die Product Vision (bisher frei, Skill `vision-synthesis` offen)
- Beads-Initialisierung (bewusst zurückgestellt). Remote: Workflow-Repo auf GitHub (erledigt), Projekt-Repos bleiben lokal. Offen: Sicherung der Projekt-Repos

## Stand der Umsetzung

| Skill | Schritt | Status |
|---|---|---|
| `process-modelling` | 3 | v0.2.0 in `skills/process-modelling/`, Testlauf 2 im Beispielprojekt abgeschlossen (2026-11-26), Feedback Nr. 5 und 6 offen |
| `ubiquitous-language` | 4 + Sprachwächter | v0.3.0 in `skills/ubiquitous-language/`, Modus A im Beispielprojekt durchlaufen (2026-11-26), Modus B als Sprachwächter noch nicht getestet |
| `context-mapping` | 5 | v0.4.0 in `skills/context-mapping/`, Testlauf im Beispielprojekt abgeschlossen (2026-11-27): 4 interne BCs plus BC-090 extern, 4 Subdomänen (2 Core), 5 Beziehungen. Kein neues Workflow-Feedback |
| `feature-map` | 6 + 7 | v0.5.0 in `skills/feature-map/`, Testlauf im Beispielprojekt abgeschlossen (2026-11-27): Runde 1 bis 5, 15 Features, 32 Ausbaustufen, 5 Releases. Workflow-Feedback Nr. 8 bis 15 offen (Sprachprüfung, Begründung der Priorität, Schritt 8 herauslösen, Vorrunde Eingang klären, Heuristiken) |
| `feature-story` | 8 (Spezifikationsabschnitt) | v0.6.0 im Beispielprojekt getestet: REL-001 komplett (7 Stufen, 116 Szenarien), daraus Prototyp als lokale Browser-Anwendung gebaut, läuft gut. v0.7.0 mit Stapelfreigabe (3 Runden, `ok außer …`), noch nicht getestet. Ablage Markdown mit Gherkin-Blöcken |
| `vision-synthesis` | 1 | offen |
| Domain-Critic, Consistency-Checker, Workshop-Facilitator | Querschnitt | offen |

Reihenfolge: Skills werden in der Reihenfolge gebaut, in der sie mit dem Beispielprojekt durchlaufen werden.

## Arbeitsweise

- Neue Skills nach demselben Muster wie `process-modelling`: `SKILL.md` + `references/spec.md`, `heuristics.md`, `templates.md`. Jeder Skill enthält den Abschnitt "Workflow-Feedback". Die Dialogregeln enthalten den Block **"IDs immer mit Inhalt"** wörtlich (Vorlage: `skills/process-modelling/SKILL.md`).
- Jeder Skill, der ab Schritt 4 in die Knowledge DB schreibt, übernimmt den Abschnitt **"Sprachprüfung"** wörtlich aus `skills/ubiquitous-language/SKILL.md` (Abschnitt "Einbindung in andere Skills") und ruft sie vor seiner Freigabefrage auf.
- Nichts raten, wenn der Eingang unleserlich ist: nachfragen.
- Keine Fachlichkeit erfinden. Annahmen mit `confidence: assumed` kennzeichnen.
- Beads ist hier **nicht initialisiert** (Dolt-Server läuft nicht). Issues nur auf ausdrückliche Bitte des RE.
- **Commits nur auf ausdrückliche Bitte des RE** (globale Regel). Skills dürfen einen Commit nach einer freigegebenen Runde *vorschlagen*, aber nicht selbst ausführen.
- Globale Regeln des Nutzers (Git-Safety, Security) gelten weiterhin.

## Nächster Schritt

Testlauf von `feature-story` v0.7.0 (Stapelfreigabe) mit den Stufen von REL-002 im Beispielprojekt: Dauer je Stufe gegenüber v0.6.0, übersehene Positionen, Lesbarkeit der Tabellen, Stufen je Session (offene Punkte in `skills/feature-story/references/spec.md`, Nr. 7). Danach offenes Feedback Nr. 5 bis 10 und 12 bis 14 für die übrigen Skills priorisieren und entscheiden, ob die Stapelfreigabe auf `feature-map` und `context-mapping` übertragen wird.
