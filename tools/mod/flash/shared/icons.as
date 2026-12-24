// Our icons (#97), drawn as vectors on a 24 by 24 grid so that they are there at once, at any size and in any colour:
// `icon(clip, name, cx, cy, size, colour)`. A glyph is a list of parts: "f" a filled path (parts of one fill cut holes out
// of each other), "s" a line of the width after it. A path is a flat list: "M"/"L" x y, "Q" cx cy x y, "O" cx cy r (a
// circle), "A" cx cy r from to (an arc in degrees, clockwise from the right).
var ICONS = {
    robot: [["f", "M", 4, 10, "Q", 4, 8, 6, 8, "L", 18, 8, "Q", 20, 8, 20, 10, "L", 20, 18, "Q", 20, 20, 18, 20, "L", 6, 20, "Q", 4, 20, 4, 18, "L", 4, 10,
        "O", 8.8, 12.6, 1.8, "O", 15.2, 12.6, 1.8, "M", 8.5, 16.2, "L", 15.5, 16.2, "L", 15.5, 17.7, "L", 8.5, 17.7, "L", 8.5, 16.2],
        ["f", "O", 12, 3.4, 1.7], ["f", "M", 11.3, 4.6, "L", 12.7, 4.6, "L", 12.7, 8, "L", 11.3, 8, "L", 11.3, 4.6],
        ["f", "M", 1.4, 11.6, "L", 3, 11.6, "L", 3, 16.4, "L", 1.4, 16.4, "L", 1.4, 11.6], ["f", "M", 21, 11.6, "L", 22.6, 11.6, "L", 22.6, 16.4, "L", 21, 16.4, "L", 21, 11.6]],
    person: [["f", "O", 12, 7.2, 4.3], ["f", "M", 3.6, 21, "Q", 3.6, 13.2, 12, 13.2, "Q", 20.4, 13.2, 20.4, 21, "L", 3.6, 21]],
    plus: [["s", 4.4, "M", 12, 4, "L", 12, 20, "M", 4, 12, "L", 20, 12]],
    swap: [["s", 2.6, "M", 4, 8, "L", 18, 8, "M", 20, 16, "L", 6, 16], ["f", "M", 16, 3, "L", 22.4, 8, "L", 16, 13, "L", 16, 3], ["f", "M", 8, 11, "L", 1.6, 16, "L", 8, 21, "L", 8, 11]],
    change: [["s", 2.6, "A", 12, 12, 8, 200, 330, "A", 12, 12, 8, 20, 150], ["f", "M", 21.8, 3.4, "L", 21.8, 11, "L", 14.6, 9, "L", 21.8, 3.4], ["f", "M", 2.2, 20.6, "L", 2.2, 13, "L", 9.4, 15, "L", 2.2, 20.6]],
    remove: [["s", 3, "M", 6, 6, "L", 18, 18, "M", 18, 6, "L", 6, 18]],
    undo: [["s", 2.6, "A", 13, 13, 6.5, 270, 450, "M", 13, 6.5, "L", 7, 6.5, "M", 13, 19.5, "L", 6, 19.5], ["f", "M", 8, 1.6, "L", 1.6, 6.5, "L", 8, 11.4, "L", 8, 1.6]],
    globe: [["s", 1.8, "A", 12, 12, 9, 0, 360, "M", 3, 12, "L", 21, 12, "M", 12, 3, "Q", 4.5, 12, 12, 21, "M", 12, 3, "Q", 19.5, 12, 12, 21]],
    lock: [["f", "M", 4.5, 11, "L", 19.5, 11, "L", 19.5, 21, "L", 4.5, 21, "L", 4.5, 11, "O", 12, 15.4, 1.9], ["s", 2.4, "M", 7.6, 11, "L", 7.6, 8, "A", 12, 8, 4.4, 180, 360, "L", 16.4, 11]],
    clock: [["s", 2, "A", 12, 12, 9, 0, 360, "M", 12, 6.5, "L", 12, 12, "L", 16, 14.4]],
    list: [["s", 2.4, "M", 9, 6, "L", 21, 6, "M", 9, 12, "L", 21, 12, "M", 9, 18, "L", 21, 18], ["f", "O", 4.4, 6, 1.8], ["f", "O", 4.4, 12, 1.8], ["f", "O", 4.4, 18, 1.8]],
    crown: [["f", "M", 3, 18, "L", 1.6, 7, "L", 7.6, 11.4, "L", 12, 4, "L", 16.4, 11.4, "L", 22.4, 7, "L", 21, 18, "L", 3, 18], ["f", "M", 3.4, 19.4, "L", 20.6, 19.4, "L", 20.6, 21.4, "L", 3.4, 21.4, "L", 3.4, 19.4]],
    check: [["s", 3.6, "M", 4, 12.6, "L", 9.6, 18.2, "L", 20.4, 6.4]],
    moon: [["f", "M", 15, 2.6, "Q", 4, 3.4, 3.6, 12.6, "Q", 4.4, 21.6, 13.4, 21.6, "Q", 19, 21.4, 21.4, 16, "Q", 10.6, 17.6, 10.4, 9.6, "Q", 10.6, 5.4, 15, 2.6]],
    mail: [["s", 2, "M", 2.6, 5.4, "L", 21.4, 5.4, "L", 21.4, 18.6, "L", 2.6, 18.6, "L", 2.6, 5.4, "L", 12, 13, "L", 21.4, 5.4]],
    sit: [["s", 3, "M", 5, 4, "L", 12, 10.4, "L", 19, 4, "M", 5, 12, "L", 12, 18.4, "L", 19, 12]],
    star: [["f", "M", 12, 2, "L", 14.9, 8.8, "L", 22.2, 9.4, "L", 16.6, 14.2, "L", 18.4, 21.4, "L", 12, 17.4, "L", 5.6, 21.4, "L", 7.4, 14.2, "L", 1.8, 9.4, "L", 9.1, 8.8, "L", 12, 2]]
};
function iconArc(clip, X, Y, k, cx, cy, r, from, to, move) {
    var steps = Math.max(2, Math.ceil(Math.abs(to - from) / 30));
    var step = (to - from) / steps * Math.PI / 180;
    var at = from * Math.PI / 180;
    if (move) {
        clip.moveTo(X + (cx + r * Math.cos(at)) * k, Y + (cy + r * Math.sin(at)) * k);
    } else {
        clip.lineTo(X + (cx + r * Math.cos(at)) * k, Y + (cy + r * Math.sin(at)) * k);
    }
    for (var i = 0; i < steps; i++) {
        var mid = at + step / 2;
        var out = r / Math.cos(step / 2);
        at += step;
        clip.curveTo(X + (cx + out * Math.cos(mid)) * k, Y + (cy + out * Math.sin(mid)) * k, X + (cx + r * Math.cos(at)) * k, Y + (cy + r * Math.sin(at)) * k);
    }
}
function icon(clip, name, cx, cy, size, colour, alpha) {
    var k = size / 24;
    var X = cx - size / 2;
    var Y = cy - size / 2;
    var parts = ICONS[name];
    alpha = alpha == undefined ? 100 : alpha;
    for (var p = 0; p < parts.length; p++) {
        var a = parts[p];
        var i = 1;
        clip.lineStyle();
        if (a[0] == "f") {
            clip.beginFill(colour, alpha);
        } else {
            clip.lineStyle(a[1] * k, colour, alpha);
            i = 2;
        }
        while (i < a.length) {
            var c = a[i];
            if (c == "M") {
                clip.moveTo(X + a[i + 1] * k, Y + a[i + 2] * k);
                i += 3;
            } else if (c == "L") {
                clip.lineTo(X + a[i + 1] * k, Y + a[i + 2] * k);
                i += 3;
            } else if (c == "Q") {
                clip.curveTo(X + a[i + 1] * k, Y + a[i + 2] * k, X + a[i + 3] * k, Y + a[i + 4] * k);
                i += 5;
            } else if (c == "O") {
                iconArc(clip, X, Y, k, a[i + 1], a[i + 2], a[i + 3], 0, 360, true);
                i += 4;
            } else {
                // An arc starts a line of its own, unless it goes on from an L before it.
                iconArc(clip, X, Y, k, a[i + 1], a[i + 2], a[i + 3], a[i + 4], a[i + 5], a[i - 3] != "L");
                i += 6;
            }
        }
        if (a[0] == "f") {
            clip.endFill();
        }
    }
    clip.lineStyle();
}
function disc(clip, cx, cy, r) {
    iconArc(clip, 0, 0, 1, cx, cy, r, 0, 360, true);
}
// The game's chrome as a round button of radius r at cx, cy: a silver rim, a navy face lighter at the top; `state` normal,
// hover (lit, a glow around it) or pressed; `warm` a red face for what takes something away (only when pointed at).
function chromeDisc(clip, cx, cy, r, state, glow, warm) {
    if (state != "normal") {
        clip.beginFill(warm ? CLOSE : glow, 35);
        disc(clip, cx, cy, r + 4);
        clip.endFill();
    }
    clip.beginFill(0x05080C, 70);
    disc(clip, cx, cy + 1.5, r + 1);
    clip.endFill();
    vertical(clip, cx - r, cy - r, r * 2, r * 2, [CHROME_LIGHT, CHROME, CHROME_DARK, CHROME_LIGHT], [0, 0.45, 0.55, 1]);
    disc(clip, cx, cy, r);
    clip.endFill();
    var f = warm && state != "normal" ? [0xe0585a, CLOSE, 0x8f2022, 0xb0302f] : state == "hover" ? [0x6f8fe0, 0x3a56a8, 0x26408a, 0x4a6ad0] : state == "pressed" ? [0x1b2357, 0x1b2357, 0x26306a, 0x2b3779]
        : [NAVY_TOP, NAVY, NAVY_LOW, NAVY_BASE];
    var q = r - 2.6;
    clip.lineStyle(1, CHROME_EDGE, 90);
    vertical(clip, cx - q, cy - q, q * 2, q * 2, f, [0, 0.49, 0.51, 1]);
    disc(clip, cx, cy, q);
    clip.endFill();
    clip.lineStyle();
}
