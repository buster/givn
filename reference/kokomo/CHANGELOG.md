# Changelog

Format: Version, Datum, Änderungen. Bei Änderungen an Dateistruktur oder Vorlagen steht ein **Migrationshinweis** für bestehende Projekte dabei.

## 0.7.1 – 2026-12-06

- **Alle Skills: IDs immer mit Inhalt** (Feedback Nr. 17, Wunsch RE). Bisher nannten Rückfragen nur IDs (z. B. `EV-026`, `RULE-008`, `Q-027`), und der RE musste nachfragen oder nachschlagen. Neuer, gleichlautender Block in den Dialogregeln aller fünf Skills: Genannte IDs stehen mit Inhalt in einer Tabelle `Bezüge` (ID, Inhalt) vor der Frage, bei einer einzelnen ID in Klammern. Inhalt je Art festgelegt (Name, Regelaussage, Feld mit Wertebereich, Frage mit Annahme), aus der Knowledge DB gelesen, höchstens etwa 12 Wörter. Ausgenommen sind IDs, deren Inhalt schon in der Nachricht steht, und Positionsnummern.
- `feature-story`: Beispiel der Entscheidungsvorlage zeigt die Tabelle `Bezüge`.
- Übersichtsspezifikation und `CLAUDE.md` (Entscheidung, Arbeitsweise für neue Skills) ergänzt.

**Migrationshinweis:** Keine Migration nötig. Die Skills kommen über die Junction automatisch an.

## 0.7.0 – 2026-12-06

- **`feature-story`: Stapelfreigabe statt Einzelbestätigung** (Feedback Nr. 16, Entscheidung RE). Im ersten Lauf hat der RE fast alle Empfehlungen einzeln bestätigt, das war der größte Zeitaufwand. Empfehlungen kommen jetzt gebündelt als **Entscheidungsvorlage** (Positionen `E1…`), **Szenarienkatalog** (eine Zeile je Szenario, Gherkin erst nach Freigabe) und **Gate-Übersicht** (Befunde `G1…`). Freigabe mit `ok`, `ok außer E4, E5` oder `E5: b, Rest ok`. Ausnahmen werden danach einzeln geklärt.
- **Weichen** (Widerspruch zu früheren Entscheidungen, Umfangsbefund, Core-Invariante mit gleichwertigen Alternativen, `blocked`-Frage, unvollständiger Eingang) werden weiterhin einzeln und vor dem Stapel gefragt. Kriterien in `references/heuristics.md`.
- **⚑** kennzeichnet Positionen ohne Grundlage in den Artefakten (Annahme, `Q`). Eindeutig Abgeleitetes steht nur als Zeile "Übernommen".
- **3 statt 4 Runden:** Eingang und Umfang sowie Detaillieren sind zur Runde Entscheidungsvorlage zusammengelegt. Zusammenfassung und erste Weiche bzw. Vorlage kommen in einer Nachricht, Rundenstarts brauchen keine eigene Bestätigung, die Stapelfreigabe ist die Rundenfreigabe.
- Regel "eine Frage pro Nachricht" wird für diesen Skill zu "eine Freigabe pro Nachricht". Neue Steuerkommandos `ok außer …`, `<SC> zeigen`, `einzeln` (Rückfallebene).
- **Je Session bis zu drei Stufen**, wenn die Session nach dem Gate noch leicht ist. Die Stufe aus dem Einstiegssatz gilt ohne Rückfrage.
- Vorlagen für die drei Nachrichtentypen, Zustand erweitert (`vorlage`, `gate_befunde`, `session_stufen`, `aktuelle_frage.art`), Entwurf in `_state/entwurf-<stufe>.md` (im Beispielprojekt schon so praktiziert).
- Übrige Skills unverändert, sie bleiben bei Einzelfragen. Übertragung nach Erfahrung mit diesem Skill.

**Migrationshinweis:** Keine Migration nötig. Freigegebene Stories bleiben gültig. Läuft in einem Projekt gerade eine Stufe nach v0.6.0, entspricht alte Runde 1 oder 2 der neuen Runde 1, alte Runde 3 der Runde 2 und alte Runde 4 der Runde 3. `runde` in `_state/feature-story.yaml` beim Fortsetzen entsprechend lesen.

