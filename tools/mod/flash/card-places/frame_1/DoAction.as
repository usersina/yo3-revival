// Where each card of the duel's card list is (tools/mod/card-places.h). The DLL loads this movie into the list's dialog
// (dlg_cardlist.swf) as _root.dialog.yo3Places and sets _root.dialog.yo3PlaceNames: one name per card of the list, "|"
// between them ("Hand|Hand|Deck"), "" for none. The dialog shows up to five cards at a time (mcCards, from `page` on);
// each gets its name on a dark plate above it, over the strip that says whose the card is, in the message's own font.
var dialog = this._parent;
// The middle of a card and the plate's bottom edge, from the card's own corner (its owner strip starts at -20).
var MIDDLE = 25;
var BOTTOM = -21;
var WIDEST = 84;
// One colour a place, by its first appearance in the list, so a change of place shows at a glance.
var EDGES = [0x58C8F0, 0xF0B040, 0x9A7AE8, 0x70D080, 0xE87890, 0xC0C0C0];
var seen = "";
var names = [];
var kinds = [];

function plate(i)
{
   this.createEmptyMovieClip("plate" + i, 10 + i);
   var p = this["plate" + i];
   p.createTextField("name", 2, 0, 0, 10, 10);
   var t = p.name;
   t.selectable = false;
   t.autoSize = "left";
   t.embedFonts = dialog.message.embedFonts;
   var format = dialog.message.getTextFormat();
   format.size = 14;
   format.align = "left";
   format.bold = false;
   t.setNewTextFormat(format);
   p.format = format;
   return p;
}

function show(i, name, edge)
{
   var p = this["plate" + i];
   if(p == undefined)
   {
      p = plate(i);
   }
   if(p.shown != name)
   {
      p.shown = name;
      p.name._xscale = 100;
      p.name.text = name;
      p.name.setTextFormat(p.format);
      p.name.textColor = 0xFFFFFF;
      if(p.name._width > WIDEST - 6)
      {
         p.name._xscale = (WIDEST - 6) / p.name._width * 100;
      }
      var w = p.name._width + 6;
      var h = p.name._height;
      p.clear();
      p.lineStyle(2, edge, 100);
      p.beginFill(0x101830, 90);
      p.moveTo(-w / 2, -h);
      p.lineTo(w / 2, -h);
      p.lineTo(w / 2, 0);
      p.lineTo(-w / 2, 0);
      p.lineTo(-w / 2, -h);
      p.endFill();
      p.name._x = (6 - w) / 2;
      p.name._y = -h;
   }
   return p;
}

this.onEnterFrame = function()
{
   var i;
   var k;
   var list = dialog.yo3PlaceNames;
   if(list == undefined)
   {
      list = "";
   }
   if(list != seen)
   {
      seen = list;
      names = list.split("|");
      kinds = [];
      for(i = 0; i < names.length; i++)
      {
         for(k = 0; k < kinds.length && kinds[k] != names[i]; k++)
         {
         }
         if(k == kinds.length && names[i] != "")
         {
            kinds.push(names[i]);
         }
      }
   }
   for(i = 0; i < dialog.displayMax; i++)
   {
      var card = dialog.mcCards[i];
      var name = names[dialog.page + i];
      if(!card._visible || name == undefined || name == "")
      {
         this["plate" + i]._visible = false;
         continue;
      }
      for(k = 0; kinds[k] != name; k++)
      {
      }
      var p = show(i, name, EDGES[k % EDGES.length]);
      p._visible = true;
      p._x = card._x + MIDDLE;
      p._y = card._y + BOTTOM;
   }
};
