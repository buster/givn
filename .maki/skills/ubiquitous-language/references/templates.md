# Vorlagen (Schritt 4)

Alle Records liegen unter `knowledge/`, der Dialogzustand unter `kokomo/state/`. Jeder Record trägt `id`, `type`, `title`, `description`, `owner`, `status`, `confidence` und typisierte Beziehungen als `[[Ziel-ID]]`-Wikilinks. Es gibt keine konsolidierten Sammeldateien und keine `Definition`-Records: Datenfelder und Wertebereiche gehören zum `Term`.

## Sprachregeln

- Fachbegriffe in der Sprache der Fachseite (Deutsch), Strukturbegriffe englisch (Event, Command, Policy, Read Model, Aggregate, Bounded Context, Epic, Story, AcceptanceCriterion, Milestone).
- Event: Begriff + Partizip II ("Pflegeantrag eingereicht"). Command: Begriff + Infinitiv ("Pflegeantrag einreichen"). Read Model: Substantiv ("Antragsübersicht").
- Ein Begriff hat je Kontext genau eine Bedeutung. Gleiches Wort mit verschiedener Bedeutung: getrennte `Term`-Records mit Kontext im Titel.
- In kontextübergreifenden Artefakten (Schnittstellen, Context Map) werden Homonyme qualifiziert: "Kunde (Vertrieb)".
- Code-Name: englisches Wort, ohne Festlegung der Schreibweise.

## terms/TERM-<nr>-<slug>.md

Ein Record je Begriff. Definition, Abgrenzung, Beispiel sowie Datenfelder und Wertebereiche stehen im Body; `context`, `anti_terms`, `code_name`, `states` und `see_also` sind typisierte Frontmatter-Felder.

`terms/TERM-001-pflegeantrag.md`:

```markdown
---
id: TERM-001
type: Term
title: Pflegeantrag
description: Antrag eines Versicherten auf Leistungen der Pflegeversicherung.
owner: shared
status: reviewed
confidence: confirmed
anti_terms: ["Antrag", "Pflege-Antrag", "Pflegeauftrag"]
code_name: careApplication
context: "[[BC-001]]"
states: ["eingereicht", "in Begutachtung", "entschieden"]
see_also: ["[[TERM-002]]", "[[TERM-007]]"]   # nur Term-Wikilinks; gegenseitige Verweise erlaubt
---
## Definition

Antrag eines Versicherten auf Leistungen der Pflegeversicherung.

## Abgrenzung

Nicht der *Widerspruch* ([[TERM-009]]) gegen einen Bescheid.

## Erlaubte Synonyme

–

## Nicht verwenden

`Antrag` (zu unscharf), `Pflege-Antrag` (Schreibweise), `Pflegeauftrag` (falsch)

## Zustände

eingereicht, in Begutachtung, entschieden (siehe [[TERM-010]] bis [[TERM-012]])

## Beispiel

Frau M. beantragt nach einem Sturz Pflegegeld.

## Beziehungen

Gestellt von [[TERM-002]] Versicherter, endet mit [[TERM-007]] Bescheid.

## Datenfelder und Wertebereiche

| Datenfeld | Typ / Wertebereich | Pflicht | Hinweis |
|---|---|---|---|
| Pflegegrad | Ganzzahl 1 bis 5 | ja nach Begutachtung | Datenfeld am `Term`, kein `Definition`-Record |
| Antragsart | Erstantrag, Folgeantrag | ja | zulässige Werte |

Grundlage: [[EV-002]], Vision, RE Runde 3.
```

`terms/TERM-004-kunde-vertrieb.md` (verkürzt):

```markdown
---
id: TERM-004
type: Term
title: Kunde (Vertrieb)
description: Interessent oder Vertragspartner im Verkauf.
owner: shared
status: draft
confidence: assumed
anti_terms: ["Kunde"]
context: "[[BC-002]]"
see_also: ["[[TERM-005]]"]
---
## Definition

...

## Nicht verwenden

`Kunde` ohne Zusatz in kontextübergreifenden Artefakten

## Beziehungen

Entspricht [[TERM-005]] Debitor im Kontext Buchhaltung, sobald ein Vertrag besteht.
```

**Format von "Nicht verwenden":** je Eintrag der Begriff in Backticks, dahinter der Grund in Klammern. Der Vorzugsbegriff ist der Titel des `Term`-Records. Kann ein verbotener Begriff zu mehreren Einträgen gehören, steht er bei allen. Der Sprachwächter erkennt daran, dass er fragen muss.

## Datenfelder und Wertebereiche statt `Definition`-Records

Begriffe, Zustände, Datenfelder und Wertebereiche werden ausschließlich am `Term` geführt. Die frühere `definitions.md` entfällt; ein Datenfeld wie `Pflegegrad` steht im Abschnitt "Datenfelder und Wertebereiche" seines `Term`-Records (oder als eigener `Term`, wenn es fachlich selbstständig ist).

## questions/Q-<nr>-<slug>.md

```markdown
---
id: Q-014
type: Question
title: Meinen Vertrieb und Buchhaltung dasselbe, wenn sie "Kunde" sagen?
description: Offene Frage zur Bedeutung von *Kunde* in zwei Kontexten.
owner: shared
status: open
confidence: assumed
addressee: customer
assumption: Nein, Buchhaltung meint nur Kunden mit Vertrag (Debitor).
affects: ["[[TERM-004]]", "[[TERM-005]]"]
---
Frage an den Kunden, kurz und ohne DDD-Jargon.
```

## kokomo/state/ubiquitous-language.yaml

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
    fundstellen: [EV-002, TERM-001, VIS-001]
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
    datei: knowledge/processes/PROC-001.md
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
  Freitext: aktuelle Zusammenfassung, noch nicht geschriebene Term-Records
```
