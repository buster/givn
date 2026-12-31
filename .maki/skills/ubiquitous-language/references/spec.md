# Spezifikation Schritt 4: Ubiquitous Language und Sprachwächter

Status: Entwurf (MVP-Stufe 1)
Beteiligte: Requirements Engineer (RE, Sparringspartner und Freigeber) + KI-Skill `ubiquitous-language`

## 1. Ziel

Aus den Artefakten des Process Modelling und der Product Vision entsteht im Dialog eine **gemeinsame, verbindliche Sprache** (Ubiquitous Language), festgehalten in `Term`-Records (`knowledge/terms/TERM-*.md`). Jeder Fachbegriff hat je Bounded Context genau eine Bedeutung. Sprachkonflikte werden sichtbar und entschieden.

Danach sorgt der Skill als **Sprachwächter** dafür, dass alle späteren Artefakte (Context Map, Epics, Milestones, Stories/BDD-Specs) diese Sprache einhalten. Er korrigiert Eindeutiges selbst und fragt bei Konflikten und Unsicherheiten nach.

Begründung: Stories (Feature Stories) sollen selbsttragend sein und von KI-Agenten im SWE umgesetzt werden. Ein Agent kann Synonyme und Homonyme nicht auflösen. Eine konsistente Sprache ist deshalb Voraussetzung für das Gate in Schritt 8 ("Alle Begriffe stammen aus den `Term`-Records").

## 2. Scope MVP

In Scope:
- Begriffsernte aus den Artefakten von Schritt 3 und der Vision
- Konflikterkennung: Synonyme, Homonyme, Schreibvarianten, unscharfe Begriffe, Kunden- vs. Projektsprache
- Definitionen mit Abgrenzung, Beispiel, Kontext, Code-Name
- Rückschreiben der Entscheidungen in die Artefakte aus Schritt 3
- Sprachprüfung (Modus B) für alle Skills ab Schritt 4, mit selbständiger Korrektur und Rückfragen
- Pause/Fortsetzen, Korrekturprotokoll mit Rücknahme

Nicht in Scope (spätere Iterationen):
- Sprachprüfung von Code und Tests im SWE
- Mehrsprachige Glossare (Übersetzung für internationale Teams)
- Automatische Prüfung per Skript (der MVP prüft durch die KI anhand des Protokolls)

## 3. Knowledge-DB-Struktur (Ausschnitt für Schritt 4)

```
knowledge/
  terms/TERM-*.md                   Term-Records, ein Record je Begriff
  questions/Q-*.md                  offene Fragen
  feedback/FB-*.md                  offene Änderungsvorschläge (status: open)
```

**Entscheidung:** Ein `Term`-Record je Begriff mit Feld `context` statt einer Datei je BC. In Schritt 4 sind die BCs erst Kandidaten, eine Aufteilung in Dateien würde bei jeder Grenzänderung Umzüge erzeugen. Homonyme sind getrennte Records mit Kontext im Titel. Eine Sicht je BC kann später aus den `Term`-Records erzeugt werden.

**Führung:** Ab Schritt 4 sind die `Term`-Records führend für Begriffe, Definitionen, Datenfelder und Wertebereiche. `Definition`-Records entfallen; Datenfelder und Wertebereiche gehören zum `Term`. So gibt es keine zwei Definitionen desselben Begriffs.

### Felder je `Term`-Record

| Feld | Pflicht | Inhalt |
|---|---|---|
| `id`, `type`, `title`, `description` | ja | stabile `TERM`-ID, `type: Term`, Titel, Ein-Satz-Beschreibung |
| `owner`, `status`, `confidence` | ja | `owner: shared`; Givn schreibt `Term` und `Persona` nur mit `status: draft` und `confidence: assumed`; Freigabe durch Mensch/RE |
| `context` | ja | `[[BC-*]]`-Wikilink oder "kontextübergreifend" im Body |
| Definition | ja | Ein Satz, Oberbegriff plus Unterscheidungsmerkmal (Body) |
| Abgrenzung oder Beispiel | ja (eins von beiden) | Womit wird es verwechselt, konkreter Fall (Body) |
| Erlaubte Synonyme / `anti_terms` | nein | zulässige Synonyme bzw. verbotene Begriffe mit Grund (Grundlage der Korrekturen) |
| `code_name` | ab Runde 4 | Englisches Wort für Code und Specs |
| `states` | bei Dingen mit Lebenszyklus | Lebenszyklus-Zustände als YAML-Liste |
| `value_range` | nein | Wertformat oder Wertebereich eines `Term` (z. B. `1..5`, `nicht leerer Text`); keine Zustandsliste und keine Wiederholung von `states` |
| `see_also` | nein | Verwandte Begriffe; Zieltyp `Term`; gegenseitige Verweise erlaubt |
| Datenfelder und Wertebereiche | ja, soweit einschlägig | Felder, Typen, Pflicht, Wertebereiche (Body oder `Term`-Daten) |

