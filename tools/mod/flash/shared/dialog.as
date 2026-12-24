// The game's own look for what we add (#97): its metal windows, title bars and buttons, put together from the kit's pieces
// (tools/mod/flash_kit.py: kit_NAME symbols, cut from the game's dlg_lib.swf and lang_lib.swf), so a dialog of ours reads as
// one of the game's. Shared by the map's movie (tag-hall, whose dialogs are made inside the kit's own movie) and the tag
// duel lobby (tag-team, whose movie holds the kit). Uses the including script's GD (GameDelegate).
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
// A line of text in the game's font.
function dialogText(note, name, depth, x, y, ww, hh, size, colour, text, align) {
    return textField(note, name, depth, x, y, ww, hh, "<p align=\"" + (align == undefined ? "left" : align) + "\"><font face=\"$DefaultFont\" size=\"" + size
        + "\" color=\"" + colour + "\">" + text + "</font></p>");
}
function escapeHtml(text) {
    return text.split("&").join("&amp;").split("<").join("&lt;").split(">").join("&gt;");
}
// A text on one line, smaller until it fits its field.
function fitLine(t, size) {
    t.wordWrap = false;
    var format = new TextFormat();
    while (t.textWidth > t._width - 6 && size > 8) {
        size--;
        format.size = size;
        t.setTextFormat(format);
    }
    return t;
}

// A piece of the kit at x, y, stretched to ww by hh when given.
function piece(mc, id, d, x, y, ww, hh) {
    var p = mc.attachMovie("kit_" + id, "p" + d, d, {_x: x, _y: y});
    if (ww != undefined) {
        p._width = ww;
    }
    if (hh != undefined) {
        p._height = hh;
    }
    return p;
}
// Three pieces in a row, ww wide: the ends (left and right px) as they are, the middle stretched.
function bar(mc, id, d, x, y, ww, left, right) {
    piece(mc, id + "2", d, x + left, y, ww - left - right);
    piece(mc, id + "1", d + 1, x, y);
    piece(mc, id + "3", d + 2, x + ww - right, y);
}
// The buttons: a dialog's pill and a list's row button, with the game's four states: normal, pointed at, pressed,
// unusable. `x`, `y` their top left. `act` runs on a click, `help` goes to the game's help line while pointed at. The
// clip keeps `setLabel(text)` and `setUsable(yes)`.
var KINDS = {pill: {end: 24, h: 24, size: 14, dy: 0}, row: {end: 24, h: 24, size: 14, dy: 0}};
function gameButton(parent, kind, name, d, x, y, ww, label, act, help, size) {
    var k = KINDS[kind];
    var bt = parent.createEmptyMovieClip(name, d);
    size = size == undefined ? k.size : size;
    bt._x = x;
    bt._y = y;
    bt.usable = true;
    bt.over = bt.down = false;
    bar(bt, kind, 1, 0, 0, ww, k.end, k.end);
    var t = textField(bt, "label", 10, 4, (k.h - size) / 2 - 4 + k.dy, ww - 8, size + 10, "");
    bt.show = function () {
        var f = !this.usable ? 4 : this.down ? 3 : this.over ? 2 : 1;
        for (var i = 1; i <= 3; i++) {
            this["p" + i].gotoAndStop(f);
        }
        this.label.htmlText = "<p align=\"center\"><font face=\"$DefaultFont\" size=\"" + size + "\" color=\"" + (this.usable ? "#FFFFFF" : "#8C8C8C") + "\">"
            + this.words + "</font></p>";
        fitLine(this.label, size);
        this.useHandCursor = this.usable;
    };
    bt.setLabel = function (text) {
        this.words = text;
        this.show();
    };
    bt.setUsable = function (yes) {
        if (this.usable != yes) {
            this.usable = yes;
            this.show();
        }
    };
    bt.onRollOver = function () {
        this.over = true;
        if (this.usable) {
            GD.call("playSE", ["SE_FOCUS"]);
        }
        if (help != undefined) {
            GD.call("setHelpText", [help]);
        }
        this.show();
    };
    bt.onRollOut = bt.onDragOut = bt.onReleaseOutside = function () {
        this.over = this.down = false;
        if (help != undefined) {
            GD.call("setHelpText", [""]);
        }
        this.show();
    };
    bt.onPress = function () {
        this.down = true;
        this.show();
    };
    bt.onRelease = function () {
        this.down = false;
        this.show();
        if (this.usable && act != undefined) {
            if (help != undefined) {
                GD.call("setHelpText", [""]);
            }
            act();
        }
    };
    bt.setLabel(label);
    return bt;
}

