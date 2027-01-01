// Edit Deck's Import, Export and Problems (#154, tools/mod/deck-desk.h): the DLL loads this movie into the trunk's movie as
// _root.yo3Desk. Three buttons stand in the empty strip under the Side Deck; what they open is put together from the game's
// own windows, buttons and scroll bar (the kit, shared/dialog.as), inside the kit's movie: its pieces attach only there.
// Everything goes through one callback, YO3Desk(what, value). Its answers come as `state(name, changed, busy, small, sum)` at once and
// `answer(what, kind, extra, text)` when the launcher has one: the movie asks for it ("poll") while it waits.
var screen = this;
var GD = _global.gfx.io.GameDelegate;
var ROWS = 9; // 8 in the 1024x600 frame
var ROW_H = 24;
var LIST_Y = 72;
var here = "";    // the folder shown
var above = "";   // the one it is in, none for the top
var places = [];  // {label, path}: where decks are likely
var all = [];     // the folder's {name, dir}: its folders, then its deck files
var more = 0;     // how many the list had no room for
var found = [];   // those the search leaves
var first = 0;
var picked = -1;  // the row of `found` chosen
var seen = "";    // the file or the link the preview is of
var typedLink = ""; // the ydke:// link in the path box
var whole;        // a field just clicked into, to select all of
var waiting = ""; // what the launcher was asked
var answering = false; // an answer is being shown: the add-on takes no question until it is
var next;         // what to do once it has answered
var ticks = 0;
var idle = 0;
var deck = {name: "", changed: false, busy: false};
var saving = false; // the file window is Export's, else Import's
var problems;     // {name, copies, row, take, brief, text}: what is wrong with the open deck, undefined until it is known
var banlist = ""; // what they were checked with
var checked;      // the cards (deck.sum) they are of
var lastSum;      // the cards a moment ago: a deck being changed is left alone
var leftOut = {}; // by a deck's name, the cards its import left out, in the same shape: nothing else knows of them later
var always = false; // imports are saved at once (the tick in Import's window)
var ticked = {};  // the files ticked, by name
var tickCount = 0;   // and how many
var queue = [];   // the files still to import
var asking;       // the one the launcher is at
var stopped = ""; // why the rest of them weren't asked for
var left = "";    // that as the list says it
var results;      // {name, brief, good, text}: what came of each of several
var opening = false; // the list opens by itself once the check is in, if there is something in it
var sheet;        // the dialog while one is open
var kit = _root.createEmptyMovieClip("yo3DeskKit", 16141).createEmptyMovieClip("kit", 1);
kit.loadMovie("yo3_kit.swf");
#include "shared/dialog.as"
#include "shared/words.as"

screen.onEnterFrame = function()
{
   if(kit.bar == undefined && kit.getBytesTotal() > 100 && kit.getBytesLoaded() >= kit.getBytesTotal())
   {
      buttons();
   }
   if(whole != undefined)
   {
      // A frame after the click, which puts the cursor where it was.
      Selection.setFocus(whole);
      Selection.setSelection(0, whole.text.length);
      whole = undefined;
   }
   // A frame after the answer: until then the add-on is still at it and takes no question.
   if(waiting == "" && next != undefined)
   {
      var then = next;
      next = undefined;
      then();
   }
   if(kit.bar != undefined && ++idle % (deck.busy ? 3 : 15) == 0 && waiting == "" && next == undefined && (sheet == undefined || sheet.problems))
   {
      watch();
   }
   if(waiting != "" && ++ticks % 3 == 0)
   {
      GD.call("YO3Desk", ["poll", ""]);
      if(ticks > 90 && sheet.wait != undefined)
      {
         sheet.wait.htmlText = sheet.wait.htmlText.split(tr("One moment...")).join(tr("Waiting for the server..."));
      }
   }
};

// ---- The keyboard: Enter is the dialog's first button, and the arrows walk the list. Escape closes (shared/dialog.as).
// Ctrl and Alt are followed by their own presses: Key.isDown is wrong for a quick one. AltGr is both, and types letters. One
// let go of in another window is not told of, so it is forgotten after a while.
var held = {};
function isHeld(k)
{
   return held[k] != undefined && (getTimer() - held[k] < 10000 || Key.isDown(k));
}
var keys = {onKeyUp: function()
{
   delete held[Key.getCode()];
}, onKeyDown: function()
{
   var k = Key.getCode();
   if(k == 16 || k == 17 || k == 18)
   {
      held[k] = getTimer();
      return undefined;
   }
   if(sheet == undefined)
   {
      return undefined;
   }
   if(k == Key.ENTER)
   {
      sheet.enter();
   }
   else if(isHeld(17) && !isHeld(18))
   {
      // The game's text boxes know none of these.
      if(k == 67) { copied(false); }
      if(k == 88) { copied(true); }
      if(k == 86) { GD.call("YO3Desk", ["clip", ""]); }
      if(k == 65)
      {
         if(field().text.length > 0) { whole = field(); } else if(tickable()) { tickAll(true); }
      }
   }
   else
   {
      if(k == Key.DOWN) { sheet.walk(1); }
      if(k == Key.UP) { sheet.walk(-1); }
      if(k == Key.PGDN) { sheet.walk(ROWS); }
      if(k == Key.PGUP) { sheet.walk(-ROWS); }
   }
}};
Key.addListener(keys);
// The text box being typed in, if any.
function field()
{
   var at = String(Selection.getFocus());
   var name = at.substr(at.lastIndexOf(".") + 1);
   return sheet[name].type == "input" ? sheet[name] : undefined;
}
// What is selected goes to the clipboard, and out of the box when it is cut.
function copied(out)
{
   var t = field();
   var from = Selection.getBeginIndex();
   var to = Selection.getEndIndex();
   if(t == undefined || from < 0 || from >= to)
   {
      return undefined;
   }
   GD.call("YO3Desk", ["clip", t.text.substring(from, to)]);
   if(out)
   {
      t.text = t.text.substring(0, from) + t.text.substring(to);
      Selection.setSelection(from, from);
      t.onChanged();
   }
}
// Whether `text` is a path from the drive, the root or the player's own folder on.
function isPath(text)
{
   var c = text.charAt(0) == "\"" ? text.substr(1) : text;
   return c.charAt(0) == "/" || c.charAt(0) == "~" || c.substr(0, 2) == "\\\\" || c.substr(1, 2) == ":\\";
}
// The clipboard's text, in place of what is selected. A link or a whole path is the path box's, wherever it was pasted.
function pasted(text)
{
   var t = field();
   text = text.split("\r").join("\n").split("\n")[0];
   // Also in the middle of another path, where it can't be meant as a part of it.
   if(sheet.path != undefined && (!saving && linkIn(text) != "" || isPath(text)))
   {
      t = sheet.path;
      t.text = text;
      Selection.setFocus(t);
      Selection.setSelection(text.length, text.length);
   }
   else if(t != undefined)
   {
      var from = Selection.getBeginIndex();
      var to = Selection.getEndIndex();
      var all = (t.text.substring(0, from) + text + t.text.substring(to)).substr(0, t.maxChars);
      t.text = all;
      var end = Math.min(all.length, from + text.length);
      Selection.setSelection(end, end);
   }
   t.onChanged();
}
// The deck link somewhere in `text`, as far as it goes: ydke://MAIN!EXTRA!SIDE!
function linkIn(text)
{
   var at = text.toLowerCase().indexOf("ydke://");
   if(at < 0)
   {
      return "";
   }
   var parts = text.substr(at + 7).split("!");
   return "ydke://" + (parts.length > 3 ? parts.slice(0, 3).join("!") + "!" : parts.join("!"));
}

