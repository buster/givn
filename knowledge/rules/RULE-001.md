---
id: RULE-001
type: Rule
title: Termin nur einmal buchen
description: Ein Termin kann nicht doppelt gebucht werden.
owner: kokomo
status: reviewed
confidence: confirmed
context: "[[BC-001]]"
constrains: ["[[CMD-001]]", "[[AGG-001]]"]
---

Ein bereits gebuchter Termin lehnt eine weitere Buchung ab. Beispiel: Nach Abschluss der Meldefrist mit vollständigen 100 Minuten wird die Ausschüttung sofort berechnet.