// A dialog as the game's (dlg_message.swf's window, its measures): the metal window, the title bar with its arcs (`colour`:
// blue, or yellow and red as the game's notices and warnings), the trims, the pale body and the dark foot, where `buttons`
// stand in the middle ([{label, act, help}], the main one first, as the game's Yes and No). The body is `bw` by `bh`,
// the whole centred at 512, 290 (inside the 600-pixel frame too; `CY` another height). `close` is Escape's. Gives the
// clip: its body's box in x0, y0, x1, y1; the caller's clips from depth 60.
var HEAD_H = 49;
var FOOT_H = 68;
function openDialog(parent, name, depth, title, bw, bh, buttons, close, CY, colour) {
    // The window's shadow is part of its right and bottom pieces (8 px).
    var W = bw + 33;
    var H = bh + HEAD_H + FOOT_H;
    var X = Math.round(512 - (W - 8) / 2);
    var Y = Math.round((CY == undefined ? 290 : CY) - (H - 8) / 2);
    var note = parent.createEmptyMovieClip(name, depth);
    note.close = close;
    // Takes the clicks around the dialog.
    var stop = note.createEmptyMovieClip("stop", 1);
    rect(stop, -1024, -768, 3072, 2304, 0x000000, 0);
    stop.onRelease = function () {};
    stop.useHandCursor = false;
    var fr = note.createEmptyMovieClip("frame", 2);
    var d = 1;
    var rows = [[1, 0, 16]];
    for (var y = 16; y < H - 16; y += 128) {
        rows.push([4, y, Math.min(128, H - 16 - y)]);
    }
    rows.push([7, H - 16, 16]);
    for (var r = 0; r < rows.length; r++) {
        piece(fr, "w" + (rows[r][0] + 1), d++, X + 16, Y + rows[r][1], W - 32, rows[r][2]);
        piece(fr, "w" + rows[r][0], d++, X, Y + rows[r][1], 16, rows[r][2]);
        piece(fr, "w" + (rows[r][0] + 2), d++, X + W - 16, Y + rows[r][1], 16, rows[r][2]);
    }
    bar(fr, colour == undefined ? "blue" : colour, 40, X, Y, W - 9, 64, 64);
    bar(fr, "trim", 44, X, Y + 32, W - 8, 64, 64);
    bar(fr, "trim", 48, X, Y + H - 67, W - 8, 64, 64);
    var x0 = X + 12;
    var y0 = Y + HEAD_H;
    var over = note.createEmptyMovieClip("over", 3);
    over.beginGradientFill("linear", [0x000000, 0x000000, 0x000000], [50, 25, 50], [0, 128, 255], {matrixType: "box", x: X + 6, y: Y + H - 52, w: W - 21, h: 39, r: 0});
    over.moveTo(X + 6, Y + H - 52);
    over.lineTo(X + W - 15, Y + H - 52);
    over.lineTo(X + W - 15, Y + H - 13);
    over.lineTo(X + 6, Y + H - 13);
    over.lineTo(X + 6, Y + H - 52);
    over.endFill();
    over.lineStyle(1, 0x999999, 100);
    rect(over, x0, y0, bw, bh, 0xffffff, 50);
    over.lineStyle();
    fitLine(dialogText(note, "title", 4, X + 60, Y + 5, W - 129, 26, 16, "#00F5F5", escapeHtml(title), "center"), 16);
    note.x0 = x0;
    note.y0 = y0;
    note.x1 = x0 + bw;
    note.y1 = y0 + bh;
    var bwide = 108;
    for (var i = 0; i < buttons.length; i++) {
        bwide = Math.max(bwide, buttons[i].w == undefined ? 0 : buttons[i].w);
    }
    var gap = 36;
    var bx = X + (W - 8 - (buttons.length * bwide + (buttons.length - 1) * gap)) / 2;
    for (var b = 0; b < buttons.length; b++) {
        gameButton(note, "pill", "button" + b, 20 + b, Math.round(bx + b * (bwide + gap)), Y + H - 45, bwide, buttons[b].label, buttons[b].act, buttons[b].help);
    }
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
// The body's rows, white and grey in turn as the game's lists: row `i` of height `hh` (all of the body's width).
function stripe(note, i, hh) {
    if (i % 2 == 1) {
        rect(note.over, note.x0, note.y0 + i * hh, note.x1 - note.x0, hh, 0x000000, 20);
    }
}
// The game's scroll bar at x, y, `hh` high, for `count` lines of which `shown` fit, `first` the top one: its arrows, the
// thumb dragged, the track pressed for a page, and the wheel. `moved(first)` when it changes.
function gameScroll(parent, name, d, x, y, hh, count, shown, first, moved) {
    var sb = parent.createEmptyMovieClip(name, d);
    sb._x = x;
    sb._y = y;
    var last = Math.max(0, count - shown);
    var track = sb.createEmptyMovieClip("track", 1);
    rect(track, 0, 0, 16, hh, 0x000000, 100);
    piece(track, "track", 1, 0, 16, undefined, hh - 32);
    var long = Math.max(36, Math.round((hh - 32) * shown / Math.max(1, count)));
    var travel = hh - 32 - long;
    var thumb = sb.createEmptyMovieClip("thumb", 2);
    piece(thumb, "thumb1", 1, 0, 0);
    piece(thumb, "thumb2", 2, 0, 14, undefined, long - 28);
    piece(thumb, "thumb3", 3, 0, long - 14);
    var up = piece(sb, "up", 3, 0, 0);
    var down = piece(sb, "down", 4, 0, hh - 16);
    var look = function (clip, f) {
        clip.gotoAndStop(f);
        for (var i = 1; i <= 3; i++) {
            clip["p" + i].gotoAndStop(f);
        }
    };
    var place = function () {
        thumb._y = 16 + (last > 0 ? Math.round(travel * first / last) : 0);
        thumb._visible = last > 0;
    };
    sb.go = function (to) {
        to = Math.max(0, Math.min(last, to));
        if (to != first) {
            first = to;
            place();
            moved(first);
        }
    };
    var held = undefined;
    var arrow = function (clip, by) {
        clip.onRollOver = function () {
            look(this, 2);
        };
        clip.onRollOut = function () {
            look(this, 1);
        };
        clip.onPress = function () {
            look(this, 3);
            held = {by: by, frames: 0};
            sb.go(first + by);
        };
        clip.onRelease = clip.onReleaseOutside = function () {
            look(this, 1);
            held = undefined;
        };
    };
    arrow(up, -1);
    arrow(down, 1);
    // An arrow held down keeps scrolling.
    sb.onEnterFrame = function () {
        if (held != undefined && ++held.frames > 12 && held.frames % 2 == 0) {
            sb.go(first + held.by);
        }
    };
    track.onPress = function () {
        sb.go(first + (sb._ymouse < thumb._y ? -shown : shown));
    };
    track.useHandCursor = false;
    var drag = undefined;
    thumb.onRollOver = function () {
        look(this, 2);
    };
    thumb.onRollOut = function () {
        look(this, drag == undefined ? 1 : 3);
    };
    thumb.onPress = function () {
        look(this, 3);
        drag = {y: sb._ymouse, first: first};
    };
    thumb.onRelease = thumb.onReleaseOutside = function () {
        look(this, 1);
        drag = undefined;
    };
    sb.mouse = {onMouseMove: function () {
        if (drag != undefined && travel > 0) {
            sb.go(drag.first + Math.round((sb._ymouse - drag.y) * last / travel));
        }
    }, onMouseWheel: function (delta) {
        sb.go(first + (delta > 0 ? -1 : 1));
    }};
    Mouse.addListener(sb.mouse);
    sb.onUnload = function () {
        Mouse.removeListener(this.mouse);
    };
    place();
    return sb;
}
