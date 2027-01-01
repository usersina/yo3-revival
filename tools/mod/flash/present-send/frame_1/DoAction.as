// Send a Present (#136, tools/mod/present-send.h): the DLL loads this movie into the Player Information window's movie
// (main_playerinfo.swf) as _root.yo3Present. It gives the window's first free button to "Send a Present" and, when it is
// pressed, draws the present screen in the same movie over the hidden window, so the game still has its one window
// open; closing the screen presses the window's own OK. The DLL asks the server (crates/yo3-server/src/front/presents.rs):
// YO3PresentCards(search, page) comes back as `cards(text)`, YO3PresentSend(check, request, player, cards, BP, message) as
// `answer(text)`; the server checks everything again, and nothing moves before the confirmation's Send.
// It is put together from the game's own windows, buttons and scroll bar (the kit, shared/dialog.as), inside the kit's movie:
// its pieces attach only there, and its texts find the game's font there.
var screen = this;
var GD = _global.gfx.io.GameDelegate;
#include "shared/words.as"
var COLS = 5;
var ROWS = 3;
var PAGE = COLS * ROWS; // presents::PAGE
var CELL_W = 82;
var CELL_H = 131;
var LINES = 8;    // the present's cards in sight
var LINE_H = 22;
var RED = "#B02020";
var window;       // the Player Information window the button is in
var to = "";
var chosen = [];  // {row, name, count, free}
var chosenFirst = 0;
var bp = 0;
var request = 0;  // the present's id: sent again after a lost answer, it is given once
var page = 0;
var pages = 1;
var query = "";
var limits = {bp: 0, cards: 20, dayBp: 2000};
var still = -1;
var sheet;        // the dialog while it is open
var kit = _root.createEmptyMovieClip("yo3Kit", 16101).createEmptyMovieClip("kit", 1);
kit.loadMovie("yo3_kit.swf");
function kitReady()
{
   return kit.getBytesTotal() > 100 && kit.getBytesLoaded() >= kit.getBytesTotal();
}
#include "shared/dialog.as"
#include "shared/icons.as"
ICONS.search = [["s", 2.6, "A", 10, 10, 6.6, 0, 360, "M", 15, 15, "L", 21, 21]];

// A field to type in: the game's white box with its dark edge.
function typing(name, depth, x, y, w, max, changed, align)
{
   var c = sheet.createEmptyMovieClip(name + "Box", depth);
   c.lineStyle(1, 0x666666, 100);
   rect(c, x, y, w, 24, 0xFFFFFF, 100);
   var t = dialogText(sheet, name, depth + 1, x + 4, y + 1, w - 8, 22, 15, "#000000", "");
   t.html = false;
   t.multiline = t.wordWrap = false;
   t.type = "input";
   t.selectable = true;
   t.maxChars = max;
   var f = new TextFormat();
   f.font = "$DefaultFont";
   f.size = 15;
   f.color = 0;
   f.align = align == undefined ? "left" : align;
   t.setNewTextFormat(f);
   // A field typed into drops its format (the system's serif at 12): it is given back at once.
   t.onChanged = function()
   {
      t.setTextFormat(f);
      t.setNewTextFormat(f);
      changed();
   };
   return t;
}
function setText(t, size, colour, text, align)
{
   t.htmlText = "<p align=\"" + (align == undefined ? "left" : align) + "\"><font face=\"$DefaultFont\" size=\"" + size + "\" color=\"" + colour + "\">" + text + "</font></p>";
}

