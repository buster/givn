# Plan: Kokomo + Givn mit gemeinsamer Knowledge Base (vaultdb)

> Historischer Entwurf. Die nach dem Review geltenden Entscheidungen (Modell A: Givn-Use-Case-Vertrag kanonisch, Vault haelt nur Indexrecords, keine Realizations, keine Dateipfade, Links nur von Givn nach Kokomo) stehen in `kokomo-knowledge-spike-assumptions.md` unter "Entscheidungen nach dem Review".

## 1. Zielbild

```text
┌────────────────────────────── knowledge/ ──────────────────────────────┐
│  Einzige gemeinsame Wissensablage, vaultdb-Vault                       │
│                                                                        │
│  vaultdb-schema.yaml, CONVENTIONS.md                                   │
│                                                                        │
│  Requirement- und Domänenwissen (Kokomo-Owner):                        │
│  PER, ACT, TERM, DEF, SD, BC, AGG, CM, IF, PROC, CMD, POL, EV, RM,     │
│  RULE, GOAL, REL, F, STAGE, SC, Q, DEC                                 │
│                                                                        │
│  Givn-Schnittstellenwissen (Givn-Owner):                               │
│  CHG (Change-Verweis), REAL (SC -> Feature/Change), FB (Feedback)      │
└───────────────┬───────────────────────────────────────┬────────────────┘
                │                                       │
                │ vaultdb CLI + vaultdb-mcp            │
                │ (query, graph, schema, edit)         │
                │                                       │
      ┌─────────┴──────────┐                 ┌──────────┴───────────────┐
      │ kokomo/            │                 │ givn/                    │
      │                    │                 │                          │
      │ Kokomo-Skills      │                 │ Givn ab Proposal         │
      │ für Ideation und   │                 │ propose, spec, design,   │
      │ Requirements-      │                 │ tasks, implement,        │
      │ Analyse            │                 │ review, archive          │
      │                    │                 │                          │
      │ schreibt           │                 │ givn/specs               │
      │ Requirement-       │                 │ givn/changes             │
      │ Records             │                 │ givn/archive             │
      └────────────────────┘                 │                          │
                                             │ docs/arc42               │
                                             │ docs/reference           │
                                             └──────────────────────────┘
```

**Leitlinien**

- Diese Integration ist ein Spike/Experiment auf einem eigenen Branch. Sie ist kein Merge- oder Release-Kandidat für `main`, solange die Spike-Ergebnisse nicht ausgewertet und freigegeben sind.
- `knowledge/` ist die einzige Wissensablage für gemeinsames Domänen- und Requirements-Wissen.
- `kokomo/` enthält die Kokomo-Integration: Skills, Referenzen, Templates und Hilfsskripte. Kokomo schreibt nicht in ein eigenes `knowledge/` unter `kokomo/`, sondern in den gemeinsamen Vault.
- `givn/` bleibt das Givn-Verzeichnis für den Givn-Workflow und die ausführbaren Specs.
- `docs/` bleibt für Implementierungsdokumentation, Arc42 und Referenzmaterial.
- Kokomo besitzt Ideation, Domänenexploration, Anforderungen und Feature-/Szenario-Katalog.
- Givn beginnt ab Proposal und besitzt Change, Use-Case-Verträge, `.feature`, Design, Tasks, Review, Archiv und Implementierungsnachweise.
- Glossar, Domänenmodell, Personas, Actors, Regeln, Prozesse, Event Storming, Context Map, Roadmap/Feature Map und Szenarienleben nur in `knowledge/`. `docs/glossary.md` und `docs/domain-model.md` werden nicht parallel gepflegt.
- Die Knowledge Base wird als Givn-Addon `knowledge` integriert und ist die Schnittstelle zwischen Kokomo und Givn.

## 2. Zielverzeichnis

