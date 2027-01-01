// The anime Enemy Controller's pad (tools/mod/card-places.h): the card asks ↑ ← ↓ → A B C Start, one press at a time,
// until a combo is entered (↑ ← ↓ → A destroys the target, ← → A B lets it be Tributed). The server asks each press as
// the number dialog (dlg_selnum.swf) from 0 to 7, titled "[pad]" and the presses so far as digits (translate/prompts.rs,
// `pad`); the DLL loads this movie into every number dialog as _root.dialog.yo3Pad, and it shows itself only under
// that title: a controller in the dialog's middle (keys after console button prompts: dark glossy rounds with
// coloured letters) and the two combos as cards beside it (no Start: no combo uses it), the presses
// so far over the dialog's message, each combo's card lighting its presses as they match. A press (click, or the arrow keys and Z X C) decides the
// dialog with its option's index, as the dialog's own OK would.
#include "shared/words.as"
var dialog = this._parent;
var MARK = "[pad]";
var shown = false;
var seen = "";
var made = false;
// The commands in the card's order: what a press answers.
var UP = 0;
var LEFT = 1;
var DOWN = 2;
var RIGHT = 3;
var A = 4;
var B = 5;
var C = 6;
var START = 7;
// The card's combos (c511000604.lua): what the display marks when one is in.
var COMBOS = ["01234", "1345"];
// The dialog's greys; the keys dark and glossy with their letters in colour, as console button prompts are
// (there is no Start: neither combo uses it).
var PANEL = 0xEFEFEF;
var SHELL_HI = 0xFDFDFE;
var SHELL_LO = 0xC4C9D2;
var SHELL_EDGE = 0x737A88;
var KEY_HI = 0x5A5E68;
var KEY_LO = 0x16181E;
var INK = 0xFFFFFF;
var GREY_INK = 0x5A6070;
// A red, B yellow, C blue: the card's art.
var KEYS = [{name:"A", colour:0xFF6070}, {name:"B", colour:0xF6C230}, {name:"C", colour:0x4A9CF0}];

function format(size, bold)
{
   var f = dialog.message.getTextFormat();
   f.size = size;
   f.align = "center";
   f.bold = bold;
   return f;
}

function label(clip, depth, text, size, colour, w, bold)
{
   clip.createTextField("t" + depth, depth, -w / 2, 0, w, size * 2);
   var t = clip["t" + depth];
   t.selectable = false;
   t.embedFonts = dialog.message.embedFonts;
   t.setNewTextFormat(format(size, bold));
   t.text = text;
   t.textColor = colour;
   t._y = -t.textHeight / 2 - 2;
   return t;
}

function gradient(clip, colours, x, y, w, h, angle)
{
   clip.beginGradientFill("linear", colours, [100, 100], [0, 255], {matrixType:"box", x:x, y:y, w:w, h:h, r:angle});
}

function roundRect(c, x, y, w, h, r)
{
   c.moveTo(x + r, y);
   c.lineTo(x + w - r, y);
   c.curveTo(x + w, y, x + w, y + r);
   c.lineTo(x + w, y + h - r);
   c.curveTo(x + w, y + h, x + w - r, y + h);
   c.lineTo(x + r, y + h);
   c.curveTo(x, y + h, x, y + h - r);
   c.lineTo(x, y + r);
   c.curveTo(x, y, x + r, y);
}

function circleAt(c, x, y, r)
{
   var k = r * 0.4142;
   var d = r * 0.7071;
   c.moveTo(x + r, y);
   c.curveTo(x + r, y + k, x + d, y + d);
   c.curveTo(x + k, y + r, x, y + r);
   c.curveTo(x - k, y + r, x - d, y + d);
   c.curveTo(x - r, y + k, x - r, y);
   c.curveTo(x - r, y - k, x - d, y - d);
   c.curveTo(x - k, y - r, x, y - r);
   c.curveTo(x + k, y - r, x + d, y - d);
   c.curveTo(x + r, y - k, x + r, y);
}