## 0.6.0 – 2026-11-29

- **Neuer Skill `feature-story`** (Spezifikationsabschnitt, früher Schritt 8) mit 4 Runden je Ausbaustufe: Eingang und Umfang (Lückeninventur, Datenmodell der Stufe wird übernommen), Detaillieren (Ziel, Domänenmodell-Ausschnitt, Regeln und Invarianten, Schnittstellen, UX-Hinweise, Out of Scope), Szenarien (Gherkin je Command, Policy, Read Model und Schnittstelle, Sorgfalt nach Subdomänen-Art, Abdeckungsmatrix), Gate und Freigabe (selbsttragende Story, DoD).
- **Entscheidung (RE): Ablage als Markdown mit Gherkin-Blöcken**, eine Datei je Stufe (`features/F-<nr>-<kurzname>/F-<nr>.<n>-<stufenname>.md`). Ein Export nach `.feature`-Dateien bleibt später möglich. Szenario-IDs `SC-<Stufe>-<lfd>` (Vorschlag).
- **Je Session eine Stufe** (Feedback Nr. 15, Nr. 6): Zustand in `_state/feature-story.yaml` mit Pflichtblock `uebergabe` (nächste Stufe, Einstiegssatz, Stand, Hinweise, offene Punkte). Der Skill empfiehlt nach jeder freigegebenen Stufe Commit und neue Session.
- **Sprachprüfung** wörtlich eingebunden, ergänzt um maschinelle Suche aller `Nicht verwenden`-Begriffe mit Beugungen und um Protokollpflicht für jede Prüfung, auch ohne Befund (Feedback Nr. 8 und 12, für diesen Skill umgesetzt, für die übrigen Skills offen). Frageschlange wird am Rundenende bereinigt (Feedback Nr. 9, für diesen Skill).
- **`feature-map`:** Schritt 8 herausgelöst (Feedback Nr. 11). Die Verweise auf "Schritt 8" und `feature-story` sind durch eine neutrale Übergabe ersetzt: Die Discovery-Phase (Schritte 1 bis 7) endet mit der freigegebenen Feature Map, Eingang der Spezifikation sind `roadmap/feature-map.md` und `features/F-*/F-*.md`. Der Abschnitt "Feature Stories" in der Feature-Datei bleibt als Platzhalter.
- **Übersichtsspezifikation:** Schritt 8 beschreibt den Skill, die Ablage und die Szenario-IDs. Die Discovery-Phase (1 bis 7) und der Spezifikationsabschnitt sind getrennt.
- **Projektvorlage:** `CLAUDE.md` trennt Discovery-Phase (Schritte 1 bis 7) und Spezifikationsabschnitt (Tabelle je Stufe).

**Migrationshinweis:** Keine Migration nötig. Bestehende Projekte können die zwei Tabellen "Stand der Workflow-Schritte" aus der Vorlage übernehmen. Die Skills kommen über die Junction automatisch an. Offen bleiben die Feedback-Einträge Nr. 5, 6 (für `feature-story` berücksichtigt), 7 bis 10 und 12 bis 14 für die übrigen Skills.

## 0.5.0 – 2026-11-27

