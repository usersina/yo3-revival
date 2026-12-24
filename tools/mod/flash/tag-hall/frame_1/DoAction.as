// The Tag Duel Hall (#97): Revival's own tile on the map, a ninth hex right of Kaiba Corporation's tower (the top
// row's next column). The connection DLL (tools/mod/tag-hall.h) loads this movie into _root.yo3Hall when the map
// starts (sisetuStart), so `this` is that clip, over the map (main.swf's bg_menu, which holds btn0-btn7). It draws
// nothing itself: the tile goes under bg_menu (depths below it), so that the game's hover over Kaiba Corporation (its
// tile at 1.5 times and its name balloon, bg_menu's `sw`) covers the hall as it covers the other tiles, and the hall's
// own hover is a copy of that `sw` inside bg_menu.
// The game draws each tile as one hexagon (main.swf shapes 48-55) filled from one painted atlas, bitmap 47, frame and
// scene together; the hall shows Kaiba Corporation's (shape 50) through a copy of the map, with its own picture cut to
// the painting's opening over it. Built by tools/mod/make-flash.py.
var hall = this;
var map = _root.bg_menu;
hall._x = map._x;
hall._y = map._y;
hall._xscale = map._xscale;
hall._yscale = map._yscale;
var GD = _global.gfx.io.GameDelegate;
var HELP = "Tag Duel Hall: team up with a partner against two opponents.";

// The hall's tile: Kaiba Corporation's (shape 50, placed at 373,72 in bg_menu) moved one column right (124.5) and one
// row up (72), in the shape's own coordinates (pixels, 167 by 145).
var ox = 373 + 124.5;
var oy = 72 - 72;
// The tile's outline, from shape 50's edges.
var OUTER = [[167, 72.5], [125.25, 145], [41.8, 145], [0, 72.5], [41.8, 0], [125.25, 0]];
// The painting's opening (the picture inside the frame), traced on bitmap 47: where the eight tiles' pixels differ,
// their frames being the same painting.
var OPENING = [[62, 12], [120, 12], [150, 63], [150, 65], [113, 126], [43, 126], [14, 76], [14, 72], [40, 29], [44, 21], [58, 20], [62, 14]];

// A closed path through `pts`, in the tile's coordinates, the tile's top left at x,y.
function outline(mc, pts, x, y) {
    mc.moveTo(x + pts[0][0], y + pts[0][1]);
    for (var p = 1; p < pts.length; p++) {
        mc.lineTo(x + pts[p][0], y + pts[p][1]);
    }
    mc.lineTo(x + pts[0][0], y + pts[0][1]);
}

function box(x, y, ww, hh, angle) {
    return {matrixType: "box", x: x, y: y, w: ww, h: hh, r: angle};
}

// The tile's clips: under bg_menu (depth 198 in main.swf's timeline, -16186), in its coordinates.
var UNDER = map.getDepth();
function underMap(name, d) {
    var mc = _root.createEmptyMovieClip(name, UNDER - d);
    mc._x = map._x;
    mc._y = map._y;
    mc._xscale = map._xscale;
    mc._yscale = map._yscale;
    return mc;
}

