// Edit Deck's card tags (tools/mod/card-tags.h, crates/yo3-server/src/card_tags.rs), in the game's own pieces. The DLL
// loads this movie into the Edit Deck movie's _root.yo3CardTags once the trunk lists cards, after it read the player's
// tags from the server.
//
// A card's tags are one byte, the game's own mark (KabanSelect+0x457E) that each trunk row gets as `mark.mark`: bit 7
// says it is ours, then Tag A-D (1, 2, 4, 8), Destiny (16), Ace (32) and Trump (64).
//  - Each tag shows as the game's own pill (the row's `mark` clip, which picks red, blue, green or yellow from its
//    `mark`): a copy per tag, stacked in the pill's corner. Destiny, Ace and Trump are a game pill with colour added.
//  - A right-click on a row opens the game's own Tag dialog (KabanSort 6, Filter by Tag's) for that card instead of
//    stepping through the game's one tag: MarkSet(card, 512) first tells the DLL which card (its place in the trunk's
//    list; 513 for a Spell or Trap, which can't be Ace). The DLL answers yo3Changed("place|byte" lines) when the dialog sets the card's tags, or "!why".
//  - A deck card's right-click (flash/deck-tags, in the deck's movie) opens the same dialog through yo3OpenTag: KabanSort
//    is this movie's callback.
//  - "#..." lines in yo3Changed are notes for the game's help line (an Ace or Trump that left another card), shown once
//    the dialog has closed (its closing clears the line).
var GD = gfx.io.GameDelegate;
var OURS = 128;
// Each tag's bit and the game's pill colour it is drawn from (1 red, 2 blue, 3 green, 4 yellow).
var BITS = [1, 2, 4, 8, 16, 32, 64];
var PILLS = [1, 2, 3, 4, 2, 2, 1];
var kaban = _root.kaban;

function rowClip(pos) {
    return kaban.kbpnl["l0" + pos];
}
// The Edit Deck trunk only: the shop and Trade Card use the same list.
function editing() {
    return kaban != undefined && !_root.shoptrad && !_root.selpresent;
}
function maskOf(row) {
    var m = row.mark.mark;
    return m != undefined && (m & OURS) ? m & 127 : 0;
}
// Destiny, Ace and Trump: the game's blue, blue and red pill with colour added (purple, cyan, pink).
var TINTS = [null, null, null, null,
             {ra: 100, ga: 100, ba: 100, aa: 100, rb: 130, gb: 0, bb: 0, ab: 0},
             {ra: 100, ga: 100, ba: 100, aa: 100, rb: 0, gb: 150, bb: 0, ab: 0},
             {ra: 100, ga: 100, ba: 100, aa: 100, rb: 0, gb: 10, bb: 120, ab: 0}];
// A row's pills: one copy of the game's pill per tag, five a column up from the pill's place, then a column to its left.
function pills(row) {
    var m = maskOf(row);
    var mark = row.mark;
    if (mark == undefined) {
        return;
    }
    // The game's own pill keeps its last colour for a byte of ours: hidden while the row is ours.
    mark._visible = !(mark.mark & OURS);
    var shown = 0;
    var k;
    for (k = 0; k < 7; k++) {
        var name = "yo3Pill" + k;
        var p = row[name];
        if (!(m & BITS[k])) {
            if (p != undefined) {
                p.removeMovieClip();
            }
            continue;
        }
        if (p == undefined) {
            mark.duplicateMovieClip(name, 16300 + k);
            p = row[name];
            if (TINTS[k] != null) {
                new Color(p).setTransform(TINTS[k]);
            }
        }
        // Its own script picks the colour from `mark` (set again each frame: the copy's first frame starts it at 0).
        if (p.mark != PILLS[k]) {
            p.mark = PILLS[k];
        }
        p._visible = true;
        // The pill is 20 x 10 (the hidden original's own size reads 0 on its empty frame).
        p._x = mark._x - Math.floor(shown / 5) * 22;
        p._y = mark._y - (shown % 5) * 11;
        shown++;
    }
}
// A note for the help line, and the frames to wait (the dialog's closing clears the line).
var note = "";
var noteWait = 0;
// The DLL's answer when the Tag dialog set a card's tags: the places in the list that changed ("place|byte" lines) and
// notes ("#..."), or "!why" (shown in the game's help line).
function yo3Changed(text) {
    if (text.charAt(0) == "!") {
        GD.call("setHelpText", [text.substr(1)]);
        return;
    }
    var lines = text.split("\n");
    var changed = {};
    var k;
    var notes = [];
    for (k = 0; k < lines.length; k++) {
        if (lines[k].charAt(0) == "#") {
            notes.push(lines[k].substr(1));
            continue;
        }
        var f = lines[k].split("|");
        if (f.length == 2) {
            changed[f[0]] = Number(f[1]);
        }
    }
    if (notes.length > 0) {
        note = notes.join(" ");
        noteWait = 8;
    }
    var pos;
    for (pos = 0; pos < 16; pos++) {
        var row = rowClip(pos);
        if (row != undefined && changed[row.cardid] != undefined) {
            row.mark.mark = changed[row.cardid] ? changed[row.cardid] | OURS : 0;
            pills(row);
        }
    }
}
_root.yo3Changed = yo3Changed;
// The DLL, for a deck card's right-click (it has named the card): the game's own Tag dialog.
_root.yo3OpenTag = function () {
    GD.call("KabanSort", [6]);
};

// A row's right-click opens the game's Tag dialog for its card (the row's own listener, which stepped the game's one
// tag, is taken off).
var rightClick = {};
rightClick.onMouseUp = function (button) {
    if (button != 2 || !editing()) {
        return;
    }
    var pos;
    for (pos = 0; pos < 16; pos++) {
        var row = rowClip(pos);
        if (row != undefined && row.enable && row.cardid >= 0 && row.hitTest(_root._xmouse, _root._ymouse)) {
            // 513 for a Spell or Trap (its race 23 or above, as the row hides its ATK/DEF): the dialog offers no Ace.
            GD.call("MarkSet", [row.cardid, row.race.CardKind >= 23 ? 513 : 512], row);
            GD.call("KabanSort", [6]);
            return;
        }
    }
};
Mouse.addListener(rightClick);

this.onEnterFrame = function () {
    if (noteWait > 0 && --noteWait == 0) {
        GD.call("setHelpText", [note]);
    }
    if (!editing()) {
        return;
    }
    var pos;
    for (pos = 0; pos < 16; pos++) {
        var row = rowClip(pos);
        if (row == undefined) {
            continue;
        }
        if (!row.yo3Hooked && row.mouseListener != undefined) {
            Mouse.removeListener(row.mouseListener);
            row.yo3Hooked = true;
        }
        pills(row);
    }
};
