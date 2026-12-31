# Heuristiken (Feature Story mit BDD-Specs)

## Weiche oder Stapel (Runde 1 bis 3)

Jede offene Entscheidung ist entweder eine **Weiche** (einzeln, vor dem Stapel) oder eine **Position** im Stapel. Im Zweifel ist es eine Position mit ⚑: Der RE kann sie mit `außer` herausgreifen.

**Weiche**, wenn mindestens eines gilt:

| Kriterium | Beispiel |
|---|---|
| Widerspruch zu einer früheren Entscheidung (Schritt 3 bis 7 oder Vorstufe) | Epic-/Story-Record nennt Pflichtfeld, das der `Term`-Record als optional führt |
| Befund zum Umfang oder Schnitt der Story (Befund für `feature-map`) | Story trägt zwei Nutzen, oder mehr als etwa 25 AcceptanceCriteria/Gherkin-Szenarien absehbar |
| Core-Invariante mit gleichwertigen Alternativen, die mehrere Szenarien verändern | Doppelte Buchung: ablehnen oder zusammenführen |
| `Q` mit Status `blocked` für die Story | Annahme akzeptieren oder warten |
| Eingang unvollständig (`draft`, `blocked`, fehlt) | trotzdem beginnen, Story bleibt `assumed` |
| Grenzproblem zwischen Kontexten (Befund für `context-mapping`) | Command gehört eigentlich in BC-003 |

**Position**, sonst. Typisch: Feld ohne Wertebereich, Berechtigung, leerer Zustand, Fehlerverhalten einer Schnittstelle, Sortierung, Titel und Hinweistexte, Übernahmen aus Vorstufen, Übergangslösungen.

**Position formulieren:**

- **Thema** in 1 bis 3 Wörtern, **Vorschlag** in höchstens etwa 12 Wörtern, **Grund** mit ID (`RULE-008`, `wie ST-003`, `Q-019`) oder in wenigen Wörtern.
- Gibt es echte Alternativen, steht der Default im Vorschlag und die Alternativen kurz dahinter: `a) springt zurück · b) neu versuchen`. Der RE antwortet dann `E5: b`.
- **⚑** nur, wenn weder ein freigegebenes Artefakt noch eine frühere Entscheidung oder Vorstufe den Vorschlag trägt. "Übliches Verhalten" ist keine Grundlage, es bekommt ⚑.
- Was **eindeutig** folgt (gleicher Fall in einer Vorstufe schon entschieden, Regel im `Rule`-Record bestätigt), ist keine Position, sondern steht in der Zeile **Übernommen** (nur IDs).
- Reihenfolge: Positionen mit ⚑ und Core-Regeln zuerst, Komfort zuletzt.

## Lückeninventur (Start, Runde 1)

Suche still je Story nach Lücken. Jede Lücke wird eine **Position** der Entscheidungsvorlage oder, wenn sie die Kriterien oben erfüllt, eine **Weiche**. Vorher gegen bestätigte Entscheidungen aus Schritt 3 bis 7 und gegen die Vorstufen prüfen: Bestätigtes kommt in die Zeile **Übernommen**.

| Lücke | Signal | Beispiel-Position |
|---|---|---|
| Command ohne Regel | Command der Story hat keine `RULE` und keine Invariante | `E2 · Zeitraum · keine Obergrenze · nicht geregelt · ⚑` |
| Feld ohne Term | Feld im Umfang fehlt in den `Term`-Records oder hat keinen Wertebereich | `E3 · Saattiefe · Zentimeter, Zahl > 0 · TERM-004 ohne Einheit · ⚑` |
| Berechtigung offen | Command oder Read Model ohne Akteur oder Rolle | `E1 · Zugang · nur ACT-001 · wie ST-001` |
| Schnittstelle ohne Fehlerverhalten | `IF` ohne Verhalten bei Fehler oder Nichtverfügbarkeit | `E6 · Ausfall IF-003 · a) abbrechen, Hinweis · b) merken, später senden · ⚑` |
| Begriff ohne `Term`-Record | neuer Fachbegriff in Epic/Story oder Regeln | Befund für die Sprachprüfung |
| Offene `Q` zur Story | `Q` mit Status offen oder blocked | offen: Position mit Annahme. blocked: Weiche |
| Umfang unklar oder zu groß | mehr Szenarien als etwa 25, oder mehrere unabhängige Nutzenversprechen | Weiche, Befund für `feature-map` |
| Nachbar-Story ohne Story | Abhängigkeit hat noch keine freigegebene Story | Position: Abhängigkeit gilt als bekannt (Annahme aus dem Epic-/Story-Record) |

