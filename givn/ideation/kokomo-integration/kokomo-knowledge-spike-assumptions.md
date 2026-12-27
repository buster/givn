# Kokomo/Givn Knowledge Spike: umgesetzter Stand und Annahmen

Stand: Spike auf Branch `ideate-kokomo-integration`. Kein Merge nach `main`,
kein Release. Die Kokomo-Anpassung ist durch die Autorin freigegeben; die
Integration bleibt ein Experiment.

## Leeres Testprojekt starten

In einem leeren Verzeichnis:

```sh
git init -b main
givn init --agents claude --user-interfaces cli
givn addons enable knowledge
givn instructions knowledge
givn addons list
givn knowledge check
```

Danach sind `kokomo/` mit den fünf Kokomo-Skills, `knowledge/` mit Schema,
Konventionen, Collection-Ordnern und Templates, `givn-knowledge` sowie die
Givn-Skills ab `proposal` vorhanden. `givn-ideation` wird in diesem Modus
nicht angeboten; `givn instructions start` und `givn instructions` routen auf
die Kokomo-Discovery-Skills. `givn instructions ideation` wird mit einem
Hinweis abgelehnt.

## Was jetzt testbar ist

```sh
# Vaultdb-Schema, Links, IDs und Ownership prüfen
cargo run -- knowledge check

# Abfragen und Graph
vaultdb --vault knowledge --recursive query . --where 'type = Rule' --format json
vaultdb --vault knowledge links RULE-001 --folder . --recursive --direction both
vaultdb --vault knowledge traverse BC-001 --folder . --recursive --depth 2
vaultdb --vault knowledge unresolved . --recursive

# Addon-Status und Anweisung
cargo run -- addons list
cargo run -- instructions knowledge

# Unit-Tests
cargo test --lib
```

Kokomo-Skills liegen unter `kokomo/skills/` und werden bei aktiviertem
`knowledge`-Addon nach `.opencode/skills/`, `.agents/skills/`,
`.claude/skills/`, `.omp/skills/` und `.maki/skills/` kopiert. Die
Givn-Skill-Liste enthält dann `givn-knowledge`; `givn-ideation` wird im
Kokomo-Modus nicht angeboten. Bei `givn addons disable knowledge` werden die
Kokomo-Kopien anhand der Markerdatei `.givn-kokomo` entfernt und
`givn-ideation` wiederhergestellt.

## Umgesetzte Teile

- `kokomo/` enthält die Kokomo-Suite aus dem bisherigen Referenzcheckout
  (`reference/kokomo/` wurde dorthin verschoben). Die Suite ist zusätzlich in
  die Givn-Binärassets eingebettet: `givn addons enable knowledge` scaffoldet
  in einem leeren Projekt `kokomo/` und `knowledge/` und kopiert danach die
  Kokomo-Skills in alle Agent-Ziele.
- `knowledge/` ist ein vaultdb-Vault mit `vaultdb-schema.yaml`,
  `CONVENTIONS.md`, 26 Collection-Ordnern und 29 Demo-Records für eine
  Terminbuchungs-Domäne.
- Givn-Addon `knowledge`:
  - opt-in (`default_enabled: false`);
  - scaffoldet `knowledge/`-Dateien und Collection-Ordner;
  - liefert `givn instructions knowledge` und den Skill `givn-knowledge`;
  - kopiert die Kokomo-Skills aus `kokomo/skills/` in die Agent-Ziele;
  - ist in diesem Projekt in `givn/config.yaml` aktiviert, damit der Spike
    direkt testbar ist.
- `givn knowledge check` prüft Frontmatter, Pflichtfelder, IDs, Dateinamen,
  Collection-Zuordnung, Ownership, Wikilink-Ziele sowie optional die
  vaultdb-Schema- und Unresolved-Prüfung.
- Bedingte Instruktionsblöcke in `proposal`, `specs` und `domain-modeling`
  verweisen im Knowledge-Modus auf `knowledge/`.
- `givn/specs/initialize-project` erwartet jetzt zwei Opt-in-Addons (`ise` und
  `knowledge`).

## Annahmen, die zu reviewen sind

