#!/usr/bin/env python3
"""Wandelt einen Miro-SVG-Export eines Event-Storming-Boards in kompaktes YAML.

Aufruf (isolierter Modus, die Eingabedatei wird nur gelesen, nie ausgefuehrt):
    python -I <skill>/scripts/svg_to_es.py <board.svg> <ausgabe.yaml>

Was das Skript aus dem SVG liest:
  * Sticky-Typ aus der Fuellfarbe (orange=event, gelb=user, rosa=external_system,
    gruen=data, grau=note). Die Legende des Boards wird erkannt und ausgeblendet.
  * Text der Stickies (Zeilenumbrueche und Silbentrennung werden zusammengefuehrt).
  * Position und Groesse jedes Stickies.
  * Pfeile (Start/Ziel) -> Reihenfolge der Events (`next`) und Systemanbindungen.
  * Ueberschriften (grosse graue Stickies) -> Bereich (`area`) und Zeile (`row`).
  * User, externe Systeme und Daten ohne Pfeil werden per raeumlicher Naehe dem
    naechsten Event zugeordnet (als `proximity` gekennzeichnet).

Annahmen und Heuristiken stehen im Kopf der Ausgabe unter `meta.heuristics`.
Nur Python-Standardbibliothek.
"""
from __future__ import annotations

import argparse
import json
import math
import re
import sys
import xml.etree.ElementTree as ET
from dataclasses import dataclass, field
from datetime import date

SVG = "{http://www.w3.org/2000/svg}"
XLINK = "{http://www.w3.org/1999/xlink}"

TYPE_BY_FILL = {
    "#ffb575": "event",
    "#fff79e": "user",
    "#ffd2f2": "external_system",
    "#6ae08d": "data",
    "#f3f5f7": "note",
}
# Beschriftungen der Legende (Text -> erwarteter Typ). Nur Stickies mit passendem
# Text UND passendem Typ gelten als Legende.
LEGEND_LABELS = {
    "Event / Ereignis": "event",
    "externes System": "external_system",
    "Daten": "data",
    "Notiz / Überschrift / Kommentar etc.": "note",
    "User": "user",
}
HEADING_MIN_WIDTH = 300.0  # graue Stickies ab dieser Breite gelten als Bereichsueberschrift
ROW_GAP = 60.0  # Events mit kleinerem y-Abstand gehoeren zur selben Zeile


@dataclass
class Widget:
    wid: str
    kind: str  # event | user | external_system | data | note | legend | text
    text: str
    lines: list[str]
    x: float
    y: float
    w: float
    h: float
    fill: str = ""
    # abgeleitet
    ident: str = ""
    area: str = ""
    row: int = 0
    actors: list[str] = field(default_factory=list)
    systems: list[dict] = field(default_factory=list)
    data: list[list[str]] = field(default_factory=list)
    nxt: list[str] = field(default_factory=list)
    has_incoming: bool = False


@dataclass
class Arrow:
    wid: str
    start: tuple[float, float]
    end: tuple[float, float]
    bidirectional: bool


def href(el: ET.Element) -> str:
    return el.get(XLINK + "href") or el.get("href") or ""


def num(s: str) -> float:
    return float(s.replace("px", "").strip())


def parse_translate(s: str) -> tuple[float, float]:
    m = re.search(r"translate\(\s*([-\d.eE]+)[ ,]+([-\d.eE]+)\s*\)", s or "")
    return (float(m.group(1)), float(m.group(2))) if m else (0.0, 0.0)


def parse_scale(s: str) -> float:
    m = re.search(r"scale\(\s*([-\d.eE]+)\s*\)", s or "")
    return float(m.group(1)) if m else 1.0


def join_lines(lines: list[str]) -> str:
    """Fuehrt Textzeilen eines Stickies zusammen.

    Miro bricht Woerter am Zeilenende teils mit '-' + Zero-Width-Space. Dann wird
    ohne Leerzeichen verbunden (Pflanz-/informationen -> Pflanzinformationen).
    """
    out = ""
    for line in lines:
        if out.endswith("-​"):
            out = out[:-2] + line
        elif not out:
            out = line
        elif out.endswith(" "):
            out += line
        else:
            out += " " + line
    return re.sub(r"\s+", " ", out.replace("​", "")).strip()