## Domänenmodell-Ausschnitt (Runde 1)

- Nimm nur die Elemente, die der **Umfang der Story** nennt, plus die Elemente, auf die sie direkt angewiesen sind (z. B. ein Read Model, das ein Command liest). Nichts aus späteren Stories.
- Das **Datenmodell der Story** (Felder, Wertebereiche) wird aus dem Epic-/Story-Record und den `Term`-Records übernommen und nicht neu verhandelt.
- Jede Invariante bekommt eine ID: die `RULE-xxx` aus den `Rule`-Records, sonst eine neue `INV-xxx` im Story-Umfeld mit Verweis, damit ein `Rule`-Record später nachgezogen werden kann.
- Formuliere Invarianten als prüfbare Aussage ("Eine Lieferung hat höchstens ein Datum"), nicht als Verfahren.

## Ableitung von AcceptanceCriteria und Gherkin-Szenarien (Runde 2)

| Einheit | AcceptanceCriteria / Gherkin-Szenarien (Mindestmenge) |
|---|---|
| **Command** | Happy Path. Je Invariante eine Verletzung (Ergebnis: Ablehnung mit fachlichem Grund, keine Zustandsänderung). Berechtigung (nicht berechtigter Akteur). Pflichtfelder und Wertebereiche (ein `AC`/Szenario je Gruppe, mit `Scenario Outline` bei vielen Werten). |
| **Policy** | Auslöser tritt ein, erwartetes Ergebnis. Auslöser tritt nicht ein, nichts geschieht. Fehlerfall im Ergebnis (z. B. Zielkontext nicht erreichbar). |
| **Read Model** | Inhalt mit Daten. Leerer Zustand. Berechtigung (wer sieht was). Sortierung oder Filter, falls im Umfang. |
| **Schnittstelle** | Erfolg. Fachlicher Fehler der Gegenseite. Nichtverfügbarkeit. Bei Anti-Corruption Layer oder Conformist: Übersetzung bzw. Übernahme eines Begriffs. |
| **Übergangslösung (Ü)** | Ein `AC`/Szenario, das das Übergangsverhalten beschreibt (z. B. Import statt Maske), mit Hinweis auf die spätere Ablösung. |

## Sorgfalt nach Subdomänen-Art

| Art | Umfang der Szenarien |
|---|---|
| Core | alle Invarianten (Verletzung und Einhaltung), alle Varianten und Ausnahmen der Story, Randwerte, Berechtigungen, Fehlerverhalten der Schnittstellen |
| Supporting | Happy Path, wichtige Regeln (die mit Wirkung nach außen), Berechtigung, ein Fehlerfall je Command |
| Generic | Integrationsszenarien: Anmeldung gelingt, Anmeldung scheitert, Dienst nicht erreichbar. Keine Szenarien für die Fachlogik der Standardlösung. |

Richtwert: Eine Story hat etwa 8 bis 25 AcceptanceCriteria/Gherkin-Szenarien. Deutlich mehr ist ein Warnsignal für eine zu große Story (Befund für `feature-map`), deutlich weniger bei Core ein Hinweis auf übersehene Invarianten.

## Akzeptanzkriterien-Katalog (Runde 2)

- **Eine Zeile je AcceptanceCriterion:** `AC-*` (flach, z. B. `AC-001`), Titel/Akzeptanzintention, Einheit, geprüfte Regel, Art, ⚑. Der Titel nennt das Ergebnis und ist in `Term`-Sprache; er muss nicht mit späteren Gherkin-Szenarientiteln übereinstimmen. Mehrere Gherkin-Szenarien dürfen denselben `@AC-*`-Tag tragen. Art und ⚑ sind Dialog-/State-Metadaten; die AC-Records führen kein `kind` und kein `assumed`.
- **Arten:** `Erfolg`, `Verletzung` (Invariante verletzt, Ablehnung), `Berechtigung`, `leer`, `Fehler` (fachlicher Fehler oder Ausfall einer Schnittstelle), `Übergang` (Übergangslösung).
- **Sortierung:** nach Einheit in der Reihenfolge der Domänenmodell-Tabelle (Commands, Policies, Read Models, Schnittstellen), innerhalb der Einheit Erfolg vor Verletzung vor Fehler.
- **Abdeckung in einer Zeile** unter dem Katalog. Fehlt einem Element ein Pflicht-AC/Szenario (Tabelle oben), ergänze das AcceptanceCriterion im Katalog und nenne es in der Abdeckungszeile ("ergänzt: AC-014 für INV-024 Einhaltung"), statt eine eigene Frage zu stellen.
- **Gherkin entsteht erst nach Freigabe des Katalogs.** Fällt beim Ausformulieren eine neue Lücke auf (fehlende Beispieldaten, unklarer Hinweistext), wird sie eine Position `G<n>` im Gate.

