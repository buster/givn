# Heuristiken (Schritt 5)

Nutze diese Heuristiken, um aus dem Eingang Themen für die **Frageschlange** zu bilden. Sortierung nach Wirkung: Grenzänderungen zuerst, dann Core-Einordnung, dann gegenseitige Abhängigkeiten, dann übrige Beziehungen, zuletzt Sammelvorschläge. Im Dialog wird immer nur **eine** Frage gestellt.

## Analyse beim Start

**Quellen**, in dieser Reihenfolge:

1. `bounded-contexts/BC-*.md` (Kandidaten, Begründung, Alternative)
2. `interfaces/IF-*.md` (Gegenstand und Art je Schnittstelle)
3. `terms/TERM-*.md` (Kontextfeld, Homonyme, Entsprechungen zwischen Kontexten)
4. `processes/PROC-*.md`, `commands/CMD-*.md`, `policies/POL-*.md`, `events/EV-*.md`, `rules/RULE-*.md`, `read-models/RM-*.md`, `actors/ACT-*.md` (Fremdsysteme, Regeln über Grenzen)
5. `vision/` (Ziele, Differenzierung, Erweiterungen, Scope-Grenzen)
6. `questions/Q-*.md` und Entscheidungen (`decisions/DEC-*.md`) der Vorschritte

Je Kontextpaar mit Schnittstelle festhalten: Schnittstellen (IDs), Aufrufrichtung, Datenflussrichtung, vermutete Upstream-Richtung, Übersetzungsbedarf (verschiedene Begriffe für dasselbe Ding in den `Term`-Records).

## Runde 1: Kontexte bestätigen

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Offene Alternative | Kandidat mit Alternative ohne Entscheidung des RE | "BC-002 und BC-003 könnten ein Kontext sein (Alternative aus Schritt 3). Getrennt lassen? Vorschlag: ja, weil eigene Sprache (TERM-010 vs. TERM-014)." |
| Bestätigung | Kandidat mit Entscheidung, ohne Befund | Sammelvorschlag: "BC-001, BC-004 übernehme ich unverändert als Bounded Context. Passt das?" |
| Homonym über Grenze passt | `Term`-Records trennen ein Wort in zwei Kontexte, die zwei BCs entsprechen | kein Thema, bestätigt die Grenze |
| Homonym im selben Kontext | `Term`-Records trennen ein Wort, beide Bedeutungen im selben BC | "*Kunde* hat in BC-002 zwei Bedeutungen. Ist BC-002 zu groß? Vorschlag: ..." |
| Kontext ohne eigene Sprache | Kein `Term` hat diesen Kontext | "BC-005 hat keinen eigenen Begriff. Eigener Kontext oder Teil von BC-004?" |
| Zu großer Kontext | Viele Prozesse, mehrere unabhängige Aggregates, Regeln ohne gemeinsame Begriffe | "BC-003 enthält 6 Prozesse und 3 Aggregates ohne gemeinsame Regel. Teilen entlang ...?" |
| Zu kleiner Kontext | Ein Aggregate ohne eigene Regeln, nur gelesen, ändert sich nie allein | "BC-006 hat nur Stammdaten ohne eigene Regel. Zu BC-004 legen?" |
| Fremdsystem fehlt | Externes System in einem `IF`- oder `ACT`-Record ohne Kontext | Sammelvorschlag: "Externe Kontexte: Zahlungsdienst, Altsystem ERP. Passt das?" |
| Zuständigkeit | Team oder Organisationseinheit für einen Kontext bekannt (Vision, Kunde) | nur fragen, wenn Hinweise da sind: "Wird BC-003 vom selben Team gebaut wie BC-002? Vorschlag: unbekannt, Annahme ein Team." |

Folgen einer Grenzänderung immer als Übersicht zeigen: verschobene Events, Regeln, Read Models, Schnittstellen, betroffene `TERM`-Kontexte.

## Runde 2: Subdomänen

### Prüffragen zur Einordnung