// ---- The buttons.
function buttons()
{
   var b = kit.createEmptyMovieClip("bar", 1);
   GD.call("YO3Desk", ["state", ""]);
   // Under the deck; in the 1024x600 frame the chat's tabs lie there, and the Side heading has the room.
   var s = deck.small;
   var x = s ? 364 : 262;
   var y = s ? 448 : 556;
   var w = s ? 90 : 146;
   var step = w + (s ? 5 : 8);
   var size = s ? 12 : 14;
   gameButton(b, "row", "import", 1, x, y, w, tr("Import"), function() { pressed("import"); }, tr("Bring in .ydk files or a ydke:// link."), size);
   gameButton(b, "row", "export", 2, x + step, y, w, tr("Export"), function() { pressed("export"); }, tr("Save this deck as a .ydk file."), size);
   gameButton(b, "row", "problems", 3, x + 2 * step, y, s ? 120 : 164, tr("Problems"), function() { pressed("problems"); }, tr("What keeps this deck from dueling, and what to do about it."), size);
}
function pressed(what)
{
   if(sheet != undefined)
   {
      return undefined;
   }
   // A preview asked for before the dialog was closed is still on its way.
   if(waiting != "")
   {
      next = function() { pressed(what); };
      return undefined;
   }
   GD.call("YO3Desk", ["state", ""]);
   if(deck.busy)
   {
      return undefined;
   }
   ROWS = deck.small ? 8 : 9;
   GD.call("playSE", ["SE_DECIDE"]);
   if(what == "problems")
   {
      if(problems == undefined)
      {
         opening = true;
         check();
      }
      else
      {
         listing();
      }
      return undefined;
   }
   saving = what == "export";
   if(what == "import")
   {
      ask("files", "");
   }
   else
   {
      ask("files", "");
   }
}
screen.state = function(name, changed, busy, small, sum)
{
   deck = {name: name, changed: changed, busy: busy, small: small, sum: sum};
};

