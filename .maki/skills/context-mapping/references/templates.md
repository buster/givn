# Vorlagen (Schritt 5)

Alle Dateien liegen unter `knowledge/`. Die Beispiele sind neutral und gehören zu keinem Projekt.

## context-map.md

Die Beziehungstabelle ist führend. Das Diagramm wird daraus erzeugt.

````markdown
---
id: CONTEXT-MAP
status: draft            # draft | reviewed | approved
source: [Schritt 5]
confidence: assumed
links: [BC-001, BC-002, BC-003, BC-090, SUBDOMAINS, INTERFACES, GLOSSARY]
---
# Context Map

Strategische Sicht auf die Bounded Contexts und ihre Beziehungen. Kanten zeigen vom Upstream (dessen Modell gilt) zum Downstream. Gestrichelte Kanten sind Annahmen. Begriffe siehe `glossary.md`, Details je Kontext siehe `domain/bounded-contexts/`.

## Kontexte

| ID | Bounded Context | Subdomäne | Art | Datei | Status |
|---|---|---|---|---|---|
| BC-001 | Bestellwesen | SD-001 | Core | [BC-001-bestellwesen.md](domain/bounded-contexts/BC-001-bestellwesen.md) | reviewed |
| BC-002 | Versand | SD-002 | Supporting | [BC-002-versand.md](domain/bounded-contexts/BC-002-versand.md) | reviewed |
| BC-003 | Benutzerkonto | SD-003 | Generic | [BC-003-benutzerkonto.md](domain/bounded-contexts/BC-003-benutzerkonto.md) | draft |
| BC-090 | Zahlungsdienst | – | extern | [BC-090-zahlungsdienst.md](domain/bounded-contexts/BC-090-zahlungsdienst.md) | reviewed |

## Diagramm

```mermaid
flowchart LR
  BC001["BC-001 Bestellwesen<br/>Core"]:::core
  BC002["BC-002 Versand<br/>Supporting"]:::supporting
  BC003["BC-003 Benutzerkonto<br/>Generic"]:::generic
  BC090["BC-090 Zahlungsdienst<br/>extern"]:::extern

  BC001 -- "CM-001 · U: OHS/PL · D: Conformist" --> BC002
  BC003 -. "CM-002 · D: Conformist (assumed)" .-> BC001
  BC090 -- "CM-003 · D: ACL" --> BC001

  classDef core stroke-width:3px
  classDef supporting stroke-width:1px
  classDef generic stroke-width:1px,opacity:0.7
  classDef extern stroke-dasharray:5 5
```

## Beziehungen

| ID | Upstream | Downstream | Muster | Schnittstellen | Begründung | Team | Status / Confidence |
|---|---|---|---|---|---|---|---|
| CM-001 | BC-001 Bestellwesen | BC-002 Versand | U: Open Host Service, Published Language · D: Conformist | IF-003, IF-004 | Bestellwesen definiert *Auftrag*, Versand übernimmt es unverändert. Weitere Abnehmer geplant (Vision 5.1) | angenommen: ein Team | reviewed / assumed |
| CM-003 | BC-090 Zahlungsdienst (extern) | BC-001 Bestellwesen | D: Anti-Corruption Layer | IF-007 | Fremdes Modell, nicht beeinflussbar. Bestellwesen übersetzt in *Zahlung* (TERM-012) | bekannt: Fremdanbieter | reviewed / confirmed |

## Externe Kontexte

| ID | System | Wer verantwortet es | Modell beeinflussbar? | Beziehungen |
|---|---|---|---|---|
| BC-090 | Zahlungsdienst | Fremdanbieter | nein | CM-003 |

## Teams und Zuständigkeit

Nur ausfüllen, wenn bekannt. Sonst: "Unbekannt. Annahme: ein Team für alle Kontexte (Q-021)."
````

**Musterangabe:** Seitenbezogene Muster mit `U:` und `D:`, beidseitige Muster (Partnership, Shared Kernel, Separate Ways) ohne Präfix, Upstream und Downstream dann in beliebiger Reihenfolge mit Richtung `↔`.

## domain/subdomains.md

