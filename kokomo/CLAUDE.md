# CLAUDE.md – DDD Discovery Workflow (Workflow-Repo)

Dieses Repo enthält den **wiederverwendbaren, KI-unterstützten Workflow für die Vorphase der Softwareentwicklung**: Aus Product Vision und Event Storming entstehen nach Domain-Driven Design **Feature Stories mit BDD-Specs** und eine wachsende **Knowledge DB**.

Es enthält **keine Projekt- oder Kundendaten**. Die liegen in den Projekt-Repos (derzeit `../projects/<name>/`). Der Workflow ist ein **MVP** und wird anhand von Beispielprojekten getestet und verfeinert.

Die Knowledge-Records heißen `Epic` (`EP-*`, früher Feature), `Story` (`ST-*`, früher Ausbaustufe/Stage), `AcceptanceCriterion` (`AC-*`, früher Scenario) und `Milestone` (`MS-*`, früher Release). Die Workflow- und Skillnamen (`feature-map`, `feature-story`, Feature Map, Feature Story) bleiben.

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
- Fragen, die nur der Kunde beantworten kann, leitet der RE weiter. Sie landen als `Question`-Records (`knowledge/questions/Q-*.md`) mit Annahme, die Arbeit läuft weiter.

## Ziel

Statt kleinteiliger User Stories entstehen **Feature Stories mit BDD-Specs**, weil KI-Agenten im SWE ganze Epics und Stories umsetzen können. Eine Feature Story ist **im Verbund selbsttragend**: Der Story-Body trägt nur story-eigene Inhalte (Ziel und Wert, UX-Hinweise, Out of Scope und Annahmen, Definition of Done), enthält keine Wikilinks und kopiert keine Fremdtexte; BC, Modell, AcceptanceCriteria und Schnittstellen liegen in ihren verknüpften Records.

**Scope:** Der Workflow endet bei freigegebenen Feature Stories mit BDD-Specs. Fragen von Architekt und Entwicklern im nachfolgenden SWE-Prozess sowie Rückkopplung aus dem SWE sind **bewusst nicht Teil** des MVP. Die Knowledge DB soll aber so strukturiert sein, dass man sie später anschließen kann.

## Workflow-Schritte (Konzeptbild: grün = Prozess, blau = Artefakt)

| # | Schritt | Beteiligte | Artefakt |
|---|---|---|---|
| 1 | Product Vision Workshop | Mensch | Product Vision |
| 2 | ES Workshop (Big Picture) | Mensch | ES Model |
| 3 | Analyse, Anreicherung, Verfeinerung (+ Process Modelling) | Mensch + KI | BCs, Prozesse, Interfaces, Daten, Domänenwissen |
| 4 | Ubiquitous Language | Mensch + KI | `Term`-Records |
| 5 | Context Mapping | Mensch + KI | Context Map (Landkarte der Knowledge DB) |
| 6 | Extract Epics | Mensch + KI | Epic-Beschreibung (high level, `EP-*`) |
| 7 | Roadmap / Prio / Planning | Mensch + KI | Roadmap, MVP-Plan, Feature Map (`MS-*`, `ST-*`) |
| 8 | BDD → ACs | KI (mit RE-Review) | Story-Beschreibung (low level, `AC-*`/BDD-Specs) |

## Vault-basierter Discovery-Stand (Givn-Integration)