// An arrow pointing `dir`, centred on x,y, of size s.
function arrow(c, dir, x, y, s, colour)
{
   var p;
   if(dir == UP)
   {
      p = [[0, -s], [s, s * 0.6], [-s, s * 0.6]];
   }
   else if(dir == DOWN)
   {
      p = [[0, s], [s, -s * 0.6], [-s, -s * 0.6]];
   }
   else if(dir == LEFT)
   {
      p = [[-s, 0], [s * 0.6, -s], [s * 0.6, s]];
   }
   else
   {
      p = [[s, 0], [-s * 0.6, -s], [-s * 0.6, s]];
   }
   c.lineStyle(0, 0, 0);
   c.beginFill(colour, 100);
   c.moveTo(x + p[0][0], y + p[0][1]);
   c.lineTo(x + p[1][0], y + p[1][1]);
   c.lineTo(x + p[2][0], y + p[2][1]);
   c.lineTo(x + p[0][0], y + p[0][1]);
   c.endFill();
}

// A command as a small prompt icon centred on 0,0 of clip `k`, of radius s (the display and the combos' hint).
function icon(k, command, s)
{
   k.lineStyle(1, 0x000000, 60);
   gradient(k, [KEY_HI, KEY_LO], -s, -s, s * 2, s * 2, Math.PI / 2);
   if(command <= RIGHT)
   {
      roundRect(k, -s, -s, s * 2, s * 2, s * 0.35);
      k.endFill();
      arrow(k, command, 0, 0, s * 0.55, INK);
   }
   else if(command < START)
   {
      circleAt(k, 0, 0, s);
      k.endFill();
      label(k, 5, KEYS[command - A].name, s * 1.1, KEYS[command - A].colour, s * 2.4, true);
   }
   else
   {
      roundRect(k, -s * 1.5, -s * 0.75, s * 3, s * 1.5, s * 0.75);
      k.endFill();
      label(k, 5, "START", s * 0.6, INK, s * 3, true);
   }
}

// The buttons, hit-tested in the dialog's coordinates: the clips' own mouse events never come in this dialog.
var buttons = [];
function under(b)
{
   var r = b.getBounds(dialog);
   return dialog._xmouse >= r.xMin && dialog._xmouse <= r.xMax && dialog._ymouse >= r.yMin && dialog._ymouse <= r.yMax;
}

// One button at x,y whose face `paint(state)` draws: 0 rest, 1 under the mouse, 2 pressed.
function button(name, depth, x, y, command, paint)
{
   var b = this.pad.createEmptyMovieClip(name, depth);
   b._x = x;
   b._y = y;
   b.paint = paint;
   b.command = command;
   b.state = -1;
   b.flash = 0;
   buttons.push(b);
   return b;
}

function byCommand(command)
{
   var i = 0;
   while(i < buttons.length)
   {
      if(buttons[i].command == command)
      {
         return buttons[i];
      }
      i++;
   }
   return undefined;
}

// A D-pad arm: charcoal, its arrow white, lighter under the mouse, pressed in when pressed.
function paintArm(state)
{
   var S = 24;
   this.clear();
   this.lineStyle(1, 0x000000, 70);
   gradient(this, state == 2 ? [KEY_LO, KEY_LO] : (state == 1 ? [0x7A7F8A, 0x30333B] : [KEY_HI, KEY_LO]), -S / 2, -S / 2, S, S, Math.PI / 2);
   roundRect(this, -S / 2, -S / 2, S, S, 3);
   this.endFill();
   arrow(this, this.command, 0, state == 2 ? 1 : 0, 6, INK);
}

// A, B or C: a dark glossy round, its letter in its colour, a ring of it under the mouse; pressed, filled with it.
function paintKey(state)
{
   var key = KEYS[this.command - A];
   var r = 16;
   this.clear();
   this.lineStyle(state == 1 ? 3 : 1, state == 1 ? key.colour : 0x000000, state == 1 ? 100 : 70);
   gradient(this, state == 2 ? [key.colour, key.colour] : [KEY_HI, KEY_LO], -r, -r, r * 2, r * 2, Math.PI / 2);
   circleAt(this, 0, state == 2 ? 1 : 0, r);
   this.endFill();
   if(state != 2)
   {
      this.lineStyle(0, 0, 0);
      this.beginFill(INK, 22);
      circleAt(this, 0, -7, 10);
      this.endFill();
   }
   this.letter.textColor = state == 2 ? INK : key.colour;
}

