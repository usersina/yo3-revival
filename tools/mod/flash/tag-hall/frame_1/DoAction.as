// The Tag Duel Hall (#97): Revival's own tile on the map, a ninth hex right of Kaiba Corporation's tower (the top
// row's next column). The connection DLL (tools/mod/tag-hall.h) loads this movie into _root.yo3Hall when the map
// starts (sisetuStart), so `this` is that clip, set over the map (main.swf's bg_menu, which holds btn0-btn7): inside
// bg_menu it got no mouse events.
// The frame is the game's own (every tile's shape 46): a copy of the map, masked to Kaiba Corporation's tile and moved
// to the hall's place; the picture inside is drawn here. Built by tools/mod/make-flash.py.
var hall = this;
var map = _root.bg_menu;
hall._x = map._x;
hall._y = map._y;
hall._xscale = map._xscale;
hall._yscale = map._yscale;
var GD = _global.gfx.io.GameDelegate;
var HELP = "Tag Duel Hall: team up with a partner against two opponents.";

// The tile's size from Kaiba Corporation's button (btn4), and its place one column right and one row up (btn4 is at
// 373,72 in the map, the top row at y 0; columns are 124.5 apart).
var bounds = map.btn4.getBounds(map);
var w = bounds.xMax - bounds.xMin;
var h = bounds.yMax - bounds.yMin;
if (!(w > 60 && w < 400 && h > 60 && h < 400)) {
    w = 166;
    h = 144;
    bounds = {xMin: 373, yMin: 72};
}
var cx = bounds.xMin + w / 2 + 124.5;
var cy = bounds.yMin + h / 2 - 72;
var t = 9; // the frame's width

// A flat-topped hexagon centred on x, y, `ww` wide and `hh` high.
function hex(mc, x, y, ww, hh) {
    var a = ww / 4;
    mc.moveTo(x - ww / 2, y);
    mc.lineTo(x - ww / 2 + a, y - hh / 2);
    mc.lineTo(x + ww / 2 - a, y - hh / 2);
    mc.lineTo(x + ww / 2, y);
    mc.lineTo(x + ww / 2 - a, y + hh / 2);
    mc.lineTo(x - ww / 2 + a, y + hh / 2);
    mc.lineTo(x - ww / 2, y);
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

var iw = w - 2 * t * 1.15;
var ih = h - 2 * t;
var left = cx - iw / 2;
var top = cy - ih / 2;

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
pic.moveTo(cx - iw * 0.35, top + ih);
pic.lineTo(cx - iw * 0.05, top);
pic.lineTo(cx + iw * 0.05, top);
pic.lineTo(cx - iw * 0.2, top + ih);
pic.endFill();
pic.beginFill(0xffffff, 12);
pic.moveTo(cx + iw * 0.35, top + ih);
pic.lineTo(cx + iw * 0.12, top);
pic.lineTo(cx + iw * 0.22, top);
pic.lineTo(cx + iw * 0.2, top + ih);
pic.endFill();
// The ground.
pic.beginGradientFill("linear", [0x3b4150, 0x1d2028], [100, 100], [0, 255], box(left, top + ih * 0.78, iw, ih * 0.22, Math.PI / 2));
pic.moveTo(left, top + ih * 0.78);
pic.lineTo(left + iw, top + ih * 0.78);
pic.lineTo(left + iw, top + ih);
pic.lineTo(left, top + ih);
pic.endFill();
// The hall: a wide front under a low roof.
var hx = cx - iw * 0.32;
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
pic.lineTo(cx, hy - ih * 0.14);
pic.lineTo(hx + hw + 6, hy);
pic.lineTo(hx - 6, hy);
pic.endFill();
// Columns.
for (var i = 0; i < 4; i++) {
    rect(pic, hx + 4 + i * (hw - 12) / 3, hy + 4, 4, hh2 - 4, 0xd8dee6, 70);
}
// The door.
rect(pic, cx - hw * 0.16, hy + hh2 * 0.42, hw * 0.32, hh2 * 0.58, 0x1f2430, 100);
rect(pic, cx - 1, hy + hh2 * 0.42, 2, hh2 * 0.58, 0x5e6878, 100);
// The banners, one each side of the door.
rect(pic, hx + hw * 0.12, hy + 6, hw * 0.13, hh2 * 0.6, 0x7fd0f4, 100);
rect(pic, hx + hw * 0.75, hy + 6, hw * 0.13, hh2 * 0.6, 0xe8707e, 100);
// The sign.
rect(pic, cx - hw * 0.36, hy + hh2 * 0.12, hw * 0.72, hh2 * 0.24, 0x0b0f16, 100);
pic.lineStyle(1, 0xd6dce2, 100);
pic.moveTo(cx - hw * 0.36, hy + hh2 * 0.12);
pic.lineTo(cx + hw * 0.36, hy + hh2 * 0.12);
pic.lineTo(cx + hw * 0.36, hy + hh2 * 0.36);
pic.lineTo(cx - hw * 0.36, hy + hh2 * 0.36);
pic.lineTo(cx - hw * 0.36, hy + hh2 * 0.12);
pic.lineStyle();
pic.createTextField("sign", 2, cx - hw * 0.36, hy + hh2 * 0.12 - 1, hw * 0.72, hh2 * 0.26);
pic.sign.embedFonts = true;
pic.sign.selectable = false;
pic.sign.html = true;
pic.sign.htmlText = "<p align=\"center\"><font face=\"$DefaultFont\" size=\"9\" color=\"#FFE08A\"><b>TAG DUEL</b></font></p>";

// The picture shows inside the frame only.
var mask = hall.createEmptyMovieClip("mask", 2);
mask.beginFill(0x000000, 100);
hex(mask, cx, cy, iw, ih);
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
hex(frameMask, cx, cy, w + 4, h + 4);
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
hex(glow, cx, cy, w + 2, h + 2);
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
    var inside = mask.hitTest(_root._xmouse, _root._ymouse, true);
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
};