## 4. Modus A: Definieren (Dialogablauf)

Modus A (`definieren`) gilt, solange `givn knowledge status` Schritt 4 als `pending` oder `in_progress` meldet oder keine `Term`-Records mit `reviewed` oder `approved` existieren; sonst gilt Modus B (`pruefen`). Ein ausdrücklicher Wunsch des RE geht vor.

### Start

1. KI liest den Stand aus `givn knowledge status` und die `Term`- sowie Modell-Records mit `vaultdb --vault knowledge ...`. Offene `Feedback`-Einträge (`knowledge/feedback/FB-*.md`, `status: open`) zu `Term`-Records klärt sie mit dem RE und setzt sie nach Freigabe auf `resolved` oder `rejected` mit `resolution`.
2. Neuer Start: Begriffsernte ohne Fragen, Zusammenfassung in max. 10 Zeilen (Anzahl Kandidaten, Konflikte je Art, Kontexte). Fortsetzung: KI nennt Schrittstatus, `draft`-Records und offene Themen aus dem Sitzungskontext.
3. Der RE bestätigt den Start von Runde 1.

### Regeln für alle Runden

Wie in Schritt 3: eine Frage pro Nachricht, Rückfragen einzeln und sofort (höchstens 2 je Thema), Frageschlange intern, Steuerkommandos, `Q` mit Annahme bei Kundenfragen, Schreiben erst nach Freigabe.

Zusätzlich: **Sammelvorschläge** für risikoarme, gleichartige Punkte (Varianten, Code-Namen, Aufnahme offensichtlicher Begriffe, Übernahme vorhandener `Term`-/Datenfeld-Angaben). Eine Liste, eine Bestätigungsfrage.

### Runden

| Runde | Fokus | Output | Typische Prüfung durch die KI |
|---|---|---|---|
| 1 Ernte und Zuschnitt | Fachbegriffe auswählen, Varianten zusammenfassen | Bestätigte Begriffsliste | Fach- vs. Allgemeinwort, Komposita, Strukturbegriffe ausfiltern |
| 2 Konflikte | Synonyme, Homonyme, unscharfe Begriffe, Kunden- vs. Projektsprache | Vorzugsbegriffe, verbotene Begriffe, Trennung je Kontext | Gleiche Fundstellen mit verschiedenen Wörtern, gleiches Wort mit verschiedenen Daten/Regeln, Allerweltswörter, Abgleich mit Vision |
| 3 Definitionen | Definition, Abgrenzung, Beispiel, Zustände, Datenfelder und Wertebereiche | `TERM`-Records | Qualitätsregeln (nicht zirkulär, nur bekannte Begriffe, fachlich), Lebenszyklus |
| 4 Verankern | Code-Namen, Sprachregeln, Rückschreiben, Abdeckung | Freigegebene `Term`-Records, angepasste Artefakte | Benennungsregeln für Events/Commands, Begriffe ohne `TERM` |

**Rückwirkung auf Schritt 3:** Ein Homonym innerhalb eines BC-Kandidaten deutet auf einen zu großen BC. Ein neuer Begriff kann eine fehlende Regel oder Definition zeigen. Die KI benennt das als eigene Frage. Bei Änderung gehen die betroffenen Artefakte auf `draft`.

## 5. Modus B: Sprachwächter

Vollständiges Protokoll: `language-check.md`. Kernpunkte:

### Auslöser