- **Status:** `givn knowledge status [--json]` ist die kanonische Sicht auf Schritte 3 bis 8 (nächster Schritt, nächste Story, offene Fragen, offenes Feedback, `draft`-Records).
- **Sitzungskontext:** Laufender Dialog und unbestätigte Entwürfe bleiben in der Session; geschrieben wird erst nach RE-Freigabe in `knowledge/`. Dauerhafte Entscheidungen stehen als `Decision` (`DEC-*`, `affects`), offene Fragen als `Question` (`Q-*`).
- **Planungsfelder:** `Process.backbone_order`, `Process.backbone_role` (`fluss`/`rand`), `Story.order` (eindeutig je Milestone), `Story.depends_on` (azyklisch) und `Decision.affects`.
- **Harte Gates in `givn knowledge check`:** `kokomo/state` darf nicht existieren; `givn new` prüft den Vault vor dem Change-Ordner; `Change.implements` verlangt eine `approved`-Story mit mindestens einem `approved`-AcceptanceCriterion und keinen `draft`-/`deprecated`-Vorgängern; `reviewed`/`approved`-Records dürfen nicht auf `deprecated`-Records verweisen; `Story.order` ist je Milestone eindeutig.
- **Inkrementelle Anfragen:** technische Änderung ohne Modelländerung -> `givn-propose`/`givn new`; neue Funktion im bestehenden Modell -> `feature-map` (Neuplanung) -> `feature-story` -> `givn new`; Änderung einer freigegebenen Story -> `feature-story` (Änderungsmodus) -> `givn new`; neue Prozesse, Begriffe oder Grenzen -> beim frühesten betroffenen Skill starten (`process-modelling` inkrementell -> `ubiquitous-language` -> `context-mapping` -> `feature-map` -> `feature-story`); offenes `Feedback` (`FB-*`) -> der zuständige Skill klärt es mit dem RE und setzt `status` auf `resolved` oder `rejected` mit `resolution`.

## Getroffene Entscheidungen