function make()
{
   var num = dialog.num.getBounds(dialog);
   var ok = dialog.btn0.getBounds(dialog);
   var mx = dialog.message._x;
   var mw = dialog.message._width;
   var top = num.yMin - 18;
   var bottom = ok.yMin - 12;
   var mid = (top + bottom) / 2;
   var p = this.createEmptyMovieClip("pad", 1);
   // The dialog's own grey over its middle: the number's hint ("Left/Right Cursor Key") has no name to hide.
   p.beginFill(PANEL, 100);
   p.moveTo(mx, top);
   p.lineTo(mx + mw, top);
   p.lineTo(mx + mw, bottom);
   p.lineTo(mx, bottom);
   p.endFill();
   // The pad on the left: the D-pad, then A B C rising to the right.
   var dx = mx + 62;
   var hub = p.createEmptyMovieClip("hub", 9);
   hub._x = dx;
   hub._y = mid;
   gradient(hub, [KEY_HI, KEY_LO], -12, -12, 24, 24, Math.PI / 2);
   roundRect(hub, -12, -12, 24, 24, 0);
   hub.endFill();
   var arms = [[UP, 0, -24], [LEFT, -24, 0], [DOWN, 0, 24], [RIGHT, 24, 0]];
   var i = 0;
   while(i < 4)
   {
      button("arm" + i, 10 + i, dx + arms[i][1], mid + arms[i][2], arms[i][0], paintArm);
      i++;
   }
   i = 0;
   while(i < 3)
   {
      var k = button("key" + i, 20 + i, dx + 96 + i * 40, mid + 14 - i * 14, A + i, paintKey);
      k.letter = label(k, 5, KEYS[i].name, 15, KEYS[i].colour, 30, true);
      i++;
   }
   // The combos on the right, one card each: what it does, then its presses.
   var cw = 132;
   var cx0 = mx + mw - cw - 8;
   var ch = (bottom - top - 18) / 2;
   cards = [];
   cards.push(card(p, 40, cx0, top + 6, cw, ch, COMBOS[0], tr("Destroy")));
   cards.push(card(p, 41, cx0, top + 12 + ch, cw, ch, COMBOS[1], tr("Tribute it")));
   made = true;
}

// A combo's card: its words over its presses as icons; `lit(n, done)` shows the first n presses matched.
var cards = [];
function card(p, depth, x, y, w, h, presses, words)
{
   var c = p.createEmptyMovieClip("card" + depth, depth);
   c._x = x;
   c._y = y;
   c.w = w;
   c.h = h;
   c.presses = presses;
   c.icons = [];
   var t = label(c, 1, words, 12, GREY_INK, w - 12, true);
   t.setTextFormat(format(12, true));
   t._x = 6;
   t._y = 2;
   var tf = t.getTextFormat();
   tf.align = "left";
   t.setTextFormat(tf);
   var i = 0;
   while(i < presses.length)
   {
      var k = c.createEmptyMovieClip("k" + i, 10 + i);
      k._x = 16 + i * 22;
      k._y = h - 14;
      icon(k, Number(presses.charAt(i)), 8);
      c.icons.push(k);
      i++;
   }
   c.lit = function(n, done)
   {
      this.clear();
      this.lineStyle(done ? 2 : 1, done ? 0x3A8AD8 : 0xC4C8D0, 100);
      this.beginFill(done ? 0xDDEBFA : 0xF7F8FA, 100);
      roundRect(this, 0, 0, this.w, this.h, 4);
      this.endFill();
      var j = 0;
      while(j < this.icons.length)
      {
         this.icons[j]._alpha = done || j < n ? 100 : 35;
         j++;
      }
   };
   c.lit(0, false);
   return c;
}

// Each card's progress: the most of its first presses that the presses so far end with, or all of it once it is in.
function updateCards(presses)
{
   var i = 0;
   while(i < cards.length)
   {
      var c = cards[i];
      var combo = c.presses;
      var done = presses.indexOf(combo) >= 0;
      var n = 0;
      var k = Math.min(combo.length, presses.length);
      while(k > 0 && n == 0)
      {
         if(presses.substr(presses.length - k) == combo.substr(0, k))
         {
            n = k;
         }
         k--;
      }
      c.lit(n, done);
      i++;
   }
}

// The presses so far over the dialog's message, the last fourteen; "Enter the command." before the first.
function showCombo(presses)
{
   var row = this.display;
   if(row == undefined)
   {
      row = this.createEmptyMovieClip("display", 50);
      this.display = row;
   }
   var i = 0;
   while(row["k" + i] != undefined)
   {
      row["k" + i].removeMovieClip();
      i++;
   }
   if(presses.length > 14)
   {
      presses = presses.substr(presses.length - 14);
   }
   var W = 28;
   var x0 = dialog.message._x + dialog.message._width / 2 - (presses.length - 1) * W / 2;
   var y = dialog.message._y + dialog.message._height / 2;
   i = 0;
   while(i < presses.length)
   {
      var k = row.createEmptyMovieClip("k" + i, i);
      k._x = x0 + i * W;
      k._y = y;
      icon(k, Number(presses.charAt(i)), 11);
      i++;
   }
   dialog.message.text = presses.length > 0 ? "" : tr("Enter the command.");
   updateCards(presses);
}

