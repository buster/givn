# CLAUDE.md – Projekt {{PROJECT_NAME}}

Projekt-Repo im **DDD Discovery Workflow**. Hier liegen ausschließlich Projektdaten. Der Workflow (Skills, Spezifikation) liegt im Workflow-Repo und ist über `.claude/skills` (Junction) eingebunden.

- **Workflow-Version bei Projektstart:** {{WORKFLOW_VERSION}}
- **Projektstart:** {{DATE}}

## Rollen und Arbeitsweise

- Nutzer = Requirements Engineer (RE). Die KI ist **Sparringspartner**: Sie fragt gezielt nach, schlägt Annahmen vor und strukturiert. Der RE entscheidet und gibt frei.
- Skills schreiben erst nach Freigabe des RE in `knowledge/`. Die gemeinsame Knowledge Base ist ein vaultdb-Vault unter Projekt-`knowledge/`; Regeln und Recordformat stehen in `knowledge/CONVENTIONS.md` und `kokomo/INTEGRATION.md`.
- Keine Fachlichkeit erfinden. Nicht Bestätigtes bekommt `confidence: assumed`.
- Nichts raten, wenn der Eingang unleserlich ist: nachfragen.
- Fragen an den Kunden: `knowledge/questions/Q-*.md` mit Annahme, Arbeit läuft weiter.
- Sprache: Fachbegriffe der Domäne auf Deutsch, Strukturbegriffe englisch (Event, Command, Policy, Aggregate, Bounded Context, Epic, Story, AcceptanceCriterion, Milestone).
- Knowledge-Records: `epics/EP-*.md` (`Epic`, früher Feature), `stories/ST-*.md` (`Story`, früher Ausbaustufe/Stage), `acceptance-criteria/AC-*.md` (`AcceptanceCriterion`, flache IDs), `milestones/MS-*.md` (`Milestone`, früher Release); Gherkin-Szenarien tragen `@AC-*`-Tags.
- Ab Schritt 4 sind die Begriffs-Records `knowledge/terms/TERM-*.md` verbindlich. Jeder Skill prüft vor dem Schreiben die Sprache (Skill `ubiquitous-language`, Sprachwächter): Eindeutiges wird korrigiert und protokolliert, bei Konflikten wird nachgefragt.
- Dialogzustand und Entwürfe liegen unter `kokomo/state/`, nicht im Vault.
- Issues und Commits nur auf ausdrückliche Bitte des RE.

## Workflow-Feedback

Auffälligkeiten am **Workflow** (nicht am Projekt) werden in `workflow-feedback.md` erfasst. Skills und Spezifikation im Workflow-Repo werden nur auf ausdrückliche Anweisung des RE während eines Laufs geändert, weil das alle Projekte betrifft.

## Versionskontrolle

- Lokales Git-Repo ohne Remote. Ein Commit nach jeder vom RE freigegebenen Runde bzw. jedem freigegebenen Artefakt, Conventional Commits (z. B. `docs: Runde 2 Akteure freigegeben`).
- Die KI schlägt nach einer freigegebenen Runde einen Commit mit Nachricht **vor** und committet nur auf ausdrückliche Bitte des RE.
- `.claude/` wird nicht versioniert (Junction auf die Skills, maschinenspezifische `settings.json`).

## Projektkontext

Kunde / Domäne: _noch auszufüllen_
Beteiligte und Ansprechpartner: _noch auszufüllen_
Besonderheiten (Quellen, Formate, Sprache): _noch auszufüllen_

## Stand der Workflow-Schritte

**Discovery-Phase** (Schritte 1 bis 7, endet mit der freigegebenen Feature Map):

| # | Schritt | Status | Anmerkung |
|---|---|---|---|
| 1 | Product Vision | offen | |
| 2 | ES Workshop (Big Picture) | offen | |
| 3 | Process Modelling | offen | |
| 4 | Ubiquitous Language | offen | |
| 5 | Context Map | offen | |
| 6 | Epics (high level) | offen | |
| 7 | Roadmap / MVP (Milestones) | offen | |

**Spezifikationsabschnitt** (eigener Skill `feature-story`, eigene Session, je Session eine bis drei Stories mit Stapelfreigabe):

| Story | Milestone | Story-Status | Anmerkung |
|---|---|---|---|
| noch keine Story spezifiziert | | | |