- **Knowledge DB:** Gemeinsamer vaultdb-Vault `knowledge/` mit Record-Dateien `<ID>-<slug>.md` (YAML-Frontmatter mit `id`, `type`, `title`, `description`, `owner`, `status`, `confidence` und typisierten Relationen als `[[Ziel-ID]]`-Wikilinks). Details: `knowledge/CONVENTIONS.md`, `kokomo/INTEGRATION.md`, `docs/spec-workflow-overview.md`.
- **Dialogform:** Skills führen interaktiv durch Runden. Der laufende Dialog (aktuelle Frage, Frageschlange, unbestätigte Entwürfe) bleibt im Sitzungskontext; geschrieben wird erst nach RE-Freigabe in `knowledge/`. Den Stand liefert `givn knowledge status` aus dem Vault; dauerhafte Entscheidungen stehen als `Decision` (`DEC-*`, `affects`), offene Fragen als `Question` (`Q-*`). Pause und Fortsetzen sind vorgesehen.
- **Sprache:** Mix. Fachbegriffe der Domäne auf Deutsch (Kundensprache), Strukturbegriffe englisch (Event, Command, Policy, Aggregate, Bounded Context, Epic, Story, AcceptanceCriterion, Milestone, Given/When/Then).
- **ES-Workshop-Realität:** Vor Ort mit Klebezetteln, **keine Aufzeichnung, kein Transkript**. Der RE überträgt das Ergebnis nach Miro. Es gibt **nur das Big Picture** als ES-Quelle (keine Workshop-Notizen erwartet). Es ist eine grobe Skizze mit Lücken, fehlenden Definitionen und Regelwerken, die im Process Modelling ausspezifiziert werden.
- **Miro-Export (entschieden, v0.2.0):** Ausschließlich **SVG** (Frame exportieren). Es enthält Füllfarbe (Typ), Koordinaten und Pfeile. PDF und CSV liefern das nicht (im Test verglichen), Fotos sind nicht lesbar. Alle drei sind nicht Teil des Workflows.
- **Reihenfolge der Events:** aus den Pfeilen im SVG (`next`). Positionsnummern (`#010`) sind verworfen.
- **Sticky-Schema:** Farbe = Typ (orange Event, gelb User, rosa externes System, grün Daten, grau Notiz/Überschrift). Die Legende des Boards wird vom Skript erkannt.
- **SVG-Werkzeug:** `skills/process-modelling/scripts/svg_to_es.py` (Python, nur Standardbibliothek, Aufruf mit `python -I`). Liegt im Skill statt in `workflow/scripts/`, damit der Skill alles mitbringt. Bekannte Grenzen: Wortumbruch mitten im Wort, Bereichszuordnung per Heuristik.
- **Dialogform (v0.2.0):** Genau **eine Frage pro Nachricht**. Rückfragen zu Antworten einzeln und sofort, höchstens 2 je Thema, danach Annahme plus `Q`. Frageschlange intern im Sitzungskontext, der RE sieht nur Fortschritt.
- **IDs immer mit Inhalt (v0.7.1, Wunsch RE 2026-12-06):** In jeder Nachricht aller Skills stehen genannte IDs (EV, CMD, RULE, TERM, AC usw.) mit Inhalt, als Tabelle `Bezüge` vor der Frage (bei einer ID in Klammern). Inhalt aus der Knowledge DB gelesen, höchstens etwa 12 Wörter. Ausgenommen sind IDs, deren Inhalt in der Nachricht schon steht, und Positionsnummern (`E1`, `G1`, `K-1`).
- **Spätere Iteration:** KI schon im Event-Storming-Workshop beteiligen (Live-Rückfragen, Lückenerkennung). Nicht jetzt bauen.
- **MVP von Schritt 3:** Aus dem Big Picture entsteht das Process Modelling durch Rückfragen der KI an den RE (5 Runden: Verstehen und Lückeninventur, Akteure/Auslöser, Commands/Policies/Regelwerke, Read Models/Daten/Begriffe, Cluster/Grenzen). Regel-Records (`RULE-*`) und Term-Records (`TERM-*`, inklusive Datenfelder und Wertebereiche) ersetzen `domain-knowledge.md` und die frühere `definitions.md`.
- **Einbindung der Skills:** Junction pro Projekt (nicht global), erzeugt durch `scripts/new-project.ps1`. Plugin erst nach dem MVP.
- **Ubiquitous Language (v0.3.0):** Skill `ubiquitous-language` mit zwei Modi. *Definieren* (Schritt 4, 4 Runden: Ernte, Konflikte, Definitionen, Verankern) und *Prüfen* (Sprachwächter, querschnittlich ab Schritt 4). Term-Records (`knowledge/terms/TERM-*.md`) mit Kontextfeld statt Dateien je BC, Homonyme als getrennte Einträge. Die Term-Records sind führend für Begriffe, Definitionen sowie Datenfelder und Wertebereiche; Definition-Records entfallen.
- **Sprachwächter:** Selbständige Korrektur nur, wenn Vorzugsbegriff im Kontext eindeutig, mindestens `reviewed`, reine Wortersetzung und nicht in geschütztem Bereich (Vision, SVG, Zitate, Kundenantworten, IDs). Sonst Rückfrage. Korrekturen werden protokolliert (`K-<nr>`) und sind umkehrbar. Prüfprotokoll: `skills/ubiquitous-language/references/language-check.md`. Skills dürfen auf diese Datei eines anderen Skills verweisen (alle Skills liegen in derselben Junction).
- **Context Mapping (v0.4.0):** Skill `context-mapping`, 4 Runden (Kontexte bestätigen, Subdomänen, Beziehungen und Muster, Verankern). **Ein Record je Bounded Context** (`knowledge/bounded-contexts/BC-<nr>-<kurzname>.md`, `kind: internal|external`, Entscheidung RE) löst `bc-candidates.md` ab. Anders als bei den Term-Records, weil die Grenzen ab Schritt 5 bestätigt sind und Epics und Stories auf einen Kontext verweisen. Verweise über die ID; Beziehungen liegen als `ContextRelationship`-Records (`knowledge/context-relationships/CM-*.md`) mit `upstream`, `downstream` und `pattern` (Enum) vor, ohne `interfaces`-Feld; Schnittstellen (`knowledge/interfaces/IF-*.md`) verweisen mit `relationship: [[CM-*]]` auf ihre Beziehung und führen kein `from`/`to`. Die Context Map (Mermaid-Diagramm und Tabelle) wird aus den CM-Records erzeugt. Upstream = wessen Modell gilt, nicht wer aufruft. Teamabhängige Muster bleiben `assumed`, solange die Organisation unbekannt ist. Externe Kontexte ab `BC-090`. Interne Kontexte brauchen `subdomain`, externe führen keins.
- **Feature Map und Roadmap (v0.5.0):** Schritte 6 und 7 in **einem** Skill `feature-map` (Entscheidung RE), weil Epics finden und in Stories und Milestones schneiden in einer Feature Map zusammengehören. 5 Runden (Backbone und Ziele, Epics schneiden, Strategie und Stories, Milestones schneiden, Verankern). Agil: Epics wachsen in **Stories** (`ST-001`, `ST-002`, flach und global eindeutig, iterativ), Milestones sind Scheiben über alle Epics (`MS-001` = MVP als Walking Skeleton, inkrementell); der Begriff Release bleibt ausgelieferten Produktversionen vorbehalten. Feature Map = Backbone (Prozesse in Nutzerreihenfolge) × Milestones. Strategie aus der Subdomänen-Art: Core eigen und tief, Supporting eigen einfach, Generic Standardlösung, Übergangslösung für frühe Stories. Epics liegen als `knowledge/epics/EP-*.md`, Stories als `knowledge/stories/ST-*.md` (mit `epic` und `milestone`), Milestones als `knowledge/milestones/MS-*.md` vor. Epic- und Story-Records sind führend, Feature Map und Abhängigkeitsgraph werden erzeugt. Ziele bekommen `GOAL`-IDs in `knowledge/goals/GOAL-*.md`, solange die Vision keine hat.
- **Einheit der Feature Story (entschieden):** die **Story** (`ST-*`, früher Ausbaustufe), nicht das ganze Epic. Die Größenregel gilt für die Story.
- **Schritt 8 als eigener Skill `feature-story`:** je Milestone, Story für Story: detaillieren, Gherkin-Szenarien, Gate. Detaillieren und BDD gehören zusammen, weil Szenarien Lücken im Detail aufdecken.
- **BDD-Format:** **Gherkin** (entschieden). Ablage: ausführbare `.feature`-Dateien in Givn unter `givn/specs/`; jedes Gherkin-Szenario trägt nur seinen `@AC-*`-Tag, mehrere Gherkin-Szenarien dürfen sich denselben Tag teilen; Relations-Tags sind unzulässig, `AC.verifies` und `AC.uses` sind die alleinige Quelle. Im Vault liegt je Story ein `Story`-Record (`knowledge/stories/ST-*.md`) und der Katalog der `AcceptanceCriterion`-Records (`knowledge/acceptance-criteria/AC-*.md`). Es gibt keine zweite Gherkin-Kopie im Vault; der Story-Body enthält keine Wikilinks und keine kopierten Fremdtexte, keine Akzeptanzintentionen und keine Abdeckungstabelle. Givn prüft `@AC-*`-Tags gegen die AC-Records und fordert Abdeckung nur für Stories, die ein `Change` über `implements` referenziert.
- **Spezifikationsabschnitt (v0.6.0):** Schritte 1 bis 7 bilden die Discovery-Phase, `feature-story` ist ein eigener Abschnitt mit eigener Session. Schnittstelle: die Epic-, Story- und Milestone-Records (`knowledge/epics/EP-*.md`, `knowledge/stories/ST-*.md`, `knowledge/milestones/MS-*.md`); die Feature Map ist eine daraus erzeugte Sicht. Je Session eine Story; die Wiederaufnahme liest `givn knowledge status`, `draft`-Records und offene `Feedback`-Einträge.
- **Stapelfreigabe in `feature-story` (v0.7.0, Entscheidung RE 2026-12-06):** Empfehlungen gebündelt als Entscheidungsvorlage, Akzeptanzkriterien-Katalog und Gate-Übersicht, Freigabe mit `ok` oder `ok außer E4`, Ausnahmen danach einzeln. Weichenstellungen weiterhin einzeln vorab, ⚑ markiert Annahmen ohne Grundlage. 3 Runden statt 4, je Session bis zu drei Stories. Grund: Im ersten Lauf wurden fast alle Empfehlungen einzeln bestätigt, und der Kunde hat alle Annahmen bestätigt. Die übrigen Skills bleiben bei Einzelfragen, bis sich der Stapel bewährt.
- **Ordnerstruktur:** `DDD Discovery Workflow/` enthält `workflow/` (Workflow-Repo) und `projects/<name>/` (Projekt-Repos, auch mehrere Beispielprojekte für die Optimierung). Nach der MVP-Optimierung werden beide in getrennte Git-Repos überführt.
- **Schritte 1 und 2** laufen ohne Skill: Der RE legt Product Vision und Big-Picture-ES (Miro-Übertragung) selbst im Projekt ab (`knowledge/vision/VIS-*.md` nach dem Template `VISION.md`, `knowledge/eventstorming/`). Das Big-Picture-Format ist frei; `process-modelling` normiert den Eingang im Dialog.