// A press while the dialog is still opening (each press asks again) waits for it: none are lost to a quick hand.
var queue = [];
var sent = false;
var closed = 0;
// Three seconds without a press clear the display: a wrong press is forgotten (the card finds a combo anywhere in the
// presses, so the old ones only crowd it). The server starts its presses over too (translate/mod.rs, `PAD_IDLE`): this
// movie is loaded afresh for each question, so it keeps nothing between presses.
var IDLE = 90;
var idle = 0;

function press(command)
{
   if(!shown)
   {
      return undefined;
   }
   gfx.io.GameDelegate.call("playSE", ["SE_SELECT"]);
   var b = byCommand(command);
   if(b != undefined)
   {
      b.flash = 6;
   }
   idle = 0;
   queue.push(command);
   seen = seen + command;
   showCombo(seen);
   send();
}

function send()
{
   if(queue.length == 0 || dialog._status != "show" || !sent)
   {
      return undefined;
   }
   sent = false;
   dialog.result = queue.shift();
   dialog.decide();
   dialog.hideDialog();
}

var mouse = new Object();
mouse.onMouseUp = function()
{
   if(!shown)
   {
      return undefined;
   }
   var i = 0;
   while(i < buttons.length)
   {
      if(under(buttons[i]))
      {
         press(buttons[i].command);
         return undefined;
      }
      i++;
   }
};
Mouse.addListener(mouse);

// The keys: arrows, Z X C for A B C, Enter for Start. The number dialog's own keys (its arrows and Enter) stay off
// while the pad is up, or they would change and send its hidden number.
var keys = new Object();
keys.onKeyDown = function()
{
   if(!shown)
   {
      return undefined;
   }
   var code = Key.getCode();
   var command = -1;
   if(code == 38)
   {
      command = UP;
   }
   else if(code == 37)
   {
      command = LEFT;
   }
   else if(code == 40)
   {
      command = DOWN;
   }
   else if(code == 39)
   {
      command = RIGHT;
   }
   else if(code == 90)
   {
      command = A;
   }
   else if(code == 88)
   {
      command = B;
   }
   else if(code == 67)
   {
      command = C;
   }
   if(command >= 0)
   {
      press(command);
   }
};
Key.addListener(keys);

this.onUnload = function()
{
   Mouse.removeListener(mouse);
   Key.removeListener(keys);
   Key.addListener(dialog);
};

function setVisible(on)
{
   dialog.num._visible = !on;
   dialog.leftBtn._visible = !on;
   dialog.rightBtn._visible = !on;
   dialog.btn0._visible = !on;
   if(on != shown)
   {
      if(on)
      {
         Key.removeListener(dialog);
      }
      else
      {
         Key.addListener(dialog);
      }
   }
   shown = on;
   this._visible = on;
}

this._visible = false;
this.onEnterFrame = function()
{
   var text = dialog.message.text;
   if(text.substr(0, MARK.length) == MARK)
   {
      if(!made)
      {
         make();
      }
      // The server's presses, plus those still queued.
      var server = text.substr(MARK.length);
      seen = server;
      var i = 0;
      while(i < queue.length)
      {
         seen = seen + queue[i];
         i++;
      }
      sent = true;
      showCombo(seen);
      setVisible(true);
   }
   else if(shown && dialog._status == "hide")
   {
      setVisible(false);
   }
   // Closed for two seconds: the combo was entered (or the question went), so presses still queued go.
   closed = dialog._status == "hide" ? closed + 1 : 0;
   if(closed > 60)
   {
      queue = [];
   }
   if(shown && queue.length == 0 && seen.length > 0 && ++idle >= IDLE)
   {
      seen = "";
      idle = 0;
      showCombo(seen);
   }
   if(shown)
   {
      send();
      i = 0;
      while(i < buttons.length)
      {
         var b = buttons[i];
         var state = b.flash > 0 ? 2 : (under(b) ? 1 : 0);
         if(b.flash > 0)
         {
            b.flash--;
         }
         if(state != b.state)
         {
            b.state = state;
            b.paint(state);
         }
         i++;
      }
   }
};
