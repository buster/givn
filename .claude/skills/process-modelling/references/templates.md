# Vorlagen für die Knowledge DB (Schritt 3)

Alle Records liegen unter `knowledge/`; der laufende Dialog bleibt im Sitzungskontext. Jeder Record trägt `id`, `type`, `title`, `description`, `owner`, `status`, `confidence` und typisierte Beziehungen als `[[Ziel-ID]]`-Wikilinks. Es gibt keine konsolidierten Sammeldateien und keine `Definition`-Records: Datenfelder und Wertebereiche gehören zum `Term`.

## Record-Konvention

```yaml
id: PROC-003
type: Process
title: Beispielprozess
description: Ein Satz, der den Record erklärt.
owner: kokomo
status: draft            # draft | reviewed | approved | deprecated
confidence: assumed      # confirmed | assumed
context: "[[BC-002]]"
trigger: ["[[EV-014]]"]      # nur Start-Events; leer, wenn ein Command den Prozess startet
```

## eventstorming/big-picture.yaml

Vom Skript `scripts/svg_to_es.py` aus dem SVG-Export erzeugt (Events, Akteure, Systeme, Daten, Bereiche, Zeilen, `next` aus den Pfeilen). Nicht von Hand ändern, bei Bedarf neu erzeugen. `knowledge/eventstorming/` ist ein Eingangsordner, keine Record-Sammlung.

## events/EV-<nr>-<slug>.md

```markdown
---
id: EV-001
type: Event
title: Bestellung aufgegeben
description: Eine Bestellung wurde vom Kunden aufgegeben.
owner: kokomo
status: draft
confidence: assumed
process: "[[PROC-001]]"
data: ["[[TERM-001]]"]      # nur Term-Wikilinks
next: ["[[EV-002]]"]
---
Fachliche Erläuterung; Grundlage aus dem Big Picture (z. B. Board-Event, Q-003).
```

## commands/CMD-<nr>-<slug>.md

`process` verweist auf den zugehörigen `Process`; nur der `Process` trägt `context`.

```markdown
---
id: CMD-001
type: Command
title: Bestellung aufgeben
description: Kunde gibt eine Bestellung auf.
owner: kokomo
status: draft
confidence: assumed
actor: "[[ACT-001]]"
process: "[[PROC-001]]"
produces: ["[[EV-001]]"]
---
Fachliche Erläuterung, Auslöser und Voraussetzungen.
```

## policies/POL-<nr>-<slug>.md

`process` verweist auf den zugehörigen `Process`, `trigger` nennt nur `Event`-Records, `result` nur `Command`-Records. Die Policy führt keine eigene `rules`-Liste; die Regeln verweisen über `Rule.constrains` auf die Policy.

```markdown
---
id: POL-001
type: Policy
title: Bei Bestellung Zahlung anfordern
description: Nach Bestellung wird die Zahlung automatisch angefordert.
owner: kokomo
status: draft
confidence: assumed
process: "[[PROC-001]]"
trigger: ["[[EV-001]]"]
result: ["[[CMD-002]]"]
---
Fachliche Erläuterung der Reaktion und ihrer Bedingungen.
```

## aggregates/AGG-<nr>-<slug>.md

Runde 5: ein `Aggregate`-Record je Konsistenzgrenze. Die Regeln stehen in den `Rule`-Records (`Rule.constrains`), nicht als Textkopie im Aggregate-Body.

```markdown
---
id: AGG-001
type: Aggregate
title: Bestellung
description: Einheitliche Konsistenzgrenze für Positionen und Status einer Bestellung.
owner: kokomo
status: draft
confidence: assumed
context: "[[BC-001]]"
---
Konsistenzgrenze mit Wurzel, enthaltenen Entitäten und den Invarianten, die sie zusammenhält. Die Regeltexte stehen in den verlinkten `Rule`-Records.
```

## processes/PROC-<nr>-<slug>.md