// The picture, drawn in the tile's own coordinates (its top left at 0,0) into `mc`, cut to the painting's opening;
// the normal tile and the hover's larger one each draw their own.
function drawPicture(mc) {
// The picture fills the opening's bounds (14-150 by 12-126), cut to the opening below.
var left = 14;
var top = 12;
var iw = 136;
var ih = 114;
var pcx = left + iw / 2;
// The placeholder picture (made for the project, until the owner's): a duel hall at dusk, its banners in the duel
// screen's two colours, light cyan and pink, and a sign over the door.
var pic = mc.createEmptyMovieClip("pic", 1);
pic.beginGradientFill("linear", [0x1a2556, 0x5b3a85, 0xd9825a], [100, 100, 100], [0, 150, 255], box(left, top, iw, ih * 0.75, Math.PI / 2));
pic.moveTo(left, top);
pic.lineTo(left + iw, top);
pic.lineTo(left + iw, top + ih);
pic.lineTo(left, top + ih);
pic.lineTo(left, top);
pic.endFill();
// Two searchlights.
pic.beginFill(0xffffff, 12);
pic.moveTo(pcx - iw * 0.35, top + ih);
pic.lineTo(pcx - iw * 0.05, top);
pic.lineTo(pcx + iw * 0.05, top);
pic.lineTo(pcx - iw * 0.2, top + ih);
pic.endFill();
pic.beginFill(0xffffff, 12);
pic.moveTo(pcx + iw * 0.35, top + ih);
pic.lineTo(pcx + iw * 0.12, top);
pic.lineTo(pcx + iw * 0.22, top);
pic.lineTo(pcx + iw * 0.2, top + ih);
pic.endFill();
// The ground.
pic.beginGradientFill("linear", [0x3b4150, 0x1d2028], [100, 100], [0, 255], box(left, top + ih * 0.78, iw, ih * 0.22, Math.PI / 2));
pic.moveTo(left, top + ih * 0.78);
pic.lineTo(left + iw, top + ih * 0.78);
pic.lineTo(left + iw, top + ih);
pic.lineTo(left, top + ih);
pic.endFill();
// The hall: a wide front under a low roof.
var hx = pcx - iw * 0.32;
var hy = top + ih * 0.36;
var hw = iw * 0.64;
var hh2 = ih * 0.44;
pic.beginGradientFill("linear", [0xa9b3c2, 0x6c7688], [100, 100], [0, 255], box(hx, hy, hw, hh2, Math.PI / 2));
pic.moveTo(hx, hy);
pic.lineTo(hx + hw, hy);
pic.lineTo(hx + hw, hy + hh2);
pic.lineTo(hx, hy + hh2);
pic.lineTo(hx, hy);
pic.endFill();
pic.beginFill(0x3d4556, 100);
pic.moveTo(hx - 6, hy);
pic.lineTo(pcx, hy - ih * 0.14);
pic.lineTo(hx + hw + 6, hy);
pic.lineTo(hx - 6, hy);
pic.endFill();
// Columns.
for (var i = 0; i < 4; i++) {
    rect(pic, hx + 4 + i * (hw - 12) / 3, hy + 4, 4, hh2 - 4, 0xd8dee6, 70);
}
// The door.
rect(pic, pcx - hw * 0.16, hy + hh2 * 0.42, hw * 0.32, hh2 * 0.58, 0x1f2430, 100);
rect(pic, pcx - 1, hy + hh2 * 0.42, 2, hh2 * 0.58, 0x5e6878, 100);
// The banners, one each side of the door.
rect(pic, hx + hw * 0.12, hy + 6, hw * 0.13, hh2 * 0.6, 0x7fd0f4, 100);
rect(pic, hx + hw * 0.75, hy + 6, hw * 0.13, hh2 * 0.6, 0xe8707e, 100);
// The sign.
rect(pic, pcx - hw * 0.36, hy + hh2 * 0.12, hw * 0.72, hh2 * 0.24, 0x0b0f16, 100);
pic.lineStyle(1, 0xd6dce2, 100);
pic.moveTo(pcx - hw * 0.36, hy + hh2 * 0.12);
pic.lineTo(pcx + hw * 0.36, hy + hh2 * 0.12);
pic.lineTo(pcx + hw * 0.36, hy + hh2 * 0.36);
pic.lineTo(pcx - hw * 0.36, hy + hh2 * 0.36);
pic.lineTo(pcx - hw * 0.36, hy + hh2 * 0.12);
pic.lineStyle();
pic.createTextField("sign", 2, pcx - hw * 0.36, hy + hh2 * 0.12 - 1, hw * 0.72, hh2 * 0.26);
pic.sign.embedFonts = true;
pic.sign.selectable = false;
pic.sign.html = true;
pic.sign.htmlText = "<p align=\"center\"><font face=\"$DefaultFont\" size=\"9\" color=\"#FFE08A\"><b>TAG DUEL</b></font></p>";

// The picture shows inside the frame only.
var mask = mc.createEmptyMovieClip("mask", 2);
mask.beginFill(0x000000, 100);
outline(mask, OPENING, 0, 0);
mask.endFill();
pic.setMask(mask);
}

