# Heuristiken (Feature Story mit BDD-Specs)

## Weiche oder Stapel (Runde 1 bis 3)

Jede offene Entscheidung ist entweder eine **Weiche** (einzeln, vor dem Stapel) oder eine **Position** im Stapel. Im Zweifel ist es eine Position mit ⚑: Der RE kann sie mit `außer` herausgreifen.

**Weiche**, wenn mindestens eines gilt:

| Kriterium | Beispiel |
|---|---|
| Widerspruch zu einer früheren Entscheidung (Schritt 3 bis 7 oder Vorstufe) | Feature-Datei nennt Pflichtfeld, das `definitions.md` als optional führt |
| Befund zum Umfang oder Schnitt der Stufe (Befund für `feature-map`) | Stufe trägt zwei Nutzen, oder mehr als etwa 25 Szenarien absehbar |
| Core-Invariante mit gleichwertigen Alternativen, die mehrere Szenarien verändern | Doppelte Buchung: ablehnen oder zusammenführen |
| `Q` mit Status `blocked` für die Stufe | Annahme akzeptieren oder warten |
| Eingang unvollständig (`draft`, `blocked`, fehlt) | trotzdem beginnen, Story bleibt `assumed` |
| Grenzproblem zwischen Kontexten (Befund für `context-mapping`) | Command gehört eigentlich in BC-003 |

**Position**, sonst. Typisch: Feld ohne Wertebereich, Berechtigung, leerer Zustand, Fehlerverhalten einer Schnittstelle, Sortierung, Titel und Hinweistexte, Übernahmen aus Vorstufen, Übergangslösungen.

**Position formulieren:**

- **Thema** in 1 bis 3 Wörtern, **Vorschlag** in höchstens etwa 12 Wörtern, **Grund** mit ID (`RULE-008`, `wie F-011.1`, `Q-019`) oder in wenigen Wörtern.
- Gibt es echte Alternativen, steht der Default im Vorschlag und die Alternativen kurz dahinter: `a) springt zurück · b) neu versuchen`. Der RE antwortet dann `E5: b`.
- **⚑** nur, wenn weder ein freigegebenes Artefakt noch eine frühere Entscheidung oder Vorstufe den Vorschlag trägt. "Übliches Verhalten" ist keine Grundlage, es bekommt ⚑.
- Was **eindeutig** folgt (gleicher Fall in einer Vorstufe schon entschieden, Regel in `rules.md` bestätigt), ist keine Position, sondern steht in der Zeile **Übernommen** (nur IDs).
- Reihenfolge: Positionen mit ⚑ und Core-Regeln zuerst, Komfort zuletzt.

## Lückeninventur (Start, Runde 1)

Suche still je Stufe nach Lücken. Jede Lücke wird eine **Position** der Entscheidungsvorlage oder, wenn sie die Kriterien oben erfüllt, eine **Weiche**. Vorher gegen bestätigte Entscheidungen aus Schritt 3 bis 7 und gegen die Vorstufen prüfen: Bestätigtes kommt in die Zeile **Übernommen**.

| Lücke | Signal | Beispiel-Position |
|---|---|---|
| Command ohne Regel | Command der Stufe hat keine `RULE` und keine Invariante | `E2 · Zeitraum · keine Obergrenze · nicht geregelt · ⚑` |
| Feld ohne Definition | Feld im Umfang fehlt in `definitions.md` oder hat keinen Wertebereich | `E3 · Saattiefe · Zentimeter, Zahl > 0 · DEF-004 ohne Einheit · ⚑` |
| Berechtigung offen | Command oder Read Model ohne Akteur oder Rolle | `E1 · Zugang · nur ACT-001 · wie F-001.1` |
| Schnittstelle ohne Fehlerverhalten | `IF` ohne Verhalten bei Fehler oder Nichtverfügbarkeit | `E6 · Ausfall IF-003 · a) abbrechen, Hinweis · b) merken, später senden · ⚑` |
| Begriff ohne Glossareintrag | neuer Fachbegriff in Feature oder Regeln | Befund für die Sprachprüfung |
| Offene `Q` zur Stufe | `Q` mit Status offen oder blocked | offen: Position mit Annahme. blocked: Weiche |
| Umfang unklar oder zu groß | mehr Szenarien als etwa 25, oder mehrere unabhängige Nutzenversprechen | Weiche, Befund für `feature-map` |
| Nachbarstufe ohne Story | Abhängigkeit hat noch keine freigegebene Story | Position: Abhängigkeit gilt als bekannt (Annahme aus der Feature-Datei) |