## Gherkin-Stil

- **Ein Gherkin-Szenario prüft eine Regel oder einen Fluss.** Der Titel nennt das Ergebnis, nicht den Ablauf ("Lieferung am Feiertag wird abgelehnt").
- `Given` beschreibt den fachlichen Zustand, `When` genau eine Handlung (Command oder Auslöser), `Then` das von außen Beobachtbare (Event, Read Model, Ablehnung mit Grund). Keine Implementierungsdetails (kein "in der Datenbank", kein Endpunkt).
- Nur **`Term`-Begriffe** und Akteure aus `ACT`-Records. Namen von Commands und Events wie im Prozessmodell.
- Konkrete, fachlich sprechende Beispieldaten. `Scenario Outline` mit `Examples` für Wertebereiche. `Background` nur, wenn alle Szenarien der Datei dieselbe Voraussetzung haben.
- Jedes Gherkin-Szenario trägt in der ersten Zeile nur seinen `@AC-*`-Tag; Relations-Tags (`@RULE-*`, `@CMD-*`, `@POL-*`, `@RM-*`, `@IF-*`) sind unzulässig. Mehrere Gherkin-Szenarien dürfen denselben `@AC-*`-Tag tragen; `verifies` und `uses` stehen allein im `AcceptanceCriterion`-Record. Der Gherkin-Titel muss nicht mit dem AC-Titel übereinstimmen. Annahmen bleiben mit `@assumed` und dem `Q` gekennzeichnet (Gherkin-Tag; kein `assumed`-Feld am AC-Record).
- Szenarien sind **voneinander unabhängig** und in beliebiger Reihenfolge ausführbar.
- Sprache: Schlüsselwörter englisch, Text deutsch.

Beispiel:

```gherkin
@AC-003
Scenario: Plan mit einem Auftrag ohne Lieferadresse wird abgelehnt
  Given der Disponent hat einen offenen Auftrag ohne Lieferadresse
  When er den Lieferplan für die Woche erzeugt
  Then wird kein Lieferplan erzeugt
  And er erhält den Hinweis, dass bei dem Auftrag die Lieferadresse fehlt
```

## Selbsttragend-Prüfung (Runde 3)

Frage dich für die Story, als wärst du ein Agent, der nur Story, `Term`-Records und verlinkte Artefakte kennt:

1. Ist klar, **wer** was **wozu** tut (Nutzer, Nutzen, Ziel)?
2. Sind alle **Begriffe** über die `Term`-Records oder die Story erklärt, auch Code-Namen?
3. Sind **Felder, Einheiten und Wertebereiche** angegeben, wo ein AC/Gherkin-Szenario sie braucht?
4. Ist jede **Regel** formuliert und durch Szenarien belegt?
5. Ist klar, was **nicht** zur Story gehört (Out of Scope), und auf welchen Stories sie aufbaut?
6. Sind **Schnittstellen** mit Richtung, Gegenstelle und Fehlerverhalten beschrieben?
7. Gibt es **Annahmen**, die der Agent kennen muss, mit `Q`-Verweis?
8. Ist die **Definition of Done** prüfbar (Gherkin-Szenarien laufen, nichts aus Out of Scope gebaut)?

Jede Antwort "nein" ist ein Befund. Du legst ihn als Position `G<n>` mit Vorschlag in der Gate-Übersicht vor und ergänzt ihn nicht stillschweigend.

## Umgang mit Neuplanung und Änderungen

- Ändert `feature-map` Umfang, Milestone oder Schnitt einer Story mit Story, nennt der Skill die betroffenen `AC`/Gherkin-Szenarien und setzt die Story nach der Freigabe der Neuplanung auf `draft`.
- Im Änderungsmodus setzt `feature-story` die betroffene `Story` und die betroffenen `AcceptanceCriterion`-Records nach Bestätigung des Änderungsumfangs auf `status: draft`; die Story durchläuft danach das Gate erneut. Die nächste Story ergibt sich aus `givn knowledge status` (`Story.order` und `Story.depends_on`, ohne `MS-999`).
- Wird ein `AcceptanceCriterion` geändert oder entfernt, behält die `AC`-ID ihre Nummer. Entfernte `AC`-Records bekommen `status: deprecated`, damit Verweise nicht ins Leere laufen; Gherkin-Szenarien werden über ihre `@AC-*`-Tags nachgeführt.