// The frame: the game's own. Shapes can't be copied from ActionScript, but the map can: a copy of bg_menu at its last
// frame (frame 5 stops), its buttons hidden, moved one column right and one row up so that Kaiba Corporation's tile
// lands on the hall's place, and masked to that tile. Our picture goes over its picture, as the game lays each tile's
// picture over its frame (main.swf: the frames at depths 1-8, the pictures at 9-16).
var copy = map.duplicateMovieClip("yo3HallFrame", UNDER - 4);
copy.gotoAndStop(5);
copy._x = map._x + 124.5 * map._xscale / 100;
copy._y = map._y - 72 * map._yscale / 100;
for (var b = 0; b < 8; b++) {
    copy["btn" + b]._visible = false;
}
var frameMask = underMap("yo3HallMask", 1);
frameMask.beginFill(0x000000, 100);
outline(frameMask, OUTER, ox, oy);
frameMask.endFill();
copy.setMask(frameMask);
// The copy's own script registered sisetuStart for itself: the map's is put back (a few frames, as the copy's script
// runs when it first plays).
var restored = 0;
function restoreMap() {
    if (restored < 10) {
        GD.addCallBack("sisetuStart", map, "sisetuStart");
        restored++;
    }
}

var tile = underMap("yo3HallTile", 3);
drawPicture(tile.createEmptyMovieClip("art", 1));
tile.art._x = ox;
tile.art._y = oy;
// The other tiles' grey while another is pointed at (bg_menu's `gray`, sprite 58: each tile's hexagon in 0x333333,
// fading in to half over its first eight frames).
var GREY_STEP = 50 / 7;
var grey = underMap("yo3HallGrey", 2);
grey.beginFill(0x333333, 100);
outline(grey, OUTER, ox, oy);
grey.endFill();
grey._alpha = 0;

// The hover: the game's own (bg_menu's `sw`, sprite 98), a copy inside bg_menu just over it (below btn0 at 36). Its
// frame "btn4" is Kaiba Corporation's: its tile at 1.5 times, centred on the tile (moved by -41,-36), and its name
// balloon (sprites 69-97: the balloon opening, then its `comment` field). Moved one column right and one row up, its
// tile lands on the hall's; the hall's picture goes over it at the same size, and the balloon names the hall.
var NAME = "Tag Duel Hall";
var big = map.sw.duplicateMovieClip("yo3HallBig", map.sw.getDepth() + 1);
big._x = map.sw._x + 124.5;
big._y = map.sw._y - 72;
big.gotoAndStop(1);
// The hall's picture over the larger tile, inside the copy (a clip made there stays when it changes frame), and the
// balloon moved over the picture.
var bigArt = big.createEmptyMovieClip("art", 1);
drawPicture(bigArt);
bigArt._x = ox - 41 - 124.5;
bigArt._y = oy - 36 + 72;
bigArt._xscale = 150;
bigArt._yscale = 150;
bigArt._visible = false;
// The balloon, placed as Blister's Hideout's is (the map's other edge tile): over the larger tile's lower left
// corner, 2,137 from its top left.
var BALLOON_X = ox - 41 + 2;
var BALLOON_Y = oy - 36 + 137;
function balloon() {
    return big.balloon;
}
function showBig(now) {
    // Moved off the timeline, the balloon stays when the copy goes back to its first frame: removed by hand.
    big.balloon.removeMovieClip();
    big.gotoAndStop(now ? "btn4" : 1);
    bigArt._visible = now;
    if (!now) {
        return;
    }
    for (var k in big) {
        var b = big[k];
        if (b instanceof MovieClip && b != bigArt) {
            b.swapDepths(2);
            b._name = "balloon";
            b._x = BALLOON_X - big._x;
            b._y = BALLOON_Y - big._y;
            return;
        }
    }
}
// The balloon's text field is made on its ninth frame, with Kaiba Corporation's name: the hall's from then on.
function nameBalloon() {
    var b = balloon();
    if (b.comment != undefined && b.comment.text != NAME) {
        b.comment.text = NAME;
    }
}

