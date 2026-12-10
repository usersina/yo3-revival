// The declare-a-Type dialog's rows for the Types the game never had (tools/mod/new-types.h). The DLL loads this
// movie into _root.dialog.yo3Types and puts the pictures' files in _root.dialog.yo3Pic25 to yo3Pic28. The dialog's
// list (list.renderers) reuses its rows as it scrolls, each showing its Type's symbol (elemSimbol, frame "e" + elem, none past 22):
// a row of 25 to 28 hides it and shows ours in its place, sized as a symbol of the game's.
var dialog = this._parent;
var size = 0;
this.onEnterFrame = function()
{
   var rows = dialog.list.renderers;
   var i;
   var r;
   var want;
   var e;
   for(i = 0; i < rows.length; i++)
   {
      r = rows[i];
      if(r.elemSimbol == undefined)
      {
         continue;
      }
      e = r.data.elem;
      want = e >= 25 && e <= 28 ? dialog["yo3Pic" + e] : undefined;
      if(want == undefined && r.elemSimbol._height > 0)
      {
         size = r.elemSimbol._height;
      }
      if(r.yo3Pic != want)
      {
         r.yo3Pic = want;
         if(r.yo3Type == undefined)
         {
            r.createEmptyMovieClip("yo3Type",16200);
            r.yo3Type.createEmptyMovieClip("pic",1);
         }
         if(want != undefined)
         {
            r.yo3Type.pic.loadMovie(want);
         }
      }
      r.elemSimbol._visible = want == undefined;
      if(r.yo3Type != undefined)
      {
         r.yo3Type._visible = want != undefined;
         r.yo3Type._x = r.elemSimbol._x;
         r.yo3Type._y = r.elemSimbol._y;
         r.yo3Type._xscale = r.yo3Type._yscale = size > 0 ? size / 64 * 100 : 25;
      }
   }
};