```text
project/
├── knowledge/                         # vaultdb-Vault, gemeinsame Wissensbasis
│   ├── vaultdb-schema.yaml
│   ├── CONVENTIONS.md
│   ├── personas/PER-*.md
│   ├── actors/ACT-*.md
│   ├── terms/TERM-*.md
│   ├── definitions/DEF-*.md
│   ├── subdomains/SD-*.md
│   ├── bounded-contexts/BC-*.md
│   ├── aggregates/AGG-*.md
│   ├── context-relationships/CM-*.md
│   ├── interfaces/IF-*.md
│   ├── processes/PROC-*.md
│   ├── commands/CMD-*.md
│   ├── policies/POL-*.md
│   ├── events/EV-*.md
│   ├── read-models/RM-*.md
│   ├── rules/RULE-*.md
│   ├── goals/GOAL-*.md
│   ├── releases/REL-*.md
│   ├── features/F-*.md
│   ├── stages/F-*.n.md
│   ├── scenarios/SC-*.md
│   ├── questions/Q-*.md
│   ├── decisions/DEC-*.md
│   ├── usecases/UC-*.md               # Use-Case-Verträge, Givn-Owner
│   ├── changes/CHG-*.md               # dünner Givn-Verweis auf givn/changes
│   ├── realizations/REAL-*.md         # SC -> Feature/Change
│   └── feedback/FB-*.md               # Givn -> Kokomo
│
├── kokomo/                            # Kokomo-Integration, nicht Wissensablage
│   ├── skills/
│   │   ├── process-modelling/
│   │   ├── ubiquitous-language/
│   │   ├── context-mapping/
│   │   ├── feature-map/
│   │   └── feature-story/
│   ├── references/
│   ├── templates/
│   ├── scripts/svg_to_es.py
│   ├── state/                         # Entwürfe und Dialogzustand, nicht im Vault
│   ├── VERSION
│   └── README.md
│
├── givn/                              # Givn-Verzeichnis bleibt bestehen
│   ├── config.yaml
│   ├── commands.yaml
│   ├── specs/<usecase>/*.feature      # Use-Case-Verträge liegen in knowledge/usecases/
│   ├── changes/<change>/proposal.md
│   ├── changes/<change>/design.md
│   ├── changes/<change>/tasks.md
│   ├── changes/<change>/review.md
│   ├── archive/
│   └── manifests, locks, Historie
│
├── docs/                              # Implementierung und Architektur
│   ├── arc42/
│   └── reference/
│
├── src/
├── tests/
└── README.md
```

Nicht mehr im Zielbild:

- `givn/ideation/` als konkurrierender Requirements-Speicher. Bestehende Inhalte werden in `knowledge/` migriert.
- `givn/personas/` als kanonischer Speicher. Personas werden aus `knowledge/personas/` gelesen und nur während der Migration als generierte Sicht bereitgestellt.
- `docs/glossary.md` und `docs/domain-model.md` als manuell editierte Dateien. Kanonisch sind die Records in `knowledge/`; optionale Sichten sind ausdrücklich generiert und read-only.
- Kokomos `knowledge/`-Vorlage unterhalb von `kokomo/`. Kokomo schreibt in das Projekt-`knowledge/`.

## 3. Verantwortlichkeiten und Wissensfluss

```mermaid
flowchart LR
    K[Kokomo-Skills\nIdeation und Requirements] -->|schreibt| KB[(knowledge/ vaultdb)]
    KB -->|liest| K
    G[Givn ab Proposal] -->|liest| KB
    G -->|schreibt UseCase/Change/Realization/Feedback| KB
    KB -->|Feedback lesen und beantworten| K
    G --> GS[givn/specs\n.feature]
    G --> GC[givn/changes\nProposal, Design, Tasks, Review]
    G --> D[docs\narc42 und reference]
```

| Wissen | Kanonischer Ort | Owner | Von wem gelesen |
|---|---|---|---|
| Vision, Ziele, Release, Feature Map, Stage-Schnitt | `knowledge/` | Kokomo | Kokomo, Givn |
| Personas und Actors | `knowledge/personas`, `knowledge/actors` | Kokomo erzeugt, Givn bestätigt Persona | Kokomo, Givn |
| Glossar, Begriffe, Definitionen | `knowledge/terms`, `knowledge/definitions` | Kokomo | Kokomo, Givn |
| Domänenmodell, BC, Aggregate, Context Map, Interfaces | `knowledge/` | Kokomo | Kokomo, Givn |
| Event Storming, Prozesse, Commands, Events, Policies, Read Models | `knowledge/` | Kokomo | Kokomo, Givn |
| Regeln und Invarianten | `knowledge/rules` | Kokomo | Kokomo, Givn |
| Szenario-Identität und Akzeptanzabsicht | `knowledge/scenarios` | Kokomo | Kokomo, Givn |
| Fragen, Annahmen, Entscheidungen | `knowledge/questions`, `knowledge/decisions` | geteilt | beide |
| Use-Case-Vertrag (Ablauf, Garantien, Capabilities, Interactions) | `knowledge/usecases/UC-*.md` | Givn | Kokomo, Givn |
| Ausführbare `.feature`-Specs | `givn/specs/` | Givn | Givn |
| Proposal, Design, Tasks, Review, Archiv | `givn/changes`, `givn/archive` | Givn | Givn |
| Change-, Realisierungs- und Feedback-Schnittstelle | `knowledge/changes`, `knowledge/realizations`, `knowledge/feedback` | Givn | Givn, Kokomo |
| Arc42, Referenz- und Implementierungsdokumentation | `docs/arc42`, `docs/reference` | Givn | Menschen, Agenten |