// The map's own hover and click, as sisetuStart wires the other tiles: the help line, the sounds and the other tiles
// greyed. Nothing while the map is locked (the startup steps, another screen opening).
function usable() {
    return _root.sisetuEnable != false && map.enabled != false && _root.yo3TeamOpen != true && _root.yo3SoonOpen != true;
}
// The game's movies here get no mouse events on a clip of their own (live: onRollOver never ran, inside bg_menu or
// over it), so the hall follows the pointer itself each frame (hitTest on its hexagon) and takes the click from a Mouse
// listener.
var over = false;
function setOver(now) {
    if (now == over) {
        return;
    }
    over = now;
    if (now) {
        GD.call("playSE", ["SE_FOCUS"]);
        GD.call("setHelpText", [HELP]);
        map.gray.gotoAndStop(2);
    } else {
        GD.call("setHelpText", [""]);
        map.gray.gotoAndStop(1);
    }
    showBig(now);
}
hall.onEnterFrame = function () {
    var inside = frameMask.hitTest(_root._xmouse, _root._ymouse, true);
    restoreMap();
    lobbyFrame();
    setOver(inside && usable());
    if (over) {
        nameBalloon();
    }
    // Greyed while another tile is pointed at, as the game greys its own.
    if (!over && map.gray._currentframe > 1) {
        grey._alpha = Math.min(50, grey._alpha + GREY_STEP);
    } else {
        grey._alpha = 0;
    }
};
var listener = {};
listener.onMouseUp = function () {
    if (!over || !usable()) {
        return;
    }
    GD.call("playSE", ["SE_CURSOR"]);
    askLobby();
};
Mouse.addListener(listener);
// The DLL's answer to YO3TagHall.
hall.yo3Opened = function (text) {
    GD.call("setHelpText", [text]);
    // The team screen: the game's Kaiba Corporation movie with our timeline, made by the launcher (yo3_data::swf), opened
    // by its name beside the game's movies (paths are the loading movie's, data/gfx/).
    var team = _root.createEmptyMovieClip("yo3Team", 9000);
    team.loadMovie("yo3_tag_team.swf");
};

// The map's two tiles the game never finished: btn5, the Arcade (text 11004, help 11024 "Play a minigame."), and btn6,
// the Team Meeting Place (11007, help 11027 "Exchange information with a team member."). main.swf's sisetuStart wires
// btn0-btn4 and btn7 only, and the game ships no screen for either (docs/client-internals.md, "The map"). They get the
// other tiles' hover (the larger tile, its name balloon, the others greyed, the sounds and the help line) and a click
// opens a "coming soon" note of ours: the owner's "ARTWORK NOT FOUND" card (Budget went to Blue-Eyes), a joke, and a
// Donate button (the DLL opens the project's donation page).
var SOON = [
    {btn: 5, name: "Arcade", help: "Arcade: minigames, coming soon.",
     text: "We had big plans for the Arcade. Then the budget went to Blue-Eyes.",
     pitch: "Donating might speed things up. We'll hide it from Kaiba."},
    {btn: 6, name: "Team Meeting Place", help: "Team Meeting Place: a board for your team, coming soon.",
     text: "The Team Meeting Place was next on the list. Then Kaiba bought another Blue-Eyes.",
     pitch: "Donating might speed things up, before he buys a fourth."}
];
// The larger tile's name balloon (the hover clip's frame "btnN" draws it; its `comment` field appears on the balloon's
// ninth frame and is empty for these two): named while pointed at.
function nameSoonBalloon(name) {
    for (var k in map.sw) {
        var b = map.sw[k];
        if (b instanceof MovieClip && b.comment != undefined && b.comment.text != name) {
            b.comment.text = name;
        }
    }
}
var soonOver = null;
function wireSoon(entry) {
    var b = map["btn" + entry.btn];
    b.onRollOver = function () {
        if (!usable()) {
            return;
        }
        soonOver = entry;
        GD.call("playSE", ["SE_FOCUS"]);
        GD.call("setHelpText", [entry.help]);
        map.gray.gotoAndStop(2);
        map.sw.gotoAndStop("btn" + entry.btn);
    };
    b.onRollOut = b.onDragOut = function () {
        if (soonOver != entry) {
            return;
        }
        soonOver = null;
        GD.call("setHelpText", [""]);
        map.gray.gotoAndStop(1);
        map.sw.gotoAndStop(1);
    };
    b.onRelease = function () {
        if (!usable()) {
            return;
        }
        GD.call("playSE", ["SE_CURSOR"]);
        this.onRollOut();
        openSoon(entry);
    };
}
for (var e = 0; e < SOON.length; e++) {
    wireSoon(SOON[e]);
}
var soonWatch = _root.createEmptyMovieClip("yo3SoonWatch", 9049);
soonWatch.onEnterFrame = function () {
    if (soonOver != null) {
        nameSoonBalloon(soonOver.name);
    }
    // Another screen took the map (the menu bar's buttons stay usable): the note goes with it.
    if (_root.yo3SoonOpen == true && map.enabled == false) {
        closeSoon(false);
        closeInvite();
    }
};

