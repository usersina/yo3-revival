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
#include "shared/words.as"
#include "shared/npc-names.as"
var HELP = tr("Tag Duel Hall: team up with a partner against two opponents.");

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
pic.sign.htmlText = "<p align=\"center\"><font face=\"$DefaultFont\" size=\"9\" color=\"#FFE08A\"><b>" + tr("TAG DUEL") + "</b></font></p>";
fitLine(pic.sign, 9);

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
var NAME = tr("Tag Duel Hall");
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
    if (_root.yo3Room != undefined) {
        askLobby(); // back to the lobby one is in
        return;
    }
    // Others' open tag duels first, when there are any to join: a lobby of one's own would hide them.
    enterWanted = true;
    askedAt = getTimer();
    ask("list");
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
    {btn: 5, name: tr("Arcade"), help: tr("Arcade: minigames, coming soon."),
     text: tr("We had big plans for the Arcade. Then the budget went to Blue-Eyes."),
     pitch: tr("Donating might speed things up. We'll hide it from Kaiba.")},
    {btn: 6, name: tr("Team Meeting Place"), help: tr("Team Meeting Place: a board for your team, coming soon."),
     text: tr("The Team Meeting Place was next on the list. Then Kaiba bought another Blue-Eyes."),
     pitch: tr("Donating might speed things up, before he buys a fourth.")}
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

