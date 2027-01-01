#!/usr/bin/env python3
"""Draws the tag duel lobby's plates (#97): each team's header and the main button (START TAG DUEL, READY, CANCEL READY) in
its states. Our own drawing: the owner's design (the pointed plate, the slanted capitals, cyan and pink) in the materials
the game's buttons are made of (brushed metal with a dark seam, glass split at the middle, lit when pointed at, black when
unusable), and the same plates blank, for the other languages: the lobby writes the word over those in the game's font. Writes plate-NAME.svg and plate-NAME.png beside itself; the lettering is outlined, so the SVGs need no font.

Usage: tools/mod/art/tag-duel/make-plates.py    (needs fontTools, Liberation Sans Bold Italic, rsvg-convert)"""
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
CYAN, PINK = "#5fe3fa", "#ff86a6"
# Glass: the upper half's top and foot, the lower half's top and foot, the letters' and the edge's colours.
GLASS = {
    "normal": ("#4a67b4", "#2f4488", "#1d2658", "#323c7c"), "hover": ("#a4ecff", "#2f97f5", "#0a5ce0", "#4fcdfb"),
    "pressed": ("#141c40", "#1c2858", "#232f68", "#3a4a94"), "disabled": ("#20242a", "#0c0e11", "#2c3036", "#484d55"),
    "blue": ("#4fb4e6", "#1f6fb4", "#0e3d7e", "#2264ac"), "red": ("#ee7f98", "#b83656", "#7a1531", "#b23a58")}
LAMP = {"normal": ("#2e4bb0", "#2e4bb0"), "hover": (CYAN, CYAN), "pressed": ("#1b2a66", "#1b2a66"), "disabled": ("#d8202c", "#d8202c")}


def letters(text, size, font):
    """The text's outline as one SVG path in pixels, and its width."""
    from fontTools.pens.svgPathPen import SVGPathPen
    from fontTools.pens.transformPen import TransformPen
    glyphs, cmap, k = font.getGlyphSet(), font.getBestCmap(), size / font["head"].unitsPerEm
    pen, x = SVGPathPen(glyphs, ntos=lambda v: "%.2f" % v), 0
    for ch in text:
        g = cmap[ord(ch)]
        glyphs[g].draw(TransformPen(pen, (k, 0, 0, -k, x, 0)))
        x += glyphs[g].width * k + size * 0.03
    return pen.getCommands(), x


def hexagon(x0, y0, x1, y1, point):
    m = (y0 + y1) / 2
    return "M%g,%g H%g L%g,%g L%g,%g H%g L%g,%g Z" % (x0 + point, y0, x1 - point, x1, m, x1 - point, y1, x0 + point, x0, m)


