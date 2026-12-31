// Edit Deck's Import, Export and Rename (#154, tools/mod/deck-desk.h): the DLL loads this movie into the trunk's movie as
// _root.yo3Desk. Three buttons stand in the empty strip under the Side Deck; what they open is put together from the game's
// own windows, buttons and scroll bar (the kit, shared/dialog.as), inside the kit's movie: its pieces attach only there.
// Everything goes through one callback, YO3Desk(what, value). Its answers come as `state(name, changed, busy)` at once and
// `answer(what, kind, extra, text)` when the launcher has one: the movie asks for it ("poll") while it waits.
var screen = this;
var GD = _global.gfx.io.GameDelegate;
var ROWS = 12;
var ROW_H = 24;
var files = [];   // the folder's deck files
var found = [];   // those the search leaves
var folder = "";
var first = 0;
var picked = "";
var waiting = ""; // what the launcher was asked
var ticks = 0;
var deck = {name: "", changed: false, busy: false};
var link = false; // the exported deck has a link to copy
var sheet;        // the dialog while one is open
var kit = _root.createEmptyMovieClip("yo3DeskKit", 16141).createEmptyMovieClip("kit", 1);
kit.loadMovie("yo3_kit.swf");
#include "shared/dialog.as"

screen.onEnterFrame = function()
{
   if(kit.bar == undefined && kit.getBytesTotal() > 100 && kit.getBytesLoaded() >= kit.getBytesTotal())
   {
      buttons();
   }
   if(waiting != "" && ++ticks % 3 == 0)
   {
      GD.call("YO3Desk", ["poll", ""]);
   }
};

