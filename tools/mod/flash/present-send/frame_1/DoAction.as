// Send a Present (#136, tools/mod/present-send.h): the DLL loads this movie into the Player Information window's movie
// (main_playerinfo.swf) as _root.yo3Present. It gives the window's first free button to "Send a Present" and, when it is
// pressed, draws the present screen in the same movie over the hidden window, so the game still has its one window
// open; closing the screen presses the window's own OK. The DLL asks the server (crates/yo3-server/src/front/presents.rs):
// YO3PresentCards(search, page) comes back as `cards(text)`, YO3PresentSend(check, request, player, cards, BP, message) as
// `answer(text)`; the server checks everything again, and nothing moves before the confirmation's Send.
var screen = this;
var GD = _global.gfx.io.GameDelegate;
var COLS = 5;
var PAGE = COLS * 3; // presents::PAGE
var X = 112;
var Y = 20; // its 560 pixels fit the 1024x600 screen too
var W = 800;
var H = 560;
var INK = 0x20262E;
var SOFT = 0x5C6570;
var RED = 0xB02020;
var window;       // the Player Information window the button is in
var to = "";
var chosen = [];  // {row, name, count, free}
var bp = 0;
var request = 0;  // the present's id: sent again after a lost answer, it is given once
var page = 0;
var pages = 1;
var query = "";
var limits = {bp: 0, cards: 20, dayBp: 2000};
var still = -1;
var sheet;

function field(clip, name, depth, x, y, w, size, colour, align, lines)
{
   clip.createTextField(name, depth, x, y, w, (size + 5) * (lines == undefined ? 1 : lines) + 4);
   var t = clip[name];
   t.embedFonts = true;
   t.selectable = false;
   var f = new TextFormat();
   f.font = "$DefaultFont";
   f.size = size;
   f.color = colour;
   f.align = align == undefined ? "left" : align;
   t.multiline = lines > 1;
   t.wordWrap = lines > 1;
   t.setNewTextFormat(f);
   return t;
}
function box(c, x, y, w, h, colours, line)
{
   if(line != undefined)
   {
      c.lineStyle(1, line, 100);
   }
   c.beginGradientFill("linear", colours, [100, 100], [0, 255], {matrixType:"box", x:x, y:y, w:w, h:h, r:Math.PI / 2});
   c.moveTo(x, y);
   c.lineTo(x + w, y);
   c.lineTo(x + w, y + h);
   c.lineTo(x, y + h);
   c.lineTo(x, y);
   c.endFill();
   c.lineStyle(undefined);
}
function button(parent, name, depth, x, y, w, h, text, press)
{
   var b = parent.createEmptyMovieClip(name, depth);
   b._x = x;
   b._y = y;
   box(b, 0, 0, w, h, [0x5B7FC8, 0x1C3475], 0x101C3C);
   var t = field(b, "label", 1, 0, (h - 22) / 2, w, 15, 0xFFFFFF, "center");
   t.text = text;
   b.onRollOver = function()
   {
      if(b._alpha == 100)
      {
         new Color(b).setTransform({ra:100, ga:100, ba:100, aa:100, rb:30, gb:30, bb:30, ab:0});
         GD.call("playSE", ["SE_CURSOR"]);
      }
   };
   b.onRollOut = b.onReleaseOutside = function()
   {
      new Color(b).setTransform({ra:100, ga:100, ba:100, aa:100, rb:0, gb:0, bb:0, ab:0});
   };
   b.onRelease = function()
   {
      if(b._alpha == 100)
      {
         GD.call("playSE", ["SE_DECIDE"]);
         press();
      }
   };
   return b;
}
function typing(parent, name, depth, x, y, w, max, changed)
{
   box(parent, x, y, w, 26, [0xFFFFFF, 0xF4F6F9], 0x8892A0);
   var t = field(parent, name, depth, x + 5, y + 2, w - 10, 15, INK);
   t.type = "input";
   t.selectable = true;
   t.maxChars = max;
   // A field typed into drops its format (the system's serif at 12): it is given back at once.
   var f = t.getNewTextFormat();
   t.onChanged = function()
   {
      t.setTextFormat(f);
      t.setNewTextFormat(f);
      changed();
   };
   return t;
}

