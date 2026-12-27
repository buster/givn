# Heuristiken (Schritt 4)

Nutze diese Heuristiken, um aus der Begriffsernte Themen für die **Frageschlange** zu bilden. Sortierung nach Wirkung: Homonyme (BC-Grenzen) zuerst, dann Synonyme in zentralen Begriffen, dann Definitionen, zuletzt Varianten und Code-Namen. Im Dialog wird immer nur **eine** Frage gestellt.

## Begriffsernte

**Quellen**, in dieser Reihenfolge:

1. `terms/TERM-*.md` (bereits definierte Begriffe, Datenfelder und Wertebereiche)
2. `events/EV-*.md`, `processes/PROC-*.md`, `commands/CMD-*.md`, `policies/POL-*.md` (Substantive in Events und Commands)
3. `actors/ACT-*.md`, `read-models/RM-*.md`, `rules/RULE-*.md`
4. `bounded-contexts/BC-*.md`, `interfaces/IF-*.md`
5. `vision/` (Kundensprache, wichtig für den Vorzugsbegriff)
6. `questions/Q-*.md` (Antworten des Kunden)

**Kandidat ist**, was fachliche Bedeutung trägt: Dinge (Antrag, Vertrag), Rollen (Sachbearbeiter), Zustände (genehmigt, aktiv), Zeit- und Mengenbegriffe mit Regelbezug (Frist, Pflegegrad), fachliche Vorgänge (Begutachtung).

**Kein Kandidat:** Strukturbegriffe (Event, Command, Policy, Read Model, Aggregate, Bounded Context, Epic, Story, AcceptanceCriterion, Milestone), allgemeine Wörter ohne fachliche Prägung (Liste, Nummer, Datum), technische Begriffe (Datenbank, API, Server).

Je Kandidat festhalten: Begriff, Varianten, Fundstellen (IDs), Kontext(e) der Fundstellen, vorhandene `Term`-/Datenfeld-Angaben.

## Runde 1: Ernte und Zuschnitt

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Aufnahme unklar | Wort zwischen Fach- und Allgemeinsprache | "Gehört *Termin* in einen `Term`-Record? Er steuert in RULE-004 die Frist. Vorschlag: ja." |
| Varianten | Gleicher Wortstamm, verschiedene Schreibweise | Sammelvorschlag: "*Pflege-Antrag*, *Pflegeantrag*, *Antrag auf Pflege* → *Pflegeantrag*. Passt das?" |
| Zusammengesetzte Begriffe | Kompositum mit eigenem Grundbegriff | "Brauchen *Erstantrag* und *Folgeantrag* eigene Einträge, oder genügt *Antrag* mit Art?" |

## Runde 2: Konflikte

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Synonym | Verschiedene Wörter, gleiche Fundstellen oder gleiche Rolle im Prozess | "*Auftrag* (EV-003) und *Bestellung* (EV-007) meinen dasselbe? Vorschlag: *Auftrag*, so steht es in der Vision." |
| Homonym | Gleiches Wort in verschiedenen Kontexten, verschiedene Daten oder Regeln | "*Kunde* im Vertrieb hat Ansprechpartner, in der Buchhaltung Bankverbindung. Zwei Begriffe? Vorschlag: trennen, *Kunde (Vertrieb)* und *Debitor*." |
| Unscharfer Begriff | Allerweltswort an fachlicher Stelle ("Vorgang", "Fall", "Daten", "Status", "bearbeiten", "prüfen", "verwalten") | "*Vorgang bearbeiten* (CMD-012): Was genau passiert? Vorschlag: *Antrag begutachten*." |
| Kunden- vs. Projektsprache | Board oder RE benutzt anderes Wort als die Vision | "Die Vision sagt *Versicherter*, das Board *Kunde*. Vorzugsbegriff ist der Begriff der Fachseite: *Versicherter*?" |
| Zustandsbegriff | Mehrere Zustandswörter für denselben Lebenszyklus | "*offen*, *neu*, *eingegangen* bei Anträgen: drei Zustände oder einer?" |
| Rolle vs. Person | Rolle und Organisationseinheit vermischt | "Ist *Pflegekasse* eine Rolle im Prozess oder die Organisation? Vorschlag: Organisation, Rolle ist *Sachbearbeiter*." |
| Englisch-deutsch gemischt | Fachbegriff mal englisch, mal deutsch | "*Case* und *Fall*: Fachbegriff ist *Fall*, englisch nur als Code-Name?" |

