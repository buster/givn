# Spezifikation Schritt 3: Process Modelling per Rückfragedialog

Status: Entwurf (MVP-Stufe 1)
Beteiligte: Requirements Engineer (RE, Sparringspartner und Freigeber) + KI-Skill `process-modelling`

## 1. Ziel

Aus dem Big-Picture-Event-Storming (vom RE nach Miro übertragen) entsteht im Dialog zwischen RE und KI ein **Prozessmodell**: Prozesse, Commands, Policies, Regelwerke, Begriffe mit Datenfeldern und Wertebereichen (`Term`), Read Models, Akteure, Bounded-Context-Kandidaten, Schnittstellen und Daten.

Die KI ist **Interviewer**, nicht Generator. Sie stellt gezielte Rückfragen, schlägt Annahmen vor und strukturiert. Der RE entscheidet.

**Ausgangslage:** Das Big Picture ist die **einzige** Event-Storming-Quelle und eine grobe Skizze mit Lücken, fehlenden Definitionen und nur angedeuteten Regelwerken. Das Process Modelling hat den Auftrag, diese Lücken zu finden und auszuspezifizieren.

## 2. Scope MVP

In Scope:
- Eingang: Big Picture als **SVG-Export aus Miro** (Frame exportieren) plus Product Vision. PDF, CSV und Fotos sind nicht Teil des Workflows (keine Farbe, keine Pfeile). Workshop-Notizen sind optional und werden nicht erwartet.
- Mechanische Umwandlung SVG → YAML durch `scripts/svg_to_es.py`, danach Plausibilitätscheck im Dialog
- Lückeninventur und Ausspezifizieren von Begriffen, Datenfeldern/Wertebereichen und Regelwerken
- Dialogische Runden 1 bis 5
- Persistenz freigegebener Ergebnisse als Records in der Knowledge DB
- Pause/Fortsetzen, Status je Artefakt, offene Kundenfragen

Nicht in Scope (spätere Iterationen):
- Weitere Eingangsformate (draw.io, PDF, CSV)
- KI-Unterstützung im Workshop selbst
- Rückkopplung aus dem SWE-Prozess
- Schritte 4 bis 8 (`Term`-Records, Context Map, Epics, Roadmap/Milestones, BDD) werden separat spezifiziert

## 3. Knowledge-DB-Struktur (Ausschnitt für Schritt 3)

```
knowledge/
  vision/VIS-*.md             Vision-Record aus dem Workshop (Eingang)
  eventstorming/
    <board>.svg                Eingang, SVG-Export aus Miro (vom RE)
    big-picture.yaml           erzeugt aus dem SVG (nie von Hand pflegen)
  processes/PROC-*.md         Prozesse mit Ablauf, `trigger` (nur Start-Events), Commands, Policies
  commands/CMD-*.md
  policies/POL-*.md
  events/EV-*.md              Events mit `data`-Verweisen nur auf `Term`-Records
  actors/ACT-*.md
  read-models/RM-*.md         `users` nur `Actor`-Records
  rules/RULE-*.md             Regelwerke mit Auslöser, Bedingung, Ergebnis, Ausnahmen, Zuständigem
  terms/TERM-*.md             Begriffe, Definitionen, Datenfelder und Wertebereiche
  bounded-contexts/BC-*.md    BC-Kandidaten mit Begründung (`kind: internal|external`)
  aggregates/AGG-*.md         Aggregate als Invarianten-Träger je Kontext (Runde 5)
  interfaces/IF-*.md          Schnittstellen zwischen BCs und zu Fremdsystemen
  questions/Q-*.md            Offene Punkte mit Adressat (RE / Kunde)
  decisions/DEC-*.md          Getroffene Entscheidungen (`resolves`, shared)
  evidence/EVID-*.md          Kundenantworten und Belege (`supports`, shared)
  feedback/FB-*.md            offene Änderungsvorschläge (`status: open`)
```

### Record-Konvention (alle Records)