- **Neuer Skill `feature-map`** (Schritte 6 und 7 zusammen, Entscheidung RE) mit 5 Runden: Backbone und Ziele, Features schneiden (Schnittregeln, Abdeckung), Strategie und Ausbaustufen (Strategie aus der Subdomänen-Art, Schnittachsen für Stufen, Größe S/M/L), Releases schneiden (Kriterien, MVP als Walking Skeleton, abhängigkeitsvollständig), Verankern.
- **Neue Artefakte:** `knowledge/roadmap/roadmap.md` (Ziele, Strategie je Subdomäne, Kriterien, Releases mit Ziel und Lernziel), `knowledge/roadmap/feature-map.md` (Backbone × Releases, Abhängigkeitsgraph als Mermaid, aus den Feature-Dateien erzeugt), `knowledge/features/F-<nr>-<kurzname>/F-<nr>-<kurzname>.md` (ein Ordner je Feature) und `_state/feature-map.yaml`. Neue ID-Formen `F-xxx.n` (Ausbaustufe), `REL-001` = MVP, `REL-999` = später. `GOAL`-IDs entstehen in `roadmap.md`, solange die Vision keine hat.
- **Entscheidungen:** Die Ausbaustufe ist die Einheit der Feature Story in Schritt 8. Schritt 8 wird ein eigener Skill `feature-story` (Detaillieren plus BDD je Stufe). BDD-Format ist Gherkin, die Ablage ist offen. Die geplanten Skills `feature-extraction`, `roadmap-planning` und `bdd-specs` entfallen.
- `roadmap/mvp.md` aus der Übersichtsspezifikation entfällt, das MVP ist ein Abschnitt in `roadmap/roadmap.md`.
- Der Skill enthält den Block "Sprachprüfung" wörtlich.
- **`context-mapping`:** Folgeschritt nennt `feature-map`.
- **Übersichtsspezifikation:** Schritte 6 und 7 verweisen auf die neue Spezifikation, Schritt 8 beschreibt die Story je Ausbaustufe, Gherkin und Sorgfalt nach Subdomänen-Art.

**Migrationshinweis:** Keine Migration nötig. Projekte, die Schritt 6 beginnen, erhalten die neuen Dateien durch den Skill. Die Skills kommen über die Junction automatisch an.

## 0.4.0 – 2026-11-26

- **Neuer Skill `context-mapping`** (Schritt 5) mit 4 Runden: Kontexte bestätigen (Kandidaten werden Bounded Contexts, Alternativen entschieden, Fremdsysteme als externe Kontexte), Subdomänen (Core/Supporting/Generic mit drei Prüffragen), Beziehungen und Muster (Upstream/Downstream nach Modelleinfluss, nicht nach Aufrufrichtung, Musterkatalog mit Signalen, teamabhängige Muster als Annahme), Verankern (Context Map, Abdeckung, Konsistenz).
- **Neue Artefakte:** `knowledge/context-map.md` (Mermaid-Diagramm aus der Beziehungstabelle `CM`, externe Kontexte, Teams), `domain/subdomains.md` (`SD`), `domain/bounded-contexts/BC-<nr>-<kurzname>.md` (eine Datei je Bounded Context, löst `bc-candidates.md` ab, ergänzt um Subdomäne, Sprache, Beziehungen) und `_state/context-mapping.yaml`. Neue ID-Präfixe `SD`, `CM`. Externe Kontexte bekommen IDs ab `BC-090`.
- **`interfaces.md`** bekommt in Schritt 5 die Spalte `Beziehung (CM)`. `bc-candidates.md` enthält danach nur noch Verweise auf die Kontextdateien. Die Übersicht aller Kontexte steht als Tabelle in `context-map.md`.
- Der Skill enthält den Block "Sprachprüfung" wörtlich (Feedback Nr. 7 aus dem Beispielprojekt, für diesen Skill erledigt).
- **Übersichtsspezifikation:** Schritt 5 verweist auf die neue Spezifikation.

**Migrationshinweis:** Keine Migration nötig. Projekte, die Schritt 5 beginnen, erhalten die neuen Dateien durch den Skill. Die Skills kommen über die Junction automatisch an.

## 0.3.0 – 2026-11-26

- **Neuer Skill `ubiquitous-language`** (Schritt 4) mit zwei Modi:
  - *Definieren:* Begriffsernte aus Schritt 3 und Vision, Runden Ernte, Konflikte (Synonyme, Homonyme, unscharfe Begriffe, Kunden- vs. Projektsprache), Definitionen, Verankern (Code-Namen, Sprachregeln, Rückschreiben in die Artefakte). Sammelvorschläge für risikoarme Punkte mit einer Bestätigungsfrage.
  - *Prüfen (Sprachwächter):* Prüfprotokoll `references/language-check.md`. Eindeutiges wird selbständig korrigiert und protokolliert (`K-<nr>`, umkehrbar mit `zurück K-<nr>`), Konflikte und Unsicherheiten führen zu Rückfragen. Geschützte Bereiche werden nie geändert.