// ---- Problems: what is wrong with the open deck, asked anew whenever its cards have changed.
function watch()
{
   GD.call("YO3Desk", ["state", ""]);
   if(deck.sum != checked && deck.sum == lastSum)
   {
      check();
   }
   lastSum = deck.sum;
}
function check()
{
   GD.call("YO3Desk", ["state", ""]);
   checked = deck.sum;
   later("check", "");
}
// The launcher's lines (desk.rs): a card each, its parts apart by tabs, "x" first for one the import left out.
function problemLines(text)
{
   var out = [];
   var lines = text.length > 0 ? text.split("\n") : [];
   for(var i = 0; i < lines.length; i++)
   {
      var p = lines[i].split("\t");
      out.push({out: p[0] == "x", name: p[1], copies: Number(p[2]), row: p[3], take: p[4], brief: p[5], text: p[6]});
   }
   return out;
}
// How many keep the deck from dueling: a card left out of the import doesn't, it only isn't there.
function real()
{
   var n = 0;
   for(var i = 0; i < problems.length; i++)
   {
      n += problems[i].out ? 0 : 1;
   }
   return n;
}
function counted()
{
   var n = real();
   var label = n > 0 ? tr("Problems ({0})", n) : problems.length > 0 ? tr("Left out ({0})", problems.length) : tr("No problems");
   kit.bar.problems.setLabel(problems == undefined ? tr("Problems") : label);
   kit.bar.problems.setUsable(problems == undefined || problems.length > 0);
}
function listing()
{
   var n = problems.length;
   var at = sheet.problems ? picked : -1;
   var name = deck.name == "" ? tr("New deck") : deck.name;
   open(real() == 0 ? tr("{0}: ready to duel", name) : real() == 1 ? tr("{0}: 1 problem", name) : tr("{0}: {1} problems", name, real()), 560, 8 + ROWS * ROW_H + 52, [
      {label: tr("Take out"), w: 130, act: takeOut, help: tr("Take out the copies of this card that can't stay.")},
      {label: tr("Take all out"), act: takeAll, help: tr("Take out every card that can't stay.")},
      {label: tr("Close"), act: closed}], closed);
   beside();
   sheet.problems = true;
   sheet.walk = function(by) { walked(by, problems.length, choose); };
   sheet.createEmptyMovieClip("list", 64);
   dialogText(sheet, "about", 66, sheet.x0 + 10, sheet.y1 - 48, 540, 46, 14, "#000000", "");
   var all = false;
   for(var i = 0; i < n; i++)
   {
      all = all || problems[i].take != "";
   }
   sheet.button1.setUsable(all);
   first = Math.max(0, Math.min(first, n - ROWS));
   choose(Math.min(at, n - 1));
}
function choose(n)
{
   picked = n;
   scrolled(problems.length, 8, problemRows);
   problemRows();
   var it = problems[n];
   sheet.button0.setUsable(it != undefined && it.take != "");
   var says = it != undefined ? it.text : problems.length == 0 ? tr("Nothing is wrong with this deck.") : tr("Checked with the banlist {0}. Choose a card to see it and what to do.", banlist);
   sheet.about.htmlText = "<p><font face=\"$DefaultFont\" size=\"14\" color=\"#000000\">" + shown(says) + "</font></p>";
   if(it != undefined && it.row != "")
   {
      GD.call("YO3Desk", ["show", it.row]);
   }
}
function problemRows()
{
   var list = emptyList(8, problems.length, tr("Ready to duel"));
   for(var i = 0; i < ROWS && first + i < problems.length; i++)
   {
      var it = problems[first + i];
      var r = listRow(list, i, first + i, choose);
      line(dialogText(r, "name", 2, 10, 1, 296, 22, 15, "#000000", ""), it.name + (it.copies > 1 ? " \u00D7" + it.copies : ""), 15, "#000000");
      line(dialogText(r, "brief", 3, 310, 2, list.w - 316, 22, 14, "#A01010", ""), it.brief, 14, "#A01010");
   }
}
function takeOut()
{
   var it = problems[picked];
   if(it != undefined && it.take != "")
   {
      GD.call("playSE", ["SE_DECIDE"]);
      GD.call("YO3Desk", ["take", it.take]);
      check();
   }
}
function takeAll()
{
   var out = [];
   for(var i = 0; i < problems.length; i++)
   {
      if(problems[i].take != "")
      {
         out.push(problems[i].take);
      }
   }
   var cards = out.join(",");
   var n = cards.split(",").length;
   GD.call("playSE", ["SE_DECIDE"]);
   note(tr("Problems"), n == 1 ? tr("Take 1 card out of the deck?\nThe saved deck stays as it is until you save.") : tr("Take {0} cards out of the deck?\nThe saved deck stays as it is until you save.", n), [
      {label: tr("Take out"), act: function() { GD.call("playSE", ["SE_DECIDE"]); GD.call("YO3Desk", ["take", cards]); shut(); opening = true; check(); }},
      {label: tr("Cancel"), act: function() { GD.call("playSE", ["SE_CANCEL"]); listing(); }}], "yellow");
}

// ---- A list in a dialog: nine rows at `y` under the body's top, the game's scroll bar beside them when there are more.
function emptyList(y, count, nothing)
{
   var list = sheet.createEmptyMovieClip("list", 64);
   list._x = sheet.x0 + 10;
   list._y = sheet.y0 + y;
   list.w = count > ROWS ? 522 : 540;
   list.lineStyle(1, 0x999999, 100);
   rect(list, 0, 0, list.w, ROWS * ROW_H, 0xFFFFFF, 60);
   list.lineStyle();
   if(count == 0)
   {
      dialogText(list, "none", 50, 10, ROWS * ROW_H / 2 - 24, list.w - 20, 50, 15, "#444444", nothing, "center");
   }
   return list;
}
function listRow(list, i, n, chosen)
{
   var r = list.createEmptyMovieClip("row" + i, i + 1);
   r._y = i * ROW_H;
   var lit = r.createEmptyMovieClip("lit", 1);
   var paint = function(over)
   {
      lit.clear();
      rect(lit, 1, 0, list.w - 1, ROW_H, n == picked || over ? 0x2A66C8 : 0x000000, n == picked ? 55 : over ? 25 : i % 2 ? 10 : 0);
   };
   paint(false);
   r.onRollOver = function() { paint(true); };
   r.onRollOut = r.onReleaseOutside = function() { paint(false); };
   r.onRelease = function() { GD.call("playSE", ["SE_CURSOR"]); chosen(n); };
   return r;
}
// The row chosen is brought in sight, with the scroll bar where it then is.
function scrolled(count, y, draw)
{
   if(picked >= 0 && (picked < first || picked >= first + ROWS))
   {
      first = Math.max(0, Math.min(picked < first ? picked : picked - ROWS + 1, count - ROWS));
   }
   sheet.scroll.removeMovieClip();
   if(count > ROWS)
   {
      gameScroll(sheet, "scroll", 65, sheet.x1 - 26, sheet.y0 + y, ROWS * ROW_H, count, ROWS, first, function(n) { first = n; draw(); });
   }
}
function walked(by, count, chosen)
{
   if(count > 0)
   {
      GD.call("playSE", ["SE_CURSOR"]);
      chosen(Math.max(0, Math.min(count - 1, picked < 0 ? 0 : picked + by)));
   }
}
// A dialog wider than the deck's side: the card's panel, to x 247, and the Trunk's buttons, to y 105, draw over it.
function beside()
{
   sheet._x = 30;
   sheet._y = deck.small ? 30 : 46;
}

