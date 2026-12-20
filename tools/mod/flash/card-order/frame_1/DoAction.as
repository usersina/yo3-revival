// Cards put in an order by dragging them (tools/mod/card-places.h): a card list that needs every one of its cards picked
// (the server's order questions: cards put back on the Deck, Card Advance, Big Eye; chain links triggered together)
// asked for one click per card in order, each getting a numbered badge, with nothing showing the order they make. The
// DLL loads this movie into the list's dialog (dlg_cardlist.swf) as _root.dialog.yo3Order. The cards stay the game's
// own (mcCards, one per card while there are five or fewer); a card pressed follows the mouse along the row, the others
// slide aside so it lands between them, and the badges always number the row from the left. The dialog's selIndex is
// kept equal to the row, so its own OK sends the order (first = leftmost: the top of the Deck, chain link 1) and the
// game and server read it as they read clicks.
var dialog = this._parent;
var STEP = 88; // the dialog's own spacing of its cards (getListInfoReturn)
var n = 0;
var slots = []; // each place's x, left to right
var row = []; // the card (index into mcCards) at each place
var held = -1; // the card being dragged
var grab = 0; // where on the card it was taken
var ready = false;

function placeOf(card)
{
   var i = 0;
   while(i < n)
   {
      if(row[i] == card)
      {
         return i;
      }
      i++;
   }
   return -1;
}

// The dialog's picks and badges follow the row: card row[k] is pick k, badge k + 1.
function commit()
{
   dialog.selIndex = row.slice();
   dialog.updateOrder();
   dialog.updateOkButton();
}

function start()
{
   n = dialog.cardNum;
   if(n < 2 || n > dialog.displayMax || dialog.selMax != n || dialog.mcCards[n - 1]._x == undefined)
   {
      return false;
   }
   var i = 0;
   while(i < n)
   {
      slots[i] = dialog.mcCards[i]._x;
      row[i] = i;
      i++;
   }
   // The window stays where it is: a press on it takes a card.
   dialog.draggable = false;
   // A click no longer picks: the row is the order, already complete.
   dialog.onCardClick = function()
   {
   };
   commit();
   button();
   return true;
}

// Confirm, where the scrollbar was (one page, nothing to scroll): the list had no OK, its last click deciding. It sends
// the row as the dialog's own OK would (`decide` with the picks).
function button()
{
   dialog.scrollbar._visible = false;
   dialog.btnLeft._visible = false;
   dialog.btnRight._visible = false;
   // The game's own button (dlg_cardlist.swf exports SubmitButton, a CLIK Button, though the list never places one).
   var ok = dialog.attachMovie("SubmitButton", "yo3Ok", dialog.getNextHighestDepth());
   if(ok != undefined)
   {
      ok.label = dialog.yo3ConfirmWord != undefined ? dialog.yo3ConfirmWord : "Confirm";
      ok._x = dialog.mcCardListGuide._x - ok._width / 2;
      ok._y = dialog.scrollbar._y + (dialog.scrollbar._height - ok._height) / 2;
      ok.addEventListener("click", this, "decide");
      return undefined;
   }
   // Without it, a pill of our own.
   var b = this.createEmptyMovieClip("confirm", 50);
   var w = 150;
   var h = 26;
   b.createTextField("label", 2, 0, 0, w, h);
   var t = b.label;
   t.selectable = false;
   t.embedFonts = dialog.message.embedFonts;
   var format = dialog.message.getTextFormat();
   format.size = 16;
   format.align = "center";
   format.bold = false;
   t.setNewTextFormat(format);
   t.text = dialog.yo3ConfirmWord != undefined ? dialog.yo3ConfirmWord : "Confirm";
   t.textColor = 0xFFFFFF;
   t._y = (h - t.textHeight) / 2 - 2;
   b.paint = function(edge, fill)
   {
      this.clear();
      this.lineStyle(2, edge, 100);
      this.beginFill(fill, 100);
      var r = h / 2;
      this.moveTo(r, 0);
      this.lineTo(w - r, 0);
      this.curveTo(w, 0, w, r);
      this.curveTo(w, h, w - r, h);
      this.lineTo(r, h);
      this.curveTo(0, h, 0, r);
      this.curveTo(0, 0, r, 0);
      this.endFill();
   };
   b.paint(0x8FB8E8, 0x1C3C78);
   b.onRollOver = function()
   {
      this.paint(0xD8ECFF, 0x3060B0);
   };
   b.onRollOut = b.onDragOut = function()
   {
      this.paint(0x8FB8E8, 0x1C3C78);
   };
   b.onRelease = function()
   {
      decide();
   };
   b._x = dialog.mcCardListGuide._x - w / 2;
   b._y = dialog.scrollbar._y + (dialog.scrollbar._height - h) / 2;
}

// Confirm: the row, as the dialog's own OK would send it.
function decide()
{
   if(held < 0)
   {
      gfx.io.GameDelegate.call("playSE", ["SE_SELECT"]);
      gfx.io.GameDelegate.call("decide", row.slice());
      dialog.hideDialog();
   }
}

function take(card)
{
   held = card;
   grab = dialog._xmouse - dialog.mcCards[held]._x;
   dialog.mcCards[held].swapDepths(dialog.getNextHighestDepth());
   gfx.io.GameDelegate.call("playSE", ["SE_SELECT"]);
}

var mouse = new Object();
mouse.onMouseDown = function()
{
   if(!ready || held >= 0 || !dialog._visible)
   {
      return undefined;
   }
   var i = 0;
   while(i < n)
   {
      // In the dialog's own coordinates: its root is not the screen's.
      var b = dialog.mcCards[i].mcCard.getBounds(dialog);
      if(dialog._xmouse >= b.xMin && dialog._xmouse <= b.xMax && dialog._ymouse >= b.yMin && dialog._ymouse <= b.yMax)
      {
         take(i);
         return undefined;
      }
      i++;
   }
};
mouse.onMouseUp = function()
{
   if(held >= 0)
   {
      held = -1;
      commit();
      gfx.io.GameDelegate.call("playSE", ["SE_CARD_CATCH"]);
   }
};
Mouse.addListener(mouse);

this.onUnload = function()
{
   Mouse.removeListener(mouse);
};

this.onEnterFrame = function()
{
   if(!ready)
   {
      ready = start();
      if(!ready)
      {
         return undefined;
      }
   }
   if(!dialog._visible)
   {
      return undefined;
   }
   if(held >= 0)
   {
      var mc = dialog.mcCards[held];
      var x = Math.max(slots[0], Math.min(slots[n - 1], dialog._xmouse - grab));
      mc._x = x;
      var to = Math.round((x - slots[0]) / STEP);
      var from = placeOf(held);
      if(to != from)
      {
         row.splice(from, 1);
         row.splice(to, 0, held);
         commit();
      }
   }
   // Every card not held slides to its place.
   var i = 0;
   while(i < n)
   {
      var card = row[i];
      if(card != held)
      {
         var c = dialog.mcCards[card];
         var d = slots[i] - c._x;
         c._x = Math.abs(d) < 1 ? slots[i] : c._x + d / 3;
      }
      i++;
   }
};