- **Neues Artefakt** `knowledge/glossary.md` (ein Glossar mit Kontextfeld, Homonyme als getrennte Einträge) und `_state/ubiquitous-language.yaml`. Das Glossar ist ab Schritt 4 führend für Begriffe, `definitions.md` verweist auf `TERM` und behält nur Datenfelder.
- **`process-modelling`:** Sprachprüfung vor der Freigabefrage, falls ein Glossar existiert. Folgeschritt nennt den Skill `ubiquitous-language`.
- **Übersichtsspezifikation:** Schritt 4 verweist auf die neue Spezifikation. Statt `glossary.md` plus Glossar je BC gibt es ein Glossar. Sprachprüfung als gemeinsames Prinzip, Sprachwächter im Querschnitt.
- **Projektvorlage:** `CLAUDE.md` nennt das Glossar als verbindlich ab Schritt 4.

**Migrationshinweis:** Keine Migration nötig. Bestehende Projekte können in ihre `CLAUDE.md` die Zeile zum Glossar aus der Vorlage übernehmen. Die Skills kommen über die Junction automatisch an.

## 0.2.0 – 2026-11-20

Aus dem abgebrochenen ersten Testlauf (Feedback Nr. 1 und 2) und Beobachtungen zum Dialog.

- **Dialog:** Genau eine Frage pro Nachricht. Rückfragen zu Antworten einzeln und sofort, höchstens 2 je Thema, danach Annahme plus `Q`. Frageschlange intern in `_state/process-modelling.yaml`, Fortschrittszeile statt Fragenliste, Steuerkommandos (`ok`, `weiter`, `später`, `Kunde fragen`, `zurück`, `pause`, `Stand`). Ersetzt "5 bis 7 Fragen pro Durchgang".
- **Ausgangslage:** Das Big Picture ist die einzige ES-Quelle und eine grobe Skizze. Process Modelling spezifiziert Lücken, fehlende Definitionen und Regelwerke aus (Runde 1 mit Lückeninventur, Regelcheck in den Heuristiken).
- **Eingang:** Nur SVG-Export aus Miro (Feedback Nr. 1). PDF, CSV, Fotos entfallen. `workshop-notes.md` entfällt als erwarteter Eingang.
- **Werkzeug:** `skills/process-modelling/scripts/svg_to_es.py` (Feedback Nr. 2), erzeugt `big-picture.yaml`. IDs jetzt dreistellig (`EV-001`). Liegt im Skill statt in `workflow/scripts/`.
- **Artefakte:** `domain-knowledge.md` ersetzt durch `rules.md` (RULE) und `definitions.md` (DEF). Neue ID-Präfixe `RULE`, `DEF`.
- Reihenfolge der Events aus Pfeilen, Positionsnummern (`#010`) verworfen.

**Migrationshinweis:** Projekte aus 0.1.0: `tools/svg_to_es.py` im Projekt löschen (das Skript liegt jetzt im Skill), `domain-knowledge.md` gibt es nicht mehr, stattdessen `rules.md` und `definitions.md`. Vorlage und `new-project.ps1` sind unverändert.

## 0.1.0 – 2026-11-19

Erster Entwurf, noch nicht in einem Projekt getestet.

- Skill `process-modelling` (Schritt 3) als Prototyp mit Spezifikation, Heuristiken, Vorlagen
- Spezifikation der Schritte 1, 2 und 4 bis 8 (`docs/spec-workflow-overview.md`)
- Projektvorlage mit `knowledge/`-Gerüst und `workflow-feedback.md`
- Skript `scripts/new-project.ps1` (legt Projekt an, verlinkt Skills per Junction)
- Versionskontrolle: lokale Git-Repos je Workflow und Projekt, Commit-Vorschlag nach freigegebener Runde, `.claude/` im Projekt ignoriert
