# Vorlagen (Schritt 5)

Alle Dateien liegen unter `knowledge/`; der laufende Dialog bleibt im Sitzungskontext. Die Beispiele sind neutral und gehören zu keinem Projekt. Knowledge-Records tragen `id`, `type`, `title`, `description`, `owner`, `status`, `confidence` und typisierte Relationen als `[[Ziel-ID]]`-Wikilinks.

## Kontext-, Subdomänen-, Beziehungs- und Schnittstellen-Records

### bounded-contexts/BC-<nr>-<slug>.md

Ein Record je Bounded Context, auch für externe Kontexte. Übernimmt den Kandidaten aus Schritt 3 und ergänzt Subdomäne, Sprache und Beziehungen. Die Beziehungen werden nicht im BC-Record gespiegelt; sie stehen in `CM`- und `IF`-Records und werden über `vaultdb links` gelesen.

`bounded-contexts/BC-001-bestellwesen.md`:

```markdown
---
id: BC-001
type: BoundedContext
title: Bestellwesen
description: Kontext für Aufträge und deren Bearbeitung.
owner: kokomo
status: reviewed
confidence: confirmed
kind: internal          # internal | external
subdomain: "[[SD-001]]"
responsibility: Aufträge annehmen, prüfen und an die Kommissionierung übergeben.
---
# BC-001 Bestellwesen

Fachlicher Zuschnitt, kein technischer Service. Die Context Map wird aus den `CM`-Records erzeugt.

## Verantwortung

Was dieser Kontext entscheidet und verantwortet, in zwei bis drei Sätzen. Was er ausdrücklich nicht tut.

## Einordnung

- **Subdomäne:** [[SD-001]] Bestellwesen (`core`)
- **Zuständigkeit:** unbekannt (Annahme ein Team, Q-021)

## Sprache

- **Kernbegriffe:** [[TERM-001]] Auftrag, [[TERM-003]] Position, [[TERM-012]] Zahlung
- **Entsprechungen in anderen Kontexten:** *Auftrag* heißt in BC-002 *Sendung* ([[TERM-020]])

## Modell

- **Prozesse / Events:** [[PROC-001]], [[EV-001]] bis [[EV-012]]
- **Aggregates:** Auftrag (Positionen, Status, Gesamtwert)
- **Regeln:** [[RULE-001]] bis [[RULE-006]]
- **Read Models:** [[RM-001]], [[RM-002]]

## Grenze

- **Begründung:** (aus dem Kandidaten übernommen, ergänzt)
- **Verworfene Alternative:** ... Dagegen: ... (Entscheidung Runde 1)
```

`bounded-contexts/BC-090-zahlungsdienst.md` (extern, verkürzt):

```markdown
---
id: BC-090
type: BoundedContext
title: Zahlungsdienst
description: Externer Kontext für die Zahlungsabwicklung.
owner: kokomo
status: reviewed
confidence: confirmed
kind: external
responsibility: Zahlungen abwickeln (Fremdanbieter)
---
# BC-090 Zahlungsdienst (extern)

- **Modell beeinflussbar:** nein
- **Beziehungen:** Upstream oder Downstream laut `CM`-Records; Rolle und Muster stehen in der Beziehung.
```

Externe Kontexte bekommen IDs ab `BC-090` und `kind: external`, damit interne Kontexte fortlaufend bleiben. Verworfene Kandidaten bekommen keinen aktiven Record, sondern bleiben mit `status: deprecated` und einem Satz Begründung erhalten.

### subdomains/SD-<nr>-<slug>.md

`subdomains/SD-001-bestellwesen.md`:

```markdown
---
id: SD-001
type: Subdomain
title: Bestellwesen
description: Kernbereich für die Auftragsabwicklung.
owner: kokomo
status: reviewed
confidence: confirmed
kind: core              # core | supporting | generic
---
# SD-001 Bestellwesen

- **Beschreibung:** Was die Fachseite in diesem Bereich tut, in ein bis zwei Sätzen.
- **Begründung:** Differenzierung (Vision 2.1: ...), Komplexität (RULE-001 bis RULE-006), nicht als Standard erhältlich.
- **Konsequenz:** eigene Entwicklung, höchste Sorgfalt bei Epics und BDD-Specs, zuerst in die Roadmap.

Die zugeordneten Bounded Contexts werden über `BC.subdomain` gelesen; die Subdomäne spiegelt keine `contexts`-Liste.
```

`kind` ist `core`, `supporting` oder `generic`.

### context-relationships/CM-<nr>-<slug>.md

`context-relationships/CM-001-bestellwesen-versand.md`:

```markdown
---
id: CM-001
type: ContextRelationship
title: Bestellwesen liefert Aufträge an Versand
description: Versand übernimmt Auftragsdaten aus dem Bestellwesen.
owner: kokomo
status: reviewed
confidence: assumed
upstream: "[[BC-001]]"
downstream: "[[BC-002]]"
pattern: open_host_service
---
# CM-001 Bestellwesen → Versand

- **Begründung:** Bestellwesen definiert *Auftrag*, Versand übernimmt es unverändert (Conformist). Weitere Abnehmer geplant (Vision 5.1); die allgemeine Schnittstelle ist ein Open Host Service mit Published Language.
- **Grundlage Team:** angenommen: ein Team (Q-021)

`pattern` ist ein Wert aus dem Enum (`partnership`, `shared_kernel`, `customer_supplier`, `conformist`, `anticorruption_layer`, `open_host_service`, `published_language`, `separate_ways`); Richtung und Rolle stehen in `upstream`/`downstream`, die Begründung nennt Kombinationen wie Open Host Service mit Published Language. `CM` führt kein `interfaces`-Feld. Die Schnittstellen der Beziehung sind `IF`-Records mit `relationship: "[[CM-001]]"`.
```