// Any text as it is: one that starts with a $ would be looked up as one of the game's own.
function shown(text)
{
   return (text.charAt(0) == "$" ? " " : "") + escapeHtml(text).split("\n").join("<br>");
}

// ---- Dialogs.
function open(title, w, h, list, close, colour)
{
   sheet.removeMovieClip();
   sheet = openDialog(kit, "sheet", 2, title, w, h, list, close, undefined, colour);
   GD.call("YO3Desk", ["lock", "1"]);
}
function shut()
{
   sheet.removeMovieClip();
   sheet = undefined;
   next = undefined;
   GD.call("setHelpText", [""]);
   GD.call("YO3Desk", ["lock", "0"]);
}
function closed()
{
   GD.call("playSE", ["SE_CANCEL"]);
   shut();
}
function ask(what, value)
{
   waiting = what;
   ticks = 0;
   // Nothing to press while the launcher works; an answer always comes, if only that there is none.
   open(what == "export" ? tr("Export") : tr("Import"), 360, 70, [], function() {});
   dialogText(sheet, "wait", 60, sheet.x0 + 10, sheet.y0 + 22, 340, 26, 16, "#000000", tr("One moment..."), "center");
   GD.call("YO3Desk", [what, value]);
}
// A message: its first paragraph, and the rest behind Details.
function note(title, text, list, colour)
{
   var at = text.indexOf("\n\n");
   var short = at < 0 ? text : text.substr(0, at);
   if(at >= 0)
   {
      list.push({label: tr("Details"), act: function() { details(title, text.substr(at + 2), list, short, colour); }});
   }
   open(title, 460, 110, list, closed, colour);
   var t = dialogText(sheet, "words", 60, sheet.x0 + 14, sheet.y0 + 10, 432, 96, 16, "#000000", shown(short), "center");
   t._y = sheet.y0 + Math.max(4, Math.round((110 - t.textHeight) / 2) - 4);
   // Only where there is nothing to choose.
   if(list[0].label == tr("OK"))
   {
      sheet.enter = list[0].act;
   }
}
function details(title, text, list, short, colour)
{
   GD.call("playSE", ["SE_DECIDE"]);
   open(title, 560, 300, [list[0]], list[0].act, colour);
   sheet._x = 30;
   sheet.enter = list[0].act;
   var t = dialogText(sheet, "words", 60, sheet.x0 + 14, sheet.y0 + 10, 510, 280, 15, "#000000", shown(text));
   if(t.maxscroll > 1)
   {
      var lines = t.bottomScroll - t.scroll + 1;
      gameScroll(sheet, "scroll", 61, sheet.x1 - 18, sheet.y0 + 2, 296, t.maxscroll + lines - 1, lines, 0, function(n) { t.scroll = n + 1; });
   }
}

// ---- Fields to type in.
function typing(name, depth, x, y, w, max, text, changed)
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
   t.setNewTextFormat(f);
   t.text = text;
   t.setTextFormat(f);
   // A field typed into drops its format: it is given back at once.
   t.onChanged = function()
   {
      t.setTextFormat(f);
      t.setNewTextFormat(f);
      changed();
   };
   Selection.setFocus(t);
   return t;
}

