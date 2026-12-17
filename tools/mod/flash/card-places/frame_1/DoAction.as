// Where each card of the duel's card list is (tools/mod/card-places.h). The DLL loads this movie into the list's dialog
// (dlg_cardlist.swf) as _root.dialog.yo3Places and sets _root.dialog.yo3PlaceNames: one name per card of the list, "|"
// between them ("Hand|Hand|Deck"), "" for none. The dialog shows up to five cards at a time (mcCards, from `page` on);
// each gets its name on a plate above it, in the message's own font, blue for the player's card and red for the
// opponent's: what the game's own strip there says (mcOwner, from the mark's 0x8000), so the plate takes its place.
var dialog = this._parent;
// The middle of a card and the plate's bottom edge, from the card's own corner (its hover frame starts at -4).
var MIDDLE = 25;
var BOTTOM = -7;
var WIDEST = 84;
var MINE = {edge:0x58C8F0, fill:0x10305C};
var THEIRS = {edge:0xF07078, fill:0x5C1420};
var seen = "";
var names = [];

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

function show(i, name, owner)
{
   var p = this["plate" + i];
   if(p == undefined)
   {
      p = plate(i);
   }
   if(p.shown != name || p.owner != owner)
   {
      p.shown = name;
      p.owner = owner;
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
      p.lineStyle(2, owner.edge, 100);
      p.beginFill(owner.fill, 95);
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
   var list = dialog.yo3PlaceNames;
   if(list == undefined)
   {
      list = "";
   }
   if(list != seen)
   {
      seen = list;
      names = list.split("|");
   }
   for(i = 0; i < dialog.displayMax; i++)
   {
      var card = dialog.mcCards[i];
      var name = names[dialog.page + i];
      if(!card._visible || name == undefined || name == "")
      {
         this["plate" + i]._visible = false;
         card.mcOwner._visible = true;
         continue;
      }
      var p = show(i, name, card.attr & 0x8000 ? THEIRS : MINE);
      card.mcOwner._visible = false;
      p._visible = true;
      p._x = card._x + MIDDLE;
      p._y = card._y + BOTTOM;
   }
};