## Bekannte Risiken und technische Hinweise

- Der Ordner liegt in **OneDrive**. Junctions können dort bei der Synchronisierung Probleme machen (nicht getestet). Bei Ärger außerhalb von OneDrive verschieben, spätestens mit dem Umzug in Git-Repos.
- `new-project.ps1` läuft unter Windows PowerShell 5.1. Textdateien werden als UTF-8 ohne BOM geschrieben. `Get-Content` ohne `-Encoding UTF8` zeigt Umlaute in 5.1 verzerrt an, die Dateien sind aber korrekt.
- Die Skills über die Junction wurden vom System als Skill erkannt (`process-modelling`, bestätigt aus einer Session in `workflow/` heraus). Ob die Erkennung auch in einer frischen Session direkt im Projektordner klappt, zeigt der erste Testlauf.

## Noch offen (beim Test klären)

- Genauigkeit des SVG-Skripts gegen weitere Boards
- Ist Frage für Frage mit Rückfragen (v0.2.0) für den RE angenehm?
- Ablage der Gherkin-Szenarien: entschieden (Givn `.feature`-Dateien mit `@AC-*`-Tags; `AcceptanceCriterion`-Records im Vault; keine zweite Gherkin-Kopie im Vault). Offen: Braucht es einen maschinellen Export, und wer konsumiert die Specs im SWE?
- Größenregeln für Stories (Schnittachsen, Warnsignale)
- Sprachwächter: Korrigiert er zu viel oder zu wenig selbständig? Stören Sprachfragen den Fluss anderer Skills?
- Braucht Runde 5 (BC-Grenzen) einen Folge-Workshop mit dem Kunden?
- Umfang der UX-Inhalte in der Story (Feature Story)
- Vision-Skill (`vision-synthesis`) ist offen; das Vision-Record (`VIS-*.md`) und das Template `VISION.md` stehen fest
- Beads-Initialisierung (bewusst zurückgestellt). Remote: Workflow-Repo auf GitHub (erledigt), Projekt-Repos bleiben lokal. Offen: Sicherung der Projekt-Repos