def text_group(widget: ET.Element) -> ET.Element | None:
    for child in widget.findall(SVG + "g"):
        if child.get("width") and child.find(f".//{SVG}text") is not None:
            return child
    return None


def parse_widgets(root: ET.Element) -> tuple[list[Widget], list[Arrow], list[str]]:
    widgets: list[Widget] = []
    arrows: list[Arrow] = []
    warnings: list[str] = []
    for g in root.findall(SVG + "g"):
        wid = g.get("data-widget-id")
        if not wid:
            continue
        if any(e.get("data-frame") for e in g.iter()):
            continue  # Frame-Hintergrund
        uses = list(g.iter(SVG + "use"))
        heads = [u for u in uses if href(u) == "#LineHeadArrow2"]
        stickers = [u for u in uses if href(u).startswith("#StickerType")]

        if heads:
            ag = next((c for c in g.findall(SVG + "g") if c.find(SVG + "path") is not None), None)
            path = g.find(f".//{SVG}path")
            if ag is None or path is None:
                warnings.append(f"Pfeil {wid}: Struktur nicht lesbar, uebersprungen")
                continue
            ox, oy = parse_translate(ag.get("transform", ""))
            head_pts = []
            for u in heads:
                hx, hy = parse_translate(u.get("transform", ""))
                head_pts.append((ox + hx, oy + hy))
            m = re.match(r"\s*M\s*([-\d.eE]+)[ ,]+([-\d.eE]+)", path.get("d", ""))
            if len(head_pts) >= 2:
                arrows.append(Arrow(wid, head_pts[0], head_pts[1], True))
            elif m:
                start = (ox + float(m.group(1)), oy + float(m.group(2)))
                arrows.append(Arrow(wid, start, head_pts[0], False))
            else:
                warnings.append(f"Pfeil {wid}: kein Startpunkt, uebersprungen")
            continue

        grp = text_group(g)
        if grp is None and not stickers:
            continue
        raw = ["".join(t.itertext()) for t in grp.iter(SVG + "text")] if grp is not None else []
        lines = [re.sub(r"\s+", " ", l.replace("​", "")).strip() for l in raw]
        lines = [l for l in lines if l]
        text = join_lines(raw)
        box_src = grp if grp is not None else g
        tr = box_src.get("transform", "")
        x, y = parse_translate(tr)
        sc = parse_scale(tr)
        w = num(box_src.get("width", "0")) * sc
        h = num(box_src.get("height", "0")) * sc
        fill = stickers[0].get("fill", "").lower() if stickers else ""
        if stickers:
            kind = TYPE_BY_FILL.get(fill, "")
            if not kind:
                warnings.append(f"Sticky {wid} ('{text}'): unbekannte Farbe {fill}, als 'note' behandelt")
                kind = "note"
        else:
            kind = "text"
        widgets.append(Widget(wid, kind, text, lines, x, y, w, h, fill))
    return widgets, arrows, warnings


def point_box_dist(px: float, py: float, b: Widget) -> float:
    dx = max(b.x - px, 0.0, px - (b.x + b.w))
    dy = max(b.y - py, 0.0, py - (b.y + b.h))
    return math.hypot(dx, dy)


def box_gap(a: Widget, b: Widget) -> tuple[float, float]:
    dx = max(a.x - (b.x + b.w), b.x - (a.x + a.w), 0.0)
    dy = max(a.y - (b.y + b.h), b.y - (a.y + a.h), 0.0)
    overlap_x = max(0.0, min(a.x + a.w, b.x + b.w) - max(a.x, b.x))
    return math.hypot(dx, dy), overlap_x