```yaml
id: PROC-003
type: Process
title: Beispielprozess
description: Ein Satz, der den Record erklärt.
owner: kokomo
status: draft           # draft | reviewed | approved | deprecated
confidence: assumed     # confirmed | assumed
context: "[[BC-002]]"
trigger: ["[[EV-014]]"]
```

ID-Präfixe: `EV` Event, `CMD` Command, `POL` Policy, `RM` ReadModel, `ACT` Actor, `PROC` Process, `RULE` Rule, `TERM` Term (Begriff, Definition, Datenfelder und Wertebereiche), `BC` BoundedContext, `AGG` Aggregate, `IF` ContextInterface, `Q` Question, `DEC` Decision, `EVID` Evidence, `HS` Hotspot (nur Board/Dialog). `Definition`-Records entfallen; Datenfelder und Wertebereiche gehören zum `Term`, wobei `states` Lebenszyklus-Zustände und `value_range` nur ein Format oder einen Wertebereich trägt. `Process.trigger` ist eine Liste von Start-`Event`-Wikilinks; `Command.process`, `Policy.process` und `Event.process` verweisen auf ihren `Process`; `Process` listet weder Commands noch Policies und trägt als einziger Record `context`. `Event.data` verweist nur auf `Term`; `ReadModel.users` nur auf `Actor`. `Policy.trigger` nennt nur `Event`, `Policy.result` nur `Command`; `Rule.constrains` nennt `Command`, `Aggregate`, `Policy` oder `Rule`. `Term` und `Persona` sind `shared`; `Term.see_also` verweist nur auf `Term`.

Regel: Alles, was nicht vom RE bestätigt ist, bleibt `confidence: assumed`. Zu offenen Kundenfragen entsteht ein `Question`-Record (`knowledge/questions/Q-*.md`); betroffene Records bleiben `confidence: assumed`.

## 4. Dialogablauf

### Start

1. KI liest den Stand aus `givn knowledge status` und den Modell-Records mit `vaultdb --vault knowledge ...`; vorhandene `draft`-Records und offene `Feedback`-Einträge (`knowledge/feedback/FB-*.md`, `status: open`) zu den Modell-Records zeigen den Einstieg. Fortsetzung: KI nennt Schrittstatus, offene Themen aus dem Sitzungskontext und wartende Kundenfragen.
2. Neues Modell: KI wandelt das SVG per Skript in `big-picture.yaml`, prüft die Plausibilität (isolierte Events, fehlende Akteure, Textfehler), legt die Frageschlange an und fasst das Board in max. 10 Zeilen zusammen. Der RE korrigiert.
3. Inkrementelle Erweiterung: Existieren bereits Modell-Records und ergänzt der RE neue Prozesse, Events, Commands, Policies oder Regeln, startet die KI ohne Big-Picture-SVG aus dem vorhandenen Modell und den offenen `Feedback`-Einträgen. Sie bearbeitet nur die betroffenen Themen.
4. Der RE wählt Runde oder bestätigt den Vorschlag.

### Regeln für alle Runden

- **Frage für Frage:** Pro Nachricht genau eine Frage. Keine Fragenlisten.
- **Rückfragen einzeln und sofort:** Eine unklare oder unvollständige Antwort führt zu einer einzelnen Rückfrage, bevor das nächste Thema beginnt. Höchstens 2 Rückfragen je Thema, danach Annahme (`assumed`) und bei Bedarf `Q`.
- **Frageschlange:** Die KI führt die Themen einer Runde intern im Sitzungskontext (nach Wirkung sortiert, höchstens etwa 10 je Runde). Der RE sieht nur Fokus und Fortschritt ("Thema 3 von ca. 9"). Eine Antwort darf mehrere Themen erledigen.
- Jede Frage nennt **Anlass** (welches Event/Artefakt), **Vorschlag der KI** als Default und höchstens 3 **Antwortoptionen**. Der RE kann mit "ok" den Vorschlag übernehmen. Steuerkommandos: `ok`, `weiter`/`später`, `Kunde fragen`, `zurück`, `pause`, `Stand`.
- Antwort "weiß ich nicht / Kunde fragen" erzeugt einen `Q`-Eintrag mit Adressat Kunde, Annahme und betroffenen Artefakten. Die Arbeit läuft mit der Annahme weiter.
- Am Rundenende: Zusammenfassung des Stands, Diff zu den Artefakten, Freigabe durch den RE (`reviewed` oder `approved`).
- Die KI schreibt nur nach Rundenabschluss oder auf ausdrückliche Bitte in die Knowledge DB. Zwischenstand und Frageschlange bleiben im Sitzungskontext; erst nach Freigabe entstehen Records, dauerhafte Entscheidungen als `Decision` (`DEC-*`, `affects`), offene Fragen als `Question` (`Q-*`).
- Die KI erfindet keine Fachlichkeit. Vorschläge sind als Vorschlag gekennzeichnet.