Schreibregel:

- Kokomo schreibt Requirement- und Domänen-Records. Givn ändert diese Records nicht.
- Givn schreibt UseCase-, Change-, Realisierungs- und Feedback-Records. Kokomo ändert diese nicht, liest UseCase-Verträge aber über vaultdb.
- Givn liest freigegebene Kokomo-Records und verweist per ID, statt Inhalte zu kopieren.
- Kokomo liest offene Feedback-Records und entscheidet im Kokomo-Prozess. Die Antwort wird am Feedback-Record oder durch Kokomo-Update dokumentiert.

## 4. Addon `knowledge`

Das Addon ist die technische Schnittstelle zwischen Kokomo und Givn.

### 4.1 Aktivierung und Materialisierung

- Neues optionales Addon `knowledge` in `src/config/addons.rs`, `src/config/manifest.rs` und `assets/default-manifest.yaml`.
- Bei Aktivierung in `givn/config.yaml`:
  - `knowledge.vault: knowledge`
  - `knowledge.kokomo_dir: kokomo`
  - `knowledge.engine: vaultdb`
  - `knowledge.vaultdb_version: "1.6"`
  - `workflow.requirements: kokomo`
- Das Addon scaffoldet:
  - `knowledge/` mit Collection-Ordnern;
  - `knowledge/vaultdb-schema.yaml`;
  - `knowledge/CONVENTIONS.md`;
  - einen Managed Block in `AGENTS.md` für die Knowledge-Base-Arbeitsregeln, falls der Addon-Mechanismus das erlaubt;
  - die Givn-Skill-Integration `givn-knowledge` (oder alternativ eine Erweiterung von `Materialization` für Dateien plus mehrere Skills).
- Aktivierung ist opt-in. Der bestehende Addon-Test „`ise` ist das einzige Opt-in-Addon“ wird an die neue Registry angepasst.

### 4.2 Kokomo-Skills einbinden

- `kokomo/` enthält die Kokomo-Suite als versionierten Bestandteil des Projekts.
- Die fünf Kokomo-Skills werden als Multi-File-Skills mit ihren `references/` und Hilfsskripten an die Agent-Ziele ausgeliefert.
- Dafür `src/skills/render.rs` und `src/skills/targets.rs` erweitern: Skills aus Addon-/Kokomo-Verzeichnissen kopieren statt nur eine einzelne `SKILL.md` aus einem eingebetteten Template zu rendern.
- Im Modus `workflow.requirements: kokomo`:
  - `givn-ideation` wird nicht angeboten oder wird zu einem Router auf Kokomo;
  - die Kokomo-Skills übernehmen Ideation, Domänenexploration, Anforderungen und Feature-Storys;
  - Givn-Skills bleiben ab `propose` verfügbar.
- Ohne das Addon bleibt das bisherige Givn-Verhalten mit `givn-ideation` erhalten.

## 5. Record- und Ontologieformat

### 5.1 Grundformat

Eine Datei pro Wissensobjekt, Dateiname = stabile ID, OKF-kompatible Frontmatter-Felder plus Ontologie-Felder:

```markdown
---
id: RULE-011
type: Rule
title: Zweite Freigabe über Grenzwert
description: Antrag über dem Grenzwert benötigt eine zweite Freigabe.
owner: kokomo
status: reviewed
confidence: confirmed
sources: ["[[Q-001]]", "[[EV-014]]"]
context: "[[BC-001]]"
constrains:
  - "[[CMD-010]]"
  - "[[AGG-003]]"
verified_by:
  - "[[SC-004.1-02]]"
---

Freitext und Beispiele. Keine zweite Kopie der Regellogik.
```