// ---- The window's button.
screen.onEnterFrame = function()
{
   if(still > 0)
   {
      still--;
      if(still == 0 && sheet != undefined)
      {
         load();
      }
   }
   var w = _root.window;
   if(w == undefined || !kitReady() || w.yo3Present == true || w._alpha < 100 || w._visible != true || w.interfaceType != 0)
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
   b.label = tr("Send a Present");
   b.helpText = tr("Give this player cards of yours or BP.");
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
   b.label = tr("Invite to Tag Duel");
   b.helpText = tr("Ask this player to join your tag duel.");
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
   chosenFirst = 0;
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
   // Escape reaches the dialog over this one too: that one closes first.
   if(kit.yo3Ask != undefined)
   {
      return undefined;
   }
   GD.call("playSE", ["SE_CANCEL"]);
   leave();
}
function leave()
{
   sheet.removeMovieClip();
   sheet = undefined;
   GD.call("setHelpText", [""]);
   window._visible = true;
   window.click_btnOk();
}

// ---- The screen: the collection on the left, the present on the right.
function draw()
{
   sheet = openDialog(kit, "yo3Sheet", 1, tr("Send a Present to {0}", to), 756, 452, [
      {label: tr("Send"), act: function() { ask(1); }},
      {label: tr("Cancel"), act: closeAll}], closeAll);
   var x = sheet.x0 + 14;
   var y = sheet.y0;
   var marks = sheet.createEmptyMovieClip("signs", 60);
   icon(marks, "search", x + 10, y + 24, 20, 0x23418F);
   typing("search", 61, x + 26, y + 12, 230, 40, function() { query = sheet.search.text; page = 0; still = 10; });
   dialogText(sheet, "found", 63, x + 262, y + 15, 148, 22, 14, "#444444", "", "right");
   sheet.createEmptyMovieClip("grid", 64);
   var rx = sheet.x0 + 462;
   var rw = sheet.x1 - rx - 14;
   sheet.rx = rx;
   sheet.rw = rw;
   fitLine(dialogText(sheet, "yours", 65, rx, y + 13, 170, 24, 15, "#000000", "<b>" + tr("Your present") + "</b>"), 15);
   dialogText(sheet, "sum", 66, rx + 170, y + 14, rw - 170, 24, 14, "#444444", "", "right");
   var back = sheet.createEmptyMovieClip("back", 67);
   back.lineStyle(1, 0x999999, 100);
   rect(back, rx, y + 38, rw, LINES * LINE_H, 0xFFFFFF, 60);
   back.lineStyle();
   for(var i = 1; i < LINES; i += 2)
   {
      rect(back, rx, y + 38 + i * LINE_H, rw, LINE_H, 0x000000, 14);
   }
   sheet.createEmptyMovieClip("list", 68);
   // The BP: what the player has beside the heading, the amount typed or stepped, and what they keep.
   var by = y + 246;
   dialogText(sheet, "bpLabel", 69, rx, y + 221, 60, 24, 15, "#000000", "<b>BP</b>");
   dialogText(sheet, "bpTotal", 81, rx + 60, y + 222, rw - 60, 24, 14, "#444444", "", "right");
   gameButton(sheet, "row", "bpDown5", 70, rx, by, 50, "-500", function() { setBp(bp - 500); });
   gameButton(sheet, "row", "bpDown", 71, rx + 51, by, 50, "-100", function() { setBp(bp - 100); });
   typing("bp", 72, rx + 104, by, rw - 208, 6, typedBp, "center");
   sheet.bp.restrict = "0-9";
   sheet.bp.text = "0";
   sheet.bp.onChanged();
   gameButton(sheet, "row", "bpUp", 74, rx + rw - 101, by, 50, "+100", function() { setBp(bp + 100); });
   gameButton(sheet, "row", "bpUp5", 82, rx + rw - 50, by, 50, "+500", function() { setBp(bp + 500); });
   dialogText(sheet, "bpKept", 83, rx, by + 25, rw, 22, 14, "#444444", "", "center");
   icon(marks, "mail", rx + 11, y + 314, 20, 0x23418F);
   typing("message", 75, rx + 28, y + 302, rw - 28, 120, function() {});
   dialogText(sheet, "limits", 77, rx, y + 334, rw, 22, 14, "#444444", "");
   dialogText(sheet, "said", 78, rx, y + 362, rw, 84, 15, RED, "");
   Selection.setFocus(sheet.search);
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
// The most BP this present can hold: never more than the player has, nor than today's limit leaves.
function mostBp()
{
   return Math.max(0, Math.min(limits.bp, limits.dayBp));
}
function overBp()
{
   say(limits.bp <= limits.dayBp ? tr("You have only {0} BP.", limits.bp) : tr("You can give at most {0} BP today.", limits.dayBp));
}
function setBp(n)
{
   var was = bp;
   bp = Math.max(0, Math.min(n, mostBp()));
   say("");
   if(n > mostBp())
   {
      overBp();
   }
   GD.call("playSE", [bp == was ? "SE_CANCEL" : "SE_CURSOR"]);
   fill();
}
// An amount typed in: digits only, and one past the most becomes the most at once.
function typedBp()
{
   var typed = sheet.bp.text;
   var digits = "";
   for(var i = 0; i < typed.length; i++)
   {
      var c = typed.charAt(i);
      if(c >= "0" && c <= "9")
      {
         digits += c;
      }
   }
   var n = digits.length == 0 ? 0 : parseInt(digits, 10);
   bp = Math.min(n, mostBp());
   say("");
   if(n > bp)
   {
      overBp();
   }
   // An emptied box stays empty while the next amount is typed.
   if(digits.length > 0 || typed.length > 0)
   {
      showBp();
   }
   fill();
}
function showBp()
{
   if(sheet.bp.text != String(bp))
   {
      sheet.bp.text = String(bp);
      sheet.bp.setTextFormat(sheet.bp.getNewTextFormat());
      Selection.setSelection(sheet.bp.text.length, sheet.bp.text.length);
   }
}
// The present as it stands.
function fill()
{
   var most = mostBp();
   var n = total();
   if(sheet.bp.text.length > 0 || bp > 0)
   {
      showBp();
   }
   setText(sheet.bpTotal, 14, "#444444", tr("You have {0}", "<b>" + limits.bp + " BP</b>"), "right");
   setText(sheet.bpKept, 14, "#444444", bp > 0 ? tr("You keep {0} BP", limits.bp - bp) : "", "center");
   sheet.bpDown5.setUsable(bp > 0);
   sheet.bpDown.setUsable(bp > 0);
   sheet.bpUp.setUsable(bp < most);
   sheet.bpUp5.setUsable(bp < most);
   setText(sheet.sum, 14, "#444444", n == 0 ? "" : n == 1 ? tr("1 card") : tr("{0} cards", n), "right");
   setText(sheet.limits, 14, "#444444", tr("Left to give today: {0} cards, {1} BP", limits.cards - n, limits.dayBp - bp));
   fitLine(sheet.limits, 14);
   sheet.button0.setUsable(chosen.length > 0 || bp > 0);
   lines();
}
function lines()
{
   chosenFirst = Math.max(0, Math.min(chosenFirst, chosen.length - LINES));
   var list = sheet.createEmptyMovieClip("list", 68);
   list._x = sheet.rx;
   list._y = sheet.y0 + 38;
   var scrolls = chosen.length > LINES;
   if(!scrolls || sheet.count != chosen.length)
   {
      sheet.count = chosen.length;
      sheet.scroll.removeMovieClip();
      if(scrolls)
      {
         gameScroll(sheet, "scroll", 79, sheet.rx + sheet.rw - 17, sheet.y0 + 39, LINES * LINE_H - 2, chosen.length, LINES, chosenFirst, function(first)
         {
            chosenFirst = first;
            lines();
         });
      }
   }
   if(chosen.length == 0)
   {
      dialogText(list, "empty", 50, 0, LINES * LINE_H / 2 - 13, sheet.rw, 24, 14, "#666666", tr("Click a card to add it."), "center");
   }
   for(var i = 0; i < LINES && chosenFirst + i < chosen.length; i++)
   {
      line(list, i, chosenFirst + i, sheet.rw - (scrolls ? 18 : 0));
   }
}
function line(list, i, at, w)
{
   var it = chosen[at];
   var row = list.createEmptyMovieClip("row" + i, i + 1);
   row._y = i * LINE_H;
   var lit = row.createEmptyMovieClip("lit", 1);
   var paint = function(alpha)
   {
      lit.clear();
      rect(lit, 1, 0, w - 1, LINE_H, 0x2A66C8, alpha);
   };
   paint(0);
   dialogText(row, "count", 2, 4, 0, 26, 22, 14, "#23418F", "<b>" + it.count + "</b>", "center");
   fitLine(dialogText(row, "name", 3, 30, 0, w - 56, 22, 14, "#000000", escapeHtml(it.name)), 14);
   icon(row.createEmptyMovieClip("less", 4), "remove", w - 14, LINE_H / 2, 13, 0xB02020);
   row.onRollOver = function()
   {
      paint(25);
      GD.call("setHelpText", [tr("Take one {0} out.", it.name)]);
   };
   row.onRollOut = row.onReleaseOutside = function()
   {
      paint(0);
      GD.call("setHelpText", [""]);
   };
   row.onRelease = function()
   {
      GD.call("playSE", ["SE_CANCEL"]);
      GD.call("setHelpText", [""]);
      it.count--;
      if(it.count == 0)
      {
         chosen.splice(at, 1);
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
   if(total() >= limits.cards || count(card.row) >= card.free)
   {
      GD.call("playSE", ["SE_CANCEL"]);
      say(total() >= limits.cards ? tr("You can give at most {0} cards today.", limits.cards)
         : card.free == 0 ? tr("You lent that card out.") : tr("You have no more copies of it to give."));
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
   chosenFirst = chosen.length;
   fill();
   marks();
}
function say(text)
{
   setText(sheet.said, 15, RED, escapeHtml(text));
}

// ---- The collection, a page at a time; its scroll bar goes from page to page.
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
   var grid = sheet.createEmptyMovieClip("grid", 64);
   if(text.length == 0)
   {
      say(tr("The server didn't answer. Try again."));
      return undefined;
   }
   if(text.charAt(0) == "!")
   {
      say(text.substr(1));
      return undefined;
   }
   var rows = text.split("\n");
   var n = 0;
   for(var i = 0; i < rows.length; i++)
   {
      var f = rows[i].split("|");
      if(f[0] == "me")
      {
         limits = {bp: Number(f[1]), cards: Number(f[2]), dayBp: Number(f[3])};
         // Spent elsewhere since: the amount follows.
         bp = Math.min(bp, mostBp());
      }
      else if(f[0] == "page")
      {
         page = Number(f[1]);
         pages = Number(f[2]);
         setText(sheet.found, 14, "#444444", Number(f[3]) == 1 ? tr("1 card") : tr("{0} cards", f[3]), "right");
         if(Number(f[3]) == 0)
         {
            dialogText(grid, "none", 90, sheet.x0 + 14, sheet.y0 + 220, COLS * CELL_W, 24, 15, "#444444", tr("You have no such card."), "center");
         }
      }
      else if(f[0] == "card" && n < PAGE)
      {
         cell(grid, n, {row: Number(f[1]), cid: f[2], art: f[3], owned: Number(f[4]), free: Number(f[5]), name: f.slice(6).join("|")});
         n++;
      }
   }
   if(sheet.pages != pages || sheet.asked != query)
   {
      sheet.pages = pages;
      sheet.asked = query;
      sheet.bar.removeMovieClip();
      if(pages > 1)
      {
         gameScroll(sheet, "bar", 80, sheet.x0 + 14 + COLS * CELL_W + 4, sheet.y0 + 46, ROWS * CELL_H - 2, pages, 1, page, function(first)
         {
            page = first;
            still = 4;
         });
      }
   }
   fill();
   marks();
};
function cell(grid, n, card)
{
   var c = grid.createEmptyMovieClip("card" + n, n + 1);
   c._x = sheet.x0 + 14 + (n % COLS) * CELL_W;
   c._y = sheet.y0 + 46 + Math.floor(n / COLS) * CELL_H;
   c.card = card;
   var edge = c.createEmptyMovieClip("edge", 1);
   var paint = function(over)
   {
      edge.clear();
      rect(edge, 0, 0, 78, 111, over ? 0x2A8FF4 : 0x222838, 100);
   };
   paint(false);
   var pic = c.createEmptyMovieClip("pic", 2);
   pic._x = pic._y = 2;
   pic._xscale = pic._yscale = 37;
   pic.createEmptyMovieClip("face", 1).loadMovie("../card/" + card.cid + "_" + card.art + ".png");
   dialogText(c, "count", 3, 0, 110, 78, 20, 13, "#000000", "x" + card.owned, "center");
   if(card.free == 0)
   {
      c._alpha = 45;
   }
   c.onRollOver = function()
   {
      paint(true);
      GD.call("setHelpText", [card.free < card.owned ? tr("{0} ({1} lent out)", card.name, card.owned - card.free) : card.name]);
   };
   c.onRollOut = c.onReleaseOutside = function()
   {
      paint(false);
      GD.call("setHelpText", [""]);
   };
   c.onRelease = function()
   {
      add(card);
   };
}
// How many of each card shown are in the present: the game's small octagon with the number, at the card's corner.
function marks()
{
   for(var i = 0; i < PAGE; i++)
   {
      var c = sheet.grid["card" + i];
      if(c == undefined)
      {
         return undefined;
      }
      c.badge.removeMovieClip();
      var n = count(c.card.row);
      if(n > 0)
      {
         var b = c.createEmptyMovieClip("badge", 4);
         b._x = 52;
         b._y = 2;
         piece(b, "sign", 1, 0, 0).gotoAndStop(2);
         dialogText(b, "n", 2, 0, 0, 24, 20, 13, "#FFFFFF", "<b>" + n + "</b>", "center");
      }
   }
}

// ---- Asking and sending.
function ask(check)
{
   say("");
   if(check == 1)
   {
      GD.call("playSE", ["SE_CURSOR"]);
   }
   var parts = [];
   for(var i = 0; i < chosen.length; i++)
   {
      parts.push(chosen[i].row + ":" + chosen[i].count);
   }
   GD.call("YO3PresentSend", [check, request, to, parts.join(","), bp, sheet.message.text]);
}
screen.answer = function(text)
{
   if(sheet == undefined)
   {
      return undefined;
   }
   kit.yo3Ask.removeMovieClip();
   if(text.length == 0)
   {
      // Sent or not, nobody can say from here: the same request sent again is given once.
      say(tr("The server didn't answer. Press Send again: your present is given only once."));
      return undefined;
   }
   var kind = text.charAt(0);
   if(kind == "!")
   {
      say(text.substr(1));
      return undefined;
   }
   over(text.substr(1), kind == "?");
};
function over(text, asking)
{
   var done = function()
   {
      GD.call("playSE", ["SE_CURSOR"]);
      kit.yo3Ask.removeMovieClip();
   };
   var end = function()
   {
      done();
      leave();
   };
   // As high as its text: twenty names take ten lines.
   var hh = Math.max(110, Math.min(300, 50 + 20 * Math.ceil(text.length / (_root.yo3Lang == 0 || _root.yo3Lang == 6 ? 24 : 44))));
   var note = openDialog(kit, "yo3Ask", 2, tr("Send a Present"), 440, hh, asking
      ? [{label: tr("Send"), act: function() { GD.call("playSE", ["SE_DECIDE"]); kit.yo3Ask.removeMovieClip(); ask(0); }}, {label: tr("Back"), act: done}]
      : [{label: tr("OK"), act: end}], asking ? done : end);
   var t = dialogText(note, "words", 60, note.x0 + 14, note.y0 + 8, 412, hh - 12, 16, "#000000", escapeHtml(text).split("\n").join("<br>"), "center");
   t._y = note.y0 + Math.max(6, (hh - t.textHeight) / 2 - 2);
}