Beidseitige Muster (Partnership, Shared Kernel, Separate Ways) stehen als eigener Enum-Wert im `pattern`; Upstream und Downstream sind dann in beliebiger Reihenfolge mit Richtung `↔` angegeben. Externe Bounded Contexts (`kind: external`) führen kein `subdomain`.

### interfaces/IF-<nr>-<slug>.md

`interfaces/IF-003-auftragsdaten-lesen.md`:

```markdown
---
id: IF-003
type: ContextInterface
title: Auftragsdaten lesen
description: Versand liest Auftragsdaten aus dem Bestellwesen.
owner: kokomo
status: reviewed
confidence: confirmed
relationship: "[[CM-001]]"
kind: sync              # sync | async
subject: Auftragsdaten
---
# IF-003 Auftragsdaten lesen

Schnittstelle zu [[CM-001]]; Upstream und Downstream stehen in der Beziehung. `IF` führt kein `from`/`to`.
```

### Context Map (generierte Sicht)

Die Context Map ist keine eigene Record-Datei. Sie wird aus `BC`, `SD`, `CM` und `IF` erzeugt und im Chat gehalten.

````markdown
# Context Map

Strategische Sicht auf die Bounded Contexts und ihre Beziehungen. Kanten zeigen vom Upstream (dessen Modell gilt) zum Downstream. Gestrichelte Kanten sind Annahmen.

## Kontexte

| ID | Bounded Context | Subdomäne | Art | Status |
|---|---|---|---|---|
| BC-001 | Bestellwesen | SD-001 | Core | reviewed |
| BC-002 | Versand | SD-002 | Supporting | reviewed |
| BC-003 | Benutzerkonto | SD-003 | Generic | draft |
| BC-090 | Zahlungsdienst | – | extern | reviewed |

## Diagramm

```mermaid
flowchart LR
  BC001["BC-001 Bestellwesen<br/>Core"]:::core
  BC002["BC-002 Versand<br/>Supporting"]:::supporting
  BC003["BC-003 Benutzerkonto<br/>Generic"]:::generic
  BC090["BC-090 Zahlungsdienst<br/>extern"]:::extern

  BC001 -- "CM-001 · open_host_service" --> BC002
  BC003 -. "CM-002 · conformist (assumed)" .-> BC001
  BC090 -- "CM-003 · anticorruption_layer" --> BC001

  classDef core stroke-width:3px
  classDef supporting stroke-width:1px
  classDef generic stroke-width:1px,opacity:0.7
  classDef extern stroke-dasharray:5 5
```

## Beziehungen

Die Spalte Schnittstellen wird aus den `IF`-Records gelesen (`IF.relationship`), nicht aus einem Feld der `CM`-Records.

| ID | Upstream | Downstream | Muster | Schnittstellen | Begründung | Team | Status / Confidence |
|---|---|---|---|---|---|---|---|
| CM-001 | BC-001 Bestellwesen | BC-002 Versand | open_host_service | IF-003, IF-004 | Bestellwesen definiert *Auftrag*, Versand übernimmt es unverändert. Weitere Abnehmer geplant (Vision 5.1) | angenommen: ein Team | reviewed / assumed |
| CM-003 | BC-090 Zahlungsdienst (extern) | BC-001 Bestellwesen | anticorruption_layer | IF-007 | Fremdes Modell, nicht beeinflussbar. Bestellwesen übersetzt in *Zahlung* (TERM-012) | bekannt: Fremdanbieter | reviewed / confirmed |

## Externe Kontexte

| ID | System | Wer verantwortet es | Modell beeinflussbar? | Beziehungen |
|---|---|---|---|---|
| BC-090 | Zahlungsdienst | Fremdanbieter | nein | CM-003 |

## Teams und Zuständigkeit

Nur ausfüllen, wenn bekannt. Sonst: "Unbekannt. Annahme: ein Team für alle Kontexte (Q-021)."
````

## questions/Q-<nr>-<slug>.md

```markdown
---
id: Q-021
type: Question
title: Werden Bestellwesen und Versand vom selben Team entwickelt?
description: Offene Frage zur Teamzuständigkeit für CM-001.
owner: shared
status: open
confidence: assumed
addressee: customer
assumption: Ein Team entwickelt beide Kontexte.
affects: ["[[CM-001]]"]
---
Frage an den Kunden, ohne DDD-Jargon formulieren.
```

## decisions/DEC-<nr>-<slug>.md (Auszug)

```markdown
---
id: DEC-004
type: Decision
title: BC-004 geht in BC-002 auf
resolves: []
affects: ["[[BC-001]]", "[[CM-001]]"]
---
Begründung, verworfene Alternative und Folgen für die betroffenen Records.
```

## Dialogzustand (Sitzungskontext)

Der laufende Dialog (aktuelle Frage, Frageschlange, Kontextliste, Subdomänen- und Beziehungsentwürfe, unbestätigte Änderungen) bleibt im Sitzungskontext und wird nicht als Datei gespeichert. Geschrieben wird erst nach Freigabe des RE in `knowledge/`:

- dauerhafte Entscheidungen als `Decision`-Records (`decisions/DEC-*.md`, `affects` nennt die geänderten Records),
- offene Fragen als `Question`-Records (`questions/Q-*.md`),
- offene Änderungsvorschläge als `Feedback`-Records (`feedback/FB-*.md`, `status: open`); nach der Klärung setzt der Skill `status` auf `resolved` oder `rejected` und trägt `resolution` ein.

Die Wiederaufnahme liest `givn knowledge status`, `draft`-Records und offene `Feedback`-Einträge mit `vaultdb`. Im Änderungsmodus setzt der Skill betroffene nachgelagerte Records nach Freigabe auf `status: draft`.