- `id` global eindeutig und unveränderlich; Dateiname `<ID>.md`.
- `type` ist OKF-Pflichtwert und bestimmt die Collection.
- `owner` ist `kokomo`, `givn` oder `shared`.
- OKF-Felder `status`, `sources`, `verified`, `generated`, `stale_after` werden unterstützt, soweit sinnvoll.
- Beziehungen sind typisierte Frontmatter-Felder mit `[[Ziel-ID]]`-Werten. Der Feldname benennt die Beziehung, das Zielrecord liefert den Zieltyp.
- `vaultdb` extrahiert `[[...]]` aus dem gesamten Dateiinhalt, einschließlich Frontmatter. Damit werden auch typisierte Frontmatter-Beziehungen zu Graphkanten. Dies wird in Phase 0 mit einem Contract-Test abgesichert.
- Listen von Wikilinks werden von vaultdb schematechnisch nur als `list` geprüft. Zieltyp- und Elementprüfung kommen in die kleine Ontologieprüfung.

### 5.2 Auflösung der Überlappungen

- **Persona:** Kokomo `PER-*` und Givn-Persona werden ein Record-Typ `Persona`. Kokomo legt Entwürfe aus Vision und Stakeholdern an; Givn bestätigt und ergänzt Assessment-Felder. Givn `givn/personas/` wird nur während der Migration als generierte Sicht bereitgestellt.
- **Actor:** bleibt ein eigener Typ für Rolle, System und externen Partner. Ein menschlicher Rollen-Actor kann per `represents` auf eine Persona verweisen. System- und externe Actors werden nie Personas.
- **Regeln:** eine `Rule`-Record. Use-Case-Verträge in `knowledge/usecases/UC-*.md` und Kokomo-Feature-Stories verlinken `[[RULE-*]]` und kopieren den Regeltext nicht als zweite Autorität.
- **Szenarien:** `Scenario` ist die Requirement-Identität in `knowledge/scenarios`. Ausführbares Gherkin lebt in `givn/specs`. `Realization` verbindet `SC`, Change, Capability und Feature-Datei.
- **Fragen und Entscheidungen:** je ein Record-Typ mit gemeinsamer ID-Registry; Kokomo und Givn verwenden dieselben Records.
- **Führung und Umsetzung:** Kokomo `Stage` und Givn `Change`/`UseCase` bleiben getrennte Typen und werden explizit verknüpft.
- **Feedback:** Givn erzeugt `Feedback`-Records mit Ziel-IDs, Evidenz und Vorschlag. Kokomo liest sie und entscheidet.

## 6. Kokomo-Integration unter `kokomo/`

- Kokomo v0.7.1 als Ausgangsstand direkt im Branch unter `kokomo/` ablegen. Der bisherige Referenzcheckout `reference/kokomo/` wird nicht parallel als zweite Kopie weitergeführt; entweder nach `kokomo/` übernommen oder aus dem Arbeitsbaum entfernt.
- **Lizenz und Experimentstatus:** Die Kokomo-Autorin hat die Anpassung freigegeben. Die Integration bleibt dennoch ein Spike/Experiment auf einem eigenen Branch und wird nicht nach `main` gemergt oder veröffentlicht, bis der Spike ausgewertet und freigegeben ist. Die Freigabe wird im Branch dokumentiert.
- Anzupassende Kokomo-Dateien:
  - `kokomo/skills/*/SKILL.md` und `kokomo/references/*`: Schreibpfade auf Projekt-`knowledge/` umstellen, Record-Konventionen und vaultdb-Befehle ergänzen;
  - `kokomo/project-template/CLAUDE.md`: durch Verweis auf `knowledge/CONVENTIONS.md` und die Agent-Regeln ersetzen;
  - `kokomo/scripts/svg_to_es.py`: Ausgabe bleibt Eingabe-Konverter; Ergebnisse werden in Records überführt;
  - Zustand und Entwürfe nach `kokomo/state/`, nicht in den Vault.
- Die fünf Skills decken Ideation und Requirements ab:
  - `process-modelling`: Event Storming, Prozesse, Commands, Events, Policies, Read Models, Regeln, Definitionen;
  - `ubiquitous-language`: Begriffe, Anti-Begriffe, Kontext, Sprachprüfung;
  - `context-mapping`: Subdomains, Bounded Contexts, Aggregate, Context Map, Interfaces;
  - `feature-map`: Ziele, Releases, Features, Stages;
  - `feature-story`: Feature-Story, Szenariokatalog, Regeln, Modellbezüge, Definition of Done.
