// Edit Deck's Filter by Type (deck_sort_syuzoku.swf) with the Types the game never had (tools/mod/new-types.h). The
// DLL loads this movie into _root.yo3Types and puts their names in _root.yo3Name25 to yo3Name27 and their pictures'
// files in _root.yo3Pic25 to yo3Pic27. Three buttons go after Divine-Beast's (l22 to l24, keys 22 to 24), the list
// scrolls that much further, and Filter sends 25 characters: the game reads its 22, the DLL the last three (the
// game keeps the whole string as GenreFlag, so they come back selected).
var klis = _root.swin.lis.klis;
var step = klis.l21._y - klis.l20._y;
var added = new Array();
var j;
var n;
var b;
for(j = 0; j < 3; j++)
{
   n = 22 + j;
   if(klis["l" + n] == undefined)
   {
      b = klis.attachMovie("listbtn","l" + n,klis.getNextHighestDepth(),{_x:klis.l21._x,_y:klis.l21._y + step * (j + 1)});
      b.toggle = true;
      b.disableFocus = true;
      b.subject = _root["yo3Name" + (25 + j)];
      b.tilenum = n;
      b.addEventListener("click",klis,"onButtonPress");
      b.createEmptyMovieClip("yo3Type",16200);
      b.yo3Type.createEmptyMovieClip("pic",1);
      b.yo3Type.pic.loadMovie(_root["yo3Pic" + (25 + j)]);
      _root.keys[n] = _root.GenreFlag.charAt(n) == "1";
      if(_root.keys[n])
      {
         b.selected = true;
         b.gotoAndPlay("selected_up");
      }
   }
   added.push(klis["l" + n]);
}
_root.swin.lis.lsb.setScrollProperties(24,0,20 + Math.round(3 * step / 15));
_root.swin.gobtn.onRelease = function()
{
   var flags = "";
   var i;
   for(i = 0; i < 25; i++)
   {
      flags += !_root.keys[i] ? "0" : "1";
   }
   gfx.io.GameDelegate.call("setHelpText",[""]);
   gfx.io.GameDelegate.call("setDefaultText",[""]);
   gfx.io.GameDelegate.call("playSE",["SE_CURSOR"]);
   gfx.io.GameDelegate.call("RaceSearchExecute",[flags],_root);
};
// Each new button's picture over its own symbol (the button's TiledImageSet, which has no tile for 22 to 24).
this.onEnterFrame = function()
{
   var k;
   var c;
   var tile;
   for(k = 0; k < added.length; k++)
   {
      b = added[k];
      tile = undefined;
      for(c in b)
      {
         if(typeof b[c] == "movieclip" && b[c].setImage != undefined)
         {
            tile = b[c];
         }
      }
      if(tile != undefined && tile._width > 0)
      {
         tile._visible = false;
         b.yo3Type._x = tile._x;
         b.yo3Type._y = tile._y;
         b.yo3Type._xscale = b.yo3Type._yscale = tile._width / 64 * 100;
      }
   }
};
