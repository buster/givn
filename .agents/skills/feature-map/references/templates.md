# Vorlagen (Schritte 6 und 7)

Alle Dateien liegen unter `knowledge/`. Die Beispiele sind neutral und gehören zu keinem Projekt.

## features/F-<nr>-<kurzname>/F-<nr>-<kurzname>.md

Ein Ordner je Feature. Die Feature-Datei ist führend für Inhalt, Strategie, Stufen, Abhängigkeiten und Release je Stufe. Der Spezifikationsabschnitt legt je Stufe die Feature Story mit Gherkin-Szenarien in denselben Ordner.

`features/F-004-lieferplan/F-004-lieferplan.md`:

```markdown
---
id: F-004
status: draft            # draft | reviewed | approved | blocked
source: [Schritt 6, Schritt 7]
confidence: assumed
bc: BC-002
subdomain: SD-002
art: core                # core | supporting | generic
strategie: eigen         # eigen | eigen_einfach | standardloesung | uebergang
stufen:
  F-004.1: {release: REL-001, reihenfolge: 3, groesse: M, status: reviewed}
  F-004.2: {release: REL-002, reihenfolge: 1, groesse: M, status: draft}
  F-004.3: {release: REL-999, groesse: S, status: draft}
links: [GOAL-002, ACT-001, PROC-004, F-001, CM-001, IF-003]
---
# F-004 Lieferplan erzeugen

## Kurzbeschreibung

Der Disponent erhält aus den offenen Aufträgen einen Lieferplan für die Woche, statt ihn von Hand zusammenzustellen.

## Nutzer und Ziele

- **Nutzer:** ACT-001 Disponent
- **Ziele:** GOAL-002 *Liefertermine verlässlich zusagen*

## Einordnung

- **Bounded Context:** BC-002 Versand
- **Subdomäne:** SD-002 Versand (Core)
- **Strategie:** eigen. Begründung: Kernnutzen laut Vision 2.2, komplexes Regelwerk (RULE-010 bis RULE-016).

## Modell

- **Prozesse:** PROC-004
- **Commands / Policies:** CMD-010 Lieferplan erzeugen, CMD-011 Lieferung verschieben, POL-006 Plan neu berechnen bei Auftragsänderung
- **Events:** EV-020 bis EV-024
- **Read Models:** RM-005 Wochenplan
- **Regeln:** RULE-010 bis RULE-016

## Ausbaustufen

| Stufe | Nutzen | Umfang | Bewusst ausgelassen | Abhängig von | Release | Größe | Risiko | Status |
|---|---|---|---|---|---|---|---|---|
| F-004.1 Grundplan | Disponent erzeugt auf Knopfdruck einen Wochenplan aus offenen Aufträgen | CMD-010, RULE-010, RULE-011, RM-005 | Verschieben, automatische Neuberechnung, Sonderfahrten | F-001.1 | REL-001 | M | fachlich: Regelwerk unvollständig (Q-030) | reviewed |
| F-004.2 Anpassen | Disponent verschiebt Lieferungen, der Plan prüft die Regeln | CMD-011, RULE-012 bis RULE-014 | automatische Neuberechnung | F-004.1 | REL-002 | M | gering | draft |
| F-004.3 Automatisch | Plan rechnet bei Auftragsänderung selbst neu | POL-006, RULE-015, RULE-016 | – | F-004.2, F-002.2 | REL-999 | S | gering | draft |

## Abhängigkeiten

- **Features:** F-001 (Aufträge, BC-001) über IF-003, CM-001
- **Übergangslösungen:** keine

## Grobe UX-Hinweise

- Wochenansicht mit Lieferungen je Tag, Knopf "Plan erzeugen"
- Verschieben per Ziehen (ab F-004.2)

## Out of Scope und Annahmen

- **Out of Scope:** Routenoptimierung (Vision 5.2, später)
- **Annahmen:** Eine Lieferung pro Auftrag (assumed, Q-031)

## Feature Stories

Platzhalter: Der Spezifikationsabschnitt ergänzt je Stufe den Verweis auf die Story-Datei.
```

**Strategie je Stufe:** Weicht eine Stufe von der Strategie des Features ab (typisch: Übergangslösung in Stufe 1), steht das in der Spalte "Umfang" mit `(Ü)` und in "Bewusst ausgelassen" die spätere Ablösung.

**Generic-Feature (verkürzt):**