- Gherkin-Grenze:
  - Kokomo liefert `Scenario`-Records mit stabiler ID, Titel, Einheit, Regeln, Typ und Annahme.
  - Givn erzeugt und pflegt `.feature` mit Capability-Routing, Steps, `@SC-*` und `@e2e`.
  - In integrierten Projekten wird kein zweites lebendes Gherkin in Kokomo gepflegt. Kokomo-allein-Projekte können weiterhin einen Gherkin-Export anbieten.

## 7. Givn-Integration ab Proposal

Givn behält `givn/`. Die Wissensbasis ersetzt die konkurrierenden Wissensdateien.

### 7.1 Instruktionen und Skills

- Neue Instruktion `assets/instructions/knowledge.md`, erreichbar über `givn instructions knowledge`.
- `givn-ideation` wird im Kokomo-Modus deaktiviert oder als Router auf Kokomo geführt.
- `givn-start` bleibt für Fragen und direkte Arbeit erhalten, sofern es nicht in den Kokomo-Requirements-Prozess eingreift.
- Ab `givn-propose`:
  - lädt freigegebene `Stage`, `Feature`, `Scenario`, `Rule`, `Term`, `Actor`, `Persona` aus `knowledge/`;
  - legt `Change`- und `Realization`-Records an;
  - erzeugt Proposal unter `givn/changes` mit ID-Verweisen;
  - legt den Use-Case-Vertrag als `knowledge/usecases/UC-*.md` an.
- `givn-spec`:
  - erzeugt `.feature` mit `@SC-*`-Tags;
  - schreibt `Realization`-Records `SC -> Change/Feature-Datei`;
  - kopiert keine Regeln oder Begriffe, sondern verlinkt sie.
- `givn-design`, `givn-design-review`, `givn-review`, `givn-tasks`, `givn-implement`:
  - lesen Domänenwissen aus `knowledge/`;
  - schreiben Design, Tasks, Arc42 und Referenzdokumentation in `givn/` und `docs/`;
  - schreiben keine kanonischen Domänen-Records.
- `givn-archive`:
  - erzeugt `Feedback`-Records für nachträglich erkannte Requirements- oder Domänenänderungen;
  - aktualisiert Realisierungsstatus;
  - ändert keine Kokomo-eigenen Records.

### 7.2 Generierte Sichten und Altbestände

- `docs/glossary.md` und `docs/domain-model.md` werden aus `knowledge/` migriert und danach nicht mehr manuell geführt. Falls eine Dokumentationsansicht nötig ist, wird sie als read-only generierte Datei unter `docs/` oder `knowledge/_views/` markiert.
- `givn/personas/` wird migriert nach `knowledge/personas/`. Bestehende Gates (`src/visual/review.rs`, `src/cli/lint/hygiene.rs`) werden auf Vault-Abfragen umgestellt; während der Migration kann eine generierte Sicht `givn/personas/` bestehen bleiben.
- `givn/specs` enthält nur noch die ausführbaren `.feature`-Dateien; `givn/changes` bleibt im Givn-Format. Beide referenzieren IDs aus `knowledge/`.
- Use-Case-Verträge werden aus bestehenden `givn/specs/<usecase>/usecase.md` nach `knowledge/usecases/UC-*.md` migriert; Givn-Instruktionen, Gates und Tests lesen den Vertrag dort.
- `docs/arc42` und `docs/reference` bleiben unverändert Givn-/Docs-Artefakte.

### 7.3 Checks, Lock und MCP

- `givn check` und Lint prüfen:
  - `vaultdb`-Schema;
  - aufgelöste `[[ID]]`-Links;
  - erlaubte Zieltypen;
  - Owner-Regeln;
  - doppelte IDs und doppelte Dateinamen;
  - generierte Sichten sind unverändert.
