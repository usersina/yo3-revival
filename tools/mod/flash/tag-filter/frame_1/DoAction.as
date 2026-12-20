// Edit Deck's Tag dialog (deck_sort_tag.swf) with the server's own tags (tools/mod/card-tags.h). The DLL loads this
// movie into _root.yo3TagFilter when the server's tags are in the trunk. Three of the game's own buttons go under Tag
// D (l6 to l8, keys 6 to 8: Destiny, Ace, Trump), their pill a game tile with colour added. Filtering, when the server
// has More cards (_root.yo3More, #146), a fourth (l9, key 9: More, the printed cards the game never had): not a tag a
// player sets, so not while tagging a card.
//  - Filter by Tag: Filter sends 10 characters: the game reads its 6 (Tag A-D, New Card, No Tag), the DLL the last four
//    (the game keeps the whole string as GenreFlag, so they come back selected).
//  - Tagging a card (a right-click on a trunk row: the DLL sets _root.yo3TagCard and the card's tags as GenreFlag, and
//    the game's texts read "Tag" and "OK"; 2 for a Spell or Trap, which gets no Ace button): No Tag and New Card are
//    hidden, and OK sends the 9 characters as Filter
//    does, which the DLL takes as the card's tags, then closes the dialog as Cancel does.
var klis = _root.swin.lis.klis;
var step = klis.l5._y - klis.l4._y;
var tagging = _root.yo3TagCard == 1 || _root.yo3TagCard == 2;
var noAce = _root.yo3TagCard == 2;
// Names in the game's language: the first three of the DLL's _root.yo3TagWords, English without it.
var NAMES = ["Destiny", "Ace", "Trump"];
if (_root.yo3TagWords != undefined && _root.yo3TagWords.split("|").length == 7) NAMES = _root.yo3TagWords.split("|").slice(0, 3);
// More is the pool's name, the same in every language.
NAMES.push("More");
var more = _root.yo3More == 1 && !tagging;
var added = new Array();
var j;
var n;
var b;
// Each new tag's pill: one of the game's tiles (0 Tag A red, 1 Tag B blue) with colour added (purple, cyan, pink; More's
// the "MORE!" mark's navy).
var TILES = [1, 1, 0, 1];
var TINTS = [{ra: 100, ga: 100, ba: 100, aa: 100, rb: 130, gb: 0, bb: 0, ab: 0},
             {ra: 100, ga: 100, ba: 100, aa: 100, rb: 0, gb: 150, bb: 0, ab: 0},
             {ra: 100, ga: 100, ba: 100, aa: 100, rb: 0, gb: 10, bb: 120, ab: 0},
             {ra: 45, ga: 55, ba: 80, aa: 100, rb: 0, gb: 0, bb: 0, ab: 0}];
// Tagging: the game's rows for No Tag (l4) and New Card (l5) aren't tags of a card.
var after = klis.l5;
if(tagging)
{
   klis.l4._visible = false;
   klis.l5._visible = false;
   _root.keys[4] = false;
   _root.keys[5] = false;
   after = klis.l3;
}
var row = 0;
for(j = 0; j < 4; j++)
{
   n = 6 + j;
   if((noAce && j == 1) || (j == 3 && !more))
   {
      _root.keys[n] = false;
      continue;
   }
   if(klis["l" + n] == undefined)
   {
      b = klis.attachMovie("listbtn","l" + n,klis.getNextHighestDepth(),{_x:after._x,_y:after._y + step * (++row)});
      b.toggle = true;
      b.disableFocus = true;
      b.subject = NAMES[j];
      b.tilenum = n;
      b.yo3Tag = j;
      b.addEventListener("click",klis,"onButtonPress");
      _root.keys[n] = _root.GenreFlag.charAt(n) == "1";
      if(_root.keys[n])
      {
         b.selected = true;
         b.gotoAndPlay("selected_up");
      }
   }
   added.push(klis["l" + n]);
}
_root.swin.gobtn.onRelease = function()
{
   var flags = "";
   var i;
   for(i = 0; i < 10; i++)
   {
      flags += !_root.keys[i] ? "0" : "1";
   }
   gfx.io.GameDelegate.call("setHelpText",[""]);
   gfx.io.GameDelegate.call("setDefaultText",[""]);
   gfx.io.GameDelegate.call("playSE",["SE_CURSOR"]);
   gfx.io.GameDelegate.call("TagSearchExecute",[flags],_root);
   if(tagging)
   {
      gfx.io.GameDelegate.call("RReadCansel",[6],this);
   }
};
// Each new button's tile shows a game pill (its TiledImageSet has no tile for 6 to 9) in the tag's colour.
this.onEnterFrame = function()
{
   var k;
   var c;
   for(k = 0; k < added.length; k++)
   {
      b = added[k];
      for(c in b)
      {
         if(typeof b[c] == "movieclip" && b[c].setImage != undefined && b[c].yo3Shown != b[c]._currentframe)
         {
            b[c].setImage(TILES[b.yo3Tag]);
            new Color(b[c]).setTransform(TINTS[b.yo3Tag]);
            b[c].yo3Shown = b[c]._currentframe;
         }
      }
   }
};
Object.registerClass("listbtn",eval("gfx.controls.Button"));