| Prüffrage | Core | Supporting | Generic |
|---|---|---|---|
| Unterscheidet es das Produkt vom Wettbewerb (Vision: Nutzen, Differenzierung)? | ja | nein | nein |
| Ist die Fachlogik komplex (viele Regeln, Ausnahmen, Berechnungen)? | meist ja | eher nein | egal |
| Gibt es das als Standard, Produkt oder Dienst zu kaufen? | nein | nein, zu speziell | ja |
| Konsequenz | eigene Entwicklung, höchste Sorgfalt bei Epics und Specs, zuerst in die Roadmap | eigene Entwicklung, einfach halten | Standardlösung oder Zukauf prüfen |

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Core aus der Vision | Vision-Ziel oder Differenzierung hängt an diesem Kontext | "Die Vision stellt *automatische Terminplanung* als Nutzen heraus (Abschnitt 2.2). Core ist SD-002 Planung? Vorschlag: ja." |
| Generic offensichtlich | Benutzerkonto, Anmeldung, Benachrichtigung, Zahlung, Dokumentablage | Sammelvorschlag: "Generic: SD-005 Benutzerkonto, SD-006 Benachrichtigung. Passt das?" |
| Zu viele Core | Mehr als zwei Subdomänen als Core vorgeschlagen | "Drei Core-Subdomänen. Welche trägt den Kernnutzen? Vorschlag: SD-002, die übrigen Supporting." |
| Kein Core | Keine Subdomäne erfüllt die Prüffragen | "Keine Subdomäne unterscheidet das Produkt. Was ist der Grund, es zu bauen statt zu kaufen?" |
| Zuordnung nicht 1:1 | Ein Kontext deckt zwei Subdomänen, oder eine Subdomäne verteilt sich auf zwei Kontexte | "BC-004 enthält Benutzerkonto (Generic) und Garten (Supporting). Trennen oder als Abweichung begründen?" |
| Vision-Erweiterung | Vision nennt spätere Erweiterungen | Hinweis in der Begründung, keine eigene Subdomäne ohne Entscheidung des RE |

Subdomänen gehören zum **Problemraum** (was die Fachseite tut), Bounded Contexts zum **Lösungsraum** (wie das Modell geschnitten ist). Namen der Subdomänen aus der Fachsprache, meist ähnlich zum Kontext.

## Runde 3: Beziehungen und Muster

### Richtung bestimmen

- **Upstream ist, wessen Modell die anderen beeinflusst.** Änderungen am Upstream wirken auf den Downstream, nicht umgekehrt.
- Die **Aufrufrichtung** (wer liest bei wem) und die **Datenflussrichtung** (wer sendet Events) sind Hinweise, aber nicht die Antwort. Liest BC-B die Daten von BC-A direkt, ist meist BC-A upstream. Sendet BC-A ein Event, das BC-B nach eigenen Regeln verarbeitet, ist meist BC-A upstream. Gibt BC-B vor, welche Daten BC-A liefern muss, kann BC-B Customer sein.
- **Gegenseitige Abhängigkeit:** Zwei Kontexte sind füreinander upstream (verschiedene Schnittstellen in beide Richtungen). Das ist ein eigenes Thema mit hoher Priorität: Partnership, Shared Kernel, eine Richtung umkehren oder Grenze ändern.

### Muster und Signale

| Muster | Seite | Signal | Vorsicht |
|---|---|---|---|
| **Partnership** | beidseitig | Zwei Kontexte ändern sich gemeinsam, gegenseitige Abhängigkeit, abgestimmte Planung | Setzt enge Abstimmung voraus. Ohne bekanntes Team: Annahme |
| **Shared Kernel** | beidseitig | Kleiner, gemeinsam genutzter Modellteil (gleiche Begriffe, gleiche Regeln), den beide pflegen | Klein halten. Großer gemeinsamer Teil heißt: Grenze prüfen |
| **Customer/Supplier** | U: Supplier, D: Customer | Downstream kann Anforderungen an den Upstream stellen, der Upstream berücksichtigt sie | Setzt Einfluss voraus (gleiche Organisation, Priorisierung) |
| **Conformist** | D | Downstream übernimmt das Modell des Upstream unverändert, weil es passt oder weil er keinen Einfluss hat | Heikel, wenn ein Core-Kontext Conformist zu einem fremden Modell ist |
| **Anti-Corruption Layer** | D | Fremdes, unpassendes oder instabiles Modell (Fremd-, Altsystem, Internetquelle), Downstream übersetzt in seine Sprache | Nicht überall: Lohnt sich bei Core-Kontexten und fremden Modellen |
| **Open Host Service** | U | Upstream hat mehrere Abnehmer und bietet eine allgemeine, stabile Schnittstelle an | Nur bei mehreren Abnehmern oder geplanter Öffnung |
| **Published Language** | U (oft mit OHS) | Ausgetauschtes Modell ist dokumentiert und versioniert (Standardformat, veröffentlichte Events) | |
| **Separate Ways** | beidseitig | Integration lohnt nicht, Kontexte lösen ihr Problem getrennt | Dann gibt es keine Schnittstelle, `IF`-Records prüfen |

Das gewählte Muster steht als **ein Enum-Wert** in `CM.pattern` (`partnership`, `shared_kernel`, `customer_supplier`, `conformist`, `anticorruption_layer`, `open_host_service`, `published_language`, `separate_ways`); die Richtung steht in `upstream`/`downstream`. Eine Kombination wie Open Host Service mit Published Language wird über `open_host_service` geführt und im Body begründet.