### Runden

| Runde | Fokus | Output | Typische Prüfung durch die KI |
|---|---|---|---|
| 1 Verstehen und Lückeninventur | Eingang prüfen, Überblick, Lücken, Reihenfolge | Bereinigte Event-Records, Prozessabschnitte, Liste offener Begriffe und Regelbedarfe | Isolierte Events, fehlende Zwischenschritte, doppelte/ähnliche Events, Events nicht in Vergangenheitsform, undefinierte Begriffe, angedeutete Regelwerke |
| 2 Akteure und Auslöser | Wer löst aus, was reagiert | `actors/ACT-*.md`, Zuordnung Event ↔ Akteur/System | Events ohne Auslöser, manuell vs. automatisch, externe Systeme |
| 3 Commands, Policies und Regelwerke | Ursache und Folge, Regeln ausspezifizieren | Command- und Policy-Records je Prozess (`commands/`, `policies/`), `rules/RULE-*.md` | Reaktionen auf Fehler-/Ausnahmeevents, implizite Regeln ("immer wenn ..."), Regelcheck (Auslöser, Bedingung, Ergebnis, Ausnahmen, Zuständiger, Beispiel) |
| 4 Read Models, Daten und Begriffe | Informationsbedarf bei Entscheidungen, Datenfelder und Wertebereiche, Begriffe | `read-models/RM-*.md`, `terms/TERM-*.md`, Daten je Command | Entscheidungen ohne Datengrundlage, Daten ohne Herkunft, undefinierte Datenfelder |
| 5 Cluster und Grenzen | Aggregates, BC-Kandidaten, Interfaces | `aggregates/AGG-*.md`, `bounded-contexts/BC-*.md`, `interfaces/IF-*.md` | Begriffe mit mehreren Bedeutungen, Änderungsgründe, Teamzuständigkeiten, Kopplung |

Runden dürfen wiederholt werden. Spätere Runden können Änderungen an früheren auslösen. Die KI weist dann auf die betroffenen Artefakte hin und setzt sie auf `draft`.

## 5. Fragenkatalog und Heuristiken

Die KI nutzt diese Heuristiken, um Fragen zu bilden:

- **Definition fehlt:** Begriff, Zustand oder Datenfeld ohne Bedeutung.
- **Regelwerk angedeutet:** Berechnung, Prüfung oder Auswahl ohne beschriebene Regel.
- **Lücke:** Zwischen zwei Events liegt ein fachlicher Sprung.
- **Auslöser fehlt:** Event ohne Akteur, Command oder Policy.
- **Ausnahme:** Zu einem Erfolgsevent fehlt das Fehlerevent.
- **Entscheidung:** Ein Command setzt voraus, dass jemand etwas weiß oder prüft.
- **Sprachkonflikt:** Gleicher Begriff in verschiedenen Prozessabschnitten oder bei verschiedenen Akteuren.
- **Verschiedene Änderungsgründe:** Zwei Bereiche ändern sich aus unterschiedlichen Gründen oder durch verschiedene Stakeholder.
- **Daten ohne Besitzer:** Information wird gelesen, aber nirgends erzeugt.