1. **Branch:** Der vorhandene Branch `ideate-kokomo-integration` wird als
   Spike-Branch weiterverwendet. Es wurde kein neuer Branch angelegt und nichts
   committet. Falls ein eigener `spike/...`-Branch gewünscht ist, kann der
   Stand dorthin übernommen werden.
2. **Kokomo-Quelle:** Die Suite wurde aus `reference/kokomo/` nach `kokomo/`
   verschoben und dort angepasst. Der alte Referenzpfad existiert nicht mehr.
   Kokomo bleibt inhaltlich ein externes Projekt; die Lizenzfreigabe ist im
   Branch dokumentiert, aber nicht als Datei im Repository nachgewiesen.
3. **Kokomo-Anpassungstiefe:** Die fünf Kokomo-Skills haben einen verbindlichen
   Integrationsteil für `knowledge/`, vaultdb, Record-Ablage und Zustand unter
   `kokomo/state/`. Die vollständige Umstellung aller Kokomo-Templates und
   Beispieltexte von Sammeldateien auf einzelne Records ist noch nicht
   abgeschlossen. Die Zuordnung der Altartefakte steht in
   `kokomo/INTEGRATION.md`; die fachlichen Spezifikationen der Skills wurden
   nicht neu geschrieben. Das ist für den Spike beabsichtigt.
4. **Gherkin-Grenze:** Die Regel "Kokomo besitzt `SC-*`, Givn besitzt
   `.feature`" ist dokumentiert und im Demo-Vault mit `SC-001.1-01` und
   `REAL-001` gezeigt. Eine automatische Umstellung von Kokomos eingebettetem
   Gherkin-Export gibt es noch nicht.
5. **Demo-Daten:** Die Records unter `knowledge/` sind Fixtures für die
   Terminbuchungs-Domäne, keine produktiven Projektdaten. Sie dienen dazu,
   Schema, Queries, Graphkanten, Ownership und die Schnittstelle zu testen.
6. **Use-Case-Verträge (durch Review-Entscheidung abgelöst):** Kanonisch ist
   jetzt der Givn-Vertrag unter `givn/specs/<usecase-id>/usecase.md`;
   `knowledge/usecases/UC-*.md` ist der Givn-eigene Indexrecord mit Relationen.
   Die ursprüngliche Spike-Annahme, der Vault sei kanonisch, ist verworfen.
   Das Demo-Record `UC-001` ist auf den Indexvertrag umgestellt.
7. **Glossar und Domänenmodell:** Die bestehenden Givn-Dokumente
   `docs/glossary.md` und `docs/domain-model.md` sowie `givn/personas/` wurden
   nicht automatisch enteignet oder gelöscht. Die Knowledge-Base-Records sind
   die neue Autorität; die Migration der Givn-Bestandsdokumente ist ein
   Folgeschritt. Für dieses Givn-Repository bleiben die bestehenden Docs
   unangetastet, um die Givn-Suite nicht zu beschädigen.
8. **vaultdb:** Verwendet wird vaultdb 1.6.1 als externes CLI. Im Sandbox
   wurde es mit `cargo install vaultdb --locked` installiert. Es wird kein
   `vaultdb-core` in Givn eingebettet und kein MCP-Server gestartet.
   `vaultdb-mcp` ist nur konfiguriert/dokumentiert, nicht als Pflichtprozess
   eingerichtet.
9. **vaultdb-Verhalten:** `vaultdb --version` existiert in 1.6.1 nicht; der
   Check testet `--help`. `vaultdb schema validate` liefert bei Verstößen
   weiterhin Exit-Code 0; `givn knowledge check` prüft deshalb zusätzlich die
   Ausgabe. Graphabfragen über Collections brauchen `--recursive` und
   `--folder .`. Frontmatter-Wikilinks werden von vaultdb als Kanten erkannt;
   dies wurde mit `RULE-001` geprüft.
10. **Addon-Mechanik:** `kokomo/` wird beim ersten Enable des `knowledge`-Addons
    aus eingebetteten Givn-Assets scaffoldet; vorhandene Projektdateien werden
    nie überschrieben. Kokomo-Skills werden als vollständige Verzeichnisse aus
    `kokomo/skills/` in die Agent-Ziele kopiert und beim Deaktivieren anhand
    der Markerdatei `.givn-kokomo` entfernt. Projekt-eigene Skill-Verzeichnisse
    mit gleichem Namen werden nicht gelöscht, sondern erhalten und gemeldet.
