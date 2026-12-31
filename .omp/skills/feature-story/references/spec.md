# Spezifikation: Feature Story mit BDD-Specs (Spezifikationsabschnitt)

## Zweck und Einordnung

Der Workflow besteht aus der **Discovery-Phase** (Schritte 1 bis 7, bis zur freigegebenen Feature Map und Roadmap) und dem **Spezifikationsabschnitt** (dieser Skill, früher "Schritt 8"). Beide sind getrennte Abschnitte mit eigenem Skill, eigener Session und einer festen Schnittstelle. Die Nummer 8 bleibt als Bezeichnung in der Übersichtsspezifikation erhalten, der Skill hängt aber nicht von `feature-map` ab außer über die Schnittstelle unten.

Ziel: je Story (`ST-*`) eine **selbsttragende Feature Story mit BDD-Specs**, die ein KI-Agent im SWE ohne Rückfragen umsetzen kann. Statt kleinteiliger User Stories entsteht eine Story als Einheit, weil KI-Agenten ganze Stories in einem Arbeitsgang umsetzen können.

**Nicht Teil des Skills:** Fragen von Architekt und Entwicklern im SWE-Prozess, Rückkopplung aus dem SWE, technische Architektur, Aufwände, Sprints. Die Knowledge DB ist so strukturiert, dass man das später anschließen kann (stabile IDs, `AcceptanceCriterion`-IDs `AC-*`).

## Schnittstelle zur Discovery-Phase (Eingang)

Eingang ist die freigegebene Feature Map. Konkret:

- `Epic`-, `Story`-, `Milestone`- und `Goal`-Records (`knowledge/epics/EP-*.md`, `knowledge/stories/ST-*.md`, `knowledge/milestones/MS-*.md`, `knowledge/goals/GOAL-*.md`)
- `Story`-Records mit `epic: "[[EP-*]]"`, `milestone: "[[MS-*]]"`, `order`, `depends_on`, Umfang, bewusst Ausgelassenem, Größe, Risiko und Status
- die Modell-Records der Schritte 3 bis 5 (`knowledge/processes/`, `commands/`, `policies/`, `events/`, `rules/`, `read-models/`, `actors/`, `interfaces/`, `context-relationships/`, `bounded-contexts/`, `subdomains/`) und die `Term`-Records (`knowledge/terms/TERM-*.md`)

**Die Story bleibt die Einheit.** Der Skill ergänzt denselben `Story`-Record (`knowledge/stories/ST-*.md`) um den Detailinhalt und schreibt `AcceptanceCriterion`-Records (`knowledge/acceptance-criteria/AC-*.md`); das `Epic`-Record bleibt unverändert, die Zugehörigkeit liegt als `STORY.epic` am Story-Record. Was er über Umfang oder Schnitt lernt, geht als Befund an `feature-map`.

## Entscheidungen

**Entscheidung (RE, 2026-11-27): Die Story ist die Einheit der Feature Story.** Die Größenregel gilt für die Story (`ST-*`, früher Ausbaustufe).

**Entscheidung (RE, 2026-11-27): BDD-Format Gherkin.**

**Entscheidung (RE, 2026-11-29, an das neue Knowledge-Modell angepasst): Ablage als Records mit Gherkin in Givn.** Ein `Story`-Record je Story (`knowledge/stories/ST-*.md`), ein `AcceptanceCriterion`-Record je Akzeptanzkriterium (`knowledge/acceptance-criteria/AC-*.md`, flache IDs) und die ausführbaren Gherkin-Szenarien in Givn (`.feature` unter `givn/specs/`, getaggt mit `@AC-*`). Begründung: Der Story-Body trägt nur story-eigene Inhalte (Ziel und Wert, UX-Hinweise, Out of Scope und Annahmen, DoD) und enthält keine Wikilinks und keine kopierten Fremdtexte; Modell, AcceptanceCriteria und Schnittstellen liegen in ihren verknüpften Records. Givn-Gherkin-Szenarien dürfen denselben `@AC-*`-Tag teilen, und es gibt keine zweite Gherkin-Kopie im Vault.

**Entscheidung (Vorschlag der KI, vom RE zu bestätigen): `AcceptanceCriterion`-IDs `AC-*` flach**, z. B. `AC-001`, `AC-002`. Die ID ist stabil und wird nie wiederverwendet; eine Kopplung an die Story-ID entfällt. Ein `AcceptanceCriterion` kann 1:n zu Gherkin-Szenarien stehen: mehrere Gherkin-Szenarien dürfen denselben `@AC-*`-Tag tragen; AC-Titel müssen nicht mit Gherkin-Szenarientiteln übereinstimmen. Gherkin trägt nur `@AC-*`; `AC.verifies` und `AC.uses` sind die alleinige Quelle der Modellrelationen.

