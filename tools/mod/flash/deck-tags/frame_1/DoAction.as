// Edit Deck's Main, Extra and Side Deck cards and their tags (tools/mod/card-tags.h, crates/yo3-server/src/card_tags.rs).
// The DLL loads this movie into the deck's movie (deck_edit.swf) as _root.yo3DeckPills once it lays out a card. The deck
// is a movie of its own, without the trunk's pill, so a card's tags are drawn here in its shape and colours: a small tab
// with a darker edge and a turned-down corner, one per tag, stacked up the card's left edge (the part the next card
// leaves showing).
//  - The tags: CardSelect(0, 516) asks the DLL, which sets _root.yo3DeckTags to "row|byte" lines (Tag A-D 1, 2, 4, 8,
//    Destiny 16, Ace 32, Trump 64, and 128 for a More card, #146: a navy tab) now and after every change. A deck card's
//    `card_num` is its row.
//  - A right-click on a deck card: CardSelect(row, 514), and the DLL opens the game's own Tag dialog for it (the trunk's
//    KabanSort 6). CardSelect's own calls are [card, 0 or 1]; 512 and above are ours.
//  - Over a deck card the help line says the game's own "Right-click to insert a Tag." ($14147), as over the trunk.
var GD = gfx.io.GameDelegate;
// Each tag's bit and colour (the game's pills and dialog tiles: red, blue, green, yellow, then Destiny, Ace and Trump's).
var BITS = [16, 32, 64, 1, 2, 4, 8, 128];
var COLOURS = [0x8C2AC8, 0x2BE8CE, 0xBE1A84, 0xC81E1E, 0x1E3CC8, 0x6EA92F, 0xF5A409, 0xE8EEF7];
var EDGES = [0x5A1088, 0x00A8B4, 0x7A0A54, 0x7A0A0A, 0x0A1A7A, 0x3A6A10, 0xA06000, 0x0F2D68];
var W = 13;
var H = 6;
var tags = {};
var seen = null;
var hovered = null;

function parse(text) {
    var map = {};
    var lines = text.split("\n");
    var k;
    for (k = 0; k < lines.length; k++) {
        var f = lines[k].split("|");
        if (f.length == 2) {
            map[f[0]] = Number(f[1]);
        }
    }
    return map;
}
// One tab at (x, y) in `c`: the colour, a lighter left half, a darker edge, the turned-down corner.
function tab(c, x, y, colour, edge) {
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
// A card's tabs, drawn again only when its tags change (the clip goes with the card, under the hover's larger card).
function draw(card) {
    var mask = tags[String(card.card_num)];
    if (mask == undefined) {
        mask = 0;
    }
    if (card.yo3Mask == mask) {
        return;
    }
    card.yo3Mask = mask;
    var c = card.yo3Tabs;
    if (c == undefined) {
        c = card.createEmptyMovieClip("yo3Tabs", 1000);
    }
    c.clear();
    var shown = 0;
    var k;
    for (k = 0; k < BITS.length; k++) {
        if (mask & BITS[k]) {
            tab(c, 2, 56 - shown * (H + 1), COLOURS[k], EDGES[k]);
            shown++;
        }
    }
}
function everyCard(f) {
    var lists = [_root.main_deck, _root.side_deck, _root.extr_deck];
    var i;
    var j;
    for (i = 0; i < lists.length; i++) {
        var list = lists[i];
        if (list == undefined) {
            continue;
        }
        for (j = 0; j < list.length; j++) {
            if (list[j] != null && list[j] != undefined) {
                if (f(list[j])) {
                    return list[j];
                }
            }
        }
    }
    return null;
}
function over(card) {
    return card.inCursol == true;
}

var rightClick = {};
rightClick.onMouseUp = function (button) {
    if (button != 2) {
        return;
    }
    var card = everyCard(over);
    if (card != null && card.card_num > 0) {
        GD.call("CardSelect", [card.card_num, 514], _root);
    }
};
Mouse.addListener(rightClick);

GD.call("CardSelect", [0, 516], _root);
this.onEnterFrame = function () {
    var text = _root.yo3DeckTags;
    if (text != undefined && text != seen) {
        seen = text;
        tags = parse(text);
    }
    everyCard(function (card) {
        draw(card);
        return false;
    });
    var now = everyCard(over);
    if (now != hovered) {
        if (now != null) {
            GD.call("setHelpText", ["$14147"]);
        } else {
            GD.call("setHelpText", [""]);
        }
        hovered = now;
    }
};