Folge eines Homonyms: Prüfe gegen die `BoundedContext`-Records (`knowledge/bounded-contexts/BC-*.md`). Liegen die Bedeutungen im selben BC-Kandidaten, ist das ein Hinweis, dass der BC zu groß ist. Nenne das als eigene Frage.

## Runde 3: Definitionen

### Qualitätsregeln für eine Definition

1. **Ein Satz**, höchstens zwei. Oberbegriff plus Unterscheidungsmerkmal ("Ein *Pflegeantrag* ist ein Antrag eines Versicherten auf Leistungen der Pflegeversicherung").
2. **Nicht zirkulär:** Der Begriff erklärt sich nicht durch sich selbst.
3. **Nur bekannte Wörter:** Andere Fachbegriffe in der Definition haben selbst einen `TERM` (sonst neues Thema in der Schlange).
4. **Fachlich, nicht technisch:** keine Tabellen, Felder, Systeme.
5. **Abgrenzung:** Was ist es ausdrücklich nicht, womit wird es verwechselt?
6. **Beispiel:** ein konkreter Fall aus der Domäne, wenn der Begriff abstrakt ist.
7. **Lebenszyklus** bei Dingen mit Zuständen: Welche Zustände gibt es (jeweils eigener `TERM` oder Aufzählung)?

Frage fehlende Bestandteile **einzeln** nach und überspringe, was bekannt ist.

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| `Term`/Datenfeld übernehmen | Angabe aus Schritt 3 vorhanden | Sammelvorschlag: "Diese 6 Begriffe und Datenfelder übernehme ich aus den `Term`-Records unverändert. Passt das?" |
| Definition fehlt | Begriff ohne `Term`-Record | "Was ist ein *Bescheid*? Vorschlag: schriftliche Entscheidung der Pflegekasse über einen Pflegeantrag." |
| Abgrenzung fehlt | Ähnlicher Begriff existiert | "Worin unterscheidet sich *Bescheid* von *Mitteilung*?" |
| Zirkulär | Definition enthält den Begriff | "Die Definition von *Fall* benutzt *Fall*. Vorschlag: ..." |
| Lebenszyklus | Ding mit Zustandsevents | "Ein Antrag ist *eingereicht*, *in Begutachtung*, *entschieden*. Fehlt ein Zustand?" |

## Runde 4: Verankern

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Code-Name | Begriff wird in Code und Specs gebraucht | Sammelvorschlag: "*Pflegeantrag* → careApplication, *Bescheid* → decisionNotice ... Passt das?" |
| Übersetzungsproblem | Kein gutes englisches Wort | "Für *Pflegegrad* gibt es kein Standardwort. Vorschlag: *pflegegrad* unübersetzt als Code-Name." |
| Benennungsregel | Event oder Command verletzt die Sprachregeln | "EV-021 heißt *Antrag prüfen*. Als Event: *Antrag geprüft*?" |
| Rückschreiben | Entscheidung betrifft viele Fundstellen | Übersicht "Prozess-Records 7×, Rule-Records 3×" mit Bestätigungsfrage |
| Abdeckung | Begriff in Events/Commands ohne `TERM` | "*Widerspruch* (EV-030) hat keinen Eintrag. Aufnehmen? Vorschlag: ja, Definition ..." |

Code-Namen: ein englisches Wort oder eine kurze Wortgruppe, fachlich treffend, eindeutig über das Projekt. Keine Schreibweise (Casing) festlegen. Bei Homonymen verschiedene Code-Namen.

## Formulierungsregeln

- **Eine Nachricht, eine Frage, ein Thema.** Risikoarmes als Sammelvorschlag mit einer Bestätigungsfrage.
- Den Default-Vorschlag so formulieren, dass "ok" reicht. Optionen höchstens 3.
- Vorzugsbegriff ist der Begriff der Fachseite (Vision, Kundenantworten), außer der RE entscheidet anders. Sage im Vorschlag, woher der Begriff stammt.
- Fundstellen nennen (IDs), damit der RE die Frage ohne Nachschlagen beantworten kann.
- Keine DDD-Begriffe in Fragen, die an den Kunden weitergegeben werden ("Meinen Vertrieb und Buchhaltung dasselbe, wenn sie *Kunde* sagen?").
- Fragen, die sich aus vorhandenen Artefakten beantworten lassen, nicht stellen.