// The note: a dialog in Desktop's style over the darkened map, the tile's name, the card, the joke, Donate and Maybe
// later. While it shows the
// map's other tiles are off (their handlers set aside, as the game blanks a tile's while its screen opens) and put
// back when it closes.
var stashed = null;
#include "shared/dialog.as"
// The thanks on the help line after Donate (the DLL opens the project's donation page: YO3Donate, tag-hall.h).
var THANKS = "Thank you! The donation page opens in your browser.";
function stashTiles() {
    stashed = [];
    for (var b = 0; b < 8; b++) {
        var btn = map["btn" + b];
        stashed[b] = {btn: btn, r: btn.onRelease, o: btn.onRollOver, u: btn.onRollOut, d: btn.onDragOut};
        btn.onRelease = btn.onRollOver = btn.onRollOut = btn.onDragOut = undefined;
    }
}
function openSoon(entry) {
    closeSoon(false);
    _root.yo3SoonOpen = true;
    stashTiles();
    // Desktop's dialog width (470).
    var note = openDialog(_root, "yo3Soon", 9050, entry.name, 470, RIM + STRIP_H + 12 + 218 + 14 + RIM, function () {
        closeSoon(true);
    });
    var fr = note.fr;
    // The owner's "ARTWORK NOT FOUND" card (300 by 435, shown at half), with a thin rim.
    var CX = note.x0;
    var CY = note.y0;
    fr.lineStyle(1, CHROME_EDGE, 100);
    fr.moveTo(CX - 1, CY - 1);
    fr.lineTo(CX + 151, CY - 1);
    fr.lineTo(CX + 151, CY + 219);
    fr.lineTo(CX - 1, CY + 219);
    fr.lineTo(CX - 1, CY - 1);
    fr.lineStyle();
    var card = note.createEmptyMovieClip("card", 6);
    card._x = CX;
    card._y = CY;
    card._xscale = 50;
    card._yscale = 50;
    card.createEmptyMovieClip("pic", 1).loadMovie("yo3_budget-went-to-blue-eyes.png");
    var TX = CX + 150 + 16;
    var TW = note.x1 - TX;
    textField(note, "soon", 7, TX, CY - 4, TW, 26,
        "<font face=\"$DefaultFont\" size=\"18\" color=\"#1B2130\"><b>Coming soon (ish)</b></font>");
    textField(note, "body", 8, TX, CY + 26, TW, 60,
        "<font face=\"$DefaultFont\" size=\"14\" color=\"#1B2130\">" + entry.text + "</font>");
    textField(note, "pitch", 9, TX, CY + 96, TW, 60,
        "<font face=\"$DefaultFont\" size=\"14\" color=\"#4D5566\">" + entry.pitch + "</font>");
    // The footer's actions: the main one rightmost, the quiet one left of it, level with the card's foot.
    var BTN_H = 34;
    var FY = CY + 218 - BTN_H;
    var DW = 124;
    var LW = 118;
    var donate = noteButton(note, "donate", 10, note.x1 - DW, FY, DW, BTN_H, "Donate", true, true);
    donate.onRelease = function () {
        GD.call("playSE", ["SE_CURSOR"]);
        GD.call("YO3Donate", []);
        closeSoon(false);
        GD.call("setHelpText", [THANKS]);
    };
    var later = noteButton(note, "later", 11, note.x1 - DW - 8 - LW, FY, LW, BTN_H, "Maybe later", false, false);
    later.onRelease = function () {
        closeSoon(true);
    };
}
function closeSoon(sound) {
    var note = _root.yo3Soon;
    if (note == undefined) {
        return;
    }
    if (sound) {
        GD.call("playSE", ["SE_CURSOR"]);
    }
    note.removeMovieClip();
    restoreTiles();
    _root.yo3SoonOpen = false;
}
function restoreTiles() {
    for (var b = 0; stashed != null && b < 8; b++) {
        var s = stashed[b];
        s.btn.onRelease = s.r;
        s.btn.onRollOver = s.o;
        s.btn.onRollOut = s.u;
        s.btn.onDragOut = s.d;
    }
    stashed = null;
}