def q(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("svg", help="SVG-Export aus Miro (nur lesen)")
    ap.add_argument("out", help="Ziel-YAML")
    ap.add_argument("--area-margin", type=float, default=200.0, help="Toleranz links der Ueberschrift fuer die Bereichszuordnung (px)")
    ap.add_argument("--attach-gap", type=float, default=40.0, help="max. Abstand fuer Zuordnung per Naehe (px)")
    ap.add_argument("--arrow-tol", type=float, default=8.0, help="max. Abstand Pfeilende zu Sticky-Rand (px)")
    args = ap.parse_args()

    root = ET.parse(args.svg).getroot()
    widgets, arrows, warnings = parse_widgets(root)

    # Legende ausblenden
    for wd in widgets:
        if LEGEND_LABELS.get(wd.text) == wd.kind or (wd.text == "Legende" and wd.kind == "text"):
            wd.kind = "legend"
    live = [w for w in widgets if w.kind != "legend"]
    events = [w for w in live if w.kind == "event"]
    others = [w for w in live if w.kind in ("user", "external_system", "data")]
    headings = [w for w in live if w.kind == "note" and w.w >= HEADING_MIN_WIDTH]
    comments = [w for w in live if w.kind in ("note", "text") and w not in headings]
    linkable = events + others

    # Bereiche
    headings.sort(key=lambda h: (round(h.y / 500), h.x))
    for el in events + others:
        cands = [h for h in headings if h.y <= el.y and h.x - args.area_margin <= el.x]
        if not cands:
            warnings.append(f"'{el.text}': kein Bereich gefunden")
            continue
        top = max(h.y for h in cands)
        best = max((h for h in cands if h.y >= top - 1), key=lambda h: h.x)
        el.area = best.text

    # Zeilen und IDs der Events
    area_order = {h.text: i for i, h in enumerate(headings)}
    for area in area_order:
        evs = sorted((e for e in events if e.area == area), key=lambda e: e.y)
        row, last_y = 0, None
        for e in evs:
            if last_y is None or e.y - last_y > ROW_GAP:
                row += 1
            e.row = row
            last_y = e.y
    events.sort(key=lambda e: (area_order.get(e.area, 99), e.row, e.x))
    for i, e in enumerate(events, 1):
        e.ident = f"EV-{i:03d}"
    for prefix, kind in (("US", "user"), ("XS", "external_system"), ("DA", "data")):
        for i, o in enumerate(sorted((o for o in others if o.kind == kind), key=lambda o: (o.y, o.x)), 1):
            o.ident = f"{prefix}-{i:03d}"

    # Pfeile -> Verbindungen
    def match(pt: tuple[float, float]) -> Widget | None:
        best = min(linkable, key=lambda b: point_box_dist(pt[0], pt[1], b), default=None)
        if best and point_box_dist(pt[0], pt[1], best) <= args.arrow_tol:
            return best
        return None

    linked_others: set[str] = set()
    flows = 0
    for a in arrows:
        src, dst = match(a.start), match(a.end)
        if not src or not dst:
            warnings.append(f"Pfeil {a.wid}: Start oder Ziel keinem Sticky zuordenbar (Start={a.start}, Ziel={a.end})")
            continue
        if src.kind == "event" and dst.kind == "event":
            src.nxt.append(dst.ident)
            dst.has_incoming = True
            if a.bidirectional:
                dst.nxt.append(src.ident)
                src.has_incoming = True
            flows += 1
            continue
        ev, other = (src, dst) if src.kind == "event" else (dst, src)
        if ev.kind != "event" or other.kind == "event":
            warnings.append(f"Pfeil {a.wid}: unerwartete Verbindung {src.kind} -> {dst.kind} ('{src.text}' / '{dst.text}')")
            continue
        link = "arrow-bidirectional" if a.bidirectional else ("arrow-to-system" if src is ev else "arrow-from-system")
        if other.kind == "external_system":
            ev.systems.append({"name": other.text, "link": link})
        elif other.kind == "data":
            ev.data.append(other.lines)
        else:
            ev.actors.append(other.text)
        linked_others.add(other.wid)

    # Naehe-Zuordnung fuer alles ohne Pfeil
    for o in others:
        if o.wid in linked_others:
            continue
        scored = []
        for e in events:
            gap, ov = box_gap(o, e)
            if gap <= args.attach_gap:
                scored.append((gap, -ov, e))
        if not scored:
            warnings.append(f"'{o.text}' ({o.kind}) keinem Event zuordenbar")
            continue
        scored.sort(key=lambda t: (t[0], t[1]))
        e = scored[0][2]
        if len(scored) > 1 and abs(scored[0][0] - scored[1][0]) < 1 and abs(scored[0][1] - scored[1][1]) < 1:
            warnings.append(f"'{o.text}' ({o.kind}): mehrdeutige Zuordnung, gewaehlt: {e.ident}")
        if o.kind == "user":
            e.actors.append(o.text)
        elif o.kind == "external_system":
            e.systems.append({"name": o.text, "link": "proximity"})
        else:
            e.data.append(o.lines)

    # Strukturelle Hinweise
    for e in events:
        if not e.has_incoming and not e.nxt:
            warnings.append(f"{e.ident} '{e.text}': ohne Pfeil (isoliert)")

    # YAML schreiben
    out: list[str] = []
    out.append("# Automatisch erzeugt aus dem Miro-SVG-Export. Nicht von Hand pflegen, sondern neu erzeugen.")
    out.append("meta:")
    out.append(f"  source: {q(args.svg.replace(chr(92), '/').split('/')[-1])}")
    out.append(f"  generated: {date.today().isoformat()}")
    out.append("  generator: process-modelling/scripts/svg_to_es.py")
    out.append(f"  counts: {{events: {len(events)}, arrows: {len(arrows)}, users: {sum(1 for o in others if o.kind == 'user')}, external_systems: {sum(1 for o in others if o.kind == 'external_system')}, data: {sum(1 for o in others if o.kind == 'data')}}}")
    out.append("  heuristics:")
    out.append("    - \"Sticky-Typ aus Fuellfarbe: orange=event, gelb=user, rosa=external_system, gruen=data, grau=note\"")
    out.append("    - \"Reihenfolge nur aus Pfeilen (next). Ohne Pfeil keine Reihenfolge, auch wenn Events nebeneinander liegen.\"")
    out.append(f"    - \"Bereich: naechste Ueberschrift oberhalb mit Toleranz {args.area_margin:g} px links (Heuristik, Ergebnis pruefen)\"")
    out.append(f"    - \"Zeile: Events im y-Abstand <= {ROW_GAP:g} px liegen in derselben Zeile\"")
    out.append(f"    - \"actors/external_systems/data mit link=proximity sind per Naehe (<= {args.attach_gap:g} px) zugeordnet, nicht per Pfeil\"")
    out.append("    - \"Texte: Zeilenumbruch mitten im Wort ohne Bindestrich wird nicht erkannt (z. B. 'Aufgabenv erwaltung' statt 'Aufgabenverwaltung')\"")
    out.append("areas:")
    for h in headings:
        out.append(f"  - {q(h.text)}")
    out.append("events:")
    for e in events:
        out.append(f"  - id: {e.ident}")
        out.append(f"    text: {q(e.text)}")
        out.append(f"    area: {q(e.area)}")
        out.append(f"    row: {e.row}")
        out.append(f"    pos: [{e.x:.0f}, {e.y:.0f}]")
        out.append(f"    actors: [{', '.join(q(a) for a in e.actors)}]")
        if e.systems:
            out.append("    external_systems:")
            for s in e.systems:
                out.append(f"      - {{name: {q(s['name'])}, link: {s['link']}}}")
        if e.data:
            out.append("    data:")
            for fields in e.data:
                out.append("      - fields: [" + ", ".join(q(f) for f in fields) + "]")
        out.append(f"    next: [{', '.join(e.nxt)}]")
    if comments:
        out.append("notes:")
        for c in comments:
            out.append(f"  - {q(c.text)}")
    out.append("warnings:")
    for wmsg in warnings:
        out.append(f"  - {q(wmsg)}")
    if not warnings:
        out[-1] = "warnings: []"

    with open(args.out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(out) + "\n")

    print(f"{len(events)} Events, {len(arrows)} Pfeile, {len(others)} User/Systeme/Daten, {len(warnings)} Hinweise -> {args.out}")
    for wmsg in warnings:
        print("  Hinweis:", wmsg, file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
