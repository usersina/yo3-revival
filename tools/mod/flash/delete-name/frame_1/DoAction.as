// Select Player's Delete asks for the player's name instead of the password (tools/mod/delete-name.h). The game's login.swf
// compares what is typed (_root.delpassword) with the password it signed in with (_root.passWord), here on the PC only: with
// a sign-in through the launcher it has none, so the real password was refused and an empty box accepted. While that window
// (_root.delwin01, frames 51 to 60, _root.selplayer the slot) is open, passWord is what makes the game's own comparison true
// exactly when the name is right, capitals aside. After it, passWord is the game's again.
#include "shared/words.as"
var OPEN = 51;
// It waits here, its buttons set.
var READY = 54;
var COMPARE = 60;
// The words of a name nobody can type on every keyboard: made before names were letters and digits.
var WORD = "DELETE";
// Nothing the box can hold.
var NEVER = "\n";
var login = this._parent;
var kept = undefined;
var wrong = false;
var shown = undefined;
var wrapped = undefined;

function wanted()
{
   var name = String(login["pname" + login.selplayer]);
   if(name.length < 1 || name.length > 16)
   {
      return WORD;
   }
   for(var i = 0; i < name.length; i++)
   {
      var c = name.charCodeAt(i);
      if(c < 32 || c > 126)
      {
         return WORD;
      }
   }
   return name;
}

// The window's label is its one line of text between the title and the box.
function label(w)
{
   for(var k in w)
   {
      var t = w[k];
      if(t instanceof TextField && t != w.pwd && t._y > 30 && t._y < 100)
      {
         return t;
      }
   }
   return undefined;
}

function right()
{
   return String(login.delpassword).toLowerCase() == wanted().toLowerCase();
}

// Confirm: a wrong name stays in the window and says so, where the game would tell of a wrong password.
function confirm(w)
{
   var game = w.okbtn.onRelease;
   w.okbtn.onRelease = function()
   {
      if(right())
      {
         game.call(this);
         return undefined;
      }
      gfx.io.GameDelegate.call("playSE",["SE_CANCEL"]);
      wrong = true;
      login.delpassword = "";
      Selection.setFocus(w.pwd);
   };
   wrapped = w.okbtn.onRelease;
}

function look()
{
   var frame = login._currentframe;
   if(frame < OPEN || frame > COMPARE)
   {
      if(kept != undefined)
      {
         login.passWord = kept;
         kept = undefined;
         // Cancel leaves what was typed: the next Delete starts empty.
         login.delpassword = "";
      }
      wrong = false;
      shown = undefined;
      return undefined;
   }
   var w = login.delwin01;
   if(frame == COMPARE || !w)
   {
      shown = undefined;
      return undefined;
   }
   if(kept == undefined)
   {
      kept = login.passWord;
   }
   login.passWord = !right() ? NEVER : login.delpassword;
   if(frame == READY && w.okbtn.onRelease != wrapped)
   {
      confirm(w);
   }
   var words = !wrong ? tr("Type \"{0}\" to delete this player.", wanted()) : tr("Wrong name. Type \"{0}\" to delete.", wanted());
   if(shown != words)
   {
      var t = label(w);
      if(t)
      {
         t.text = words;
         // On its one line, whatever the language and the name.
         var format = t.getTextFormat();
         if(t.yo3Size == undefined)
         {
            t.yo3Size = format.size;
         }
         format.size = t.yo3Size;
         t.setTextFormat(format);
         while(t.textWidth > t._width - 8 && format.size > 9)
         {
            format.size--;
            t.setTextFormat(format);
         }
         w.pwd.password = false;
         w.pwd.maxChars = 16;
         Selection.setFocus(w.pwd);
         shown = words;
      }
   }
}
this.onEnterFrame = look;