// The tag duel lobby (#97): this movie, there as long as the map is, hears what the server tells about it (the DLL's
// YO3TagNews, asked ten times a second; crates/yo3-server/src/front/tag_lobby.rs says the words) and opens the lobby's
// screen (tag-team) whenever the player is in one: from the hall's tile (a lobby of one's own), from the Duel Menu's Tag
// Duel (the list below), an accepted invitation, or back on the map from a duel or another screen.
var room = undefined;
var lobbyWanted = false;
var browseWanted = false;
var heard = false;
var helloAt = -99999;
var askedAt = undefined;
var invite = undefined;
var inviteShown = false;
var newsTick = 0;
// The help line's note, to be cleared after a while, and why the player is out of their lobby, for its dialog.
var saidAt = undefined;
var outText = undefined;
var PREVIEW = hall.preview == "1";
function ask(words) {
    GD.call("YO3TagAsk", [words]);
}
// A lobby of one's own, for a duel with the computer or friends one invites.
function askLobby() {
    ask("new|0");
    askedAt = getTimer();
}
function news(text) {
    var kind = text.split("\n")[0].split("|");
    var team = _root.yo3TeamOpen == true ? _root.yo3Team : undefined;
    heard = true;
    if (kind[0] == "room") {
        askedAt = undefined;
        _root.yo3Room = text;
        if (team != undefined) {
            team.yo3Room(text);
        } else if (kind[2] != "duel") {
            // While its duel is played the map leaves it alone (someone back early may do as they like).
            lobbyWanted = true;
            closeTables(true);
        }
    } else if (kind[0] == "none") {
        _root.yo3Room = undefined;
        lobbyWanted = false;
        if (team != undefined) {
            team.yo3Closed();
        }
    } else if (kind[0] == "invite") {
        invite = {room: kind[1], host: kind[2], partner: kind[3] == "1"};
        closeInvite();
    } else if (kind[0] == "noinvite") {
        invite = undefined;
        closeInvite();
    } else if (kind[0] == "list") {
        drawTables(text);
    } else if (kind[0] == "out") {
        outText = kind[1];
    } else if (kind[0] == "note") {
        if (team != undefined) {
            team.yo3Note(kind[1]);
        } else {
            GD.call("setHelpText", [kind[1]]);
            saidAt = getTimer();
            _root.yo3Tables.note.htmlText = "<font face=\"$DefaultFont\" size=\"13\" color=\"#A02020\">" + escapeHtml(kind[1]) + "</font>";
        }
    }
}
hall.yo3News = news;
hall.yo3Browse = function () {
    browseWanted = true;
};
// The Duel Menu opened (the DLL: tag-lobby.h): the list closes, rather than lie under a second dialog.
hall.yo3MenuUp = function () {
    closeTables(true);
};
function lobbyFrame() {
    if (_root.sisetuEnable == false) {
        return;
    }
    // Said until the server answers: the map may be up before the connection.
    if (!heard && getTimer() - helloAt > 3000) {
        helloAt = getTimer();
        ask("hello");
    }
    if (++newsTick % 3 == 0) {
        GD.call("YO3TagNews", []);
    }
    if (askedAt != undefined && getTimer() - askedAt > 5000) {
        askedAt = undefined;
        GD.call("setHelpText", ["The server didn't answer. Try again in a moment."]);
    }
    if (saidAt != undefined && getTimer() - saidAt > 6000) {
        saidAt = undefined;
        GD.call("setHelpText", [""]);
    }
    if (outText != undefined && usable()) {
        showOut();
    }
    if (invite != undefined && !inviteShown && (usable() || _root.yo3TeamOpen == true && _root.yo3SoonOpen != true && map.enabled != false)) {
        showInvite();
    }
    if (!usable()) {
        return;
    }
    // Back from a duel with the computer: the DLL sets the flag.
    if (_root.yo3HallReopen == true) {
        _root.yo3HallReopen = false;
        if (_root.yo3Room == undefined) {
            askLobby();
        }
    }
    if (lobbyWanted) {
        lobbyWanted = browseWanted = false;
        GD.call("YO3TagHall", []);
    } else if (browseWanted) {
        browseWanted = false;
        openTables();
    }
}