```markdown
---
id: SUBDOMAINS
status: draft
source: [Schritt 5, Runde 2]
confidence: assumed
links: [CONTEXT-MAP, BC-001, BC-002, BC-003]
---
# Subdomänen

Problemraum der Fachseite, eingeordnet nach Core (Wettbewerbsvorteil), Supporting (nötig, speziell, kein Vorteil) und Generic (Standard, zukaufbar).

## Übersicht

| ID | Subdomäne | Art | Bounded Contexts | Status |
|---|---|---|---|---|
| SD-001 | Bestellwesen | Core | BC-001 | reviewed |
| SD-002 | Versand | Supporting | BC-002 | reviewed |
| SD-003 | Benutzerkonto | Generic | BC-003 | draft |

## SD-001 Bestellwesen

- **Art:** Core
- **Beschreibung:** Was die Fachseite in diesem Bereich tut, in ein bis zwei Sätzen.
- **Begründung:** Differenzierung (Vision 2.1: ...), Komplexität (RULE-001 bis RULE-006), nicht als Standard erhältlich.
- **Bounded Contexts:** BC-001
- **Konsequenz:** eigene Entwicklung, höchste Sorgfalt bei Features und BDD-Specs, zuerst in die Roadmap
- **Quelle / Status / Confidence:** Vision 2.1, RE Runde 2 / reviewed / confirmed
```

## domain/bounded-contexts/BC-<nr>-<kurzname>.md

Eine Datei je Bounded Context, auch für externe Kontexte. Löst den Abschnitt in `bc-candidates.md` ab, übernimmt dessen Felder und ergänzt Subdomäne, Sprache und Beziehungen. Dateiname: ID plus Kurzname in Kleinbuchstaben, Umlaute ausgeschrieben.

`domain/bounded-contexts/BC-001-bestellwesen.md`:

```markdown
---
id: BC-001
status: draft            # draft | reviewed | approved | blocked
source: [bc-candidates.md, Schritt 5]
confidence: assumed
links: [SD-001, CM-001, CM-003, IF-003, IF-004, IF-007, PROC-001]
---
# BC-001 Bestellwesen

Fachlicher Zuschnitt, kein technischer Service. Beziehungen im Überblick siehe `context-map.md`.

## Verantwortung

Was dieser Kontext entscheidet und verantwortet, in zwei bis drei Sätzen. Was er ausdrücklich nicht tut.

## Einordnung

- **Subdomäne:** SD-001 Bestellwesen (Core)
- **Zuständigkeit:** unbekannt (Annahme ein Team, Q-021)

## Sprache

- **Kernbegriffe:** TERM-001 Auftrag, TERM-003 Position, TERM-012 Zahlung
- **Entsprechungen in anderen Kontexten:** *Auftrag* heißt in BC-002 *Sendung* (TERM-020)

## Modell

- **Prozesse / Events:** PROC-001, EV-001 bis EV-012
- **Aggregates:** Auftrag (Positionen, Status, Gesamtwert)
- **Regeln:** RULE-001 bis RULE-006
- **Read Models:** RM-001, RM-002

## Beziehungen und Schnittstellen

| Beziehung | Rolle dieses Kontexts | Gegenüber | Muster | Schnittstellen |
|---|---|---|---|---|
| CM-001 | Upstream | BC-002 Versand | Open Host Service, Published Language | IF-003, IF-004 |
| CM-003 | Downstream | BC-090 Zahlungsdienst (extern) | Anti-Corruption Layer | IF-007 |

## Grenze

- **Begründung:** (aus bc-candidates.md übernommen, ergänzt)
- **Verworfene Alternative:** ... Dagegen: ... (Entscheidung Runde 1)

## Status

- **Quelle / Status / Confidence:** Schritt 3 Runde 5, Schritt 5 / reviewed / confirmed
```

`domain/bounded-contexts/BC-090-zahlungsdienst.md` (extern, verkürzt):

```markdown
---
id: BC-090
status: reviewed
source: [interfaces.md, Schritt 5 Runde 1]
confidence: confirmed
links: [CM-003, IF-007]
---
# BC-090 Zahlungsdienst (extern)

- **Verantwortung:** Zahlungen abwickeln (Fremdanbieter)
- **Modell beeinflussbar:** nein
- **Beziehungen:** Upstream für BC-001 (CM-003, dort Anti-Corruption Layer)
- **Schnittstellen:** IF-007
```

