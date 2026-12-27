# Heuristiken für Rückfragen (Schritt 3)

Nutze diese Heuristiken, um aus dem aktuellen Stand Themen für die **Frageschlange** zu bilden (sortiert nach Wirkung auf Modell und BC-Grenzen). Im Dialog wird immer nur **eine** Frage gestellt (siehe Formulierungsregeln unten). Das Big Picture ist eine grobe Skizze: Rechne mit Lücken, fehlenden Begriffsklärungen und nur angedeuteten Regelwerken.

## Runde 1: Verstehen

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Lücke | Fachlicher Sprung zwischen zwei Events | "Zwischen *Bestellung aufgegeben* (EV-003) und *Ware versendet* (EV-004) fehlt etwas. Vorschlag: *Zahlung geprüft* und *Ware kommissioniert*. Passt das?" |
| Duplikat | Ähnliche Namen | "EV-007 *Auftrag angelegt* und EV-012 *Bestellung erfasst*: dasselbe oder verschieden?" |
| Zeitform | Event nicht in Vergangenheit | "EV-009 *Rechnung erstellen* ist ein Command. Welches Event meinst du, *Rechnung erstellt*?" |
| Reihenfolge | Parallel oder sequenziell unklar | "Passieren EV-005 und EV-006 nacheinander oder unabhängig?" |
| Hotspot | Offene Frage auf dem Board | "HS-002: Wer entscheidet bei Streitfall? Wurde das im Workshop geklärt?" |
| Eingang unsicher | Isoliertes Event ohne Pfeil, Wortumbruch-Fehler, unsichere Bereichszuordnung (Hinweise des SVG-Skripts) | "EV-040 hat keinen Pfeil. Gehört es hinter EV-012, oder steht es für sich?" |
| `Term` fehlt | Begriff, Zustand oder Datenfeld ohne Bedeutung | "Was genau heißt *aktiv* bei einem Vertrag? Vorschlag: Vertrag läuft und ist nicht gekündigt." |
| Regelwerk angedeutet | Event oder Sticky setzt eine Berechnung, Prüfung oder Auswahl voraus, die nirgends beschrieben ist | "EV-014 *Konflikt erkannt*: Nach welcher Regel wird ein Konflikt erkannt und wer löst ihn auf?" |

## Runde 2: Akteure und Auslöser

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Auslöser fehlt | Event ohne Akteur/Command/Policy | "Wer oder was löst EV-011 aus?" |
| Manuell/automatisch | Unklar, ob Mensch oder System | "Passiert *Rechnung versendet* automatisch oder manuell?" |
| Externes System | Hinweis auf Fremdsystem | "Kommt *Bonitätsprüfung* aus einem externen System? Welches, und wie wird es angebunden?" |
| Rolle | Mehrere Rollen für ähnliche Aufgaben | "Dürfen Sachbearbeiter und Teamleiter beide freigeben?" |

## Runde 3: Commands und Policies

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Ausnahme | Erfolgsevent ohne Fehlerevent | "Was passiert, wenn *Zahlung* fehlschlägt? Gibt es ein Event dafür?" |
| Implizite Regel | "immer wenn", "dann automatisch" | "Du sagst 'dann geht automatisch eine Mail raus': Policy *Bei Auftragsbestätigung Mail senden*?" |
| Voraussetzung | Command setzt Prüfung voraus | "Was muss zutreffen, damit *Auftrag freigeben* möglich ist?" |
| Frist/Zeit | Zeitbezogene Auslöser | "Gibt es Fristen oder Zeitauslöser, z. B. Erinnerung nach 14 Tagen?" |
| Regel ausspezifizieren | Regel nur dem Namen nach bekannt | Siehe Regelcheck unten, ein Bestandteil pro Frage |

## Runde 4: Read Models und Daten

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Entscheidung ohne Daten | Command braucht Wissen | "Was muss der Sachbearbeiter sehen, bevor er *Auftrag freigeben* ausführt?" |
| Daten ohne Herkunft | Wird gelesen, nirgends erzeugt | "RM-003 zeigt *Lieferstatus*. Wo entsteht diese Information?" |
| Daten ohne Besitzer | Mehrere Prozesse ändern dieselben Daten | "Wer darf *Kundenadresse* ändern, Vertrieb, Buchhaltung oder beide?" |
| Berechtigung | Sichtbarkeit unklar | "Dürfen alle Rollen das Read Model sehen?" |
| Datenfeld undefiniert | Feld auf einem Daten-Sticky ohne Typ, Pflicht, Wertebereich | "Das Feld *Pflegeanspruch*: Freitext oder feste Auswahl? Vorschlag: Freitext." |

## Runde 5: Cluster und Grenzen

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Sprachkonflikt | Gleicher Begriff, verschiedene Bedeutung | "*Kunde* in Vertrieb und Buchhaltung: gleich oder verschieden? Vorschlag: zwei BCs mit eigener Sicht." |
| Änderungsgrund | Bereiche ändern sich aus verschiedenen Gründen | "Ändern sich Preislogik und Katalogpflege aus verschiedenen Gründen oder durch dieselbe Abteilung?" |
| Zuständigkeit | Verschiedene Teams/Abteilungen | "Wer ist fachlich für Zahlungsabwicklung zuständig? Dieselbe Abteilung wie für Bestellungen?" |
| Konsistenz | Was muss sofort konsistent sein | "Muss *Bestand reduziert* in derselben Transaktion wie *Bestellung bestätigt* passieren, oder darf es kurz verzögert sein?" |
| Kopplung | Viele Abhängigkeiten zwischen Clustern | "Cluster A und B haben 6 gemeinsame Events. Zusammenlegen oder Schnittstelle definieren?" |
| Alternative | BC-Kandidat braucht Gegenvorschlag | "Alternative zu BC-002: Vertrieb und Angebot als ein Kontext. Was spricht dagegen?" |

## Regelcheck (Regelwerke ausspezifizieren)

Eine Regel (`RULE`) gilt als ausspezifiziert, wenn diese Bestandteile benannt sind. Frage sie **nacheinander, je eine Frage**, und überspringe, was schon bekannt ist:

1. Auslöser: Wann greift die Regel?
2. Bedingung: Was muss zutreffen?
3. Ergebnis: Was passiert, was wird berechnet oder entschieden?
4. Ausnahmen und Konflikte: Was gilt, wenn Regeln oder Quellen sich widersprechen?
5. Zuständiger: Wer pflegt oder entscheidet die Regel (Mensch, System, Kunde)?
6. Beispiel: Ein konkreter Fall, der die Regel bestätigt.

Mehr als diese Bestandteile braucht es im Process Modelling nicht. Feinheiten (Szenarien, Grenzwerte) folgen in Schritt 8.

## Formulierungsregeln

- **Eine Nachricht, eine Frage, ein Thema.** Keine Doppelfragen, keine Fragenlisten, keine versteckten Zusatzfragen.
- **Rückfragen zu einer Antwort einzeln und sofort**, höchstens 2 je Thema, dann Annahme plus `Q`.
- Den Default-Vorschlag so formulieren, dass "ok" reicht. Optionen höchstens 3.
- Keine DDD-Begriffe in Fragen, die an den Kunden weitergegeben werden.
- Fragen, die sich aus vorhandenen Artefakten beantworten lassen, nicht stellen.
