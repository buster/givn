# Vorlagen (Schritt 4)

Alle Dateien liegen unter `knowledge/`.

## glossary.md

Das Glossar ist eine Datei mit einem Abschnitt je Begriff. Die Übersichtstabelle wird aus den Abschnitten erzeugt und nie von Hand gepflegt.

```markdown
---
id: GLOSSARY
status: draft            # draft | reviewed | approved
source: [Schritt 4]
confidence: assumed
links: []
---
# Glossar (Ubiquitous Language)

Verbindlich ab Freigabe von Schritt 4. Gilt für alle Artefakte der Knowledge DB und für die Feature Stories. Änderungen laufen über den Skill `ubiquitous-language`.

## Sprachregeln

- Fachbegriffe in der Sprache der Fachseite (Deutsch), Strukturbegriffe englisch (Event, Command, Policy, Read Model, Aggregate, Bounded Context, Feature).
- Event: Begriff + Partizip II ("Pflegeantrag eingereicht"). Command: Begriff + Infinitiv ("Pflegeantrag einreichen"). Read Model: Substantiv ("Antragsübersicht").
- Ein Begriff hat je Kontext genau eine Bedeutung. Gleiches Wort mit verschiedener Bedeutung: getrennte Einträge mit Kontext im Titel.
- In kontextübergreifenden Artefakten (Schnittstellen, Context Map) werden Homonyme qualifiziert: "Kunde (Vertrieb)".
- Code-Name: englisches Wort, ohne Festlegung der Schreibweise.

## Übersicht

| ID | Begriff | Kontext | Kurzdefinition | Status |
|---|---|---|---|---|
| TERM-001 | Pflegeantrag | BC-001 Antragswesen | Antrag eines Versicherten auf Pflegeleistungen | reviewed |
| TERM-004 | Kunde (Vertrieb) | BC-002 Vertrieb | Interessent oder Vertragspartner im Verkauf | draft |
| TERM-005 | Debitor | BC-003 Buchhaltung | Schuldner offener Forderungen | draft |

## Begriffe

### TERM-001 Pflegeantrag

- **Definition:** Antrag eines Versicherten auf Leistungen der Pflegeversicherung.
- **Abgrenzung:** Nicht der *Widerspruch* (TERM-009) gegen einen Bescheid.
- **Kontext:** BC-001 Antragswesen
- **Erlaubte Synonyme:** –
- **Nicht verwenden:** `Antrag` (zu unscharf), `Pflege-Antrag` (Schreibweise), `Pflegeauftrag` (falsch)
- **Code-Name:** careApplication
- **Zustände:** eingereicht, in Begutachtung, entschieden (siehe TERM-010 bis TERM-012)
- **Beispiel:** Frau M. beantragt nach einem Sturz Pflegegeld.
- **Beziehungen:** gestellt von TERM-002 Versicherter, endet mit TERM-007 Bescheid
- **Quelle:** DEF-004, EV-002, Vision, RE Runde 3
- **Status / Confidence:** reviewed / confirmed

### TERM-004 Kunde (Vertrieb)

- **Definition:** ...
- **Kontext:** BC-002 Vertrieb
- **Nicht verwenden:** `Kunde` ohne Zusatz in kontextübergreifenden Artefakten
- **Beziehungen:** entspricht TERM-005 Debitor im Kontext Buchhaltung, sobald ein Vertrag besteht
- ...
```

**Format von "Nicht verwenden":** je Eintrag der Begriff in Backticks, dahinter der Grund in Klammern. Der Vorzugsbegriff ist der Titel des Abschnitts. Kann ein verbotener Begriff zu mehreren Einträgen gehören, steht er bei allen. Der Sprachwächter erkennt daran, dass er fragen muss.

## domain/definitions.md nach Schritt 4

Begriffe verweisen auf das Glossar, Datenfelder bleiben mit Typ und Wertebereich in `definitions.md`.

```markdown
| ID | Begriff / Zustand / Datenfeld | Definition | Gilt für | Quelle | Confidence |
|---|---|---|---|---|---|
| DEF-004 | Pflegeantrag | → TERM-001 | | | |
| DEF-011 | Pflegegrad (Datenfeld) | Ganzzahl 1 bis 5, Pflicht nach Begutachtung | PROC-002 | RE, Runde 4 | confirmed |
```

## open-questions.md

Wie in Schritt 3. In `Betrifft` stehen die `TERM`-IDs.

```markdown
| Q-014 | Meinen Vertrieb und Buchhaltung dasselbe, wenn sie "Kunde" sagen? | Kunde | Nein, Buchhaltung meint nur Kunden mit Vertrag (Debitor) | TERM-004, TERM-005 | offen | |
```

## _state/ubiquitous-language.yaml

```yaml
modus: definieren            # definieren | pruefen
schritt4: in_arbeit          # in_arbeit | abgeschlossen
runde: 2
rundenstatus:
  1: approved
  2: in_arbeit
  3: offen
  4: offen
aktuelle_frage:
  thema: "Kunde: Vertrieb vs. Buchhaltung"
  anlass: [EV-003, EV-031]
  nachfragen_gestellt: 1     # höchstens 2 je Thema
frageschlange:               # intern, nach Wirkung sortiert, nicht dem RE zeigen
  - {thema: "Vorgang bearbeiten", anlass: CMD-012, art: unscharf}
  - {thema: "Zustände Antrag", anlass: [EV-002, EV-005], art: lebenszyklus}
kandidaten:                  # Begriffsernte (Runde 1)
  - begriff: Pflegeantrag
    varianten: [Pflege-Antrag, Antrag auf Pflege]
    fundstellen: [EV-002, DEF-004, vision.md]
    kontexte: [BC-001]
    stand: aufgenommen       # kandidat | aufgenommen | verworfen | zusammengefasst
    term: TERM-001
entscheidungen:
  - datum: 2026-11-26
    runde: 2
    entscheidung: "Kunde getrennt: Kunde (Vertrieb) und Debitor (Buchhaltung)"
    bezug: [TERM-004, TERM-005, BC-002, BC-003]
korrekturen:                 # Protokoll der selbständigen Korrekturen (Modus B)
  - id: K-012
    datum: 2026-11-28
    datei: knowledge/domain/process-model.md
    alt: Bestellung
    neu: Auftrag
    anzahl: 3
    term: TERM-006
    ausgeloest_von: "process-modelling, Runde 3"
    stand: angewendet        # angewendet | zurueckgenommen
offene_sprachbefunde:
  - {befund: "Kunde mehrdeutig", fundstelle: IF-003, art: homonym, q: Q-014}
letzte_pruefung:
  datum: 2026-11-28
  ausloeser: "process-modelling, Runde 3"
  umfang: entwurf
  korrekturen: 4
  fragen: 2
zwischenstand: |
  Freitext: aktuelle Zusammenfassung, noch nicht geschriebene Glossareinträge
```