```markdown
---
id: F-010
status: draft
source: [Schritt 6, Schritt 7]
confidence: assumed
bc: BC-003
subdomain: SD-003
art: generic
strategie: standardloesung
stufen:
  F-010.1: {release: REL-001, reihenfolge: 1, groesse: S, status: draft}
links: [ACT-001, PROC-001, Q-032]
---
# F-010 Anmelden

- **Kurzbeschreibung:** Nutzer melden sich mit einem bestehenden Konto an.
- **Strategie:** Standardlösung integrieren (Identitätsdienst). Welche, entscheidet der Kunde (Q-032).

| Stufe | Nutzen | Umfang | Bewusst ausgelassen | Abhängig von | Release | Größe | Risiko | Status |
|---|---|---|---|---|---|---|---|---|
| F-010.1 Anmelden | Nutzer meldet sich an und ab | Anbindung Identitätsdienst, CMD-001 | Rollen, Registrierung durch Nutzer | – | REL-001 | S | extern: Dienst noch offen | draft |
```

## roadmap/roadmap.md

```markdown
---
id: ROADMAP
status: draft
source: [Schritt 7]
confidence: assumed
links: [FEATURE-MAP, SUBDOMAINS, REL-001, REL-002, REL-999]
---
# Roadmap

Fachliche Planung in Releases. Releases sind Inhalte mit Ziel, keine Termine. Inhalt je Release siehe `feature-map.md`, Details je Feature in `features/`.

## Ziele

| ID | Ziel | Vision | Status / Confidence |
|---|---|---|---|
| GOAL-001 | Aufträge an einem Ort erfassen | 2.1 | reviewed / confirmed |
| GOAL-002 | Liefertermine verlässlich zusagen | 2.2 | reviewed / confirmed |
| GOAL-003 | Einfache Bedienung (gilt für alle Features) | 3 | reviewed / assumed |

## Strategie je Subdomäne

| Subdomäne | Art | Strategie | Konsequenz für die Planung |
|---|---|---|---|
| SD-002 Versand | Core | eigen | früh ins MVP, mehrere Ausbaustufen, höchste Sorgfalt in der Spezifikation |
| SD-001 Bestellwesen | Supporting | eigen einfach | so viel wie der Fluss braucht, wenige Stufen |
| SD-003 Benutzerkonto | Generic | Standardlösung | Anbindung im MVP, Auswahl durch den Kunden (Q-032) |

## Kriterien

Reihenfolge nach Gewicht (RE, Runde 4): 1. Ziel-Beitrag, 2. Risiko und Lernziel, 3. Abhängigkeit, 4. Aufwand. Core-Anteil als Tiebreaker.

## Releases

### REL-001 MVP

- **Ziel:** Ein Disponent plant eine Woche vom erfassten Auftrag bis zum Lieferplan.
- **Lernziel:** Verstehen Disponenten den erzeugten Plan und vertrauen sie ihm?
- **Walking Skeleton:** PROC-001 → PROC-002 → PROC-004 → PROC-006
- **Inhalt:** F-010.1, F-001.1, F-004.1, F-006.1 (Reihenfolge siehe Feature Map)
- **Übergangslösungen:** Aufträge per Import statt Erfassungsmaske (F-001.1 (Ü))
- **Bewusst ausgelassen:** Verschieben (F-004.2), Benachrichtigungen (F-008), Auswertungen (F-009)
- **Risiken:** Regelwerk der Lieferplanung unvollständig (Q-030)
- **Status / Confidence:** reviewed / assumed

### REL-002

- **Ziel:** Der Plan lässt sich im Alltag anpassen.
- **Lernziel:** Welche Anpassungen sind häufig?
- **Inhalt:** F-004.2, F-001.2, F-008.1

### REL-999 Später

- **Inhalt:** F-004.3, Vision-Erweiterungen 5.1 bis 5.3 (ohne Ausbaustufen)

## Annahmen zur Priorisierung

- Ein Team, keine Terminvorgabe (assumed, Q-033)
```

## roadmap/feature-map.md

Wird aus den Feature-Dateien erzeugt und nie von Hand gepflegt. Bei Abweichung gelten die Feature-Dateien.

````markdown
---
id: FEATURE-MAP
status: draft
source: [Schritt 6, Schritt 7]
confidence: assumed
links: [ROADMAP, F-001, F-004, F-006, F-010]
---
# Feature Map

Spalten: Backbone (Prozesse in Nutzerreihenfolge, gruppiert nach Bounded Context). Zeilen: Releases. Zellen: Ausbaustufen. **Fett** = Core, (Ü) = Übergangslösung, (a) = Annahme.

## Map

| | BC-003 Benutzerkonto | BC-001 Bestellwesen | BC-002 Versand | BC-002 Versand |
|---|---|---|---|---|
| **Backbone** | PROC-001 Anmelden | PROC-002 Auftrag erfassen | PROC-004 Lieferplan erzeugen | PROC-006 Plan ansehen |
| **REL-001 MVP** | F-010.1 Anmelden | F-001.1 Import (Ü) | **F-004.1 Grundplan** | **F-006.1 Wochenansicht** |
| **REL-002** | | F-001.2 Erfassungsmaske | **F-004.2 Anpassen** | |
| **REL-999 später** | | | **F-004.3 Automatisch** | F-006.2 Export (a) |

