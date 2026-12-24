// A tag duel's cockpit (#97, tools/mod/tag-duel.h): the partner's head has the place under the portrait where the game
// fades in "Now Thinking", so that is never seen, and a small bubble beside the head thinks instead: three dots one after
// the other, as the game's own bubble in rock-paper-scissors. It follows the game's fade (thinking0/1's _alpha, set by
// setThinkingPlayer for the clocks, a computer's turn and a slow NPC). Your side's is up only while your partner plays
// (the DLL sets _root.yo3PartnerPlays): you know when it's you.
var CYCLE = 36;
var W = 42;
var H = 22;
function circle(mc, cx, cy, r) {
    var k = r * Math.tan(Math.PI / 8);
    var d = r * Math.SQRT1_2;
    mc.moveTo(cx + r, cy);
    mc.curveTo(cx + r, cy + k, cx + d, cy + d);
    mc.curveTo(cx + k, cy + r, cx, cy + r);
    mc.curveTo(cx - k, cy + r, cx - d, cy + d);
    mc.curveTo(cx - r, cy + k, cx - r, cy);
    mc.curveTo(cx - r, cy - k, cx - d, cy - d);
    mc.curveTo(cx - k, cy - r, cx, cy - r);
    mc.curveTo(cx + k, cy - r, cx + d, cy - d);
    mc.curveTo(cx + r, cy - k, cx + r, cy);
}
function bubble(mc, x, y, w, h) {
    var r = h / 2;
    var m = x + w / 2;
    mc.moveTo(x + r, y);
    mc.lineTo(m - 5, y);
    mc.lineTo(m, y - 6);
    mc.lineTo(m + 5, y);
    mc.lineTo(x + w - r, y);
    mc.curveTo(x + w, y, x + w, y + r);
    mc.curveTo(x + w, y + h, x + w - r, y + h);
    mc.lineTo(x + r, y + h);
    mc.curveTo(x, y + h, x, y + r);
    mc.curveTo(x, y, x + r, y);
}
// The bubble under the portrait, inward of the partner's head, its tail up at the portrait: whoever plays is thinking, not
// the partner beside it.
function make(side, x, y) {
    var b = createEmptyMovieClip("bubble" + side, 10 + side);
    var edge = side == 0 ? 0x2E9BD6 : 0xD6486C;
    b._x = x;
    b._y = y;
    b.lineStyle(2, edge, 100);
    b.beginFill(0xF4F8FC, 100);
    bubble(b, 0, 0, W, H);
    b.endFill();
    for (var i = 0; i < 3; i++) {
        var dot = b.createEmptyMovieClip("dot" + i, 1 + i);
        dot.beginFill(edge, 100);
        circle(dot, W / 2 + (i - 1) * 10, H / 2, 3);
        dot.endFill();
    }
    b._visible = false;
    return b;
}
var bubbles = [make(0, 242, 221), make(1, 937, 221)];
var tick = 0;
onEnterFrame = function () {
    tick = (tick + 1) % CYCLE;
    for (var side = 0; side < 2; side++) {
        var game = _root["thinking" + side];
        game._visible = false;
        var b = bubbles[side];
        b._visible = game._alpha > 0 && (side == 1 || _root.yo3PartnerPlays == true);
        b._alpha = game._alpha;
        for (var i = 0; i < 3; i++) {
            b["dot" + i]._alpha = tick >= 4 + i * 8 && tick < 32 ? 100 : 20;
        }
    }
};
