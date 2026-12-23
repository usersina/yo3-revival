// Destiny Draw's moment (tools/mod/destiny-draw.h): the duel fades to black, the card comes up in a gold glow, turns
// over and goes to its hand; the draw itself follows. The DLL loads this movie into the duel's cockpit as
// _root.yo3Destiny, with _root.yo3DestinyCard the card's picture ("" when the card is the opponent's: only its back is
// shown) and _root.yo3DestinyMine 1 for the player's own draw (from below; the opponent's comes from above). A click
// skips to the end. _root.yo3DestinyOver is 1 once it is over, and the DLL lets the duel go on.
var FADE = 250;       // the field dark by then
var RISE = 150;       // the card starts, and is in the middle RISEN ms in
var RISEN = 850;
var TURNED = 1100;    // its face up
var LEAVE = 1750;     // on its way to the hand
var OVER = 2050;
var X = 635;          // the field's middle: the card panel takes the left of the screen
var Y = 340;
var SCALE = 115;
var BACK = "../card/0000.png";
var face = _root.yo3DestinyCard;
var mine = _root.yo3DestinyMine == 1;
var edge = mine ? 960 : -200;
var STEP = 100;       // the most one frame moves the clock: a slow first frame doesn't swallow the card's rise
var clock = 0;
var last = getTimer();
var skipped = false;
_root.yo3DestinyOver = 0;

function box(clip, colour, alpha)
{
   clip.beginFill(colour, alpha);
   clip.moveTo(-2000, -2000);
   clip.lineTo(4000, -2000);
   clip.lineTo(4000, 4000);
   clip.lineTo(-2000, 4000);
   clip.lineTo(-2000, -2000);
   clip.endFill();
}

function glow(clip, r, colours, alphas)
{
   clip.beginGradientFill("radial", colours, alphas, [0, 110, 255], {matrixType:"box", x:-r, y:-r, w:2 * r, h:2 * r, r:0});
   clip.moveTo(-r, -r);
   clip.lineTo(r, -r);
   clip.lineTo(r, r);
   clip.lineTo(-r, r);
   clip.lineTo(-r, -r);
   clip.endFill();
}

function rays(clip, count, r)
{
   var i;
   for(i = 0; i < count; i++)
   {
      var a = i / count * Math.PI * 2;
      var w = i % 2 ? 0.05 : 0.09;
      var len = i % 2 ? r * 0.75 : r;
      clip.beginGradientFill("radial", [0xFFF0B0, 0xFFC040, 0xFF9000], [55, 25, 0], [0, 120, 255], {matrixType:"box", x:-len, y:-len, w:2 * len, h:2 * len, r:0});
      clip.moveTo(0, 0);
      clip.lineTo(Math.cos(a - w) * len, Math.sin(a - w) * len);
      clip.lineTo(Math.cos(a + w) * len, Math.sin(a + w) * len);
      clip.lineTo(0, 0);
      clip.endFill();
   }
}

function part(t, from, to)
{
   return t <= from ? 0 : t >= to ? 1 : (t - from) / (to - from);
}

this.createEmptyMovieClip("dark", 1);
box(dark, 0x000000, 100);
dark._alpha = 0;
this.createEmptyMovieClip("light", 2);
light.createEmptyMovieClip("beams", 1);
rays(light.beams, 14, 420);
light.createEmptyMovieClip("halo", 2);
glow(light.halo, 330, [0xFFF6D0, 0xFFC840, 0xFF9000], [100, 55, 0]);
light._x = X;
this.createEmptyMovieClip("card", 3);
card._x = X;
card.createEmptyMovieClip("back", 1);
card.back._x = -100;
card.back._y = -145;
card.back.loadMovie(BACK);
card.createEmptyMovieClip("front", 2);
card.front._x = -100;
card.front._y = -145;
if(face != undefined && face != "")
{
   card.front.loadMovie(face);
}
card.front._visible = false;
this.createEmptyMovieClip("burst", 4);
box(burst, 0xFFF8E0, 100);
burst._alpha = 0;

function show(t)
{
   var up = part(t, RISE, RISEN);
   up = 1 - Math.pow(1 - up, 3);
   var away = part(t, LEAVE, OVER);
   away = away * away;
   var turn = face != undefined && face != "" ? part(t, RISEN, TURNED) : 0;
   var y = edge + (Y - edge) * up;
   y = y + (edge - y) * away;
   var size = (SCALE * (0.55 + 0.45 * up)) * (1 - 0.5 * away);
   card._y = y;
   card._yscale = size;
   card._xscale = Math.max(1, size * Math.abs(Math.cos(turn * Math.PI)));
   card.front._visible = turn > 0.5;
   card.back._visible = turn <= 0.5;
   light._y = y;
   light._alpha = 100 * up * (1 - away);
   light._xscale = light._yscale = 60 + 40 * up + 4 * Math.sin(t / 120);
   light.beams._rotation = t / 25;
   dark._alpha = 82 * part(t, 0, FADE) * (1 - part(t, LEAVE, OVER));
   burst._alpha = 45 * (part(t, RISEN, RISEN + 125) - part(t, RISEN + 125, RISEN + 425));
}

this.onEnterFrame = function()
{
   var now = getTimer();
   clock += Math.min(now - last, STEP);
   last = now;
   var t = clock;
   if(t >= OVER)
   {
      show(OVER);
      this._visible = false;
      _root.yo3DestinyOver = 1;
      delete this.onEnterFrame;
      return;
   }
   show(t);
};
this.onMouseDown = function()
{
   if(!skipped && clock < LEAVE)
   {
      skipped = true;
      clock = LEAVE;
   }
};
show(0);