// The dialogs on the map close as the "coming soon" note does: its tiles' handlers put back.
function mapDialog(name, title, W, H, close, CY) {
    closeSoon(false);
    _root.yo3SoonOpen = true;
    if (stashed == null) {
        stashTiles();
    }
    return openDialog(_root, name, 9050, title, W, H, close, CY);
}
function closeMapDialog(name) {
    if (_root[name] == undefined) {
        return;
    }
    _root[name].removeMovieClip();
    restoreTiles();
    _root.yo3SoonOpen = false;
}

// Taken out of the lobby by its host: the screen closed under the player's hands, so a dialog says why.
function showOut() {
    var text = outText;
    outText = undefined;
    GD.call("playSE", ["SE_CANCEL"]);
    var shut = function () {
        GD.call("playSE", ["SE_CURSOR"]);
        closeMapDialog("yo3Out");
    };
    var note = mapDialog("yo3Out", "Tag Duel", 420, 150, shut);
    dialogText(note, "text", 7, note.x0, note.y0 + 4, note.x1 - note.x0, 44, 16, "#1B2130", escapeHtml(text), "center");
    noteButton(note, "ok", 10, (note.x0 + note.x1) / 2 - 55, note.y1 - 34, 110, 34, "OK", true).onRelease = shut;
}

// An invitation: who asks, and on which side one would play.
function showInvite() {
    inviteShown = true;
    GD.call("playSE", ["SE_DECIDE"]);
    var note = mapDialog("yo3Invite", "Tag Duel", 420, 190, function () {
        answerInvite(false);
    });
    var ww = note.x1 - note.x0;
    dialogText(note, "text", 7, note.x0, note.y0, ww, 26, 17, "#1B2130", "<b>" + escapeHtml(invite.host) + "</b> asks you to a tag duel.");
    dialogText(note, "side", 8, note.x0, note.y0 + 30, ww, 24, 14, "#4D5566", invite.partner ? "You would be their partner." : "You would play against them.");
    noteButton(note, "yes", 10, note.x1 - 110, note.y1 - 34, 110, 34, "Join", true).onRelease = function () {
        answerInvite(true);
    };
    noteButton(note, "no", 11, note.x1 - 110 - 8 - 110, note.y1 - 34, 110, 34, "Not now", false).onRelease = function () {
        answerInvite(false);
    };
}
function closeInvite() {
    inviteShown = false;
    closeMapDialog("yo3Invite");
}
function answerInvite(yes) {
    GD.call("playSE", [yes ? "SE_DECIDE" : "SE_CANCEL"]);
    ask(yes ? "answer|yes" : "answer|no");
    invite = undefined;
    closeInvite();
}