- Jeder Skill ab Schritt 4 ruft die Prüfung **vor seiner Freigabefrage** für seinen Entwurf auf (Abschnitt "Sprachprüfung" im Skill).
- Der RE fordert sie an ("Sprache prüfen", "Sprache prüfen <Datei>").
- Jede Änderung an `Term`-Records löst die Prüfung der Fundstellen aus.

### Selbständige Korrektur vs. Rückfrage

Korrigiert wird selbständig (Klasse K), wenn **alle** Bedingungen zutreffen:
1. Vorzugsbegriff im Kontext eindeutig,
2. Vorzugsbegriff mindestens `reviewed`,
3. reine Wortersetzung ohne Bedeutungsänderung,
4. nicht in geschütztem Bereich.

Typische K-Befunde: verbotener Begriff, Schreibvariante, Tippfehler, abweichender Code-Name, alter Begriff nach Umbenennung.

Sonst wird gefragt (Klasse F): mehrdeutiger Vorzugsbegriff, Homonym ohne Kontext, Bedeutungsabweichung, neuer Fachbegriff, Begriff im fremden Kontext, unscharfer Begriff an entscheidender Stelle, Benennungsregel verletzt, `Term`-Record widerspricht neuem Wissen.

### Nachvollziehbarkeit

- Korrekturen in geschriebenen Artefakten ändern Status und Confidence nicht (Inhalt bleibt gleich), werden aber protokolliert (`K-<nr>`) und sind einzeln umkehrbar.
- Der RE sieht einen Bericht in höchstens 4 Zeilen, Details auf Wunsch.
- Offene Befunde ändern den Wortlaut nicht. Das Artefakt bekommt `confidence: assumed`, bei Bedarf entsteht ein `Question`-Record.

### Geschützte Bereiche

Vision, SVG, `big-picture.yaml`, wörtliche Zitate, Kundenantworten und bereits an den Kunden gegebene Fragen in `Question`-Records (`knowledge/questions/Q-*.md`), IDs.

## 6. Pause, Fortsetzen, Blockaden

- Laufender Dialog (aktuelle Frage, Frageschlange, Begriffsernte, unbestätigte Entwürfe) und Korrekturprotokoll bleiben im Sitzungskontext. Wiederaufnahme über `givn knowledge status`, `draft`-Records und offene `Feedback`-Einträge; dauerhafte Entscheidungen als `Decision` (`DEC-*`, `affects`), offene Fragen und Befunde als `Question` (`Q-*`).
- Fortsetzen meldet Schrittstatus, offene Themen und wartende Kundenfragen.
- Offene Kundenfragen blockieren die Runde nicht, wenn eine Annahme vorliegt. Betroffene `TERM` behalten `confidence: assumed`.

## 7. Definition of Done für Schritt 4

- Jeder Fachbegriff in Events, Commands, Policies, Regeln, Read Models und Akteuren hat einen `TERM` oder ist bewusst ausgenommen.
- Jeder Konflikt ist entschieden oder als `Q` mit Annahme erfasst.
- Jeder `TERM` hat Definition, Kontext und Abgrenzung oder Beispiel sowie Datenfelder und Wertebereiche, soweit einschlägig.
- Homonyme sind je Kontext getrennt und passen zu den `BoundedContext`-Records (`knowledge/bounded-contexts/BC-*.md`).
- Die Artefakte aus Schritt 3 benutzen die Vorzugsbegriffe (Sprachprüfung ohne offene Befunde).
- Es gibt keine `Definition`-Records; Datenfelder und Wertebereiche stehen am `Term`.
- Der RE hat die `Term`-Records freigegeben (`reviewed` oder `approved`).

## 8. Offene Punkte (beim Test klären)

1. Ist die Grenze zwischen selbständiger Korrektur und Rückfrage richtig gezogen, oder korrigiert der Sprachwächter zu viel oder zu wenig?
2. Reicht ein `Term`-Record je Begriff mit Kontextfeld, oder braucht es ab Schritt 5 eine Sicht je BC?
3. Werden Code-Namen in Schritt 4 schon gebraucht oder erst in Schritt 8?
4. Lohnt sich ein Prüfskript (verbotene Begriffe per Textsuche) als Vorstufe, um Tokens und Übersehenes zu sparen?
5. Wie viele Sprachfragen verträgt eine Runde eines anderen Skills, bevor sie den Fluss stören?
