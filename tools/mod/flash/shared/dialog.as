// Our dialogs, drawn as Desktop's are (docs/launcher-style.md, crates/yo3-skin): shared by the map's movie (tag-hall) and
// the tag duel lobby (tag-team). Uses the including script's GD (GameDelegate).
function gradientBox(x, y, ww, hh, angle) {
    return {matrixType: "box", x: x, y: y, w: ww, h: hh, r: angle};
}
function rect(mc, x, y, ww, hh, colour, alpha) {
    mc.beginFill(colour, alpha);
    mc.moveTo(x, y);
    mc.lineTo(x + ww, y);
    mc.lineTo(x + ww, y + hh);
    mc.lineTo(x, y + hh);
    mc.lineTo(x, y);
    mc.endFill();
}
function textField(mc, name, d, x, y, ww, hh, html) {
    mc.createTextField(name, d, x, y, ww, hh);
    var t = mc[name];
    t.embedFonts = true;
    t.selectable = false;
    t.multiline = true;
    t.wordWrap = true;
    t.html = true;
    t.htmlText = html;
    return t;
}
// The note is drawn as Desktop's dialogs are (docs/launcher-style.md, crates/yo3-skin): a silver chrome frame with four
// bolts, a navy title strip with stripes, a cyan line and the close control, a light-grey body with dark text, and
// chamfered buttons with a silver rim: navy for the main action (rightmost), light silver for the way out left of it.
var NAVY_TOP = 0x4a63b5;
var NAVY = 0x26306a;
var NAVY_LOW = 0x1b2357;
var NAVY_BASE = 0x2b3779;
var CHROME_LIGHT = 0xf4f6f8;
var CHROME = 0xaab3bd;
var CHROME_DARK = 0x7b848f;
var CHROME_EDGE = 0x4c545e;
var PANEL_TOP = 0xf1f1f1;
var PANEL = 0xd4d4d4;
var PANEL_LOW = 0xbebebe;
var ROW_ALT = 0xd9d9d9;
var STRIP_TOP = 0x11507f;
var STRIP = 0x063058;
var STRIP_LOW = 0x021a33;
var GLOW = 0x43b6ff;
var INK = 0x1b2130;
var INK_SOFT = 0x4d5566;
var CLOSE = 0xc4383a;
// `c` mixed toward `to` by `t` (0-1), as the kit's `mix`.
function mix(c, to, t) {
    var r = (c >> 16) & 255;
    var g = (c >> 8) & 255;
    var bl = c & 255;
    r = Math.round(r + (((to >> 16) & 255) - r) * t);
    g = Math.round(g + (((to >> 8) & 255) - g) * t);
    bl = Math.round(bl + ((to & 255) - bl) * t);
    return (r << 16) | (g << 8) | bl;
}
// A vertical gradient over x,y,ww,hh: colours at ratios 0-1.
function vertical(mc, x, y, ww, hh, colours, at) {
    var alphas = [];
    var ratios = [];
    for (var i = 0; i < colours.length; i++) {
        alphas.push(100);
        ratios.push(Math.round(at[i] * 255));
    }
    mc.beginGradientFill("linear", colours, alphas, ratios, gradientBox(x, y, ww, hh, Math.PI / 2));
}
// A rectangle with rounded corners (radius r), its path only.
function rounded(mc, x, y, ww, hh, r) {
    mc.moveTo(x + r, y);
    mc.lineTo(x + ww - r, y);
    mc.curveTo(x + ww, y, x + ww, y + r);
    mc.lineTo(x + ww, y + hh - r);
    mc.curveTo(x + ww, y + hh, x + ww - r, y + hh);
    mc.lineTo(x + r, y + hh);
    mc.curveTo(x, y + hh, x, y + hh - r);
    mc.lineTo(x, y + r);
    mc.curveTo(x, y, x + r, y);
}
// The kit's button outline: a rectangle with its corners cut by `cut`.
function chamfer(mc, x, y, ww, hh, cut) {
    mc.moveTo(x + cut, y);
    mc.lineTo(x + ww - cut, y);
    mc.lineTo(x + ww, y + cut);
    mc.lineTo(x + ww, y + hh - cut);
    mc.lineTo(x + ww - cut, y + hh);
    mc.lineTo(x + cut, y + hh);
    mc.lineTo(x, y + hh - cut);
    mc.lineTo(x, y + cut);
    mc.lineTo(x + cut, y);
}
// A button of the note, as the kit's pill: navy (main) or light silver (quiet), lighter with a cyan glow under the
// pointer, darker while pressed; `web` adds the mark of a control that opens a web page (an arrow leaving a box).
function noteButton(note, name, d, x, y, ww, hh, label, main, web, size, help) {
    size = size == undefined ? 14 : size;
    var bt = note.createEmptyMovieClip(name, d);
    bt._x = x;
    bt._y = y;
    var ink = main ? 0xffffff : NAVY;
    var faces = main ? [NAVY_TOP, NAVY, NAVY_LOW, NAVY_BASE] : [0xffffff, PANEL_TOP, ROW_ALT, PANEL_TOP];
    bt.paint = function (state) {
        this.clear();
        var cut = (hh - 4) * 0.32;
        if (state != "normal") {
            this.lineStyle(3, GLOW, 55);
            chamfer(this, 2, 2, ww - 4, hh - 4, cut);
            this.lineStyle();
        }
        vertical(this, 2, 2, ww - 4, hh - 4, [CHROME_LIGHT, CHROME, CHROME_DARK, CHROME_LIGHT], [0, 0.45, 0.55, 1]);
        chamfer(this, 2, 2, ww - 4, hh - 4, cut);
        this.endFill();
        var f = [];
        for (var i = 0; i < 4; i++) {
            f.push(state == "pressed" ? mix(faces[i], 0x000000, 0.22) : (state == "hover" ? mix(faces[i], 0xffffff, 0.14) : faces[i]));
        }
        var fc = cut * (hh - 8) / (hh - 4);
        this.lineStyle(1, CHROME_EDGE, 80);
        vertical(this, 4, 4, ww - 8, hh - 8, f, [0, 0.49, 0.51, 1]);
        chamfer(this, 4, 4, ww - 8, hh - 8, fc);
        this.endFill();
        this.lineStyle();
        var down = state == "pressed" ? 1 : 0;
        this.label._y = (hh - size - 8) / 2 + down;
        if (web) {
            var sz = hh * 0.2;
            var cx = this.markX;
            var cy = hh / 2 + down;
            this.lineStyle(1.6, ink, 100);
            this.moveTo(cx - sz * 0.1, cy - sz);
            this.lineTo(cx - sz, cy - sz);
            this.lineTo(cx - sz, cy + sz);
            this.lineTo(cx + sz, cy + sz);
            this.lineTo(cx + sz, cy + sz * 0.1);
            this.moveTo(cx + sz * 0.25, cy - sz);
            this.lineTo(cx + sz, cy - sz);
            this.lineTo(cx + sz, cy - sz * 0.25);
            this.moveTo(cx + sz, cy - sz);
            this.lineTo(cx, cy);
            this.lineStyle();
        }
    };
    var colour = main ? "#FFFFFF" : "#26306A";
    var t = textField(bt, "label", 1, 0, (hh - 22) / 2, ww, 22,
        "<p align=\"center\"><font face=\"$DefaultFont\" size=\"" + size + "\" color=\"" + colour + "\"><b>" + label + "</b></font></p>");
    if (web) {
        // The words and the mark centred together.
        var words = t.textWidth;
        var mark = hh * 0.4;
        var gap = hh * 0.22;
        t._x = (ww - (words + gap + mark)) / 2 - (ww - words) / 2;
        bt.markX = (ww - (words + gap + mark)) / 2 + words + gap + mark / 2;
    }
    bt.paint("normal");
    bt.onRollOver = function () {
        GD.call("playSE", ["SE_FOCUS"]);
        if (help != undefined) {
            GD.call("setHelpText", [help]);
        }
        this.paint("hover");
    };
    bt.onRollOut = bt.onDragOut = function () {
        if (help != undefined) {
            GD.call("setHelpText", [""]);
        }
        this.paint("normal");
    };
    bt.onPress = function () {
        this.paint("pressed");
    };
    return bt;
}
// A dialog's frame over a darkened screen, W by H, centred at 512, 290 (inside the 600-pixel frame too; `CY` another
// height, for a tall one there: the open chat covers that frame from y 432): its title strip,
// its close control (and Escape) calling `close`, which the caller has remove it. Gives the clip: its body's left, top (under the
// strip), right and bottom in `x0`, `y0`, `x1`, `y1`; the caller's clips from depth 6.
var RIM = 6;
var STRIP_H = 30;
function openDialog(parent, name, depth, title, W, H, close, CY) {
    var X = 512 - W / 2;
    var Y = (CY == undefined ? 290 : CY) - H / 2;
    var note = parent.createEmptyMovieClip(name, depth);
    note.close = close;
    // The darkened screen, which also takes the clicks around the dialog.
    var dim = note.createEmptyMovieClip("dim", 1);
    rect(dim, -1024, -768, 3072, 2304, 0x000000, 45);
    dim.onRelease = function () {};
    dim.useHandCursor = false;
    var fr = note.createEmptyMovieClip("frame", 2);
    // Its shadow, the silver rim, the body, the title strip with its stripes and cyan line, the bolts.
    fr.beginFill(0x000000, 45);
    rounded(fr, X, Y + 3, W, H, 8);
    fr.endFill();
    fr.lineStyle(1, 0xffffff, 55);
    vertical(fr, X, Y, W, H, [CHROME_LIGHT, CHROME, CHROME_DARK, CHROME, CHROME_EDGE], [0, 0.06, 0.5, 0.94, 1]);
    rounded(fr, X, Y, W, H, 8);
    fr.endFill();
    fr.lineStyle();
    var BX = X + RIM;
    var BY = Y + RIM;
    var BW = W - 2 * RIM;
    var BH = H - 2 * RIM;
    fr.lineStyle(1, CHROME_EDGE, 100);
    vertical(fr, BX, BY, BW, BH, [PANEL_TOP, PANEL, PANEL_LOW], [0, 0.55, 1]);
    rounded(fr, BX, BY, BW, BH, 3);
    fr.endFill();
    fr.lineStyle();
    vertical(fr, BX, BY, BW, STRIP_H, [STRIP_TOP, STRIP, STRIP_LOW], [0, 0.5, 1]);
    rounded(fr, BX, BY, BW, STRIP_H, 3);
    fr.endFill();
    for (var i = 0; i < 7; i++) {
        var sx = BX + BW - 52 - i * 9;
        fr.lineStyle(3, GLOW, 12 + 5 * i);
        fr.moveTo(sx, BY + 5);
        fr.lineTo(sx - 9, BY + STRIP_H - 5);
    }
    fr.lineStyle();
    rect(fr, BX, BY + STRIP_H - 1.5, BW, 1.5, GLOW, 90);
    var bolts = [[X + 16, Y + RIM / 2], [X + W - 16, Y + RIM / 2], [X + 16, Y + H - RIM / 2], [X + W - 16, Y + H - RIM / 2]];
    for (var k = 0; k < 4; k++) {
        fr.lineStyle(0.8, CHROME_EDGE, 90);
        fr.beginGradientFill("radial", [0xffffff, CHROME_EDGE], [100, 100], [0, 255], gradientBox(bolts[k][0] - 2.3, bolts[k][1] - 2.3, 4.6, 4.6, 0));
        fr.moveTo(bolts[k][0] + 2.3, bolts[k][1]);
        fr.curveTo(bolts[k][0] + 2.3, bolts[k][1] + 2.3, bolts[k][0], bolts[k][1] + 2.3);
        fr.curveTo(bolts[k][0] - 2.3, bolts[k][1] + 2.3, bolts[k][0] - 2.3, bolts[k][1]);
        fr.curveTo(bolts[k][0] - 2.3, bolts[k][1] - 2.3, bolts[k][0], bolts[k][1] - 2.3);
        fr.curveTo(bolts[k][0] + 2.3, bolts[k][1] - 2.3, bolts[k][0] + 2.3, bolts[k][1]);
        fr.endFill();
    }
    fr.lineStyle();
    // The title, in capitals as Desktop's frame titles, with a dark copy a pixel down for its shadow.
    var TITLE = "<font face=\"$DefaultFont\" size=\"18\" color=\"#COLOUR\"><b><i>" + title.toUpperCase() + "</i></b></font>";
    textField(note, "shade", 3, BX + 14, BY + 4, BW - 60, 26, TITLE.split("#COLOUR").join("#000000"))._alpha = 60;
    textField(note, "title", 4, BX + 13, BY + 3, BW - 60, 26, TITLE.split("#COLOUR").join("#FFFFFF"));
    // The close control: a cross, red under the pointer.
    var cross = note.createEmptyMovieClip("cross", 5);
    cross._x = BX + BW - 40;
    cross._y = BY + 2;
    cross.paint = function (over) {
        this.clear();
        rect(this, 0, 0, 34, 26, over ? CLOSE : 0x000000, over ? 100 : 0);
        this.lineStyle(2, 0xffffff, over ? 100 : 85);
        this.moveTo(12, 8);
        this.lineTo(22, 18);
        this.moveTo(22, 8);
        this.lineTo(12, 18);
        this.lineStyle();
    };
    cross.paint(false);
    cross.onRollOver = function () {
        this.paint(true);
    };
    cross.onRollOut = cross.onDragOut = function () {
        this.paint(false);
    };
    cross.onRelease = function () {
        note.close();
    };
    note.fr = fr;
    note.x0 = BX + 14;
    note.y0 = BY + STRIP_H + 12;
    note.x1 = BX + BW - 14;
    note.y1 = BY + BH - 14;
    note.keys = {onKeyDown: function () {
        if (Key.getCode() == Key.ESCAPE) {
            note.close();
        }
    }};
    Key.addListener(note.keys);
    note.onUnload = function () {
        Key.removeListener(this.keys);
    };
    return note;
}
// A line of a dialog in its ink.
function dialogText(note, name, depth, x, y, ww, hh, size, colour, text, align) {
    return textField(note, name, depth, x, y, ww, hh, "<p align=\"" + (align == undefined ? "left" : align) + "\"><font face=\"$DefaultFont\" size=\"" + size
        + "\" color=\"" + colour + "\">" + text + "</font></p>");
}
function escapeHtml(text) {
    return text.split("&").join("&amp;").split("<").join("&lt;").split(">").join("&gt;");
}
