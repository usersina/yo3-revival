// The duel's card name search (tools/mod/card-search.h): The True Name's list of every card (dlg_cardlistex.swf) searched
// only when Filter was pressed, the name alone and exactly as typed, so a card the player knew took too long to find.
// The DLL loads this movie into the list's dialog as _root.dialog.yo3Name. The list follows the text as it is typed
// (each search starts from the whole list: the game's revert, then its search; Filter, with nothing left to do, is
// hidden and the text box takes its room), and a Fuzzy switch left of the reset
// button (on at first, kept for the next search) asks the DLL's matcher for every word in any order, in the name or the
// effect text, with a typo forgiven; off, the name contains the text as typed, case aside. The query starts with
// character 1 while Fuzzy is on (YO3_NAME_FUZZY). The cards' ATK/DEF line, whose font the movie lacks (boxes), gets the
// message line's font.
var dialog = this._parent;
var FUZZY = String.fromCharCode(1);
var WAIT = 5; // frames without a keystroke before the list follows (the list is the whole card database)
if(_global.yo3NameFuzzy == undefined)
{
   _global.yo3NameFuzzy = true;
}
var typed = dialog.mcSearchText.text;
var still = -1;

function search(text)
{
   gfx.io.GameDelegate.call("revert", []);
   if(text.length > 0)
   {
      gfx.io.GameDelegate.call("search", [(_global.yo3NameFuzzy ? FUZZY : "") + text]);
   }
   gfx.io.GameDelegate.call("getListInfo", [], dialog, "getListInfoReturn");
   dialog.setPage(0);
   dialog.lastSearchText = text;
   typed = text;
   still = -1;
}

// Enter (and Filter, hidden) searches at once; the reset button empties the text.
dialog.onSearchClick = function()
{
   search(dialog.mcSearchText.text);
   gfx.io.GameDelegate.call("playSE", ["SE_CURSOR"]);
};
dialog.onRevertClick = function()
{
   dialog.mcSearchText.text = "";
   search("");
   gfx.io.GameDelegate.call("playSE", ["SE_CURSOR"]);
};

// The placeholder says what the search looks for in each mode (the DLL's words, in the game's language).
function hint()
{
   var input = dialog.mcSearchText;
   var words = _global.yo3NameFuzzy ? dialog.yo3HintFuzzy : dialog.yo3HintExact;
   if(words == undefined)
   {
      return undefined;
   }
   input._guideText = words;
   if(input.textField.text.length == 0)
   {
      input.guideTextField.text = words;
   }
}

// The box is scaled to its new width (TextInputEx has no setSize; with one, the placeholder takes the text field's
// frame): both text fields are scaled back so the letters keep their shape, and the placeholder starts at the left as
// typed text does (TextInput keeps its text field the box's width; the placeholder field keeps its own).
function guide()
{
   var input = dialog.mcSearchText;
   var t = input.textField;
   var g = input.guideTextField;
   if(t == undefined || g == undefined)
   {
      return undefined;
   }
   if(Math.abs(input._xscale - 100) < 0.5)
   {
      if(g._width != t._width || g._x != t._x)
      {
         g._width = t._width;
         g._x = t._x;
      }
      return undefined;
   }
   var back = 10000 / input._xscale;
   if(g.yo3Left != true)
   {
      // The placeholder starts where typed text does (it was centred in a field narrower than the box).
      var format = g.getTextFormat();
      format.align = "left";
      g.setNewTextFormat(format);
      g.setTextFormat(format);
      g._x = t._x;
      g.yo3Left = true;
   }
   var fields = [t, g];
   var k = 0;
   while(k < fields.length)
   {
      if(Math.abs(fields[k]._xscale - back) > 0.5)
      {
         fields[k]._xscale = back;
      }
      k++;
   }
}

function captions()
{
   var format = dialog.message.getTextFormat();
   var i = 0;
   while(i < dialog.displayMax)
   {
      var names = ["txAtk", "txDef", "txSlash"];
      var k = 0;
      while(k < names.length)
      {
         var t = dialog.mcCards[i][names[k]];
         if(t != undefined && t.yo3Font != true)
         {
            var f = t.getTextFormat();
            f.font = format.font;
            t.embedFonts = dialog.message.embedFonts;
            t.setNewTextFormat(f);
            t.setTextFormat(f);
            t.yo3Font = true;
         }
         // Japanese and Korean faces are taller than the movie's own: a field left at its height cut the numbers' feet off.
         if(t != undefined && t.textHeight + 4 > t._height)
         {
            t._height = t.textHeight + 4;
         }
         k++;
      }
      i++;
   }
}

// The switch ("Aa", lit for an exact name, as editors light theirs for the stricter search; unlit, the default, is Fuzzy): the reset button's size, just left of it. Filter has nothing left to do (the list follows the text, Enter
// searches at once): it goes, and the text box takes its room up to the switch.
function toggle()
{
   var r = dialog.btnRevert;
   var w = Math.round(r._width);
   var h = Math.round(r._height);
   var gap = 4;
   dialog.btnSearch._visible = false;
   // The box takes the room; guide() keeps its text unstretched.
   var input = dialog.mcSearchText;
   var wide = r._x - w - 2 * gap - input._x;
   if(input.setSize != undefined)
   {
      input.setSize(wide, input._height);
   }
   else
   {
      input._width = wide;
   }
   hint();
   var b = dialog.createEmptyMovieClip("yo3Fuzzy", dialog.getNextHighestDepth());
   b._x = r._x - w - gap;
   b._y = r._y;
   b.paint = function(over)
   {
      var on = !_global.yo3NameFuzzy;
      this.clear();
      this.lineStyle(2, over ? 0xD8ECFF : (on ? 0x8FB8E8 : 0x707070), 100);
      this.beginFill(on ? (over ? 0x3060B0 : 0x1C3C78) : (over ? 0x505050 : 0x303030), 100);
      var c = 6;
      this.moveTo(c, 0);
      this.lineTo(w - c, 0);
      this.curveTo(w, 0, w, c);
      this.lineTo(w, h - c);
      this.curveTo(w, h, w - c, h);
      this.lineTo(c, h);
      this.curveTo(0, h, 0, h - c);
      this.lineTo(0, c);
      this.curveTo(0, 0, c, 0);
      this.endFill();
      this.label.textColor = on ? 0xFFFFFF : 0x8A8A8A;
   };
   // "Aa", as editors mark their case switch, in the message line's font.
   b.createTextField("label", 2, 0, 0, w, h);
   var t = b.label;
   t.selectable = false;
   t.embedFonts = dialog.message.embedFonts;
   var format = dialog.message.getTextFormat();
   format.size = Math.round(h * 0.5);
   format.align = "center";
   format.bold = true;
   t.setNewTextFormat(format);
   t.text = "Aa";
   t._y = (h - t.textHeight) / 2 - 2;
   b.paint(false);
   b.onRollOver = function()
   {
      this.paint(true);
   };
   b.onRollOut = b.onDragOut = function()
   {
      this.paint(false);
   };
   b.onRelease = function()
   {
      _global.yo3NameFuzzy = !_global.yo3NameFuzzy;
      this.paint(true);
      hint();
      gfx.io.GameDelegate.call("playSE", ["SE_CURSOR"]);
      if(dialog.mcSearchText.text.length > 0)
      {
         search(dialog.mcSearchText.text);
      }
   };
}

toggle();
this.onEnterFrame = function()
{
   captions();
   guide();
   var text = dialog.mcSearchText.text;
   if(text != typed)
   {
      typed = text;
      still = 0;
   }
   else if(still >= 0 && ++still >= WAIT)
   {
      search(text);
   }
};