// ---- The buttons.
function buttons()
{
   var b = kit.createEmptyMovieClip("bar", 1);
   GD.call("YO3Desk", ["state", ""]);
   // Under the deck; in the 1024x600 frame the chat's tabs lie there, and the Side heading has the room.
   var x = deck.small ? 372 : 330;
   var y = deck.small ? 448 : 556;
   var w = deck.small ? 96 : 110;
   var step = w + (deck.small ? 4 : 10);
   gameButton(b, "row", "import", 1, x, y, w, "Import", function() { pressed("import"); }, "Bring in a deck from EDOPro: a .ydk file or a copied link.");
   gameButton(b, "row", "export", 2, x + step, y, w, "Export", function() { pressed("export"); }, "Save this deck as a .ydk file for EDOPro, or copy its link.");
   gameButton(b, "row", "rename", 3, x + 2 * step, y, w, "Rename", function() { pressed("rename"); }, "Give this deck another name.");
}
function pressed(what)
{
   if(sheet != undefined || waiting != "")
   {
      return undefined;
   }
   GD.call("YO3Desk", ["state", ""]);
   if(deck.busy)
   {
      return undefined;
   }
   GD.call("playSE", ["SE_DECIDE"]);
   if(what == "import")
   {
      if(deck.changed)
      {
         note("Unsaved changes", "Importing opens another deck. The changes you haven't saved here would be lost.", [
            {label: "Go on", act: function() { ask("files", ""); }}, {label: "Cancel", act: closed}], "yellow");
         return undefined;
      }
      ask("files", "");
   }
   else if(deck.name == "" || deck.changed)
   {
      note(what == "export" ? "Export" : "Rename", deck.name == "" ? "Save or load a deck first." : "Save your changes first.", [{label: "OK", act: closed}], "yellow");
   }
   else if(what == "export")
   {
      ask("export", "ask");
   }
   else
   {
      renaming();
   }
}
screen.state = function(name, changed, busy, small)
{
   deck = {name: name, changed: changed, busy: busy, small: small};
};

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
   open(what == "export" ? "Export" : what == "rename" ? "Rename" : "Import", 360, 70, [], function() {});
   dialogText(sheet, "wait", 60, sheet.x0 + 10, sheet.y0 + 22, 340, 26, 16, "#000000", "One moment...", "center");
   GD.call("YO3Desk", [what, value]);
}
// A message: its first paragraph, and the rest behind Details.
function note(title, text, list, colour)
{
   var at = text.indexOf("\n\n");
   var short = at < 0 ? text : text.substr(0, at);
   if(at >= 0)
   {
      list.push({label: "Details", act: function() { details(title, text.substr(at + 2), list, short, colour); }});
   }
   open(title, 460, 110, list, closed, colour);
   var t = dialogText(sheet, "words", 60, sheet.x0 + 14, sheet.y0 + 10, 432, 96, 16, "#000000", shown(short), "center");
   t._y = sheet.y0 + Math.max(4, Math.round((110 - t.textHeight) / 2) - 4);
}
function details(title, text, list, short, colour)
{
   GD.call("playSE", ["SE_DECIDE"]);
   open(title, 560, 300, [list[0]], list[0].act, colour);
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

// ---- Import: the folder's files.
function choosing()
{
   open("Import a deck", 480, ROWS * ROW_H + 70, [
      {label: "Import", act: function() { ask("import", picked); }},
      {label: "Paste link", act: function() { ask("paste", ""); }, help: "Import the ydke:// link you copied."},
      {label: "Cancel", act: closed}], closed);
   var x = sheet.x0 + 10;
   var y = sheet.y0 + 8;
   dialogText(sheet, "find", 58, x, y + 1, 60, 24, 15, "#000000", "Search");
   typing("search", 60, x + 62, y, 398, 60, "", function() { first = 0; filter(); });
   fitLine(dialogText(sheet, "where", 63, x, sheet.y1 - 27, 460, 22, 13, "#444444", shown(folder)), 13);
   first = 0;
   picked = "";
   filter();
}
function filter()
{
   var words = sheet.search.text.toLowerCase();
   found = [];
   picked = "";
   for(var i = 0; i < files.length; i++)
   {
      if(files[i].toLowerCase().indexOf(words) >= 0)
      {
         found.push(files[i]);
      }
   }
   sheet.scroll.removeMovieClip();
   if(found.length > ROWS)
   {
      gameScroll(sheet, "scroll", 65, sheet.x1 - 26, sheet.y0 + 38, ROWS * ROW_H, found.length, ROWS, first, function(n) { first = n; rows(); });
   }
   rows();
}
function rows()
{
   var list = sheet.createEmptyMovieClip("list", 64);
   list._x = sheet.x0 + 10;
   list._y = sheet.y0 + 38;
   var w = found.length > ROWS ? 442 : 460;
   list.lineStyle(1, 0x999999, 100);
   rect(list, 0, 0, w, ROWS * ROW_H, 0xFFFFFF, 60);
   list.lineStyle();
   if(found.length == 0)
   {
      dialogText(list, "none", 50, 10, ROWS * ROW_H / 2 - 24, w - 20, 50, 15, "#444444", files.length > 0 ? "No deck has that name." : "No .ydk files here yet.<br>Save a deck in EDOPro, or paste a link.", "center");
   }
   for(var i = 0; i < ROWS && first + i < found.length; i++)
   {
      row(list, i, found[first + i], w);
   }
   sheet.button0.setUsable(picked != "");
}
function row(list, i, name, w)
{
   var r = list.createEmptyMovieClip("row" + i, i + 1);
   r._y = i * ROW_H;
   var lit = r.createEmptyMovieClip("lit", 1);
   var paint = function(over)
   {
      lit.clear();
      rect(lit, 1, 0, w - 1, ROW_H, name == picked ? 0x2A66C8 : over ? 0x2A66C8 : 0x000000, name == picked ? 55 : over ? 25 : i % 2 ? 10 : 0);
   };
   paint(false);
   fitLine(dialogText(r, "name", 2, 8, 1, w - 16, 22, 15, "#000000", shown(name)), 15);
   r.onRollOver = function() { paint(true); };
   r.onRollOut = r.onReleaseOutside = function() { paint(false); };
   r.onRelease = function()
   {
      // Pressed again: that is the one.
      if(name == picked)
      {
         ask("import", picked);
         return undefined;
      }
      GD.call("playSE", ["SE_CURSOR"]);
      picked = name;
      rows();
   };
}

// ---- Rename.
function renaming()
{
   var go = function()
   {
      if(sheet.name.text.length > 0 && sheet.name.text != deck.name)
      {
         ask("rename", sheet.name.text);
      }
   };
   open("Rename", 420, 70, [{label: "Rename", act: go}, {label: "Cancel", act: closed}], closed);
   var usable = function() { sheet.button0.setUsable(sheet.name.text.length > 0 && sheet.name.text != deck.name); };
   typing("name", 60, sheet.x0 + 20, sheet.y0 + 23, 380, 32, deck.name, usable);
   Selection.setSelection(0, deck.name.length);
   usable();
}

// ---- The launcher's answers.
function exported(text)
{
   var list = [{label: "OK", act: closed}];
   if(link)
   {
      list.push({label: "Copy link", act: function() { GD.call("YO3Desk", ["copy", ""]); }});
   }
   note("Export", text, list);
}
screen.answer = function(what, kind, extra, text)
{
   if(what == "copy")
   {
      GD.call("playSE", [kind == "ok" ? "SE_DECIDE" : "SE_CANCEL"]);
      sheet.button1.setLabel(kind == "ok" ? "Copied" : "Try again");
      return undefined;
   }
   waiting = "";
   if(kind == "no")
   {
      GD.call("playSE", ["SE_CANCEL"]);
      note(what == "export" ? "Export" : what == "rename" ? "Rename" : "Import", text, [{label: "OK", act: closed}], "red");
   }
   else if(what == "files")
   {
      folder = extra;
      files = text.length > 0 ? text.split("\n") : [];
      choosing();
   }
   else if(what == "export" && kind == "exists")
   {
      note("Export", "The folder already has another deck called \"" + extra + "\".", [
         {label: "Keep both", act: function() { ask("export", "new"); }},
         {label: "Replace", act: function() { ask("export", "yes"); }},
         {label: "Cancel", act: closed}], "yellow");
   }
   else if(what == "export")
   {
      link = extra != "";
      exported(text);
   }
   else if(what == "rename")
   {
      GD.call("playSE", ["SE_DECIDE"]);
      shut();
   }
   else
   {
      GD.call("playSE", ["SE_DECIDE"]);
      note("Import", text, [{label: "OK", act: closed}]);
   }
};
