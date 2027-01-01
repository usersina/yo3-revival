// A tag duel partner's janken (tools/mod/tag-hall.h): the leaders' throws are shown as they happen, and the three hands
// are only to look at. The DLL loads this movie into duel_janken.swf and sets _root.yo3Watching while it is so; the
// game's cards (CardEffect) take the mouse by these handlers of their class, whatever `buttonEnabled` says later.
var game = this._parent;
var NAMES = ["onMouseDown", "onMouseUp", "onRollOver", "onRollOut", "onDragOut"];
function nothing()
{
}
// Frame 30 of the game's movie on: a hand is thrown.
var CHOOSING = 27;
var CHOSEN = 30;
// The turn order is somebody else's to choose.
var WAITING = 102;
this.onEnterFrame = function()
{
   var on = game.yo3Watching == 1;
   var hand = game.myHand;
   var choosing = on && game._currentframe >= CHOOSING && game._currentframe < CHOSEN;
   for(var i = 0; i < 3; i++)
   {
      var card = hand["card" + i];
      if(on)
      {
         for(var k = 0; k < NAMES.length; k++)
         {
            card[NAMES[k]] = nothing;
         }
         if(card.buttonEnabled)
         {
            // The game lights the card under the pointer as it enables it.
            card.buttonEnabled = false;
            card.gotoAndPlay("default");
         }
      }
   }
   // The hands as one: a script that sets a property of a card stops the game's animation of it, and the cards never come.
   var alpha = !choosing ? 100 : 50;
   if(hand && Math.abs(hand._alpha - alpha) > 1)
   {
      hand._alpha = alpha;
   }
   // The turn order's "the other one is thinking" bubble (without a name) is the opponent's: not while our leader chooses.
   if(on && game.yo3Ours == 1 && game._currentframe == WAITING)
   {
      for(var name in game)
      {
         var clip = game[name];
         if(typeof clip == "movieclip" && Math.abs(clip._x - 472) < 1 && Math.abs(clip._y - 180) < 1)
         {
            clip._visible = false;
         }
      }
   }
};