Externe Kontexte bekommen IDs ab `BC-090`, damit interne Kontexte fortlaufend bleiben. Verworfene Kandidaten bekommen keine Datei, sie stehen mit Status `verworfen` und einem Satz Begründung in `bc-candidates.md`.

## domain/bc-candidates.md nach Schritt 5

```markdown
---
id: BC-CANDIDATES
status: reviewed
source: [Schritt 3, Schritt 5]
confidence: confirmed
links: [BC-001, BC-002]
---
# Bounded-Context-Kandidaten (abgelöst)

Ab Schritt 5 abgelöst durch die Kontextdateien in `bounded-contexts/`. Ältere Fassungen in der Git-Historie.

| ID | Kandidat | Ergebnis Schritt 5 |
|---|---|---|
| BC-001 | Bestellwesen | → `bounded-contexts/BC-001-bestellwesen.md` (bestätigt) |
| BC-004 | Lager | verworfen, aufgegangen in BC-002 (Runde 1) |
```

## domain/interfaces.md nach Schritt 5

Neue Spalte `Beziehung (CM)`. Sonst unverändert.

```markdown
| ID | Von BC | Nach BC / System | Gegenstand (Events/Daten) | Art (synchron/asynchron, bekannt?) | Beziehung (CM) | Status |
|---|---|---|---|---|---|---|
| IF-003 | BC-002 Versand | BC-001 Bestellwesen | Auftragsdaten für die Sendung | direkt lesen | CM-001 | reviewed |
```

## open-questions.md

Wie in Schritt 3. In `Betrifft` stehen `BC`-, `SD`- oder `CM`-IDs. Fragen ohne DDD-Jargon.

```markdown
| Q-021 | Werden Bestellwesen und Versand vom selben Team entwickelt? | Kunde | Ja, ein Team | CM-001 | offen | |
```

## _state/context-mapping.yaml

```yaml
schritt5: in_arbeit          # in_arbeit | abgeschlossen
runde: 3
rundenstatus:
  1: reviewed
  2: reviewed
  3: in_arbeit
  4: offen
aktuelle_frage:
  thema: "Richtung zwischen BC-001 und BC-002"
  anlass: [IF-004, IF-005]
  nachfragen_gestellt: 1     # höchstens 2 je Thema
frageschlange:               # intern, nach Wirkung sortiert, nicht dem RE zeigen
  - {thema: "Zahlungsdienst: ACL?", anlass: [IF-007], art: extern}
  - {thema: "Rein lesende Beziehungen", anlass: [IF-002, IF-006], art: sammelvorschlag}
kontexte:                    # Ergebnis Runde 1
  - {bc: BC-001, name: Bestellwesen, ergebnis: bestaetigt}
  - {bc: BC-004, name: Lager, ergebnis: verworfen, grund: "aufgegangen in BC-002"}
  - {bc: BC-090, name: Zahlungsdienst, ergebnis: extern_neu}
subdomaenen:                 # Entwurf Runde 2 (nach Freigabe in subdomains.md)
  - {sd: SD-001, name: Bestellwesen, art: core, bc: [BC-001], confidence: confirmed}
beziehungen:                 # Entwurf Runde 3
  - id: CM-001
    upstream: BC-001
    downstream: BC-002
    muster_u: [open_host_service, published_language]
    muster_d: [conformist]
    beidseitig: null         # partnership | shared_kernel | separate_ways
    schnittstellen: [IF-003, IF-004]
    begruendung: "Bestellwesen definiert Auftrag, Versand übernimmt unverändert"
    team: angenommen
    confidence: assumed
folgeaenderungen:            # Grenzänderungen mit Wirkung auf Schritt 3 und 4
  - {aenderung: "BC-004 in BC-002", betrifft: [EV-030, RULE-009, TERM-022], stand: offen}
offene_fragen: [Q-021]
entscheidungen:
  - datum: 2026-11-27
    runde: 1
    entscheidung: "BC-004 Lager geht in BC-002 Versand auf"
    bezug: [BC-002, BC-004]
zwischenstand: |
  Freitext: aktuelle Zusammenfassung, noch nicht geschriebene Änderungen
```