**Entscheidung (Vorschlag der KI, vom RE zu bestätigen): Je Session eine Story** (Feedback Nr. 15, Nr. 6). Die Wiederaufnahme liest `givn knowledge status`, `draft`-Records und offene `Feedback`-Einträge; es gibt keine Übergabenotiz in einer Zustandsdatei. Nach jeder freigegebenen Story empfiehlt der Skill einen Commit und eine neue Session mit fertigem Einstiegssatz. **Geändert in v0.7.0:** Mit der Stapelfreigabe ist der Dialog je Story kürzer. Ist die Session nach dem Gate noch leicht, darf der Skill bis zu drei Stories in einer Session anbieten. Die Grenze wird nach dem ersten Lauf mit v0.7.0 überprüft.

**Entscheidung (RE, 2026-12-06): Stapelfreigabe statt Einzelbestätigung** (Feedback Nr. 16). Im ersten Lauf (`MS-001` im Beispielprojekt) hat der RE fast alle Empfehlungen einzeln mit "ja" bestätigt, und der Kunde hat alle Annahmen so beantwortet, wie sie getroffen waren. Das einzelne Bestätigen war der größte Zeitaufwand im ganzen Workflow. Darum gilt:

- Empfehlungen werden **gebündelt** vorgelegt: Entscheidungsvorlage (Lücken und Detail), Akzeptanzkriterien-Katalog (eine Zeile je `AC`, Gherkin erst danach), Gate-Übersicht (Befunde). Freigabe pauschal (`ok`) oder mit Ausnahmen (`ok außer E4, E5`). Ausnahmen werden danach einzeln geklärt.
- **Weichen** (Entscheidungen, die andere verändern) werden weiterhin einzeln und vor dem Stapel gefragt.
- **⚑** kennzeichnet Annahmen ohne Grundlage in den Artefakten, damit der RE seine Aufmerksamkeit dort bündelt.
- Die Runden 1 (Eingang und Umfang) und 2 (Detaillieren) aus v0.6.0 sind zur Runde **Entscheidungsvorlage** zusammengelegt. Es bleiben 3 Runden und etwa drei Freigaben je Story.
- Die Sorgfalt sinkt nicht: Der Katalog zeigt alle `AcceptanceCriterion`-Einträge, die Abdeckung bleibt Gate-Kriterium, jedes `AC` ist auf Wunsch mit seinen Gherkin-Szenarien abrufbar.
- Die Regel "eine Frage pro Nachricht" aus den Vorgänger-Skills wird für diesen Skill zu "eine Freigabe pro Nachricht". Die übrigen Skills bleiben vorerst bei Einzelfragen, weil dort die Fragen öfter wirklich offen sind. Eine Übertragung wird nach Erfahrung mit diesem Skill entschieden.

## Aufbau der Story

Die Abschnitte der Story und ihre Quellen:

| Abschnitt | Inhalt | Quelle |
|---|---|---|
| Ziel und Wert | Nutzer, Nutzen, Ziel (`GOAL`), Rückbezug auf Vision | Epic-/Story-Record, `Goal`-Record |
| UX-Hinweise | Verhalten und Inhalte, keine Layouts | Epic-/Story-Record, RE |
| Out of Scope und Annahmen | bewusst Ausgelassenes der Story, Annahmen mit `Q` | Story-Record, Dialog |
| Definition of Done | prüfbare Punkte für den Agenten | Vorlage plus Story |

Der Story-Body enthält nur diese story-eigenen Inhalte: keine Wikilinks und keine kopierten Fremdtexte. Bounded Context, Sprache, Domänenmodell-Ausschnitt, AcceptanceCriteria und Schnittstellen liegen in ihren Records (`BC`, `SD`, `TERM`, `CMD`, `EV`, `POL`, `RM`, `RULE`, `AC`, `IF`, `CM`) und werden über die IDs im Story-Frontmatter und in den `AcceptanceCriterion`-Records gelesen. Die AcceptanceCriteria (`AC-*`) sind eigene Records; der Story-Body verlinkt sie nicht und dupliziert weder Akzeptanzintentionen noch eine Abdeckungstabelle. Die ausführbaren Gherkin-Szenarien liegen in Givn `.feature`-Dateien, tragen nur `@AC-*`-Tags und dürfen denselben AC-Tag teilen; Relationen stehen in `AC.verifies`/`AC.uses`.