## Stand der Umsetzung

| Skill | Schritt | Status |
|---|---|---|
| `process-modelling` | 3 | v0.2.0 in `skills/process-modelling/`, Testlauf 2 im Beispielprojekt abgeschlossen (2026-11-26), Feedback Nr. 5 und 6 offen |
| `ubiquitous-language` | 4 + Sprachwächter | v0.3.0 in `skills/ubiquitous-language/`, Modus A im Beispielprojekt durchlaufen (2026-11-26), Modus B als Sprachwächter noch nicht getestet |
| `context-mapping` | 5 | v0.4.0 in `skills/context-mapping/`, Testlauf im Beispielprojekt abgeschlossen (2026-11-27): 4 interne BCs plus BC-090 extern, 4 Subdomänen (2 Core), 5 Beziehungen. Kein neues Workflow-Feedback |
| `feature-map` | 6 + 7 | v0.5.0 in `skills/feature-map/`, Testlauf im Beispielprojekt abgeschlossen (2026-11-27): Runde 1 bis 5, 15 Epics, 32 Stories, 5 Milestones. Workflow-Feedback Nr. 8 bis 15 offen (Sprachprüfung, Begründung der Priorität, Schritt 8 herauslösen, Vorrunde Eingang klären, Heuristiken) |
| `feature-story` | 8 (Spezifikationsabschnitt) | v0.6.0 im Beispielprojekt getestet: MS-001 komplett (7 Stories, 116 Gherkin-Szenarien), daraus Prototyp als lokale Browser-Anwendung gebaut, läuft gut. v0.7.0 mit Stapelfreigabe (3 Runden, `ok außer …`), noch nicht getestet. Ablage: AcceptanceCriteria im Vault, Gherkin in Givn |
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

Testlauf von `feature-story` v0.7.0 (Stapelfreigabe) mit den Stories von MS-002 im Beispielprojekt: Dauer je Story gegenüber v0.6.0, übersehene Positionen, Lesbarkeit der Tabellen, Stories je Session (offene Punkte in `skills/feature-story/references/spec.md`, Nr. 7). Danach offenes Feedback Nr. 5 bis 10 und 12 bis 14 für die übrigen Skills priorisieren und entscheiden, ob die Stapelfreigabe auf `feature-map` und `context-mapping` übertragen wird.