// ---- Import and Export: the folders of this PC and their deck files, as in a file window of Windows'.
function choosing()
{
   var list = [{label: saving ? tr("Save") : tr("Import"), w: saving ? 110 : 150, act: function() { take(); }}, {label: tr("Cancel"), act: closed}];
   open(saving ? tr("Export a deck") : tr("Import a deck"), 560, LIST_Y + ROWS * ROW_H + 68, list, closed);
   beside();
   sheet.enter = function() { take(); };
   sheet.walk = function(by) { walked(by, found.length, pick); };
   typedLink = "";
   var x = sheet.x0 + 10;
   var y = sheet.y0 + 8;
   gameButton(sheet, "row", "up", 54, x, y, 58, tr("Up"), function() { if(above != "") { go(above); } }, tr("The folder this one is in."));
   typing("path", 60, x + 66, y, 474, 2000, "", addressed);
   sheet.path.onSetFocus = function() { whole = sheet.path; };
   fitLine(dialogText(sheet, "find", 58, x + 260, y + 33, 64, 24, 14, "#000000", tr("Search"), "right"), 14);
   typing("search", 62, x + 324, y + 32, 216, 60, "", function() { first = 0; filter(); });
   sheet.createEmptyMovieClip("list", 64);
   if(saving)
   {
      fitLine(dialogText(sheet, "call", 66, x, sheet.y1 - 55, 50, 24, 15, "#000000", tr("Name")), 15);
      typing("name", 90, x + 50, sheet.y1 - 56, 490, 32, deck.name == "" ? tr("New deck") : deck.name, function()
      {
         // A name typed over a chosen row is another file's.
         if(picked >= 0) { pick(-1); } else { rows(); }
      });
   }
   else
   {
      dialogText(sheet, "about", 66, x, sheet.y1 - 65, 385, 22, 14, "#000000", "");
      dialogText(sheet, "names", 67, x, sheet.y1 - 45, 385, 22, 13, "#444444", "");
   }
   dialogText(sheet, "why", 68, x, sheet.y1 - 25, 540, 22, 13, "#A01010", "");
}
// A tick box with its words: `act` turns it, unless it is `fixed`.
function tickBox(name, depth, x, y, label, on, fixed, act)
{
   var c = sheet.createEmptyMovieClip(name, depth);
   c._x = x;
   c._y = y;
   tickMark(c, 0, 3, on);
   dialogText(c, "words", 2, 20, 0, 124, 22, 14, "#000000", label);
   fitLine(c.words, 14);
   c.words.selectable = false;
   pressable(c, 3, 0, 20);
   c._alpha = fixed ? 45 : 100;
   if(!fixed)
   {
      c.onRelease = function() { GD.call("playSE", ["SE_CURSOR"]); act(); };
   }
   return c;
}
// This player finds the mouse over text only, not over what is drawn: a blank text takes the presses there.
function pressable(c, depth, x, w)
{
   dialogText(c, "press", depth, x, 0, w, ROW_H, 15, "#000000", "&nbsp;");
   c.press.selectable = false;
}
function tickMark(c, x, y, on)
{
   c.lineStyle(1, 0x555555, 100);
   rect(c, x, y, 14, 14, 0xFFFFFF, 100);
   if(on)
   {
      c.lineStyle(3, 0x1A4A9C, 100);
      c.moveTo(x + 3, y + 7);
      c.lineTo(x + 6, y + 11);
      c.lineTo(x + 11, y + 3);
   }
   c.lineStyle();
}
// Under the list: all of them, and whether they are saved at once. Several always are: only one deck can be open.
function boxes()
{
   if(saving || sheet.path == undefined)
   {
      return undefined;
   }
   var several = tickCount > 1;
   tickBox("atOnce", 92, sheet.x0 + 408, sheet.y1 - 43, tr("Save to my decks"), always || several, several, function()
   {
      always = !always;
      GD.call("YO3Desk", ["saves", always ? "1" : "0"]);
      boxes();
   });
   sheet.every.removeMovieClip();
   if(tickable() > 1)
   {
      var every = true;
      for(var i = 0; i < found.length; i++)
      {
         every = every && (found[i].dir || ticked[found[i].name] == true);
      }
      tickBox("every", 91, sheet.x0 + 408, sheet.y1 - 65, tr("Select all"), every, false, function() { tickAll(!every); });
   }
}
// How many of the decks listed can be ticked.
function tickable()
{
   var n = 0;
   for(var i = 0; !saving && sheet.path != undefined && i < found.length; i++)
   {
      n += found[i].dir ? 0 : 1;
   }
   return n;
}
function tickSet(name, on)
{
   if(on && ticked[name] != true)
   {
      ticked[name] = true;
      tickCount++;
   }
   else if(!on && ticked[name] == true)
   {
      delete ticked[name];
      tickCount--;
   }
}
function tickAll(on)
{
   for(var i = 0; i < found.length; i++)
   {
      if(!found[i].dir)
      {
         tickSet(found[i].name, on);
      }
   }
   selected();
}
// A row ticked or not. Ctrl also takes in the row chosen before it, Shift all between, as in any file window.
function tickRow(n, ctrl, shift)
{
   var was = picked >= 0 && !found[picked].dir ? picked : -1;
   if(tickCount == 0 && (ctrl || shift) && was >= 0 && was != n)
   {
      tickSet(found[was].name, true);
   }
   if(shift && was >= 0)
   {
      for(var i = Math.min(was, n); i <= Math.max(was, n); i++)
      {
         if(!found[i].dir)
         {
            tickSet(found[i].name, true);
         }
      }
   }
   else
   {
      tickSet(found[n].name, ticked[found[n].name] != true);
   }
   picked = n;
   selected();
}
function chosenFiles()
{
   var out = [];
   for(var i = 0; i < all.length; i++)
   {
      if(!all[i].dir && ticked[all[i].name] == true)
      {
         out.push(all[i].name);
      }
   }
   return out;
}
// What the window says of the ticks: of one the deck, as if it was pressed; of several their names.
function selected()
{
   var list = chosenFiles();
   if(list.length == 1)
   {
      for(var i = 0; i < found.length; i++)
      {
         if(!found[i].dir && found[i].name == list[0])
         {
            pick(i);
            return undefined;
         }
      }
   }
   if(list.length == 0)
   {
      pick(-1);
      return undefined;
   }
   if(sheet.path.text != here)
   {
      typedLink = "";
      sheet.path.text = here;
   }
   seen = "";
   rows();
   tell(list.length == 1 ? tr("1 deck selected") : tr("{0} decks selected", list.length), list.join(", "), "");
}
// Asks without a dialog of its own, once what was asked before is answered.
function later(what, value)
{
   if(waiting != "" || answering)
   {
      next = function() { later(what, value); };
      return undefined;
   }
   waiting = what;
   ticks = 0;
   if(what == "preview")
   {
      sheet.asked = value;
   }
   GD.call("YO3Desk", [what, value]);
}
function go(path)
{
   GD.call("playSE", ["SE_DECIDE"]);
   later("files", path);
}
function within(name)
{
   var last = here.charAt(here.length - 1);
   if(here == tr("This PC"))
   {
      return name;
   }
   return here + (last == "/" || last == "\\" ? "" : here.indexOf("\\") >= 0 ? "\\" : "/") + name;
}
// The launcher's list (browse.rs): a line each, its parts apart by tabs.
function arrived(text)
{
   var lines = text.split("\n");
   var chosen = "";
   above = "";
   places = [];
   all = [];
   ticked = {};
   tickCount = 0;
   more = 0;
   for(var i = 0; i < lines.length; i++)
   {
      var p = lines[i].split("\t");
      if(p[0] == "w") { here = p[1]; }
      else if(p[0] == "u") { above = p[1]; }
      else if(p[0] == "s") { chosen = p[1]; }
      else if(p[0] == "k") { always = true; }
      else if(p[0] == "p") { places.push({label: p[1], path: p[2]}); }
      else if(p[0] == "m") { more = Number(p[1]); }
      else { all.push({name: p[1], dir: p[0] == "d"}); }
   }
   if(sheet.path == undefined)
   {
      choosing();
   }
   sheet.path.text = here;
   sheet.path.onChanged();
   sheet.search.text = "";
   sheet.up.setUsable(above != "");
   for(var k = 0; k < 4; k++)
   {
      sheet["place" + k].removeMovieClip();
      if(k < places.length)
      {
         place(k, places[k]);
      }
   }
   first = 0;
   filter();
   for(var f = 0; chosen != "" && f < found.length; f++)
   {
      if(!found[f].dir && found[f].name == chosen)
      {
         pick(f);
      }
   }
   if(saving)
   {
      Selection.setFocus(sheet.name);
      whole = sheet.name;
   }
   else
   {
      Selection.setFocus(sheet.search);
   }
}
function place(k, to)
{
   gameButton(sheet, "row", "place" + k, 70 + k, sheet.x0 + 10 + k * 86, sheet.y0 + 40, 82, to.label, function() { go(to.path); }, to.path, 12);
}
function filter()
{
   var words = sheet.search.text.toLowerCase();
   found = [];
   for(var i = 0; i < all.length; i++)
   {
      if(all[i].name.toLowerCase().indexOf(words) >= 0)
      {
         found.push(all[i]);
      }
   }
   if(tickCount > 0)
   {
      picked = -1;
      scrolled(found.length, LIST_Y, rows);
      selected();
   }
   else
   {
      pick(-1);
   }
}
// The path box was typed or pasted in: a link is looked at as it is there, a path waits for Enter.
function addressed()
{
   var was = typedLink;
   typedLink = saving ? "" : linkIn(sheet.path.text);
   if(typedLink != "")
   {
      if(typedLink != was)
      {
         picked = -1;
         rows();
         look(typedLink);
      }
      return undefined;
   }
   if(was != "")
   {
      pick(-1);
   }
   rows();
}
// What a deck holds, under the list.
function look(at)
{
   seen = at;
   tell("...", "", "");
   if(waiting == "")
   {
      later("preview", seen);
   }
}
// Row `n` of those found is chosen (none: -1): in sight, and a deck with what it holds under the list.
function pick(n)
{
   picked = n;
   scrolled(found.length, LIST_Y, rows);
   rows();
   var it = found[n];
   if(it != undefined || n >= 0)
   {
      if(typedLink != "" || sheet.path.text != here)
      {
         typedLink = "";
         sheet.path.text = here;
         rows();
      }
   }
   if(saving)
   {
      if(it != undefined && !it.dir)
      {
         sheet.name.text = it.name;
         sheet.name.setTextFormat(sheet.name.getNewTextFormat());
         rows();
      }
      tell("", "", "");
      return undefined;
   }
   if(it != undefined && !it.dir)
   {
      look(within(it.name + ".ydk"));
      return undefined;
   }
   if(typedLink != "")
   {
      return undefined;
   }
   seen = "";
   tell(more > 0 ? tr("{0} more aren't shown: this folder has too many.", more) : tr("You can also paste a folder or a ydke:// link above."), "", "");
}
// Import, Enter or a second press: a folder opens, a deck is imported.
function take()
{
   var it = found[picked];
   if(typedLink == "" && sheet.path.text != here)
   {
      go(sheet.path.text);
      return undefined;
   }
   if(!saving && tickCount > 1)
   {
      several();
      return undefined;
   }
   if(saving && !(it.dir))
   {
      if(sheet.name.text.length > 0)
      {
         save("ask");
      }
      return undefined;
   }
   if(typedLink == "" && it == undefined)
   {
      return undefined;
   }
   if(typedLink == "" && it.dir)
   {
      go(within(it.name));
      return undefined;
   }
   var file = typedLink != "" ? typedLink : within(it.name + ".ydk");
   if(!sheet.button0.usable)
   {
      return undefined;
   }
   var go = function() { ready(function() { ask(always ? "keep" : "import", file); }); };
   GD.call("YO3Desk", ["state", ""]);
   if(deck.changed)
   {
      careful(go);
   }
   else
   {
      go();
   }
}
// Runs `act` once nothing is asked any more.
function ready(act)
{
   if(waiting != "")
   {
      next = act;
   }
   else
   {
      act();
   }
}
function careful(go)
{
   note(tr("Unsaved changes"), tr("This opens another deck. What you haven't saved here would be lost."), [
      {label: tr("Open anyway"), w: 130, act: go}, {label: tr("Cancel"), act: closed}], "yellow");
}