11. **Initialisierung:** Das Addon ist opt-in. Ein frisches `givn init` ohne
    explizite Aktivierung enthält kein `knowledge`; sein Verhalten bleibt wie
    bisher. Dieses Givn-Projekt hat `knowledge: true` in `givn/config.yaml`,
    damit der Spike lokal testbar ist.
12. **Scope-Grenze:** Nicht umgesetzt sind automatische Migration von Kokomo-
    Sammeldateien oder Givn-Dokumenten, automatische Feedback-Erzeugung im
    Archive-Schritt, automatische Realization-Erzeugung aus `.feature`
    (entfällt nach Review-Entscheidung), vollständige Umstellung aller
    Givn-Instruktionen (für die Knowledge-Bezüge umgesetzt) und eine dauerhafte
    Grafikdatei unter `docs/`. Konfigurationsschlüssel (`knowledge.vault`,
    `knowledge.engine`, `workflow.requirements`), Lock-Metadaten für
    vaultdb-Version/Schema-Hash und ein verwalteter AGENTS.md-Block sind noch
    nicht implementiert; die feste Vault-Ablage `knowledge/` und die
    Addon-Aktivierung steuern den Spike-Modus. Der Kokomo-Befehl
    `scripts/new-project.ps1` und `project-template/knowledge/open-questions.md`
    sind Legacy für den eigenständigen Kokomo-Betrieb und nicht der
    Einstiegspfad für integrierte Givn-Projekte. Diese Punkte bleiben die
    nächsten Schritte nach der Spike-Bewertung.
13. **Givn-Checks:** `givn knowledge check` ist ein Contract-Validator, kein
    Query-Engine-Ersatz. Query, Graph und Edit bleiben vollständig bei
    vaultdb. Der Check verwendet für die Schema- und Linkprüfung die externe
    vaultdb-CLI; ohne sie schlägt der Check mit einem Hinweis auf
    `cargo install vaultdb` fehl.
14. **Tests:** Die lib-Unit-Tests (715) und die `initialize-project`-Akzeptanztests
    (144 Szenarien) wurden ausgeführt und bestanden. Wegen der Spike-Änderungen
    an der Addon-Anzahl wurden die bestehenden Erwartungen an die zwei
    Opt-in-Addons angepasst.

15. **Dateinamen und Slugs:** Records werden als `<ID>-<slug>.md` benannt; die
    ID bleibt unveränderlich im Frontmatter `id`. Legacy `<ID>.md` bleibt
    gültig. Der Slug darf sich ändern; `vaultdb rename` aktualisiert alle
    `[[...]]`-Wikilinks und lässt die Frontmatter-ID unangetastet. Ein eigener
    Givn-Rename-Befehl existiert in der Explorationsphase bewusst nicht.
    vaultdb löst Wikilinks über den Dateinamen-Stamm auf, deshalb zeigen Links
    bei geslugten Dateien auf `[[ID-slug]]`, nicht auf die nackte ID. Das Testprojekt
    `/home/buster/projects/kokomotest` war in dieser Umgebung nicht vorhanden;
    die Regel ist im Givn-Repository und in den Addon-Assets umgesetzt.

## Entscheidungen nach dem Review

- **Modell A:** Der kanonische Use-Case-Vertrag liegt unter
  `givn/specs/<usecase-id>/usecase.md` und im Change-Delta. Der Vault hält
  `knowledge/usecases/UC-*.md` als Givn-eigenen Indexrecord mit Relationen,
  ohne Prosa-Kopie und ohne Pfade. Modell B (Use Cases nur unter `givn/`) wurde
  verworfen, weil vaultdb nur den Vault indexiert und die gemeinsame
  Query-Oberfläche erhalten bleiben soll.
- **Link-Richtung:** Givn-Records verweisen auf Kokomo-IDs; Kokomo-Records
  verweisen nie auf Givn-Records. Shared Questions und Decisions dürfen auf
  Kokomo-Records verweisen.
- **Keine beweglichen Pfade:** `realizations/`, `SC.realized_by`,
  `REAL.feature_file` und `CHG.path` entfallen. Ein Change-Indexrecord trägt
  die stabile `change_id`; Dateipfade leitet Givn ab.
