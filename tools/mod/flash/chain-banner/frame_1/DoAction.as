// The banner over a chain question answered on the field (tools/mod/card-places.h): the game's Ritual banner
// (dlg_ritual.swf) with no stars to show. The DLL loads this movie into its dialog, where it keeps the title bar and the
// two lines of text and masks the empty box for the stars away: whole, the window covered the opponent's cards.
var WIDTH = 471;
// The groove under the text ends here.
var HEIGHT = 90;
this.createEmptyMovieClip("shown", 1);
shown.beginFill(0, 100);
shown.moveTo(0, 0);
shown.lineTo(WIDTH, 0);
shown.lineTo(WIDTH, HEIGHT);
shown.lineTo(0, HEIGHT);
shown.lineTo(0, 0);
shown.endFill();
this._parent.dragReceiver.setMask(shown);
// The window's own edge, along the cut.
this.createEmptyMovieClip("edge", 2);
edge.lineStyle(2, 0x2A3F6A, 100);
edge.moveTo(5, HEIGHT - 1);
edge.lineTo(WIDTH - 11, HEIGHT - 1);