// ---- Several decks: one after the other, each saved, the open deck left as it is. What came of them is one list at the end.
function several()
{
   queue = [];
   var names = chosenFiles();
   for(var i = 0; i < names.length; i++)
   {
      queue.push({name: names[i], file: within(names[i] + ".ydk")});
   }
   results = [];
   var total = queue.length;
   open(tr("Import"), 360, 70, [{label: tr("Stop"), act: function() { queue = []; sheet.button0.setUsable(false); }}], function() {});
   dialogText(sheet, "count", 60, sheet.x0 + 10, sheet.y0 + 22, 340, 26, 16, "#000000", "", "center");
   sheet.total = total;
   ready(another);
}
function another()
{
   if(queue.length == 0)
   {
      GD.call("playSE", ["SE_DECIDE"]);
      picked = -1;
      first = 0;
      outcome();
      return undefined;
   }
   sheet.count.htmlText = "<p align=\"center\"><font face=\"$DefaultFont\" size=\"16\" color=\"#000000\">" + tr("Importing {0} of {1}...", results.length + 1, sheet.total) + "</font></p>";
   waiting = "keep";
   ticks = 0;
   asking = queue[0];
   GD.call("YO3Desk", ["keep", asking.file]);
}
function cameOf(kind, extra, text)
{
   queue.shift(); // none left when it was stopped meanwhile
   var was = asking;
   if(kind == "ok")
   {
      var end = text.indexOf("\n");
      var verdict = text.substr(0, end).split("\t"); // whether it could duel, a sentence, and that in short
      var left = problemLines(text.substr(end + 1));
      leftOut[extra] = left;
      var names = [];
      var n = 0;
      for(var i = 0; i < left.length; i++)
      {
         n += left[i].copies;
         names.push(left[i].name + (left[i].copies > 1 ? " \u00D7" + left[i].copies : ""));
      }
      var fine = verdict[0] == "1";
      results.push({name: extra, saved: true, good: fine && n == 0, brief: (n > 0 ? tr("{0} left out", n) + "  \u00B7  " : "") + verdict[2],
         text: n > 0 ? tr("{0}. This game doesn't have: {1}", verdict[1], names.join(", ")) : verdict[1]});
   }
   else
   {
      results.push({name: was.name, saved: false, good: false,
         brief: extra == "later" ? tr("Here from the next start on") : tr("Not imported"), text: text});
      // No room left, or the server is gone: the rest would say the same, each after its wait.
      if(extra == "stop")
      {
         results[results.length - 1].after = true;
         stopped = text;
      }
      while(extra == "stop" && queue.length > 0)
      {
         results.push({name: queue.shift().name, saved: false, good: false, after: true, brief: tr("Not imported"), text: text});
      }
   }
   next = another;
}
function outcome()
{
   var saved = 0;
   // First what didn't come, then what needs something.
   var lost = [];
   var needy = [];
   var fine = [];
   // And what came after the last place was taken, or the server went: for the one reason, told below the list.
   var after = [];
   for(var i = 0; i < results.length; i++)
   {
      saved += results[i].saved ? 1 : 0;
      (results[i].after ? after : !results[i].saved ? lost : results[i].good ? fine : needy).push(results[i]);
   }
   results = lost.concat(needy, fine, after);
   open(saved < results.length ? tr("{0} of {1} decks saved", saved, results.length) : saved == 1 ? tr("1 deck saved") : tr("{0} decks saved", saved), 560, 8 + ROWS * ROW_H + 52, [
      {label: tr("Open"), act: openChosen, help: tr("Open this deck here. Problems then lists what it needs.")},
      {label: tr("Close"), act: function() { results = undefined; closed(); }}], function() { results = undefined; closed(); });
   beside();
   sheet.walk = function(by) { walked(by, results.length, outcomeOf); };
   sheet.enter = openChosen;
   dialogText(sheet, "about", 66, sheet.x0 + 10, sheet.y1 - 48, 540, 46, 14, "#000000", "");
   left = after.length == 0 ? "" : tr("{0} didn't come, at the end of the list: {1}", after.length, stopped);
   outcomeOf(-1);
}
function openChosen()
{
   var it = results[picked];
   if(it == undefined || !it.saved)
   {
      return undefined;
   }
   var go = function()
   {
      GD.call("playSE", ["SE_DECIDE"]);
      GD.call("YO3Desk", ["open", it.name]);
      looked();
   };
   results = undefined;
   GD.call("YO3Desk", ["state", ""]);
   if(deck.changed)
   {
      careful(go);
   }
   else
   {
      go();
   }
}
// A deck was just opened: its problems are listed if it has any.
function looked()
{
   shut();
   opening = true;
   next = check;
}
function outcomeOf(n)
{
   picked = n;
   scrolled(results.length, 8, outcomeRows);
   outcomeRows();
   var it = results[n];
   sheet.button0.setUsable(it.saved == true);
   sheet.about.htmlText = "<p><font face=\"$DefaultFont\" size=\"14\" color=\"#000000\">" + shown(it != undefined ? it.text : left != "" ? left : tr("The saved ones are in Load Deck. Choose one to see what it needs, or open it.")) + "</font></p>";
}
function outcomeRows()
{
   var list = emptyList(8, results.length, tr("Stopped before the first deck."));
   for(var i = 0; i < ROWS && first + i < results.length; i++)
   {
      var it = results[first + i];
      var r = listRow(list, i, first + i, outcomeOf);
      var colour = it.good ? "#1A7A2A" : "#A01010";
      line(dialogText(r, "name", 2, 10, 1, 246, 22, 15, "#000000", ""), it.name, 15, "#000000");
      line(dialogText(r, "brief", 3, 260, 2, list.w - 266, 22, 14, colour, ""), it.brief, 14, colour);
   }
}
var target = "";  // the folder and the name of the file being saved
function save(over)
{
   if(over == "ask")
   {
      target = here + "\t" + sheet.name.text + "\t";
   }
   ask("export", target + over);
}
// The three lines under the list.
function tell(about, names, why, good)
{
   if(!saving)
   {
      line(sheet.about, about, 14, "#000000");
      line(sheet.names, names, 13, "#444444");
   }
   line(sheet.why, why, 13, good ? "#1A7A2A" : "#A01010");
}
// One line of text in its field: what doesn't fit is made up to two sizes smaller, then cut, with dots.
function line(t, text, size, colour)
{
   var put = function(s)
   {
      t.htmlText = "<p align=\"left\"><font face=\"$DefaultFont\" size=\"" + size + "\" color=\"" + colour + "\">" + shown(s) + "</font></p>";
   };
   t.wordWrap = false;
   var least = size - 2;
   put(text);
   while(t.textWidth > t._width - 6 && size > least)
   {
      size--;
      put(text);
   }
   if(t.textWidth <= t._width - 6)
   {
      return undefined;
   }
   var low = 0;
   var high = text.length;
   while(low < high)
   {
      var mid = Math.ceil((low + high) / 2);
      put(text.substr(0, mid) + "...");
      if(t.textWidth <= t._width - 6) { low = mid; } else { high = mid - 1; }
   }
   put(text.substr(0, low) + "...");
}
function rows()
{
   var list = emptyList(LIST_Y, found.length, all.length > 0 ? tr("Nothing here has that name.") : tr("No folders or .ydk files here."));
   var left = saving ? 0 : 22;
   for(var i = 0; i < ROWS && first + i < found.length; i++)
   {
      var it = found[first + i];
      var r = listRow(list, i, first + i, pressedRow);
      var mark = r.createEmptyMovieClip("icon", 3);
      mark._x = left;
      icon(mark, it.dir);
      line(dialogText(r, "name", 2, 30 + left, 1, list.w - 38 - left, 22, 15, "#000000", ""), it.name, 15, "#000000");
      if(!saving && !it.dir)
      {
         tickMark(r.createEmptyMovieClip("tick", 4), 7, 5, ticked[it.name] == true);
         pressable(r, 5, 0, 30);
      }
   }
   var typed = typedLink == "" && sheet.path.text != here;
   if(typedLink != "" && tickCount > 0)
   {
      // A link typed is the one deck meant.
      ticked = {};
      tickCount = 0;
      rows();
      return undefined;
   }
   var folder = typed || typedLink == "" && found[picked].dir;
   var several = !saving && tickCount > 1;
   boxes();
   sheet.button0.setLabel(several ? tr("Import {0} decks", tickCount) : folder ? tr("Open") : saving ? tr("Save") : tr("Import"));
   sheet.button0.setUsable(several || folder || (saving ? sheet.name.text.length > 0 : typedLink != "" || found[picked] != undefined));
}
// A folder opens at once; a deck is looked at first, and pressed again it is the one.
function pressedRow(n)
{
   var ctrl = isHeld(17);
   var shift = isHeld(16);
   if(!saving && !found[n].dir && (ctrl || shift || tickCount > 0 || sheet.list["row" + (n - first)]._xmouse < 26))
   {
      tickRow(n, ctrl, shift);
      return undefined;
   }
   if(found[n].dir || n == picked)
   {
      // The row is what is meant, whatever stands in the path: a wrong one typed before, or a link.
      typedLink = "";
      sheet.path.text = here;
      picked = n;
      take();
   }
   else
   {
      pick(n);
   }
}
// A folder, or a card for a deck.
function icon(c, dir)
{
   c.lineStyle(1, dir ? 0x8A6A10 : 0x5A3010, 100);
   if(dir)
   {
      rect(c, 9, 5, 7, 4, 0xE8C050, 100);
      rect(c, 9, 7, 16, 11, 0xF4D470, 100);
   }
   else
   {
      rect(c, 11, 4, 11, 16, 0xC8823C, 100);
      c.lineStyle();
      rect(c, 13, 8, 7, 6, 0xF4E0C0, 100);
   }
}