### Fragen je Beziehung

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Richtung unklar | Schnittstellen in beide Richtungen oder Daten und Aufruf gegenläufig | "IF-004 und IF-005 laufen zwischen BC-001 und BC-002 in beide Richtungen. Wessen Modell gilt? Vorschlag: BC-001 upstream, IF-004 als Rückmeldung in der Sprache von BC-001." |
| Einfluss | Downstream braucht Änderungen beim Upstream | "Kann BC-003 bestimmen, welche Daten BC-002 übergibt? Vorschlag: ja (ein Team, Annahme), Customer/Supplier." |
| Externes Modell | Fremdsystem, Internetquelle, Altsystem | "Die Quelle (extern) hat ein eigenes, unkontrolliertes Format. ACL in BC-001? Vorschlag: ja, BC-001 übersetzt in seine Begriffe." |
| Core als Conformist | Core-Kontext übernimmt fremdes Modell | "BC-002 (Core) übernimmt das Modell von BC-004. Bewusst? Vorschlag: ja, nur Lesen des Namens, Risiko gering." |
| Rein lesend, eindeutig | Downstream liest wenige Daten, keine Übersetzung | Sammelvorschlag: "IF-002, IF-007: Conformist zum Upstream. Passt das?" |
| Mehrere Abnehmer | Ein Kontext wird von drei oder mehr Kontexten gelesen | "BC-001 wird von BC-002 und BC-003 gelesen. Gemeinsame Schnittstelle (Open Host Service)? Vorschlag: ..." |
| Übersetzungsbedarf | `Term`-Records haben verschiedene Begriffe für dasselbe Ding in zwei Kontexten (Beziehungsfeld "entspricht") | Begründung für ACL oder Customer/Supplier mit Übersetzung beim Downstream |
| Team unbekannt | Muster hängt von Teambeziehung ab | Annahme "ein Team" bzw. "abgestimmte Planung", `assumed`, bei Bedarf `Q` an den Kunden ohne Jargon: "Werden Planung und Aufgaben vom selben Team entwickelt?" |

## Runde 4: Verankern

| Heuristik | Signal | Beispielfrage |
|---|---|---|
| Abdeckung Schnittstellen | `IF` ohne `CM` | "IF-006 gehört zu keiner Beziehung. Zu CM-003?" |
| Abdeckung Kontexte | BC ohne SD oder ohne Beziehung | "BC-004 hat keine Beziehung. Bewusst isoliert?" |
| Diagramm vs. Tabelle | Kante oder Muster im Diagramm weicht von den `CM`-Records ab | selbst korrigieren aus den `CM`-Records, im Bericht nennen |
| Folgeänderungen | Grenzänderung aus Runde 1 noch nicht in Schritt-3-Artefakten | Übersicht der Fundstellen mit Bestätigungsfrage |

## Formulierungsregeln

- **Eine Nachricht, eine Frage, ein Thema.** Risikoarmes als Sammelvorschlag mit einer Bestätigungsfrage.
- Den Default-Vorschlag so formulieren, dass "ok" reicht, mit Begründung in einem Satz. Optionen höchstens 3.
- Fundstellen nennen (IDs), damit der RE ohne Nachschlagen antworten kann.
- Musternamen beim ersten Vorkommen in einem Halbsatz erklären ("Anti-Corruption Layer, also: BC-001 übersetzt das fremde Format in eigene Begriffe").
- Keine DDD-Begriffe in Fragen, die an den Kunden weitergegeben werden.
- Fragen, die sich aus vorhandenen Artefakten oder früheren Entscheidungen beantworten lassen, nicht stellen.

## Mermaid-Konvention für das Diagramm

- `flowchart LR`, ein Knoten je Bounded Context: `BC001["BC-001 Bestellwesen<br/>Core"]`.
- Externe Kontexte gestrichelt umrandet (`classDef extern stroke-dasharray: 5 5`).
- Einordnung als Klasse: `core` (kräftig), `supporting` (normal), `generic` (blass). Farben neutral, in hellem und dunklem Theme lesbar.
- Kante **vom Upstream zum Downstream**, Beschriftung `CM-001 · open_host_service` (Enum-Wert). Beidseitige Muster als ungerichtete Kante `---` mit `CM-002 · partnership`.
- Annahmen (`assumed`) als gestrichelte Kante `-.->`.
- Das Diagramm wird aus den `CM`-Records erzeugt und nie von Hand gepflegt. Bei Abweichung gelten die `CM`-Records.