- **Szenario-Kopplung:** `@SC-*`-Tags in den Givn-`.feature`-Dateien verbinden
  Szenario-Katalog und ausführbare Spezifikation. Es gibt keine separate
  Realization-Collection.
- **Abgelehnt:** Eine zweite Pflege der Use-Case-Erzählung im Vault oder
  Dateipfade im Vault. Beides erzeugt Drift mit den Givn-Gates.

## Entscheidungen zur Modellschärfung (2026-12-27)

Die Vorschläge aus der Kokomotest-Prüfung wurden Punkt für Punkt entschieden.
Das Paket wird direkt auf diesem Spike-Branch umgesetzt (kein formaler
Givn-Change).

- **Unbesetzte Record-Typen:** `Decision` (`DEC-*`), `Evidence` (`EVID-*`),
  `Feedback` (`FB-*`) und `Aggregate` (`AGG-*`) bleiben im Schema und bekommen
  feste Schreiber-Skills, Templates und Validator-Regeln. `Vision` und
  `Persona` werden als Schritt-1-Records mit Templates geführt.
- **Redundante Relationen:** `Policy.result` verweist nur auf `Command`,
  `Process.trigger` nur auf Start-`Event`s. `Command.context`/`Event.context`
  und `Story.rules`/`Story.processes` bleiben und werden per
  `givn knowledge check` gegen `Process.context` bzw. `AC.verifies`/`AC.uses`
  geprüft. `Story`- und `Vision`-Bodies wiederholen keine Frontmatter-Links und
  kopieren keine `Rule`-Texte.
- **Struktur-Wrapper:** `ContextInterface`, `Subdomain` und `Epic` bleiben
  eigene Records. `ContextRelationship.pattern` wird zum Enum,
  `BoundedContext.kind: internal` erfordert `subdomain`,
  `BoundedContext.kind: external` verbietet es, und `Epic`-Titel sind fachliche
  Nutzenklammern, keine Kopien von `Process`-/`Command`-/`Event`-Titeln.
- **Grenze Kokomo -> Givn:** Gherkin-Szenarien tragen nur noch `@AC-*`;
  `AC.verifies`/`AC.uses` sind die alleinige Quelle der Modellrelationen. Das
  neue Kommando `givn knowledge sync` erzeugt `knowledge/usecases/UC-*.md`
  deterministisch aus `usecase.md`, den `@AC-*`-Tags und `AC.story`.
  `givn knowledge check` prüft den Index auf Aktualität und validiert die
  `## Interactions`-Tabelle samt E2E-Szenariotiteln.
- **`Change` und `Milestone`:** `Change` hat kein `milestone`-Feld; die
  Zuordnung läuft über `implements -> Story.milestone`. `Change`-Bodies
  tragen keine Prosa. `change_id` ist im Schema ein Pflichtfeld.
- **Defekt-Fixes:** `Question.affects` und `Evidence.supports` erlauben alle
  fachlichen Record-Typen, `description` steht in allen `required`-Listen des
  Schemas, `Persona.represents` entfällt, `Goal.metric` ergänzt das optionale
  Erfolgsmaß, `Term.value_range` (Format/Wertebereich) und `Term.states`
  (Lebenszyklus) werden semantisch getrennt und der Validator meldet
  wiederholte Zustände in `value_range`. Ein `Decision.resolves` setzt die
  verknüpfte `Question` auf `answered`.

## Offene Folgeschritte

1. Bestehende Givn-Bestandsdokumente nach `knowledge/` migrieren;
   `givn/specs/*/usecase.md` bleibt kanonisch, der Vault hält nur den
   Givn-Indexrecord `knowledge/usecases/UC-*.md`.
2. Kokomo-Referenztexte vollständig auf Record-Erzeugung umschreiben.
3. `givn-propose`, `givn-spec`, `givn-archive` und die übrigen
   Proposal-nahen Skripte um echte `Change`-, `UseCase`-Index- und
   `Feedback`-Schreibpfade ergänzen; `Realization` entfällt.
4. Optional `vaultdb-mcp` als Projektkonfiguration dokumentieren und
   schreibende MCP-Rechte nur nach Freigabe aktivieren.
5. Grafik aus dem Plan als dauerhaftes Artefakt ablegen.
