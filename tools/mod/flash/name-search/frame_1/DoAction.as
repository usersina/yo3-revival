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
         k++;
      }
      i++;
   }
}

// The switch: the reset button's size, just left of it. Filter has nothing left to do (the list follows the text, Enter
// searches at once): it goes, and the text box takes its room up to the switch.
function toggle()
{
   var r = dialog.btnRevert;
   var w = Math.round(r._width);
   var h = Math.round(r._height);
   var gap = 4;
   dialog.btnSearch._visible = false;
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
   var b = dialog.createEmptyMovieClip("yo3Fuzzy", dialog.getNextHighestDepth());
   b._x = r._x - w - gap;
   b._y = r._y;
   b.paint = function(over)
   {
      var on = _global.yo3NameFuzzy;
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
      // Two waves: "≈", roughly.
      this.lineStyle(3, on ? 0xFFFFFF : 0x8A8A8A, 100);
      var x0 = w * 0.24;
      var x1 = w * 0.76;
      var q = (x1 - x0) / 4;
      var k = 0;
      while(k < 2)
      {
         var y = h * (0.4 + 0.22 * k);
         this.moveTo(x0, y);
         this.curveTo(x0 + q, y - h * 0.12, x0 + 2 * q, y);
         this.curveTo(x0 + 3 * q, y + h * 0.12, x1, y);
         k++;
      }
   };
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
