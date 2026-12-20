// The card info panel's tags (tools/mod/card-tags.h, crates/yo3-server/src/card_tags.rs). The DLL loads this movie into
// the panel's movie (infowin.swf) as _root.yo3InfoTags and sets _root.yo3InfoTagsMask at every setCardText: the shown
// card's tags (Tag A-D 1, 2, 4, 8, Destiny 16, Ace 32, Trump 64, and 128 for a More card, #146: the printed cards the
// game never had, a white pill with the "MORE!" mark's navy edge), 0 for none or outside Edit Deck and the shop.
// Each tag is a pill in the game's colours with its name in the ATK/DEF line's own text format, in a row ending at that
// line's right edge, just above it (the space under the card's name). Too wide for that row, only the pills.
var BITS = [16, 32, 64, 1, 2, 4, 8, 128];
// Names in the game's language: the DLL's _root.yo3TagWords (Destiny|Ace|Trump|Tag A|...|Tag D: the game's own Tag A-D
// texts, or their ids $14141 to $14144, which the game's translator puts in place in its own font), English without it.
var NAMES = ["Destiny", "Ace", "Trump", "$14141", "$14142", "$14143", "$14144"];
if (_root.yo3TagWords != undefined && _root.yo3TagWords.split("|").length == 7) NAMES = _root.yo3TagWords.split("|");
// More is the pool's name, the same in every language (as the server's More Cards setting).
NAMES.push("More");
var COLOURS = [0x8C2AC8, 0x2BE8CE, 0xBE1A84, 0xC81E1E, 0x1E3CC8, 0x6EA92F, 0xF5A409, 0xE8EEF7];
var EDGES = [0x5A1088, 0x00A8B4, 0x7A0A54, 0x7A0A0A, 0x0A1A7A, 0x3A6A10, 0xA06000, 0x0F2D68];
var W = 13;
var H = 7;
var GAP = 3;
var seen = -1;

// One pill at (x, y) in `c`: the colour, a lighter left half, a darker edge, the turned-down corner.
function pill(c, x, y, colour, edge) {
    c.lineStyle(1, edge, 100);
    c.beginFill(colour, 100);
    c.moveTo(x, y);
    c.lineTo(x + W, y);
    c.lineTo(x + W, y + H - 2);
    c.lineTo(x + W - 2, y + H);
    c.lineTo(x, y + H);
    c.lineTo(x, y);
    c.endFill();
    c.lineStyle();
    c.beginFill(0xFFFFFF, 30);
    c.moveTo(x + 1, y + 1);
    c.lineTo(x + W / 2, y + 1);
    c.lineTo(x + W / 2, y + H - 1);
    c.lineTo(x + 1, y + H - 1);
    c.endFill();
    c.beginFill(0xFFFFFF, 70);
    c.moveTo(x + W, y + H - 2);
    c.lineTo(x + W - 2, y + H - 2);
    c.lineTo(x + W - 2, y + H);
    c.endFill();
}

function show(mask) {
    var win = _root.infwin;
    var line = win.atkdef;
    if (win == undefined || line == undefined) {
        return;
    }
    var row = win.yo3Tags;
    if (row != undefined) {
        row.removeMovieClip();
    }
    if (!mask) {
        return;
    }
    row = win.createEmptyMovieClip("yo3Tags", 16140);
    // The page it was drawn on (the card's).
    win.yo3Frame = win._currentframe;
    var format = line.getTextFormat();
    if (format.size != undefined) {
        format.size = Math.round(format.size * 0.8);
    }
    format.align = "left";
    var labels = [];
    var colours = [];
    var widths = [];
    var total = 0;
    var tall = 0;
    var k;
    for (k = 0; k < BITS.length; k++) {
        if (!(mask & BITS[k])) {
            continue;
        }
        var n = labels.length;
        row.createTextField("t" + n, 10 + n, 0, 0, 10, 10);
        var t = row["t" + n];
        t.embedFonts = line.embedFonts;
        t.selectable = false;
        t.autoSize = "left";
        t.setNewTextFormat(format);
        t.text = NAMES[k];
        // A `$` id's translation arrives without the new text format: the format again over the whole text.
        t.setTextFormat(format);
        t.textColor = 0xFFFFFF;
        labels.push(t);
        colours.push(k);
        widths.push(t._width);
        total += W + 2 + t._width + GAP;
        if (t._height > tall) {
            tall = t._height;
        }
    }
    var right = line._x + line._width - 2;
    // The row under the name is free from the panel's left edge (its card icons start on the line below).
    var named = total <= right - 4;
    if (!named) {
        total = labels.length * (W + GAP);
    }
    var top = line._y - tall + 1;
    var x = right - total + GAP;
    for (k = 0; k < labels.length; k++) {
        pill(row, x, top + (tall - H) / 2, COLOURS[colours[k]], EDGES[colours[k]]);
        x += W + 2;
        if (named) {
            labels[k]._x = x;
            labels[k]._y = top;
            x += widths[k] + GAP;
        } else {
            labels[k]._visible = false;
            x += GAP - 2;
        }
    }
}

this.onEnterFrame = function () {
    var mask = _root.yo3InfoTagsMask;
    if (mask == undefined) {
        mask = 0;
    }
    if (mask != seen) {
        seen = mask;
        show(mask);
    }
    // Only with the card's own page: the panel's other tabs (news, the player's) have no ATK/DEF line, and the row stays
    // after Edit Deck closes until the next card.
    var win = _root.infwin;
    if (win.yo3Tags != undefined) {
        win.yo3Tags._visible = win.atkdef != undefined && win.atkdef._visible && win._currentframe == win.yo3Frame;
    }
};
