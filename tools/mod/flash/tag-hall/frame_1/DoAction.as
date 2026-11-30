// The Tag Duel Hall (#97): Revival's own tile on the map, a ninth hex right of Kaiba Corporation's tower (the top
// row's next column). The connection DLL (tools/mod/tag-hall.h) loads this movie into _root.yo3Hall when the map
// starts (sisetuStart), so `this` is that clip, set over the map (main.swf's bg_menu, which holds btn0-btn7): inside
// bg_menu it got no mouse events.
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

// A closed path through `pts`, in the tile's coordinates.
function outline(mc, pts) {
    mc.moveTo(ox + pts[0][0], oy + pts[0][1]);
    for (var p = 1; p < pts.length; p++) {
        mc.lineTo(ox + pts[p][0], oy + pts[p][1]);
    }
    mc.lineTo(ox + pts[0][0], oy + pts[0][1]);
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

// The picture fills the opening's bounds (14-150 by 12-126), cut to the opening below.
var left = ox + 14;
var top = oy + 12;
var iw = 136;
var ih = 114;
var pcx = left + iw / 2;

// The placeholder picture (made for the project, until the owner's): a duel hall at dusk, its banners in the duel
// screen's two colours, light cyan and pink, and a sign over the door.
var pic = hall.createEmptyMovieClip("pic", 1);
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
var mask = hall.createEmptyMovieClip("mask", 2);
mask.beginFill(0x000000, 100);
outline(mask, OPENING);
mask.endFill();
pic.setMask(mask);

// The frame: the game's own. Shapes can't be copied from ActionScript, but the map can: a copy of bg_menu at its last
// frame (frame 5 stops), its buttons hidden, moved one column right and one row up so that Kaiba Corporation's tile
// lands on the hall's place, and masked to that tile. Our picture goes over its picture, as the game lays each tile's
// picture over its frame (main.swf: the frames at depths 1-8, the pictures at 9-16).
var copy = map.duplicateMovieClip("yo3HallFrame", hall.getDepth() - 1);
copy.gotoAndStop(5);
copy._x = map._x + 124.5 * map._xscale / 100;
copy._y = map._y - 72 * map._yscale / 100;
for (var b = 0; b < 8; b++) {
    copy["btn" + b]._visible = false;
}
var frameMask = _root.createEmptyMovieClip("yo3HallMask", hall.getDepth() + 1);
frameMask._x = hall._x;
frameMask._y = hall._y;
frameMask._xscale = hall._xscale;
frameMask._yscale = hall._yscale;
frameMask.beginFill(0x000000, 100);
outline(frameMask, OUTER);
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

// The hover glow.
var glow = hall.createEmptyMovieClip("glow", 4);
glow.lineStyle(3, 0x9fe6ff, 90);
outline(glow, OUTER);
glow._visible = false;

// The map's own hover and click, as sisetuStart wires the other tiles: the help line, the sounds and the other tiles
// greyed. Nothing while the map is locked (the startup steps, another screen opening).
function usable() {
    return _root.sisetuEnable != false && map.enabled != false;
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
    glow._visible = now;
}
hall.onEnterFrame = function () {
    var inside = frameMask.hitTest(_root._xmouse, _root._ymouse, true);
    restoreMap();
    setOver(inside && usable());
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
    var k = _root.createEmptyMovieClip("yo3Kaiba", 9000);
    k.loadMovie("kaiba_main.swf");
    var ticks = 0;
    var watcher = _root.createEmptyMovieClip("yo3ProbeWatch", 9001);
    watcher.onEnterFrame = function () {
        ticks++;
        var kc = _root.yo3Kaiba;
        if (ticks % 10 == 0 && ticks < 60) {
            GD.call("setHelpText", ["t" + ticks + " url " + kc._url + " f" + kc._currentframe + "/" + kc._totalframes + " sm " + typeof kc.selectMonitor + " bytes " + kc.getBytesLoaded()]);
        }
        if (ticks == 60) {
            kc.gotoAndPlay("select_npc");
        }
        if (ticks == 70) {
            var sm = kc.selectMonitor;
            sm.show();
            var rm = sm.rightMonitor;
            rm.setNpcType = function (type) {
                this.npcType = type;
                this.btnTagGroup.setSelectedButton(this["btnTag" + type]);
                this.setNpcList("Yami Yugi", 1, 120, 3, "Seto Kaiba", 2, 123, 3, "Joey Wheeler", 1, 126, 1, "Dartz", 3, 197, 3);
            };
            rm.npcType = -1;
            rm.setNpcType(0);
            sm.leftMonitor.setNpcId = function (type, index, npcid, level) {
                this.setNpcInfo("Picked " + npcid, level + 1, "Wins 0 / Losses 0", 0, "Deck " + level, "Help for " + npcid, type);
            };
            GD.call("setHelpText", ["frame " + kc._currentframe + "/" + kc._totalframes + " sm " + (sm != undefined) + " rm " + (rm != undefined)]);
            delete this.onEnterFrame;
        }
    };
};
