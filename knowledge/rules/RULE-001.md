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
verified_by: ["[[SC-001.1-01]]"]
examples: ["Zwei Kundinnen versuchen denselben Termin zu buchen."]
---
Ein bereits gebuchter Termin lehnt eine weitere Buchung ab.