// ---- The window's button.
screen.onEnterFrame = function()
{
   if(still > 0)
   {
      still--;
      if(still == 0 && sheet != undefined)
      {
         page = 0;
         load();
      }
   }
   var w = _root.window;
   if(w == undefined || w.yo3Present == true || w._alpha < 100 || w._visible != true || w.interfaceType != 0)
   {
      return undefined;
   }
   w.yo3Present = true;
   var shown = 0;
   var i = 0;
   while(i < 8 && w["btn" + i] != undefined && w["btn" + i]._visible)
   {
      shown++;
      i++;
   }
   if(shown > 0 && !w.mcStatusBlack._visible)
   {
      inviteButton(w, i);
      i++;
   }
   var b = w["btn" + i];
   if(shown == 0 || b == undefined || i == 8 || w.mcStatusBlack._visible)
   {
      return undefined;
   }
   window = w;
   // Out of the window's group: its itemClick sends the button's data to the game and closes the window.
   w.buttonGroup.removeButton(b);
   b.label = "Send a Present";
   b.helpText = "Give this player cards of yours or BP.";
   b.data = 16;
   b.disabled = false;
   b._visible = true;
   b.addEventListener("click", screen, "opened");
};
// Invite to Tag Duel (#97), the first button left: a free seat of the lobby one leads; in no lobby the
// server makes a lobby for it (crates/yo3-server/src/front/tag_lobby.rs, `invite|-|NAME`).
function inviteButton(w, i)
{
   var b = w["btn" + i];
   if(b == undefined || i == 8)
   {
      return undefined;
   }
   w.buttonGroup.removeButton(b);
   b.label = "Invite to Tag Duel";
   b.helpText = "Ask this player to join your tag duel.";
   b.data = 17;
   b.disabled = false;
   b._visible = true;
   b.addEventListener("click", {invite:function()
   {
      GD.call("YO3TagAsk", ["invite|-|" + w.strPlayerName]);
      GD.call("setHelpText", [""]);
      w.click_btnOk();
   }}, "invite");
}
screen.opened = function()
{
   to = window.strPlayerName;
   chosen = [];
   request = 1 + Math.floor(Math.random() * 2000000000);
   bp = 0;
   page = 0;
   query = "";
   window._visible = false;
   GD.call("setHelpText", [""]);
   draw();
   load();
};
function closeAll()
{
   sheet.removeMovieClip();
   sheet = undefined;
   window._visible = true;
   window.click_btnOk();
}