- `givn/config-lock.yaml` oder ein Addon-Lock enthält vaultdb-Version, Schema-Hash und den Kokomo-Referenzstand.
- Agenten nutzen primär `vaultdb` CLI. `vaultdb-mcp --vault knowledge` wird als optionale MCP-Anbindung dokumentiert und konfiguriert. Schreibende MCP-Tools nur nach ausdrücklicher Projektfreigabe aktivieren; Standard bleibt Lesen und Planen.
- `vaultdb schema validate` liefert bei Verstößen weiterhin Exit-Code 0. Die Prüfung darf sich nicht auf den Exit-Code allein verlassen; Givn wertet Verstöße aus oder nutzt `vaultdb-core` beziehungsweise einen kleinen Upstream-Patch.

## 8. Durchgängiger Workflow

```mermaid
sequenceDiagram
    participant RE as Kokomo / Requirements Engineer
    participant KB as knowledge/ (vaultdb)
    participant G as Givn ab Proposal

    RE->>KB: schreibt/aktualisiert Requirement-Records
    RE->>KB: prüft Schema und unaufgelöste Links
    G->>KB: liest freigegebene Stage, Feature, Szenarien, Regeln, Begriffe
    G->>G: Proposal in givn/changes/
    G->>KB: UseCase-Vertrag in knowledge/usecases/
    G->>G: .feature in givn/specs/
    G->>KB: Change- und Realization-Records
    G->>G: Design, Tasks, Implementierung, Review, Archive
    G->>KB: Feedback-Records für erkannte Domänenänderungen
    RE->>KB: liest offenes Feedback und entscheidet
    RE->>KB: aktualisiert Requirement-Record bei Bedarf
```

## 9. Umsetzungsphasen auf dem Branch

Branch-Regel: Die Integration ist ein Spike/Experiment und läuft ausschließlich auf einem eigenen Branch, nicht auf `main`. Der vorhandene Branch `ideate-kokomo-integration` kann weiterverwendet oder für die Umsetzung in einen neuen Spike-Branch wie `spike/kokomo-knowledge-integration` überführt werden. Kein Merge nach `main` und kein Release ohne ausdrückliche Spike-Auswertung und Freigabe. Vor jedem Push sind Freigabestand, Diff und Tests zu prüfen.

### Phase 0: Spike und Vertrag

- vaultdb 1.6.x in einer Fixture testen: Frontmatter-Wikilinks als Kanten, `unresolved`, `links`/`traverse` über Typgrenzen, `schema validate`-Exitverhalten, Listenfelder, Schreibpfade, MCP.
- Entscheidung fixiert: `vaultdb` bleibt extern über CLI/MCP. Givn und Kokomo verwenden dieselben Werkzeuge, damit Agenten die gemeinsame Wissensbasis durchsuchen und bearbeiten können.
- Kleine Integrationsprüfung festlegen (Schema-Exit, Zieltypen, Listen, Owner).

### Phase 1: Vault und Ontologie

- `knowledge/` mit `vaultdb-schema.yaml`, `CONVENTIONS.md` und Record-Templates anlegen.
- Collection-Ordner und Recordtypen aus Kokomo und Givn anlegen.
- Migrationsregeln und Tests für `vaultdb`-Abfragen schreiben.
- Verifikation: Schema- und Linkprüfung auf Fixture, keine doppelten IDs.

### Phase 2: Kokomo unter `kokomo/`

- Kokomo-Suite in `kokomo/` übernehmen und die fünf Skills auf den Vault umstellen.
- Projekt-Template, Zustandsverzeichnis und Gherkin-Grenze anpassen.
- Multi-File-Skill-Auslieferung in `src/skills/` vorbereiten.
- Verifikation: Kokomo-Beispielprojekt erzeugt gültige Records von Vision bis Feature-Story.

### Phase 3: Addon `knowledge`

- Addon-Registrierung, Manifest, Config, Lock und Tests.
- `givn instructions knowledge` und `givn-knowledge`-Skill.
- `givn-ideation` im Kokomo-Modus deaktivieren/routen.
- Onboarding: `givn addons enable knowledge` scaffoldet `knowledge/`.
- Verifikation: Projekt ohne Addon bleibt unverändert; Projekt mit Addon nutzt Kokomo-Skills und Vault.

### Phase 4: Givn ab Proposal