// ---- The launcher's answers.
function exported(text)
{
   note(tr("Export"), text, [{label: tr("OK"), act: closed}]);
}
screen.answer = function(what, kind, extra, text)
{
   answering = true;
   answered(what, kind, extra, text);
   answering = false;
};
function answered(what, kind, extra, text)
{
   if(what == "clip")
   {
      // Ours alone: no question to the launcher, so none is answered by it.
      pasted(text);
      return undefined;
   }
   var asked = waiting;
   waiting = "";
   if(what == "check")
   {
      problems = kind == "ok" ? problemLines(text).concat(leftOut[deck.name] != undefined ? leftOut[deck.name] : []) : undefined;
      banlist = extra;
      counted();
   }
   if(next != undefined)
   {
      return undefined;
   }
   if(what == "keep" && results != undefined)
   {
      cameOf(kind, extra, text);
      return undefined;
   }
   if(what == "check")
   {
      var wanted = opening;
      opening = false;
      if(sheet.problems || wanted && problems.length > 0)
      {
         listing();
      }
      else if(wanted && kind == "no")
      {
         note(tr("Problems"), text, [{label: tr("OK"), act: closed}], "red");
      }
   }
   else if(what == "preview" && asked == "preview")
   {
      // Of a dialog closed since, or of another row by now.
      if(sheet.path == undefined || seen == "")
      {
         return undefined;
      }
      var of = sheet.asked;
      sheet.asked = undefined;
      if(of != seen)
      {
         next = function() { if(seen != "") { later("preview", seen); } };
         return undefined;
      }
      var p = text.split("\n");
      var can = p[2].split("\t");
      tell(kind == "no" ? "" : p[0] == "" && typedLink != "" ? tr("A deck link.") : p[0], kind == "no" ? "" : p[1], kind == "no" ? text : can[1], can[0] == "1");
      sheet.button0.setUsable(kind != "no");
   }
   else if(what == "files" && kind == "no" && sheet.path != undefined)
   {
      // A path that leads nowhere: the folder stays.
      GD.call("playSE", ["SE_CANCEL"]);
      tell("", "", text);
   }
   else if(kind == "no")
   {
      GD.call("playSE", ["SE_CANCEL"]);
      note(what == "export" ? tr("Export") : tr("Import"), text, [{label: tr("OK"), act: closed}], "red");
   }
   else if(what == "files")
   {
      arrived(text);
   }
   else if(what == "export" && kind == "exists")
   {
      note(tr("Export"), tr("The folder already has another deck called \"{0}\".", extra), [
         {label: tr("Keep both"), act: function() { save("new"); }},
         {label: tr("Replace"), act: function() { save("yes"); }},
         {label: tr("Cancel"), act: closed}], "yellow");
   }
   else if(what == "export")
   {
      exported(text);
   }
   else
   {
      // The deck is open: that says it. The list opens if something is wrong with it, or didn't come.
      GD.call("playSE", ["SE_DECIDE"]);
      var end = text.indexOf("\n");
      leftOut[extra] = problemLines(text.substr(end + 1));
      if(what == "keep")
      {
         GD.call("YO3Desk", ["open", extra]);
      }
      looked();
   }
}