Diese Liste ist ein Startpunkt und wird beim Test mit dem Beispielprojekt ergänzt.

## 6. Pause, Fortsetzen, Blockaden

- Der laufende Dialog (aktuelle Frage, Frageschlange, unbestätigte Entwürfe) bleibt im Sitzungskontext. Den Stand für die Wiederaufnahme liefern `givn knowledge status`, `draft`-Records und offene `Feedback`-Einträge; getroffene Entscheidungen stehen als `Decision`-Records (`DEC-*`), offene Fragen als `Question`-Records (`Q-*`).
- Der Skill kann jederzeit unterbrochen werden. Beim Wiederaufruf meldet er den Schrittstatus aus `givn knowledge status`, vorhandene `draft`-Records und Punkte, die auf den Kunden warten.
- Offene `Feedback`-Einträge zu Modell-Records klärt die KI beim Start mit dem RE; nach Freigabe setzt sie `FB.status` auf `resolved` oder `rejected` mit `resolution`.
- Eine Runde gilt als **abgeschlossen**, wenn der RE sie freigibt. Offene Kundenfragen blockieren die Runde nicht, wenn eine Annahme vorliegt. Betroffene Artefakte behalten `confidence: assumed`.
- Auf Wunsch erzeugt der Skill aus den `Question`-Records (`knowledge/questions/Q-*.md`) eine **Fragenliste für den Kunden** (kurz, verständlich, ohne DDD-Jargon, mit Kontext je Frage).

## 7. Definition of Done für Schritt 3

- Alle Events aus dem Big Picture sind einem Prozess, einem Akteur oder System und einer Reihenfolge zugeordnet.
- Alle im Big Picture angedeuteten Regelwerke sind als `Rule`-Records (`knowledge/rules/RULE-*.md`) ausspezifiziert oder als Annahme mit `Q` markiert.
- Alle fachlich relevanten Begriffe, Datenfelder und Wertebereiche sind in `Term`-Records (`knowledge/terms/TERM-*.md`) festgehalten oder mit einem `Q` erfasst.
- Zu jedem Prozess existieren Commands und Policies, soweit fachlich relevant. Jedes Aggregat hat einen `Aggregate`-Record (`knowledge/aggregates/AGG-*.md`).
- Getroffene Entscheidungen stehen als `Decision`-Records (`knowledge/decisions/DEC-*.md`); verknüpfte `Question`-Records sind `answered`. Belege aus Kundenantworten oder Workshops stehen als `Evidence`-Records (`knowledge/evidence/EVID-*.md`).
- Entscheidungsrelevante Read Models sind benannt.
- BC-Kandidaten haben eine Begründung und mindestens eine genannte Alternative.
- Schnittstellen zwischen BCs sind benannt (Art und Richtung noch ohne Context-Map-Muster, das folgt in Schritt 5).
- Alle offenen Kundenfragen sind als `Question`-Records (`knowledge/questions/Q-*.md`) mit Annahme erfasst.
- Der RE hat die Artefakte freigegeben (`reviewed` oder `approved`).

## 8. Offene Punkte (beim Test mit dem Beispielprojekt klären)

1. ~~Export-Format~~ geklärt: SVG (Farbe, Position, Pfeile). Genauigkeit des Skripts gegen weitere Boards testen (Wortumbruch, Bereichszuordnung)
2. Sticky-Schema: Farbe = Typ funktioniert über die SVG-Füllfarbe. Reihenfolge kommt aus Pfeilen, nicht aus Positionsnummern
3. Sprache der Artefakte (Deutsch, Englisch oder gemischt)
4. BDD-Format (Gherkin oder Markdown) und Konsumenten, relevant erst für Schritt 8
5. Dialogform: Ist Frage für Frage mit sofortiger Rückfrage (höchstens 2 je Thema) angenehm? Passt die Größe der Frageschlange (etwa 10 je Runde)?
6. Braucht Runde 5 einen separaten Folge-Workshop oder reicht der Dialog?