- `givn-propose`, `givn-spec`, `givn-design`, `givn-tasks`, `givn-implement`, `givn-review` und `givn-archive` auf Vault-Verweise umstellen.
- `UseCase`-, `Change`-, `Realization`- und `Feedback`-Records implementieren; bestehende `usecase.md` nach `knowledge/usecases/UC-*.md` migrieren und `givn/specs/` auf `.feature` reduzieren.
- Persona-, Glossar- und Domänenmodell-Gates auf `knowledge/` umstellen; generierte Sichten für die Übergangszeit.
- `docs/glossary.md` und `docs/domain-model.md` aus dem manuellen Pfad entfernen; `givn/personas/` migrieren.
- Verifikation: Givn-Change ab Proposal bis Archive mit einem Kokomo-Beispielprojekt.

### Phase 5: Migration, Härtung, Visualisierung

- Migrationsskript für bestehende Kokomo-Sammeldateien, Givn-Glossar, Domänenmodell und Personas, mit Dry-Run und Bericht.
- End-to-End-Test: Kokomo-Discovery → Givn-Change → Archive → Feedback → Kokomo-Antwort.
- Contract-Tests gegen die gepinnte vaultdb-Version; CI integriert.
- Das Zielbild als dauerhafte Grafik unter `docs/` oder `knowledge/_views/` ablegen, aus dem Plan generiert. Die Grafiken im Plan sind die Arbeitsgrundlage.
- Kokomo-Freigabe liegt vor; vor Merge oder Veröffentlichung wird der Spike ausgewertet und die Branch-Entscheidung dokumentiert.

## 10. Risiken und Rückfallebenen

- **vaultdb ist jung:** MIT erlaubt Fork/Vendoring; `vaultdb-core` bleibt Bibliotheksgrenze. Version pinnen und Contract-Tests pflegen.
- **Typisierte Relationen sind konventionell:** Feldname = Beziehung, Graph selbst ist ungetypt. Zieltyp- und Listenprüfung muss die kleine Ontologieprüfung leisten.
- **Kokomo-Freigabe und Experimentstatus:** Die Anpassung ist freigegeben, aber die Integration bleibt ein Spike auf einem Branch. Ohne ausdrückliche Freigabe nach der Auswertung kein Merge und keine Veröffentlichung. Die fehlende Lizenzdatei im Ausgangsrepository wird im Branch dokumentiert.
- **Schreibkonflikte:** vaultdb schützt nur eigene Mutationen. Menschen und Agenten müssen vor dem Commit validieren; Git/Fossil bleibt Audit-Trail.
- **Addon-Mechanik:** Givn-Addons materialisieren derzeit einfache Dateien, einen Managed Block oder genau einen Skill. Multi-File-Kokomo-Skills brauchen eine kleine Erweiterung in `src/skills/` oder eine Addon-Materialisierung für Skill-Verzeichnisse.
- **Brücke zwischen zwei Verzeichnissen:** `kokomo/` darf keine zweite Wissensablage erhalten. Jede Kokomo-Ausgabe muss in `knowledge/` landen; `kokomo/state/` ist ausschließlich flüchtiger Dialogzustand.

## 11. Entscheidungen

1. **Kokomo-Einbindung:** Die angepasste Kokomo-Suite wird direkt im Branch unter `kokomo/` committet. Abgelehnt: externer Fork/Submodul, weil der Spike selbstständig auf einem Branch laufen soll.
2. **vaultdb-Abhängigkeit:** `vaultdb` bleibt extern über CLI und MCP. Givn und Kokomo nutzen dieselbe Wissensbasis, weil die Agenten sie über diese Werkzeuge durchsuchen und bearbeiten. Abgelehnt: eingebettetes `vaultdb-core` und vendorter Stand wegen doppelter Integrationspfade und Wartungsaufwand.
3. **Use-Case-Verträge:** Sie liegen kanonisch unter `knowledge/usecases/UC-*.md`; `givn/specs/` enthält die `.feature`-Dateien. Abgelehnt: Verbleib unter `givn/specs/`, weil Kokomo die Verträge sonst nicht über vaultdb abfragen kann; abgelehnt: dünne Index-Records, weil sie Sync-Aufwand schaffen.
4. **Kokomo-Lizenz und Branch:** Die Anpassung ist durch die Autorin freigegeben. Die Integration ist ein Spike/Experiment auf einem eigenen Branch und wird nicht gemergt oder veröffentlicht, bis der Spike ausgewertet und freigegeben ist. Abgelehnt: dauerhaft interner Branch ohne Auswertung; abgelehnt: Verzicht auf Kokomo-Texte im Repository.

Alle vier Punkte sind entschieden. Die Umsetzung startet mit Phase 0 auf dem Spike-Branch.
