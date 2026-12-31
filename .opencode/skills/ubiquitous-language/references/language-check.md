# Prüfprotokoll Sprachwächter (Modus B)

Dieses Protokoll gilt für den Skill `ubiquitous-language` im Modus B und für **jeden anderen Skill**, der ab Schritt 4 in die Knowledge DB schreibt. Es setzt voraus, dass `Term`-Records (`knowledge/terms/TERM-*.md`) existieren. Gibt es keine `Term`-Records, entfällt die Prüfung.

Dialogregeln wie im Skill: eine Frage pro Nachricht, Vorschlag als Default, höchstens 2 Rückfragen je Befund, danach Annahme plus `Q`.

## 1. `Term`-Records laden

Lies aus den `Term`-Records (`knowledge/terms/TERM-*.md`) je `TERM`:

- Begriff und Kontext (BC oder kontextübergreifend)
- Status und Confidence
- Erlaubte Synonyme
- Nicht verwenden (verbotene Begriffe mit Vorzugsbegriff)
- Code-Name
- Definition und Abgrenzung (für die Bedeutungsprüfung) sowie Datenfelder und Wertebereiche

Dazu die Sprachregeln aus dem Skill und den `Term`-Records (Benennung von Events, Commands, Read Models).

## 2. Prüfumfang bestimmen

| Auslöser | Prüfumfang |
|---|---|
| Ein anderer Skill vor seiner Freigabefrage | Nur der Entwurf dieser Runde (noch nicht geschriebene Änderungen) |
| RE: "Sprache prüfen <Datei>" | Diese Datei |
| RE: "Sprache prüfen" | Alle Artefakte unter `knowledge/` außer den geschützten Bereichen |
| Term-Änderung (Umbenennung, neue verbotene Begriffe) | Alle Fundstellen des alten Begriffs |
| Abschluss Runde 4 in Modus A | Alle Artefakte aus Schritt 3 |

## 3. Geschützte Bereiche (nie ändern, nur lesen)

- `knowledge/vision/` (Eingang des Kunden)
- `knowledge/eventstorming/*.svg` und `big-picture.yaml` (Eingang, mechanisch erzeugt)
- Wörtliche Zitate (in Anführungszeichen mit Quelle Kunde oder Workshop)
- `Question.answer` in `knowledge/questions/Q-*.md` und Fragen, die laut Status schon an den Kunden gegangen sind
- IDs (`EV-001`, `TERM-004` ...) und Dateinamen
- `workflow-feedback.md` und Sitzungskontext bzw. Entwürfe anderer Skills

Ein Befund in einem geschützten Bereich ist höchstens ein Hinweis (H), nie eine Korrektur.

## 4. Kontext je Fundstelle bestimmen

1. Frontmatter oder Feld des Artefakts nennt einen BC (`context: "[[BC-002]]"` in `Command`-, `Epic`-, `Story`-, `Rule`-Records usw.): dieser Kontext.
2. Das Artefakt gehört eindeutig zu einem Prozess, der einem BC zugeordnet ist: dieser Kontext.
3. Sonst **kontextübergreifend** (z. B. `IF`- und `CM`-Records, Context Map, Vision-Bezug). Dort müssen Homonyme qualifiziert werden ("Kunde (Vertrieb)").

## 5. Befunde und Klassen

| Befund | Beispiel | Klasse |
|---|---|---|
| Verbotener Begriff, ein eindeutiger Vorzugsbegriff im Kontext | "Bestellung" statt "Auftrag" im BC Vertrieb | K |
| Schreibvariante, Flexion, Tippfehler eines `Term`-Begriffs | "Pflege-Antrag" → "Pflegeantrag" | K |
| Alter Begriff nach vom RE entschiedener Umbenennung | "Antragsteller" → "Versicherter" | K |
| Code-Name weicht von den `Term`-Records ab | `order` statt `salesOrder` in einer Story | K |
| Verbotener Begriff mit mehreren möglichen Vorzugsbegriffen | "Vorgang" kann Antrag oder Fall sein | F |
| Homonym in kontextübergreifendem Artefakt ohne Qualifizierung | "Kunde" in IF-003 | F |
| Bedeutungsabweichung: Begriff wird anders benutzt als definiert | "aktiv" für einen gekündigten, noch laufenden Vertrag | F |
| Neuer Fachbegriff ohne `Term`-Record | "Eilantrag" taucht in einem Epic oder einer Story auf | F (mit Vorschlag für `Term`-Record) |
| Begriff aus fremdem Kontext ohne Übersetzung | Begriff der Buchhaltung in einer Story des Vertriebs | F |
| Allerweltsbegriff an fachlich entscheidender Stelle | "Daten bearbeiten", "Status ändern" in einem Command | F, bei geringer Wirkung H |
| Benennungsregel verletzt (Event nicht im Partizip, Command nicht im Infinitiv) | Event "Antrag einreichen" | F (die Korrektur kann den Typ ändern) |
| `Term`-Record widerspricht neuem Wissen | RE-Antwort definiert einen Begriff anders | F (Term-Änderung) |
| Zielbegriff ist nur `draft` oder `blocked` | | F statt K |
| Strukturbegriff, Zitat, geschützter Bereich | "Event", Kundenzitat | H, nicht ändern |