// ---- The screen.
function draw()
{
   // In the window's own movie, not this one: text finds only the fonts of the movie its clip was made in.
   sheet = _root.createEmptyMovieClip("yo3Sheet", 16101);
   // Everything under it is out of reach; the frame is drawn over a dimmed map.
   sheet.beginFill(0, 45);
   sheet.moveTo(0, 0);
   sheet.lineTo(1024, 0);
   sheet.lineTo(1024, 768);
   sheet.lineTo(0, 768);
   sheet.endFill();
   var stop = sheet.createEmptyMovieClip("stopper", 1);
   stop.beginFill(0, 0);
   stop.moveTo(0, 0);
   stop.lineTo(1024, 0);
   stop.lineTo(1024, 768);
   stop.lineTo(0, 768);
   stop.endFill();
   stop.onRelease = function() {};
   stop.useHandCursor = false;
   var p = sheet.createEmptyMovieClip("panel", 2);
   p._x = X;
   p._y = Y;
   box(p, 0, 0, W, H, [0xF1F3F6, 0xC3C9D2], 0x2A3140);
   box(p, 0, 0, W, 38, [0x31549F, 0x0B1A45], 0x2A3140);
   var t = field(p, "title", 1, 0, 6, W, 18, 0xFFFFFF, "center");
   t.text = "Send a Present to " + to;
   field(p, "searchLabel", 2, 18, 50, 70, 14, SOFT).text = "Search";
   typing(p, "search", 3, 80, 48, 250, 40, function() { query = p.search.text; still = 10; });
   p.createEmptyMovieClip("grid", 4);
   button(p, "prev", 5, 18, H - 46, 90, 30, "Previous", function() { if(page > 0) { page--; load(); } });
   button(p, "next", 6, 368, H - 46, 90, 30, "Next", function() { if(page < pages - 1) { page++; load(); } });
   field(p, "pages", 7, 118, H - 42, 240, 14, SOFT, "center");
   box(p, 474, 48, 310, 214, [0xFFFFFF, 0xF4F6F9], 0x8892A0);
   field(p, "yours", 8, 482, 52, 296, 14, SOFT).text = "Your present (click a card to add it)";
   p.createEmptyMovieClip("list", 9);
   field(p, "bpLabel", 10, 474, 274, 60, 15, INK).text = "BP";
   field(p, "bp", 11, 606, 274, 76, 17, INK, "center");
   button(p, "bpDown5", 12, 508, 272, 46, 26, "-500", function() { setBp(bp - 500); });
   button(p, "bpDown", 13, 558, 272, 46, 26, "-100", function() { setBp(bp - 100); });
   button(p, "bpUp", 14, 684, 272, 46, 26, "+100", function() { setBp(bp + 100); });
   button(p, "bpUp5", 15, 734, 272, 46, 26, "+500", function() { setBp(bp + 500); });
   field(p, "messageLabel", 16, 474, 308, 300, 14, SOFT).text = "Message";
   typing(p, "message", 17, 474, 328, 310, 120, function() {});
   field(p, "limits", 18, 474, 366, 310, 14, SOFT, "left", 3);
   field(p, "said", 19, 474, 424, 310, 15, RED, "left", 4);
   button(p, "send", 20, 474, H - 50, 150, 36, "Send", function() { ask(1); });
   button(p, "cancel", 21, 634, H - 50, 150, 36, "Cancel", closeAll);
   Selection.setFocus(p.search);
   fill();
}
function total()
{
   var n = 0;
   for(var i = 0; i < chosen.length; i++)
   {
      n += chosen[i].count;
   }
   return n;
}
function setBp(n)
{
   bp = Math.max(0, Math.min(n, Math.min(limits.bp, limits.dayBp)));
   fill();
}
// The present as it stands.
function fill()
{
   var p = sheet.panel;
   p.bp.text = String(bp);
   p.limits.text = "You have " + limits.bp + " BP. Left to give today: " + (limits.cards - total()) + " cards and " + (limits.dayBp - bp) + " BP.";
   var list = p.createEmptyMovieClip("list", 9);
   for(var i = 0; i < chosen.length && i < 8; i++)
   {
      line(list, i);
   }
   if(chosen.length > 8)
   {
      field(list, "more", 90, 482, 76 + 8 * 22, 290, 14, SOFT).text = "and " + (chosen.length - 8) + " more";
   }
   p.send._alpha = chosen.length > 0 || bp > 0 ? 100 : 40;
}
function line(list, i)
{
   var it = chosen[i];
   var row = list.createEmptyMovieClip("row" + i, i + 1);
   row._x = 480;
   row._y = 74 + i * 22;
   row.beginFill(0x31549F, 0);
   row.moveTo(0, 0);
   row.lineTo(298, 0);
   row.lineTo(298, 21);
   row.lineTo(0, 21);
   row.endFill();
   var t = field(row, "name", 1, 2, 0, 270, 14, INK);
   t.text = it.count + " x " + it.name;
   field(row, "minus", 2, 274, 0, 22, 14, RED, "center").text = "-";
   row.minus.textColor = RED;
   row.onRelease = function()
   {
      GD.call("playSE", ["SE_CURSOR"]);
      it.count--;
      if(it.count == 0)
      {
         chosen.splice(i, 1);
      }
      fill();
      marks();
   };
}
function count(row)
{
   for(var i = 0; i < chosen.length; i++)
   {
      if(chosen[i].row == row)
      {
         return chosen[i].count;
      }
   }
   return 0;
}
function add(card)
{
   say("");
   if(total() >= limits.cards)
   {
      say("You can give " + limits.cards + " more cards today.");
      return undefined;
   }
   if(count(card.row) >= card.free)
   {
      say(card.free == 0 ? "You lent that card out." : "You have no more copies of it to give.");
      return undefined;
   }
   GD.call("playSE", ["SE_CURSOR"]);
   for(var i = 0; i < chosen.length; i++)
   {
      if(chosen[i].row == card.row)
      {
         chosen[i].count++;
         fill();
         marks();
         return undefined;
      }
   }
   chosen.push({row: card.row, name: card.name, count: 1});
   fill();
   marks();
}
function say(text)
{
   sheet.panel.said.text = text;
}