def plate(w, h, state, text, size, font, team=None):
    d, tw = letters(text, size, font) if text else ("", 0)
    a, b, c, e = GLASS[team or state]
    big = h > 45
    rim, point = (7, 26) if big else (4, 15)
    m = (h - 2) / 2
    out = ['<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d" viewBox="0 0 %d %d"><title>%s: %s</title><defs>' % (w, h, w, h, text or "blank", team or state)]
    stops = lambda pairs: "".join('<stop offset="%g" stop-color="%s"/>' % p for p in pairs)
    grad = lambda name, pairs, across=False: out.append('<linearGradient id="%s" x1="0" y1="0" x2="%d" y2="%d">%s</linearGradient>' % (name, across, not across, stops(pairs)))
    grad("metal", [(0, "#ffffff"), (.12, "#dfe2e4"), (.45, "#b4b9bd"), (.5, "#e9ebec"), (.7, "#a6abb0"), (1, "#5c6268")])
    grad("inner", [(0, "#6a7076"), (.3, "#a9aeb3"), (.7, "#d9dcde"), (1, "#ffffff")])
    grad("glass", [(0, a), (.5, b), (.501, c), (1, e)])
    grad("letter", [(0, "#ffffff"), (.5, "#f3f7fc"), (.52, "#b7c6dc"), (1, "#eaf1fb")] if state != "disabled" else [(0, "#8b929c"), (1, "#6b727c")])
    grad("edge", [(0, CYAN), (.42, CYAN), (.58, PINK), (1, PINK)], True)
    out.append('<pattern id="brush" width="7" height="3" patternUnits="userSpaceOnUse"><path d="M0,.5 H7" stroke="#fff" stroke-opacity=".35"/><path d="M0,1.5 H7" stroke="#000" stroke-opacity=".10"/></pattern>')
    out.append('<clipPath id="face"><path d="%s"/></clipPath></defs>' % hexagon(1 + rim * 1.5, 1 + rim, w - 1 - rim * 1.5, h - 2 - rim, point - 3))
    if big:
        # The clamps the plate sits in, at its corners, and the lamps beside its points.
        for s in (0, 1):
            flip = ' transform="translate(%d,0) scale(-1,1)"' % w if s else ""
            out.append('<g%s><path d="M30,0.5 H92 L98,6 H36 L10,%g V%g L36,%g H98 L92,%g H30 L4,%g V%g Z" fill="url(#metal)" stroke="#23282e"/>' % (flip, m - 8, m + 8, h - 7, h - 1.5, m + 10, m - 10)
                       + '<rect x="0.5" y="%g" width="9" height="20" fill="#3b4046" stroke="#15181c"/><rect x="2.5" y="%g" width="5" height="16" fill="%s"/>' % (m - 10, m - 8, LAMP[state][s])
                       + '<path d="M3.5,%g V%g M5.5,%g V%g" stroke="#fff" stroke-opacity=".35"/></g>' % (m - 7, m + 7, m - 7, m + 7))
    x0, y0, x1, y1 = (9, 3.5, w - 9, h - 4.5) if big else (1, 1, w - 1, h - 2)
    if not big:
        out.append('<path d="%s" fill="#05080c" fill-opacity=".6"/>' % hexagon(x0, y0 + 1.5, x1, y1 + 1.5, point))
    shape = hexagon(x0, y0, x1, y1, point)
    out.append('<path d="%s" fill="url(#metal)"/><path d="%s" fill="url(#brush)" stroke="#1b2026"/>' % (shape, shape))
    fx, fy = x0 + rim * 1.35, y0 + rim - .5
    face = hexagon(fx, fy, w - fx, y1 - rim + .5, point - rim * .55)
    out.append('<path d="%s" fill="none" stroke="url(#inner)" stroke-width="3"/><path d="%s" fill="url(#glass)" stroke="#0a0e1c" stroke-width="1.4"/>' % (face, face))
    if big and state != "disabled":
        # The two teams' light along the glass's foot.
        out.append('<path d="M%g,%g L%g,%g H%g L%g,%g" fill="none" stroke="url(#edge)" stroke-width="2.4" stroke-opacity="%s"/>'
                   % (fx + 3, m + 1, fx + point - rim * .55 + .5, y1 - rim - 2, w - fx - point + rim * .55 - .5, w - fx - 3, m + 1, "1" if state != "pressed" else ".55"))
    if team:
        # The owner's slanted stripes at the plate's outer end.
        for i in range(2):
            sx = 24 + i * 10
            sx = sx if team == "blue" else w - sx - 12
            out.append('<path d="M%g,%g h5 l%g,%g h-5 Z" fill="%s"/>' % ((sx + 7, fy + 3, -7, y1 - y0 - 2 * rim - 5, "#c9f6ff") if team == "blue" else (sx + 7, fy + 3, -7, y1 - y0 - 2 * rim - 5, "#ffd9e2")))
    top = '<path d="%s" fill="#fff" fill-opacity=".10"/>' % ("M%g,%g H%g L%g,%g H%g Z" % (fx + point - rim, fy + 1, w - fx - point + rim, w - fx - point + rim + 3, fy + 4, fx + point - rim - 3))
    out.append(top)
    base = (h - 2) / 2 + size * 0.355
    at = 'transform="translate(%.2f,%.2f)"' % ((w - tw) / 2, base)
    glow = {"hover": "#0a4fc0"}.get(state, "#070b1c")
    if team == "red":
        glow = "#3a0816"
    if not text:
        return "\n".join(out) + "</svg>"
    out.append('<g %s><path d="%s" transform="translate(1.2,1.6)" fill="#000" fill-opacity=".45"/><path d="%s" fill="%s" stroke="%s" stroke-width="%g" stroke-linejoin="round"/><path d="%s" fill="url(#letter)"/></g></svg>'
               % (at, d, d, glow, glow, size * .17, d))
    return "\n".join(out)


def main():
    if len(sys.argv) > 1:
        print(__doc__)
        return
    from fontTools.ttLib import TTFont
    path = subprocess.run(["fc-match", "-f", "%{file}", "Liberation Sans:bold:italic"], capture_output=True, text=True, check=True).stdout
    font = TTFont(path)
    plates = {"blue": (250, 34, "normal", "BLUE TEAM", 17, font, "blue"), "red": (250, 34, "normal", "RED TEAM", 17, font, "red"),
              "blank-blue": (250, 34, "normal", "", 17, font, "blue"), "blank-red": (250, 34, "normal", "", 17, font, "red")}
    for state in ("normal", "hover", "pressed", "disabled"):
        plates["start-" + state] = (340, 62, state, "START TAG DUEL", 26, font)
        plates["blank-" + state] = (340, 62, state, "", 26, font)
        plates["ready-" + state] = (340, 62, state, "READY", 28, font)
        plates["cancel-" + state] = (340, 62, state, "CANCEL READY", 26, font)
    for name, how in plates.items():
        svg = HERE / ("plate-%s.svg" % name)
        svg.write_text(plate(*how) + "\n")
        subprocess.run(["rsvg-convert", str(svg), "-o", str(svg.with_suffix(".png"))], check=True)


if __name__ == "__main__":
    main()