// The open tag duels (the Duel Menu's Tag Duel): each with its teams, Join, and a new one of one's own, open to all.
// Each row says its host, then a line a team: two computers' names together don't fit half a line.
var TABLE_ROWS = 4;
var TABLE_H = 64;
var tables = [];
var tablesFirst = 0;
var tablesAt = 0;
function openTables() {
    tables = undefined;
    tablesFirst = 0;
    // In the 1024x600 frame (the map's setH600 moved it to y 38) its foot stays above the open chat (y 432).
    var H = RIM + STRIP_H + 12 + TABLE_ROWS * TABLE_H + 12 + 34 + 14 + RIM;
    var note = mapDialog("yo3Tables", "Tag Duel", 516, H, closeTables, map._y == 38 ? 426 - H / 2 : undefined);
    var ww = note.x1 - note.x0;
    rect(note.fr, note.x0, note.y0, ww, TABLE_ROWS * TABLE_H, 0xffffff, 55);
    noteButton(note, "make", 10, note.x1 - 170, note.y1 - 34, 170, 34, "New tag duel", true, false, 14, "Make a tag duel that anyone can join.").onRelease = function () {
        GD.call("playSE", ["SE_DECIDE"]);
        closeTables(true);
        ask("new|1");
        askedAt = getTimer();
    };
    noteButton(note, "shut", 11, note.x1 - 170 - 8 - 90, note.y1 - 34, 90, 34, "Close", false).onRelease = function () {
        closeTables();
    };
    dialogText(note, "note", 12, note.x0, note.y1 - 32, ww - 280, 36, 13, "#4D5566", "");
    dialogText(note, "empty", 13, note.x0, note.y0 + TABLE_ROWS * TABLE_H / 2 - 24, ww, 50, 15, "#4D5566", "Looking for open tag duels...", "center");
    note.wheel = {onMouseWheel: function (delta) {
        tablesFirst += delta > 0 ? -1 : 1;
        paintTables();
    }};
    Mouse.addListener(note.wheel);
    note.onEnterFrame = function () {
        if (getTimer() - tablesAt > 3000) {
            tablesAt = getTimer();
            ask("list");
        }
        // Another screen took the map.
        if (map.enabled == false) {
            closeTables(true);
        }
    };
    tablesAt = getTimer();
    ask("list");
    if (PREVIEW) {
        drawTables("list\ntable|7|Kuriboss|1|invited|20|Kuriboss|\ntable|9|Marik_99|3|join|20|Marik_99, Odion|Ishizu\ntable|4|Tea|2|full|20|Tea, Yugi|Seto Kaiba (computer), Mokuba Kaiba (computer)\ntable|5|Joey_W|4|duel|3|Joey_W, Serenity|Tristan, Duke\n");
    }
}
function closeTables(quiet) {
    if (_root.yo3Tables == undefined) {
        return;
    }
    if (quiet != true) {
        GD.call("playSE", ["SE_CANCEL"]);
    }
    Mouse.removeListener(_root.yo3Tables.wheel);
    closeMapDialog("yo3Tables");
}
function drawTables(text) {
    if (_root.yo3Tables == undefined || text == tables.text) {
        return;
    }
    tables = [];
    tables.text = text;
    var lines = text.split("\n");
    for (var i = 1; i < lines.length; i++) {
        var f = lines[i].split("|");
        if (f[0] == "table") {
            tables.push({id: f[1], host: f[2], people: Number(f[3]), state: f[4], blue: f[6], red: f[7]});
        }
    }
    paintTables();
}
function paintTables() {
    var note = _root.yo3Tables;
    if (tables == undefined) {
        return;
    }
    tablesFirst = Math.max(0, Math.min(tablesFirst, tables.length - TABLE_ROWS));
    note.empty.htmlText = "<p align=\"center\"><font face=\"$DefaultFont\" size=\"15\" color=\"#4D5566\">" + (tables.length > 0 ? ""
        : "No tag duel is open right now.\nMake a new one: others find it here and can join.") + "</font></p>";
    for (var r = 0; r < TABLE_ROWS; r++) {
        note["row" + r].removeMovieClip();
        var t = tables[tablesFirst + r];
        if (t == undefined) {
            continue;
        }
        var row = note.createEmptyMovieClip("row" + r, 20 + r);
        row._x = note.x0;
        row._y = note.y0 + r * TABLE_H;
        var ww = note.x1 - note.x0;
        rect(row, 0, 1, ww, TABLE_H - 2, t.state == "invited" ? 0xffe9a8 : 0xe6e9ee, 100);
        var usableRow = t.state == "join" || t.state == "invited";
        var said = t.state == "invited" ? "  <font color=\"#8A5A00\">asks you to join</font>" : "";
        dialogText(row, "host", 1, 10, 4, ww - 130, 24, 15, usableRow ? "#1B2130" : "#7B848F", "<b>" + escapeHtml(t.host) + "</b>" + said);
        var side = function (names, colour) {
            return "<font color=\"" + colour + "\"><b>" + (names == "" ? "-" : escapeHtml(names)) + "</b></font>";
        };
        fitLine(dialogText(row, "blue", 2, 10, 25, ww - 130, 20, 12, "#4D5566", side(t.blue, "#0E6E8C")), 12);
        fitLine(dialogText(row, "red", 4, 10, 42, ww - 130, 20, 12, "#4D5566", "vs  " + side(t.red, "#A8405E")), 12);
        if (usableRow) {
            noteButton(row, "join", 3, ww - 104, 16, 96, 32, "Join", true).onRelease = joinTable(t.id);
        } else {
            dialogText(row, "state", 3, ww - 112, 22, 104, 22, 13, "#7B848F", t.state == "duel" ? "Duelling" : "Full", "center");
        }
    }
}
// A text on one line, smaller until it fits its field (two computers with long names).
function fitLine(t, size) {
    t.wordWrap = false;
    var format = new TextFormat();
    while (t.textWidth > t._width - 6 && size > 8) {
        size--;
        format.size = size;
        t.setTextFormat(format);
    }
}
function joinTable(id) {
    return function () {
        GD.call("playSE", ["SE_DECIDE"]);
        ask("join|" + id);
    };
}