// Our dialogs on the map are made inside the kit's own movie (yo3_kit.swf, which the launcher puts beside the game's): its
// pieces attach only there. Loaded with the map, long before anything opens one.
var kitHolder = _root.createEmptyMovieClip("yo3Kit", 9050);
var kit = kitHolder.createEmptyMovieClip("kit", 1);
kit.loadMovie("yo3_kit.swf");
// Loading replaces what is in the clip: nothing opens there before it is done.
function kitReady() {
    return kit.getBytesTotal() > 100 && kit.getBytesLoaded() >= kit.getBytesTotal();
}
// While one shows the map's other tiles are off (their handlers set aside, as the game blanks a tile's while its screen
// opens) and put back when it closes.
var stashed = null;
#include "shared/dialog.as"
#include "shared/icons.as"
// The thanks on the help line after Donate (the DLL opens the project's donation page: YO3Donate, tag-hall.h).
var THANKS = tr("Thank you! The donation page opens in your browser.");
function stashTiles() {
    // A tile pointed at as it opens never hears the pointer leave: its highlight goes now.
    if (map.gray._currentframe > 1) {
        soonOver = null;
        GD.call("setHelpText", [""]);
        map.gray.gotoAndStop(1);
        map.sw.gotoAndStop(1);
    }
    stashed = [];
    for (var b = 0; b < 8; b++) {
        var btn = map["btn" + b];
        stashed[b] = {btn: btn, r: btn.onRelease, o: btn.onRollOver, u: btn.onRollOut, d: btn.onDragOut};
        btn.onRelease = btn.onRollOver = btn.onRollOut = btn.onDragOut = undefined;
    }
}
// The "coming soon" note: the tile's name, the owner's card, the joke, Donate and Maybe later.
function openSoon(entry) {
    closeSoon(false);
    _root.yo3SoonOpen = true;
    stashTiles();
    var note = openDialog(kit, "yo3Soon", 1, entry.name, 440, 240, [
        {label: tr("Donate"), w: 124, help: tr("Opens the project's donation page in your browser."), act: function () {
            GD.call("playSE", ["SE_CURSOR"]);
            GD.call("YO3Donate", []);
            closeSoon(false);
            GD.call("setHelpText", [THANKS]);
        }},
        {label: tr("Maybe later"), w: 124, act: function () {
            closeSoon(true);
        }}
    ], function () {
        closeSoon(true);
    }, dialogMiddle(240));
    // The owner's "ARTWORK NOT FOUND" card (300 by 435, shown at half).
    var card = note.createEmptyMovieClip("card", 60);
    card._x = note.x0 + 12;
    card._y = note.y0 + 11;
    card._xscale = 50;
    card._yscale = 50;
    card.createEmptyMovieClip("pic", 1).loadMovie("yo3_budget-went-to-blue-eyes.png");
    var TX = note.x0 + 180;
    var TW = note.x1 - TX - 14;
    fitLine(dialogText(note, "soon", 61, TX, note.y0 + 18, TW, 26, 18, "#000000", "<b>" + tr("Coming soon (ish)") + "</b>"), 18);
    dialogText(note, "body", 62, TX, note.y0 + 56, TW, 80, 15, "#000000", entry.text);
    dialogText(note, "pitch", 63, TX, note.y0 + 142, TW, 80, 15, "#444444", entry.pitch);
}
function closeSoon(sound) {
    var note = kit.yo3Soon;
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
var enterWanted = false;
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
        // Another lobby than before: joined from the list, which lies over one's own.
        if (_root.yo3Room.split("|")[1] != kind[1]) {
            closeTables(true);
        }
        _root.yo3Room = text;
        enterWanted = false;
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
        if (enterWanted) {
            enterWanted = false;
            askedAt = undefined;
            if (text.indexOf("|join|") < 0 && text.indexOf("|invited|") < 0) {
                askLobby();
            } else {
                browseWanted = true;
            }
        }
        drawTables(text);
    } else if (kind[0] == "out") {
        outText = kind[1];
    } else if (kind[0] == "note") {
        if (team != undefined) {
            team.yo3Note(kind[1]);
        } else {
            GD.call("setHelpText", [kind[1]]);
            saidAt = getTimer();
        }
    }
}
hall.yo3News = news;
// The faces the game rendered of the lobby's people, for the team screen (the DLL: tag-lobby.h).
hall.yo3Faces = function (text) {
    _root.yo3Faces = text;
    if (_root.yo3TeamOpen == true) {
        _root.yo3Team.yo3Faces(text);
    }
};
hall.yo3Browse = function () {
    // The "coming soon" note makes way for it.
    closeSoon(false);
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
        enterWanted = false;
        GD.call("setHelpText", [tr("The server didn't answer. Try again in a moment.")]);
    }
    if (saidAt != undefined && getTimer() - saidAt > 6000) {
        saidAt = undefined;
        GD.call("setHelpText", [""]);
    }
    if (!kitReady()) {
        return;
    }
    if (outText != undefined && usable()) {
        showOut();
    }
    // Over one's own lobby too, where the Duel Menu opens as well.
    var overTeam = _root.yo3TeamOpen == true && _root.yo3SoonOpen != true && map.enabled != false;
    if (invite != undefined && !inviteShown && (usable() || overTeam)) {
        showInvite();
        return;
    }
    if (browseWanted && overTeam) {
        browseWanted = false;
        openTables();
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
function mapDialog(name, title, bw, bh, buttons, close, colour) {
    closeSoon(false);
    _root.yo3SoonOpen = true;
    if (stashed == null) {
        stashTiles();
    }
    return openDialog(kit, name, 1, title, bw, bh, buttons, close, dialogMiddle(bh), colour);
}
// A map dialog's middle: the chat window lies over the map, in the 1024x600 frame (the map's setH600 moved it to y 38)
// from y 432, and a dialog ends above it.
function dialogMiddle(bh) {
    return map._y == 38 ? Math.min(290, 429 - (bh + HEAD_H + FOOT_H - 8) / 2) : 290;
}
function closeMapDialog(name) {
    if (kit[name] == undefined) {
        return;
    }
    kit[name].removeMovieClip();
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
    var note = mapDialog("yo3Out", tr("Tag Duel"), 360, 84, [{label: tr("OK"), act: shut}], shut, "yellow");
    dialogText(note, "text", 60, note.x0 + 10, note.y0 + 20, note.x1 - note.x0 - 20, 44, 16, "#000000", escapeHtml(text), "center");
}

// An invitation: who asks, and on which side one would play.
function showInvite() {
    inviteShown = true;
    GD.call("playSE", ["SE_DECIDE"]);
    var no = function () {
        answerInvite(false);
    };
    var note = mapDialog("yo3Invite", tr("Tag Duel"), 380, 100, [{label: tr("Join"), act: function () {
        answerInvite(true);
    }}, {label: tr("Not now"), act: no}], no);
    var ww = note.x1 - note.x0 - 20;
    fitLine(dialogText(note, "text", 60, note.x0 + 10, note.y0 + 22, ww, 26, 16, "#000000", tr("{0} asks you to a tag duel.", escapeHtml(invite.host)), "center"), 16);
    fitLine(dialogText(note, "side", 61, note.x0 + 10, note.y0 + 52, ww, 24, 16, "#000000", invite.partner ? tr("You would be their partner.") : tr("You would play against them."), "center"), 16);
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
// Each row says its host and terms, then both teams' faces and names.
var TABLE_ROWS = 3;
var TABLE_H = 66;
var tables = [];
var tablesFirst = 0;
var tablesAt = 0;
function openTables() {
    tables = undefined;
    tablesFirst = 0;
    var off = 0;
    // No wider: the side window (to x 248) lies over the map and all on it.
    var bh = TABLE_ROWS * TABLE_H;
    var make = function (words) {
        return function () {
            GD.call("playSE", ["SE_DECIDE"]);
            closeTables(true);
            ask(words);
            askedAt = getTimer();
        };
    };
    var note = mapDialog("yo3Tables", tr("Tag Duel"), 500, bh, [{label: tr("New tag duel"), w: 130, help: tr("Make a tag duel that anyone can join."), act: make("new|1")},
        {label: tr("Invite only"), w: 130, help: tr("Make a tag duel for those you invite, or against the computer."), act: make("new|0")},
        {label: tr("Close"), act: closeTables}], closeTables);
    for (var i = 0; i < TABLE_ROWS; i++) {
        stripe(note, i, TABLE_H);
    }
    dialogText(note, "empty", 60, note.x0, note.y0 + bh / 2 - 24, note.x1 - note.x0, 50, 16, "#000000", tr("Looking for open tag duels..."), "center");
    note.onEnterFrame = function () {
        if (getTimer() - tablesAt > 3000) {
            tablesAt = getTimer();
            ask("list");
        }
        // Another screen took the map (for longer than the Duel Menu's closing holds it).
        off = map.enabled == false ? off + 1 : 0;
        if (off > 30) {
            closeTables(true);
        }
    };
    tablesAt = getTimer();
    ask("list");
    if (PREVIEW) {
        drawTables("list\ntable|7|Kuriboss|1|invited|20|Kuriboss||180|Season 16|pKuriboss|-|-|-\ntable|9|Marik_99|3|join|20|a|b|180|Revival Season|pMarik_99|31^Odion|pIshizu|-\ntable|4|Tea|2|duel|20|a|b|180|Season 16|pTea|pYugi|1^Seto Kaiba|2^Joey Wheeler\n");
    }
}
function closeTables(quiet) {
    if (kit.yo3Tables == undefined) {
        return;
    }
    if (quiet != true) {
        GD.call("playSE", ["SE_CANCEL"]);
    }
    closeMapDialog("yo3Tables");
}
function drawTables(text) {
    if (kit.yo3Tables == undefined || text == tables.text) {
        return;
    }
    tables = [];
    tables.text = text;
    var lines = text.split("\n");
    for (var i = 1; i < lines.length; i++) {
        var f = lines[i].split("|");
        if (f[0] == "table") {
            tables.push({id: f[1], host: f[2], people: Number(f[3]), state: f[4], seconds: Number(f[8]), banlist: f[9], seats: f.slice(10, 14)});
        }
    }
    paintTables();
}
function paintTables() {
    var note = kit.yo3Tables;
    if (tables == undefined) {
        return;
    }
    tablesFirst = Math.max(0, Math.min(tablesFirst, tables.length - TABLE_ROWS));
    note.empty.htmlText = "<p align=\"center\"><font face=\"$DefaultFont\" size=\"16\" color=\"#000000\">" + (tables.length > 0 ? ""
        : tr("No tag duel is open right now.\nMake a new one: others find it here and can join.")) + "</font></p>";
    var scrolls = tables.length > TABLE_ROWS;
    if (note.count != tables.length) {
        note.count = tables.length;
        note.scroll.removeMovieClip();
        if (scrolls) {
            gameScroll(note, "scroll", 90, note.x1 - 17, note.y0 + 1, TABLE_ROWS * TABLE_H - 2, tables.length, TABLE_ROWS, tablesFirst, function (first) {
                tablesFirst = first;
                paintTables();
            });
        }
    }
    var ww = note.x1 - note.x0 - (scrolls ? 18 : 0);
    for (var r = 0; r < TABLE_ROWS; r++) {
        note["row" + r].removeMovieClip();
        var t = tables[tablesFirst + r];
        if (t == undefined) {
            continue;
        }
        var row = note.createEmptyMovieClip("row" + r, 70 + r);
        row._x = note.x0;
        row._y = note.y0 + r * TABLE_H;
        var usableRow = t.state == "join" || t.state == "invited";
        // The host, their crown before it, and the terms as the lobby shows them: the clock, the banlist and who is in.
        var ink = usableRow ? "#000000" : "#606060";
        icon(row, "crown", 19, 13, 15, usableRow ? 0xB07800 : 0x808080);
        fitLine(dialogText(row, "host", 1, 30, 1, 166, 24, 15, ink, "<b>" + escapeHtml(t.host) + "</b>" + (t.state == "invited" ? "  <font color=\"#B02020\">" + tr("asks you") + "</font>" : "")), 15);
        var terms = [{glyph: "clock", w: 64, text: t.seconds > 0 ? tr("{0} s", t.seconds) : tr("None")}, {glyph: "list", w: 126, text: t.banlist == "" ? tr("No banlist") : t.banlist},
            {glyph: "person", w: 48, text: t.people + "/4"}];
        var tx = 200;
        for (var k = 0; k < 3; k++) {
            icon(row, terms[k].glyph, tx + 8, 13, 14, usableRow ? 0x23418F : 0x808080);
            fitLine(dialogText(row, "term" + k, 2 + k, tx + 17, 3, terms[k].w - 18, 22, 13, ink, escapeHtml(terms[k].text)), 13);
            tx += terms[k].w;
        }
        // Both teams: their two faces, the names beside them one under the other, with VS between the teams.
        for (var s = 0; s < 4; s++) {
            drawSeatOf(row, s, t.seats[s], s < 2 ? 10 : 208, usableRow);
        }
        dialogText(row, "vs", 9, 178, 31, 30, 24, 14, ink, "<b><i>VS</i></b>", "center");
        if (usableRow) {
            gameButton(row, "row", "join", 60, ww - 92, 31, 84, tr("Join"), joinTable(t.id));
        } else {
            fitLine(dialogText(row, "state", 61, ww - 92, 32, 84, 24, 15, ink, t.state == "duel" ? tr("Duelling") : tr("Full"), "center"), 15);
        }
    }
}
// A seat of a listed tag duel, its team's block at x: the face in the team's colour, the name right of both faces.
function drawSeatOf(row, s, seat, x, lit) {
    var kind = seat.charAt(0);
    var cell = row.createEmptyMovieClip("seat" + s, 20 + s * 4);
    var F = 36;
    var y = 25;
    var fx = x + (s % 2) * (F + 3);
    rect(cell, fx, y, F, F, !lit ? 0x808080 : s < 2 ? 0x2A8FC4 : 0xC8405E, 100);
    rect(cell, fx + 2, y + 2, F - 4, F - 4, kind == "-" ? 0xC4C8CE : 0x14294A, 100);
    var slot = seat.split("^")[0];
    if (kind == "-") {
        icon(cell, "person", fx + F / 2, y + F / 2, 22, 0x9AA2AE);
    } else {
        var pic = cell.createEmptyMovieClip("pic", 1);
        pic._x = fx + 2;
        pic._y = y + 2;
        // The duel's faces are 128 square, the owner's silhouette 110.
        pic._xscale = pic._yscale = (F - 4) * 100 / (kind == "p" ? 110 : 128);
        pic.createEmptyMovieClip("img", 1).loadMovie(kind == "p" ? "yo3_you-silhouette.png" : "../face/np" + (slot.length < 2 ? "00" : slot.length < 3 ? "0" : "") + slot + "f0.png");
        pic._alpha = lit ? 100 : 60;
        if (kind != "p") {
            sign(cell.createEmptyMovieClip("robot", 2), "robot", fx + F - 6, y + F - 6, 12, SIGN);
        }
    }
    var name = kind == "-" ? tr("Free seat") : kind == "p" ? seat.substr(1) : npcName(Number(slot), seat.split("^")[1]);
    fitLine(dialogText(cell, "name", 3, x + 2 * F + 5, y - 1 + (s % 2) * 17, 94, 20, 12, !lit ? "#606060" : kind == "-" ? "#707070" : s < 2 ? "#1C50A8" : "#A82038", escapeHtml(name)), 12);
}
function joinTable(id) {
    return function () {
        GD.call("playSE", ["SE_DECIDE"]);
        ask("join|" + id);
    };
}