## Features

| ID | Feature | BC | Art | Strategie | Stufen | Status |
|---|---|---|---|---|---|---|
| F-001 | Aufträge erfassen | BC-001 | Supporting | eigen einfach | 2 | reviewed |
| F-004 | Lieferplan erzeugen | BC-002 | Core | eigen | 3 | reviewed |
| F-010 | Anmelden | BC-003 | Generic | Standardlösung | 1 | draft |

## Abhängigkeiten

```mermaid
flowchart LR
  subgraph REL001["REL-001 MVP"]
    F010_1["F-010.1 Anmelden"]:::generic
    F001_1["F-001.1 Import (Ü)"]:::uebergang
    F004_1["F-004.1 Grundplan"]:::core
    F006_1["F-006.1 Wochenansicht"]:::core
  end
  subgraph REL002["REL-002"]
    F001_2["F-001.2 Erfassungsmaske"]:::supporting
    F004_2["F-004.2 Anpassen"]:::core
  end
  F001_1 --> F004_1
  F004_1 --> F006_1
  F004_1 --> F004_2
  F001_1 --> F001_2

  classDef core stroke-width:3px
  classDef supporting stroke-width:1px
  classDef generic stroke-width:1px,opacity:0.7
  classDef uebergang stroke-dasharray:5 5
```

## Ausgeschlossen

| Command / Policy | Grund | Entscheidung |
|---|---|---|
| CMD-030 Archivieren | kein Ziel, Vision nennt es nicht | RE Runde 2 |

## Verworfen

| ID | Feature | Grund |
|---|---|---|
| F-007 | Aufträge löschen | aufgegangen in F-001 (Runde 2) |
````

## open-questions.md

Wie in den Vorschritten. In `Betrifft` stehen `F`-, `F-xxx.n`- oder `REL`-IDs. Fragen ohne DDD- und Planungsjargon.

```markdown
| Q-032 | Gibt es einen Anmeldedienst, den Sie schon nutzen und den die Anwendung verwenden soll? | Kunde | Ja, vorhandener Firmendienst | F-010 | offen | |
```

## _state/feature-map.yaml

```yaml
schritt6: in_arbeit          # in_arbeit | abgeschlossen
schritt7: offen
modus: neu                   # neu | neuplanung
runde: 3
rundenstatus:
  1: reviewed
  2: reviewed
  3: in_arbeit
  4: offen
  5: offen
aktuelle_frage:
  thema: "Ausbaustufen F-004"
  anlass: [F-004, CMD-010, POL-006]
  nachfragen_gestellt: 1     # höchstens 2 je Thema
frageschlange:               # intern, nach Wirkung sortiert, nicht dem RE zeigen
  - {thema: "Ausbaustufen F-006", anlass: [F-006], art: core}
  - {thema: "Supporting-Features mit einer Stufe", anlass: [F-001, F-008], art: sammelvorschlag}
backbone:                    # Ergebnis Runde 1, Nutzerreihenfolge
  - {proc: PROC-001, bc: BC-003, rolle: rand}
  - {proc: PROC-002, bc: BC-001, rolle: fluss}
  - {proc: PROC-004, bc: BC-002, rolle: fluss}
ziele:
  - {goal: GOAL-001, text: "Aufträge an einem Ort erfassen", vision: "2.1", confidence: confirmed}
erweiterungen: {aufnehmen: true, release: REL-999, mit_stufen: false}
features:                    # Entwurf (nach Freigabe in features/)
  - id: F-004
    titel: Lieferplan erzeugen
    bc: BC-002
    art: core
    strategie: eigen
    stufen:
      - {id: F-004.1, name: Grundplan, umfang: [CMD-010, RULE-010], abhaengig: [F-001.1], groesse: M}
kriterien: [ziel, risiko_lernziel, abhaengigkeit, aufwand]   # Runde 4, nach Gewicht
releases:                    # Entwurf Runde 4
  - {id: REL-001, name: MVP, ziel: "...", lernziel: "...", stufen: [F-010.1, F-001.1, F-004.1]}
ausgeschlossen:
  - {id: CMD-030, grund: "kein Ziel"}
befunde_vorschritte:         # fehlende Commands, Regeln, Kontexte
  - {befund: "Regel für Sonderfahrten fehlt", schritt: 3, q: Q-030}
offene_fragen: [Q-030, Q-032]
entscheidungen:
  - datum: 2026-11-27
    runde: 2
    entscheidung: "PROC-004 wird in F-001 (BC-001) und F-004 (BC-002) geteilt"
    bezug: [F-001, F-004]
zwischenstand: |
  Freitext: aktuelle Zusammenfassung, noch nicht geschriebene Änderungen
```