## Domänenmodell-Ausschnitt (Runde 1)

- Nimm nur die Elemente, die der **Umfang der Stufe** nennt, plus die Elemente, auf die sie direkt angewiesen sind (z. B. ein Read Model, das ein Command liest). Nichts aus späteren Stufen.
- Das **Datenmodell der Stufe** (Felder, Wertebereiche) wird aus der Feature-Datei übernommen und nicht neu verhandelt.
- Jede Invariante bekommt eine ID: die `RULE-xxx` aus `rules.md`, sonst eine neue `INV-xxx` im Story-Frontmatter mit Verweis, damit `rules.md` später nachgezogen werden kann.
- Formuliere Invarianten als prüfbare Aussage ("Eine Lieferung hat höchstens ein Datum"), nicht als Verfahren.

## Szenarienableitung (Runde 2)

| Einheit | Szenarien (Mindestmenge) |
|---|---|
| **Command** | Happy Path. Je Invariante eine Verletzung (Ergebnis: Ablehnung mit fachlichem Grund, keine Zustandsänderung). Berechtigung (nicht berechtigter Akteur). Pflichtfelder und Wertebereiche (ein Szenario je Gruppe, mit `Scenario Outline` bei vielen Werten). |
| **Policy** | Auslöser tritt ein, erwartetes Ergebnis. Auslöser tritt nicht ein, nichts geschieht. Fehlerfall im Ergebnis (z. B. Zielkontext nicht erreichbar). |
| **Read Model** | Inhalt mit Daten. Leerer Zustand. Berechtigung (wer sieht was). Sortierung oder Filter, falls im Umfang. |
| **Schnittstelle** | Erfolg. Fachlicher Fehler der Gegenseite. Nichtverfügbarkeit. Bei Anti-Corruption Layer oder Conformist: Übersetzung bzw. Übernahme eines Begriffs. |
| **Übergangslösung (Ü)** | Ein Szenario, das das Übergangsverhalten beschreibt (z. B. Import statt Maske), mit Hinweis auf die spätere Ablösung. |

## Sorgfalt nach Subdomänen-Art

| Art | Umfang der Szenarien |
|---|---|
| Core | alle Invarianten (Verletzung und Einhaltung), alle Varianten und Ausnahmen der Stufe, Randwerte, Berechtigungen, Fehlerverhalten der Schnittstellen |
| Supporting | Happy Path, wichtige Regeln (die mit Wirkung nach außen), Berechtigung, ein Fehlerfall je Command |
| Generic | Integrationsszenarien: Anmeldung gelingt, Anmeldung scheitert, Dienst nicht erreichbar. Keine Szenarien für die Fachlogik der Standardlösung. |

Richtwert: Eine Stufe hat etwa 8 bis 25 Szenarien. Deutlich mehr ist ein Warnsignal für eine zu große Stufe (Befund für `feature-map`), deutlich weniger bei Core ein Hinweis auf übersehene Invarianten.

## Szenarienkatalog (Runde 2)