// ---- The collection, a page at a time.
function load()
{
   GD.call("YO3PresentCards", [query, page]);
}
screen.cards = function(text)
{
   if(sheet == undefined)
   {
      return undefined;
   }
   var grid = sheet.panel.createEmptyMovieClip("grid", 4);
   if(text.length == 0)
   {
      say("The server doesn't answer. Try again.");
      return undefined;
   }
   if(text.charAt(0) == "!")
   {
      say(text.substr(1));
      return undefined;
   }
   var lines = text.split("\n");
   var n = 0;
   for(var i = 0; i < lines.length; i++)
   {
      var f = lines[i].split("|");
      if(f[0] == "me")
      {
         limits = {bp: Number(f[1]), cards: Number(f[2]), dayBp: Number(f[3])};
      }
      else if(f[0] == "page")
      {
         page = Number(f[1]);
         pages = Number(f[2]);
         sheet.panel.pages.text = Number(f[3]) == 0 ? "No card of yours is named so." : "Page " + (page + 1) + " of " + pages + " (" + f[3] + " cards)";
      }
      else if(f[0] == "card" && n < PAGE)
      {
         cell(grid, n, {row: Number(f[1]), cid: f[2], art: f[3], owned: Number(f[4]), free: Number(f[5]), name: f.slice(6).join("|")});
         n++;
      }
   }
   sheet.panel.prev._alpha = page > 0 ? 100 : 40;
   sheet.panel.next._alpha = page < pages - 1 ? 100 : 40;
   fill();
   marks();
};
function cell(grid, n, card)
{
   var c = grid.createEmptyMovieClip("card" + n, n + 1);
   c._x = 20 + (n % COLS) * 89;
   c._y = 84 + Math.floor(n / COLS) * 142;
   c.card = card;
   box(c, 0, 0, 80, 116, [0x3A4256, 0x222838], 0x101522);
   var pic = c.createEmptyMovieClip("pic", 1);
   pic._xscale = pic._yscale = 40;
   pic.createEmptyMovieClip("face", 1).loadMovie("../card/" + card.cid + "_" + card.art + ".png");
   var t = field(c, "count", 3, 0, 117, 80, 14, INK, "center");
   t.text = "x" + card.owned;
   if(card.free == 0)
   {
      c._alpha = 45;
   }
   c.onRollOver = function()
   {
      GD.call("setHelpText", [card.name + (card.free < card.owned ? " (" + (card.owned - card.free) + " lent out)" : "")]);
   };
   c.onRollOut = c.onReleaseOutside = function()
   {
      GD.call("setHelpText", [""]);
   };
   c.onRelease = function()
   {
      add(card);
   };
}
// How many of each card shown are in the present.
function marks()
{
   var grid = sheet.panel.grid;
   for(var i = 0; i < PAGE; i++)
   {
      var c = grid["card" + i];
      if(c == undefined)
      {
         return undefined;
      }
      var n = count(c.card.row);
      c.count.text = n > 0 ? "x" + c.card.owned + " (" + n + ")" : "x" + c.card.owned;
      c.count.textColor = n > 0 ? 0x1C50C0 : INK;
   }
}

// ---- Asking and sending.
function ask(check)
{
   say("");
   var parts = [];
   for(var i = 0; i < chosen.length; i++)
   {
      parts.push(chosen[i].row + ":" + chosen[i].count);
   }
   GD.call("YO3PresentSend", [check, request, to, parts.join(","), bp, sheet.panel.message.text]);
}
screen.answer = function(text)
{
   if(sheet == undefined)
   {
      return undefined;
   }
   if(text.length == 0)
   {
      // Sent or not, nobody can say from here: the same request sent again is given once.
      sheet.over.removeMovieClip();
      say("The server didn't answer. Press Send again: your present is given only once.");
      return undefined;
   }
   var kind = text.charAt(0);
   if(kind == "!")
   {
      sheet.over.removeMovieClip();
      say(text.substr(1));
      return undefined;
   }
   over(text.substr(1), kind == "?");
};
function over(text, asking)
{
   var o = sheet.createEmptyMovieClip("over", 5);
   o.beginFill(0, 40);
   o.moveTo(X, Y);
   o.lineTo(X + W, Y);
   o.lineTo(X + W, Y + H);
   o.lineTo(X, Y + H);
   o.endFill();
   o.onRelease = function() {};
   o.useHandCursor = false;
   var d = sheet.createEmptyMovieClip("dialog", 6);
   d._x = 262;
   d._y = Y + 150;
   box(d, 0, 0, 500, 230, [0xF6F7F9, 0xC9CED6], 0x2A3140);
   var t = field(d, "words", 1, 24, 24, 452, 16, INK, "center", 7);
   t.text = text;
   function done()
   {
      d.removeMovieClip();
      o.removeMovieClip();
   }
   if(asking)
   {
      button(d, "yes", 2, 80, 180, 150, 34, "Send", function() { done(); ask(0); });
      button(d, "no", 3, 270, 180, 150, 34, "Back", done);
   }
   else
   {
      button(d, "ok", 2, 175, 180, 150, 34, "OK", function() { done(); closeAll(); });
   }
}