```markdown
---
id: PROC-001
type: Process
title: Bestellung abwickeln
description: Ablauf von der Bestellung bis zur Zahlung.
owner: kokomo
status: draft
confidence: assumed
context: "[[BC-001]]"
trigger: ["[[EV-014]]"]       # nur Start-Events; leer, wenn ein Command den Prozess startet
---
# PROC-001 Bestellung abwickeln

**Ziel:** Bestellung ist bestätigt und bezahlt

| Schritt | Command | Event | Policy / Regel | Akteur |
|---|---|---|---|---|
| 1 | [[CMD-001]] Bestellung aufgeben | [[EV-001]] Bestellung aufgegeben | [[POL-001]] Bei Bestellung Zahlung anfordern | [[ACT-001]] |

**Ausnahmen:** [[EV-020]] Zahlung fehlgeschlagen → [[POL-004]] ...
**Offene Punkte:** [[Q-003]]
Grundlage (Board-Event, RE-Antwort): EV-001, Q-003.
```

## actors/ACT-<nr>-<slug>.md

`Actor.tasks` entfällt; fachliche Aufgaben stehen höchstens im Body.

```markdown
---
id: ACT-001
type: Actor
title: Kunde
description: Menschliche Rolle, die Bestellungen aufgibt.
owner: kokomo
status: draft
confidence: assumed
actor_type: role          # role | system | external
represents: "[[PER-001]]"
---
Fachliche Aufgaben und Zuständigkeiten in Prosa.
```

## read-models/RM-<nr>-<slug>.md

`users` verweist nur auf `Actor`-Records.

```markdown
---
id: RM-001
type: ReadModel
title: Bestellübersicht
description: Zeigt offene Bestellungen für die Sachbearbeitung.
owner: kokomo
status: draft
confidence: assumed
users: ["[[ACT-001]]"]       # nur Actor-Wikilinks
source_events: ["[[EV-001]]"]
---
Inhalt, Entscheidung, die das Read Model stützt, und Datenherkunft.
```

## bounded-contexts/BC-<nr>-<slug>.md (Kandidat nach Schritt 3)

```markdown
---
id: BC-001
type: BoundedContext
title: Bestellwesen
description: Kandidat für den Kontext rund um Bestellungen.
owner: kokomo
status: draft
confidence: assumed
kind: internal            # internal | external
---
## Verantwortung

...

## Enthaltene Prozesse/Events

[[PROC-001]], [[EV-001]] ...

## Begründung

(Sprache, Änderungsgründe, Zuständigkeit)

## Alternative

Zusammen mit BC-002 als ein Kontext. Dagegen: ...
```

## interfaces/IF-<nr>-<slug>.md

Im Vault ist `relationship: "[[CM-*]]"` Pflicht; bis Schritt 5 bleibt die Schnittstelle Entwurf im Sitzungskontext oder trägt einen Vermerk. Ein `from`/`to` gibt es nicht.

```markdown
---
id: IF-001
type: ContextInterface
title: Auftragsdaten lesen
description: Schnittstelle zwischen Bestellwesen und Versand.
owner: kokomo
status: draft
confidence: assumed
kind: sync                # sync | async
subject: Auftragsdaten
# relationship: "[[CM-001]]"  # wird in Schritt 5 gesetzt
---
Schnittstelle zwischen den betroffenen Kontexten. `ContextInterface` führt kein `from`/`to`; ab Schritt 5 ergänzt der Skill `context-mapping` die Beziehung mit `relationship: "[[CM-*]]"`.
```

## rules/RULE-<nr>-<slug>.md

```markdown
---
id: RULE-001
type: Rule
title: Freigabegrenze
description: Aufträge über dem Grenzwert benötigen eine zweite Freigabe.
owner: kokomo
status: draft
confidence: assumed
context: "[[BC-001]]"
constrains: ["[[CMD-004]]", "[[POL-002]]"]
---
- **Auslöser:** [[CMD-004]] Auftrag freigeben
- **Bedingung:** Auftragswert über Grenzwert
- **Ergebnis:** Zweite Freigabe durch Teamleiter nötig
- **Ausnahmen / Konflikte:** Bestandskunden? ([[Q-001]])
- **Zuständiger:** [[ACT-003]] Teamleiter pflegt die Grenze
- **Beispiel:** Auftrag über 6.000 EUR geht an den Teamleiter
- **Grundlage:** [[EV-014]], [[Q-001]] / draft / assumed
```

## terms/TERM-<nr>-<slug>.md