- **Eine Zeile je Szenario:** SC-ID (Kurzform `SC-07`), Titel, Einheit, geprüfte Regel, Art, ⚑. Der Titel nennt das Ergebnis und ist später der Titel im Gherkin, darum gleich in Glossarsprache.
- **Arten:** `Erfolg`, `Verletzung` (Invariante verletzt, Ablehnung), `Berechtigung`, `leer`, `Fehler` (fachlicher Fehler oder Ausfall einer Schnittstelle), `Übergang` (Übergangslösung).
- **Sortierung:** nach Einheit in der Reihenfolge der Domänenmodell-Tabelle (Commands, Policies, Read Models, Schnittstellen), innerhalb der Einheit Erfolg vor Verletzung vor Fehler.
- **Abdeckung in einer Zeile** unter dem Katalog. Fehlt einem Element ein Pflichtszenario (Tabelle oben), ergänze das Szenario im Katalog und nenne es in der Abdeckungszeile ("ergänzt: SC-14 für INV-024 Einhaltung"), statt eine eigene Frage zu stellen.
- **Gherkin entsteht erst nach Freigabe des Katalogs.** Fällt beim Ausformulieren eine neue Lücke auf (fehlende Beispieldaten, unklarer Hinweistext), wird sie eine Position `G<n>` im Gate.

## Gherkin-Stil

- **Ein Szenario prüft eine Regel oder einen Fluss.** Der Titel nennt das Ergebnis, nicht den Ablauf ("Lieferung am Feiertag wird abgelehnt").
- `Given` beschreibt den fachlichen Zustand, `When` genau eine Handlung (Command oder Auslöser), `Then` das von außen Beobachtbare (Event, Read Model, Ablehnung mit Grund). Keine Implementierungsdetails (kein "in der Datenbank", kein Endpunkt).
- Nur **Glossarbegriffe** und Akteure aus `actors.md`. Namen von Commands und Events wie im Prozessmodell.
- Konkrete, fachlich sprechende Beispieldaten. `Scenario Outline` mit `Examples` für Wertebereiche. `Background` nur, wenn alle Szenarien der Datei dieselbe Voraussetzung haben.
- Jedes Szenario hat eine **ID** (`SC-004.1-03`) als Tag oder Kommentar in der ersten Zeile und einen Verweis auf Regel, Command oder Policy (`@RULE-011`). Annahmen sind mit `@assumed` und dem `Q` gekennzeichnet.
- Szenarien sind **voneinander unabhängig** und in beliebiger Reihenfolge ausführbar.
- Sprache: Schlüsselwörter englisch, Text deutsch.

Beispiel:

```gherkin
@SC-004.1-03 @CMD-010 @RULE-011
Scenario: Plan mit einem Auftrag ohne Lieferadresse wird abgelehnt
  Given der Disponent hat einen offenen Auftrag ohne Lieferadresse
  When er den Lieferplan für die Woche erzeugt
  Then wird kein Lieferplan erzeugt
  And er erhält den Hinweis, dass bei dem Auftrag die Lieferadresse fehlt
```

## Selbsttragend-Prüfung (Runde 3)

Frage dich für die Story, als wärst du ein Agent, der nur Story, Glossar und verlinkte Artefakte kennt:

1. Ist klar, **wer** was **wozu** tut (Nutzer, Nutzen, Ziel)?
2. Sind alle **Begriffe** über das Glossar oder die Story erklärt, auch Code-Namen?
3. Sind **Felder, Einheiten und Wertebereiche** angegeben, wo ein Szenario sie braucht?
4. Ist jede **Regel** formuliert und durch Szenarien belegt?
5. Ist klar, was **nicht** zur Stufe gehört (Out of Scope), und auf welchen Stufen sie aufbaut?
6. Sind **Schnittstellen** mit Richtung, Gegenstelle und Fehlerverhalten beschrieben?
7. Gibt es **Annahmen**, die der Agent kennen muss, mit `Q`-Verweis?
8. Ist die **Definition of Done** prüfbar (Szenarien laufen, nichts aus Out of Scope gebaut)?

Jede Antwort "nein" ist ein Befund. Du legst ihn als Position `G<n>` mit Vorschlag in der Gate-Übersicht vor und ergänzt ihn nicht stillschweigend.

## Umgang mit Neuplanung und Änderungen

- Ändert `feature-map` Umfang, Release oder Schnitt einer Stufe mit Story, nennt der Skill die betroffenen `SC` und setzt die Story nach der Freigabe der Neuplanung auf `draft`.
- Wird ein Szenario geändert oder entfernt, behält die ID ihre Nummer. Entfernte Szenarien stehen mit Status `entfallen` in der Abdeckung, damit Verweise nicht ins Leere laufen.
