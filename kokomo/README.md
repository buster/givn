# DDD Discovery Workflow

Ein KI-unterstützter, wiederverwendbarer Workflow für die Vorphase der Softwareentwicklung. Aus Product Vision und Event Storming entstehen nach Domain-Driven Design **Feature Stories mit BDD-Specs** (Gherkin) und eine wachsende **Knowledge DB** (Records im gemeinsamen vaultdb-Vault `knowledge/`).

Der Workflow ist ein **MVP** und wird an Beispielprojekten getestet und verfeinert. Dieses Repo enthält **keine Projekt- oder Kundendaten**.

## Givn-Integration (Spike)

Dieses Verzeichnis ist die angepasste Kokomo-Suite für die gemeinsame
`knowledge/`-Wissensbasis. Verbindliche Regeln: `knowledge/CONVENTIONS.md` und
`kokomo/INTEGRATION.md`.

- Alle Projektdaten liegen im Projekt-`knowledge/` und werden über
  `vaultdb --vault knowledge ...` gelesen und geschrieben.
- Ein Wissensobjekt ist ein Record `<ID>-<slug>.md` mit YAML-Frontmatter und
  typisierten Beziehungen als `[[Ziel-ID]]`-Wikilinks. Konsolidierte
  Sammeldateien werden im integrierten Modus nicht mehr gepflegt.
- Dialogzustand und Entwürfe liegen unter `kokomo/state/`, nicht im Vault.
- Kokomo liefert den Akzeptanzkriterien-Katalog (`AC-*`,
  `AcceptanceCriterion`). Givn besitzt die ausführbaren `.feature`-Dateien
  unter `givn/specs/`; jedes Gherkin-Szenario trägt seinen `@AC-*`-Tag,
  mehrere Szenarien dürfen denselben Tag tragen.
- Die Knowledge-Records heißen `Epic` (`EP-*`, früher `Feature`) und `Story`
  (`ST-*`, früher `Stage`/Ausbaustufe); Roadmap-Inkremente sind `Milestone`
  (`MS-*`, früher `Release`); `Definition`-Records entfallen, Datenfelder und
  Wertebereiche stehen am `Term` (`TERM-*`). Die Workflow-Namen und
  Skill-Ordner (`feature-map`, `feature-story`, „Feature Map“) bleiben.

## Inhalt

| Ordner | Zweck |
|---|---|
| `skills/` | Claude-Code-Skills (`process-modelling`, `ubiquitous-language`, `context-mapping`, `feature-map`, `feature-story`) |
| `docs/` | Übersichtsspezifikation (Schritte 1 bis 8, Querschnitt) |
| `project-template/` | Gerüst für neue Projekte |
| `scripts/new-project.ps1` | Legt ein Projekt an und verlinkt die Skills |
| `CLAUDE.md` | Kontext, getroffene Entscheidungen, Arbeitsweise |
| `VERSION`, `CHANGELOG.md` | Versionierung mit Migrationshinweisen |

Einstieg: zuerst `CLAUDE.md`, dann `docs/spec-workflow-overview.md`.

## Voraussetzungen

- Windows mit PowerShell 5.1 oder neuer (das Skript legt eine Junction an)
- [Claude Code](https://claude.com/claude-code)
- Python 3 (für `skills/process-modelling/scripts/svg_to_es.py`, nur Standardbibliothek)
- Git

## Einrichten

1. Repo klonen, **nicht in einen OneDrive-Ordner** (`.git` und Junctions können dort Probleme machen):

   ```powershell
   git clone https://github.com/SarahRoehe/Kokomo.git workflow
   ```

2. Der Ordner, der `workflow/` enthält, ist die Arbeitsumgebung. Neben `workflow/` entsteht `projects/`. Beispiel:

   ```
   DDD Discovery Workflow/
     workflow/    dieses Repo
     projects/    deine Projekt-Repos (nicht in diesem Repo)
   ```

3. Neues Projekt anlegen:

   ```powershell
   cd workflow
   .\scripts\new-project.ps1 -Name mein-projekt
   ```

   Das Skript kopiert die Vorlage nach `../projects/mein-projekt`, legt die Ordner der Knowledge DB an und bindet `workflow/skills` per Junction als `.claude/skills` ein. Mit `-ProjectsRoot` lässt sich ein anderer Ablageort wählen.

4. Im Projekt ein eigenes Git-Repo anlegen (`git init`) und Claude Code im Projektordner starten. Die Skills stehen dort zur Verfügung.

## Projekt und Workflow bleiben getrennt

- **Projektdaten** (`knowledge/`, `workflow-feedback.md`) liegen nur im Projekt-Repo, nie in diesem Repo.
- **Verbesserungen am Workflow** aus Projektläufen werden zuerst in `<projekt>/workflow-feedback.md` erfasst und später hier eingearbeitet (Ablauf in `CLAUDE.md`, Abschnitt "Feedback einarbeiten").

## Mitarbeiten

- Änderungen über Feature-Branches und Pull Requests, nicht direkt auf `main`.
- Commit-Format: Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `chore:`).
- Bei Änderungen an Skills, Dateistruktur oder Vorlagen: `VERSION` erhöhen und `CHANGELOG.md` ergänzen, bei Strukturänderungen mit Migrationshinweis. Zu jeder Version gehört ein Tag (`v0.7.1`).
- Keine Kunden- oder Projektdaten in Beispielen, Tests oder Commit-Nachrichten.
