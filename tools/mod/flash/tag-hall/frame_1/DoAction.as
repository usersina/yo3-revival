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

function rect(mc, x, y, ww, hh, colour, alpha) {
    mc.beginFill(colour, alpha);
    mc.moveTo(x, y);
    mc.lineTo(x + ww, y);
    mc.lineTo(x + ww, y + hh);
    mc.lineTo(x, y + hh);
    mc.lineTo(x, y);
    mc.endFill();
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
    // Back from a tag duel: the hall opens again by itself once the map is usable (the DLL sets the flag).
    if (_root.yo3HallReopen == true && usable()) {
        _root.yo3HallReopen = false;
        GD.call("YO3TagHall", []);
    }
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
    GD.call("YO3TagHall", []);
};
Mouse.addListener(listener);
// The DLL's answer to YO3TagHall: the screen isn't built yet.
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
    }
};

// The note: a dialog in Desktop's style over the darkened map, the tile's name, the card, the joke, Donate and Maybe
// later. While it shows the
// map's other tiles are off (their handlers set aside, as the game blanks a tile's while its screen opens) and put
// back when it closes.
var stashed = null;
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
    mc.beginGradientFill("linear", colours, alphas, ratios, box(x, y, ww, hh, Math.PI / 2));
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
function noteButton(note, name, d, x, y, ww, hh, label, main, web) {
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
        this.label._y = (hh - 22) / 2 + down;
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
        "<p align=\"center\"><font face=\"$DefaultFont\" size=\"14\" color=\"" + colour + "\"><b>" + label + "</b></font></p>");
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
        this.paint("hover");
    };
    bt.onRollOut = bt.onDragOut = function () {
        this.paint("normal");
    };
    bt.onPress = function () {
        this.paint("pressed");
    };
    return bt;
}
// The thanks on the help line after Donate (the DLL opens the project's donation page: YO3Donate, tag-hall.h).
var THANKS = "Thank you! The donation page opens in your browser.";
function openSoon(entry) {
    closeSoon(false);
    _root.yo3SoonOpen = true;
    stashed = [];
    for (var b = 0; b < 8; b++) {
        var btn = map["btn" + b];
        stashed[b] = {btn: btn, r: btn.onRelease, o: btn.onRollOver, u: btn.onRollOut, d: btn.onDragOut};
        btn.onRelease = btn.onRollOver = btn.onRollOut = btn.onDragOut = undefined;
    }
    // Desktop's dialog width (470), centred on the 1024 frame and high enough for its 600-pixel layout.
    var RIM = 6;
    var STRIP_H = 30;
    var W = 470;
    var H = RIM + STRIP_H + 12 + 218 + 14 + RIM;
    var X = 512 - W / 2;
    var Y = 290 - H / 2;
    var note = _root.createEmptyMovieClip("yo3Soon", 9050);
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
        fr.beginGradientFill("radial", [0xffffff, CHROME_EDGE], [100, 100], [0, 255], box(bolts[k][0] - 2.3, bolts[k][1] - 2.3, 4.6, 4.6, 0));
        fr.moveTo(bolts[k][0] + 2.3, bolts[k][1]);
        fr.curveTo(bolts[k][0] + 2.3, bolts[k][1] + 2.3, bolts[k][0], bolts[k][1] + 2.3);
        fr.curveTo(bolts[k][0] - 2.3, bolts[k][1] + 2.3, bolts[k][0] - 2.3, bolts[k][1]);
        fr.curveTo(bolts[k][0] - 2.3, bolts[k][1] - 2.3, bolts[k][0], bolts[k][1] - 2.3);
        fr.curveTo(bolts[k][0] + 2.3, bolts[k][1] - 2.3, bolts[k][0] + 2.3, bolts[k][1]);
        fr.endFill();
    }
    fr.lineStyle();
    // The title, in capitals as Desktop's frame titles, with a dark copy a pixel down for its shadow.
    var TITLE = "<font face=\"$DefaultFont\" size=\"18\" color=\"#COLOUR\"><b><i>" + entry.name.toUpperCase() + "</i></b></font>";
    textField(note, "shade", 3, BX + 14, BY + 4, BW - 60, 26, TITLE.split("#COLOUR").join("#000000"))._alpha = 60;
    textField(note, "title", 4, BX + 13, BY + 3, BW - 60, 26, TITLE.split("#COLOUR").join("#FFFFFF"));
    // The close control: a cross, red under the pointer.
    var close = note.createEmptyMovieClip("close", 5);
    close._x = BX + BW - 40;
    close._y = BY + 2;
    close.paint = function (over) {
        this.clear();
        rect(this, 0, 0, 34, 26, over ? CLOSE : 0x000000, over ? 100 : 0);
        this.lineStyle(2, 0xffffff, over ? 100 : 85);
        this.moveTo(12, 8);
        this.lineTo(22, 18);
        this.moveTo(22, 8);
        this.lineTo(12, 18);
        this.lineStyle();
    };
    close.paint(false);
    close.onRollOver = function () {
        this.paint(true);
    };
    close.onRollOut = close.onDragOut = function () {
        this.paint(false);
    };
    close.onRelease = function () {
        closeSoon(true);
    };
    // The owner's "ARTWORK NOT FOUND" card (300 by 435, shown at half), with a thin rim.
    var CX = BX + 14;
    var CY = BY + STRIP_H + 12;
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
    var TW = BX + BW - 14 - TX;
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
    var donate = noteButton(note, "donate", 10, BX + BW - 14 - DW, FY, DW, BTN_H, "Donate", true, true);
    donate.onRelease = function () {
        GD.call("playSE", ["SE_CURSOR"]);
        GD.call("YO3Donate", []);
        closeSoon(false);
        GD.call("setHelpText", [THANKS]);
    };
    var later = noteButton(note, "later", 11, BX + BW - 14 - DW - 8 - LW, FY, LW, BTN_H, "Maybe later", false, false);
    later.onRelease = function () {
        closeSoon(true);
    };
    var keys = {};
    keys.onKeyDown = function () {
        var code = Key.getCode();
        if (code == Key.ESCAPE) {
            closeSoon(true);
        }
    };
    Key.addListener(keys);
    note.keys = keys;
}
function closeSoon(sound) {
    var note = _root.yo3Soon;
    if (note == undefined) {
        return;
    }
    if (sound) {
        GD.call("playSE", ["SE_CURSOR"]);
    }
    Key.removeListener(note.keys);
    note.removeMovieClip();
    for (var b = 0; stashed != null && b < 8; b++) {
        var s = stashed[b];
        s.btn.onRelease = s.r;
        s.btn.onRollOver = s.o;
        s.btn.onRollOut = s.u;
        s.btn.onDragOut = s.d;
    }
    stashed = null;
    _root.yo3SoonOpen = false;
}