`Definition`-Records entfallen. Begriffe, Zustände, Datenfelder und Wertebereiche werden als `Term` geführt; Definitionen aus Schritt 4 verweisen nicht mehr auf eine separate `definitions`-Sammlung. `states` führt Lebenszyklus-Zustände, `value_range` nur ein Werteformat oder einen Wertebereich (z. B. `1..5`); Zustandsnamen stehen nicht zusätzlich in `value_range`.

```markdown
---
id: TERM-001
type: Term
title: Aktiv (Vertrag)
description: Vertrag läuft und ist nicht gekündigt.
owner: shared
status: draft
confidence: assumed
anti_terms: ["laufend"]
code_name: activeContract
context: "[[BC-001]]"
states: ["aktiv", "ruhend", "gekündigt"]
see_also: []              # nur Term-Wikilinks; gegenseitige Verweise erlaubt
---
## Definition

Vertrag läuft und ist nicht gekündigt.

## Datenfelder und Wertebereiche

| Datenfeld | Typ / Wertebereich | Pflicht | Hinweis |
|---|---|---|---|
| Vertragsstatus | aktiv, ruhend, gekündigt | ja | Zustandswerte siehe `states` |
| Pflegegrad | Ganzzahl 1 bis 5 | nein | Datenfeld mit Wertebereich (z. B. `value_range: "1..5"`) |

Grundlage: RE Runde 4, [[Q-001]].
```

## questions/Q-<nr>-<slug>.md

```markdown
---
id: Q-001
type: Question
title: Gilt die Freigabegrenze auch für Bestandskunden?
description: Offene Frage zur Freigabegrenze.
owner: shared
status: open             # open | answered | blocked
confidence: assumed
addressee: customer      # RE | customer
assumption: Ja, einheitlich 5.000 EUR.
affects: ["[[CMD-004]]", "[[POL-002]]"]
---
Frage an den Kunden, kurz und ohne DDD-Jargon.
```

## decisions/DEC-<nr>-<slug>.md

Jede vom RE getroffene Entscheidung wird als `Decision`-Record festgehalten (owner `shared`); die verknüpfte `Question` geht auf `status: answered`.

```markdown
---
id: DEC-001
type: Decision
title: Freigabegrenze gilt auch für Bestandskunden
description: Die Freigabegrenze wird einheitlich für alle Kunden angewandt.
owner: shared
status: approved
confidence: confirmed
resolves: ["[[Q-001]]"]
context: "[[BC-001]]"
affects: ["[[CMD-004]]", "[[POL-002]]"]
rationale: Einheitliche Regel, geringerer Schulungsaufwand.
options: ["einheitlich 5.000 EUR", "differenziert nach Kundengruppe"]
---
Kurze Begründung und Folgen für die betroffenen Records.
```

## evidence/EVID-<nr>-<slug>.md

Kundenantworten, Workshop-Notizen, Interviews, Dokumente und Beobachtungen werden als `Evidence`-Record abgelegt (owner `shared`); `supports` nennt die belegten Records.

```markdown
---
id: EVID-001
type: Evidence
title: Kunde bestätigt einheitliche Freigabegrenze
description: Kundenantwort zur offenen Frage der Freigabegrenze.
owner: shared
status: reviewed
confidence: confirmed
kind: customer_answer
reference: Kunde, E-Mail vom 2026-12-23
captured_at: 2026-12-23
supports: ["[[Q-001]]", "[[RULE-001]]"]
---
Kurzfassung der Antwort und ihre Bedeutung für die verknüpften Records.
```

## Dialogzustand (Sitzungskontext)

Der laufende Dialog (aktuelle Frage, Frageschlange, unbestätigte Entwürfe) bleibt im Sitzungskontext und wird nicht als Datei gespeichert. Geschrieben wird erst nach Freigabe des RE in `knowledge/`:

- dauerhafte Entscheidungen als `Decision`-Record (`knowledge/decisions/DEC-*.md`, `affects` nennt die geänderten Records),
- offene Fragen als `Question`-Record (`knowledge/questions/Q-*.md`),
- offene Änderungsvorschläge als `Feedback`-Record (`knowledge/feedback/FB-*.md`, `status: open`); nach der Klärung setzt der Skill `status` auf `resolved` oder `rejected` und trägt `resolution` ein.

Die Wiederaufnahme liest `givn knowledge status`, `draft`-Records und offene `Feedback`-Einträge mit `vaultdb`.