Die Abdeckung wird im Gate aus den `AcceptanceCriterion`-Records und den Gherkin-`@AC-*`-Tags geprüft und nicht als Tabelle im Story-Body dupliziert. Bei Abweichung gelten die `AC`-Records und Gherkin-Tags.

## Dialog und Runden

3 Runden je Story (siehe `SKILL.md`): Entscheidungsvorlage, Akzeptanzkriterien-Katalog, Gate und Freigabe. Jede Runde endet mit einer Stapelfreigabe (`ok` / `ok außer …`). Aus den Vorgänger-Skills bleiben: Default-Vorschlag mit Begründung, höchstens 2 Rückfragen je Thema (hier: je Ausnahme), Frageschlange intern, Fortschrittszeile. Bei jedem Start prüft der Skill offene `Feedback`-Einträge (`FB-*`, `status: open`) zu `Story`- und `AcceptanceCriterion`-Records, klärt sie mit dem RE und setzt sie nach Freigabe auf `resolved` oder `rejected` mit `resolution`.

- **Weichen** einzeln mit Ausgangslage, Folge und höchstens drei Optionen (Feedback Nr. 13), vor dem Stapel.
- **Positionen** im Stapel einzeilig mit Nummer, Thema, Vorschlag, Grund und ⚑ bei Annahmen. Ausnahmen werden wie Weichen einzeln geklärt.
- **AcceptanceCriteria** zuerst als Katalog, Gherkin erst nach Freigabe des Katalogs (in Runde 3) oder auf Wunsch einzeln; `AC.verifies`/`AC.uses` stehen in den AC-Records und werden nicht aus Gherkin-Tags abgeleitet.
- Rückfallebene `einzeln`: Der RE kann für einen Stapel zur Einzelbestätigung zurückkehren.

## Gate, Rückkopplung, Zustand

**Gate:** siehe `SKILL.md`, Abschnitt "Abschluss einer Story".

**Rückkopplung:**

- Umfang oder Schnitt der Story passt nicht: Befund für `feature-map`. Die Story bleibt `draft`, bis der RE entschieden hat.
- Neue Fachbegriffe: über die Sprachprüfung als `Term`-Record anlegen.
- Grenzprobleme zwischen Kontexten: Befund für `context-mapping`.
- Bei Neuplanung durch `feature-map` nennt dieser Skill (bzw. `feature-map`) die betroffenen Stories. Ihr Status geht nach Freigabe der Neuplanung auf `draft`. Im Änderungsmodus setzt `feature-story` die betroffene `Story` und die betroffenen `AcceptanceCriterion`-Records nach Bestätigung des Änderungsumfangs auf `status: draft`.

**Dialogzustand:** Laufender Dialog (aktuelle Frage, Stapel, Frageschlange, unbestätigte Entwürfe, Prüfprotokoll) bleibt im Sitzungskontext. Geschrieben wird erst nach Freigabe in `knowledge/`; dauerhafte Entscheidungen stehen als `Decision`-Records (`DEC-*`, `affects`), offene Fragen als `Question` (`Q-*`), offene Änderungsvorschläge als `Feedback` (`FB-*`, `status: open`; nach Klärung `resolved` oder `rejected` mit `resolution`). Die Wiederaufnahme liest `givn knowledge status`, `draft`-Records und offene `Feedback`-Einträge.

## Noch offen (beim Test klären)

1. Trägt die Systematik der Ableitung von AcceptanceCriteria und Gherkin-Szenarien (Core, Supporting, Generic) oder entstehen zu viele oder zu wenige `AC`/Szenarien je Story?
2. Ist die Story für den KI-Agenten im SWE wirklich selbsttragend? (Prüfen mit einem echten Umsetzungsversuch, später.)
3. Umfang der UX-Inhalte in der Story.
4. Reicht `givn knowledge status` zusammen mit `draft`-Records und offenen `Feedback`-Einträgen für den Sessionwechsel? Wachsen Story-Records so, dass das Wiederlesen teuer wird?
5. Braucht es einen maschinellen Export nach `.feature`-Dateien?
6. AcceptanceCriteria/Gherkin-Szenarien der Übergangslösungen: genügt ein eigenes `AC`/Szenario oder braucht es einen Ablöse-Hinweis in der späteren Story?
7. Stapelfreigabe (v0.7.0): Übersieht der RE im Stapel etwas, das er früher einzeln bemerkt hätte? Hilft ⚑ bei der Auswahl? Sind 15 Positionen je Nachricht und 25 Katalogzeilen gut lesbar? Wie viele Stories passen in eine Session?