### Bedingungen für K (alle müssen zutreffen)

1. Der Vorzugsbegriff ist im Kontext der Fundstelle **eindeutig**.
2. Der Vorzugsbegriff hat mindestens Status `reviewed`.
3. Die Ersetzung ist eine **reine Wortersetzung**, der Satz behält seine Bedeutung (Grammatik darf angepasst werden: Artikel, Kasus, Plural).
4. Die Fundstelle liegt nicht in einem geschützten Bereich.

Trifft eine Bedingung nicht zu oder bist du unsicher, wird der Befund F. **Im Zweifel fragen.**

## 6. Korrekturen anwenden (K)

- **Entwurf eines aufrufenden Skills:** Korrektur direkt im Entwurf. Kein Dateieintrag nötig, aber im Bericht nennen.
- **Bereits geschriebene Artefakte:** Korrektur in der Datei. Status und Confidence des Artefakts bleiben, weil sich der Inhalt nicht ändert. Eintrag ins Korrekturprotokoll im Sitzungskontext (ID `K-<nr>`, Datei, alt, neu, Anzahl, `TERM`, Auslöser). Dauerhafte Sprachregeln oder Entscheidungen aus Korrekturen hältst du als `Decision`-Record (`knowledge/decisions/DEC-*.md`, mit `affects`) fest.
- `zurück K-<nr>` stellt den alten Wortlaut wieder her und setzt den Protokolleintrag auf `zurueckgenommen`. Frage danach einmal, ob der `Term`-Record angepasst werden soll (z. B. weiteres erlaubtes Synonym).

## 7. Bericht und Rückfragen (F)

Bericht in höchstens 4 Zeilen, keine Liste aller Fundstellen:

```
Sprachprüfung (process-modelling, Runde 3): 4 Korrekturen, 2 Fragen
Korrigiert: Bestellung → Auftrag (3×), Pflege-Antrag → Pflegeantrag (1×)
Details: "Korrekturen zeigen" · Rückgängig: "zurück K-012"
```

Danach die erste Frage, z. B.:

```
Sprachprüfung · Frage 1 von 2
Fundstelle: IF-003 (kontextübergreifend)
**"Kunde" ist hier mehrdeutig. Welcher ist gemeint?**
Vorschlag: a) Kunde (Vertrieb) · b) Kunde (Buchhaltung) · c) beide, als zwei Felder
```

Ist ein Befund nach 2 Rückfragen offen: Wortlaut **nicht ändern**, Befund im Sitzungskontext festhalten, bei Bedarf `Q` anlegen (Adressat RE oder Kunde). Der aufrufende Skill darf weiterlaufen, das betroffene Artefakt bekommt `confidence: assumed`.

Keine Befunde: eine Zeile "Sprachprüfung: keine Abweichungen" und weiter.

## 8. `Term`-Records fortschreiben

- **Neuer Begriff** (F bestätigt): `Term`-Record mit Definition, Kontext, Datenfeldern/Wertebereichen als `status: draft`. Confidence `confirmed`, wenn der RE die Definition bestätigt hat, sonst `assumed`.
- **Umbenennung:** alter Begriff wandert in "Nicht verwenden" (`anti_terms`), alle Fundstellen werden korrigiert (K).
- **Bedeutungsänderung:** Fundstellen des Begriffs auflisten (Anzahl je Datei) und einmal fragen, welche Artefakte neu geprüft werden müssen. Diese gehen auf `status: draft`.
- Neues Homonym: Hinweis an den RE, dass es eine Grenze zwischen Bounded Contexts anzeigen kann (Rückwirkung auf Schritt 3 oder 5).

`Term`-Änderungen schreibst du nach Bestätigung des RE sofort, nicht erst am Rundenende des aufrufenden Skills, damit die weitere Prüfung den neuen Stand nutzt.

## 9. Zustand

Die letzte Prüfung (Datum, Auslöser, Umfang, Anzahl Korrekturen und Fragen) hältst du im Sitzungskontext fest; dauerhafte Entscheidungen daraus werden `Decision`-Records (`DEC-*`, mit `affects`), offene Befunde `Question`-Records (`Q-*`).
