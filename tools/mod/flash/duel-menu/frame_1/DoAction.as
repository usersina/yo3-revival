// Tag Duel in the Duel Menu (#97): added after the game's own scripts to a copy of duel_kind_menu.swf (yo3_data::added),
// which the connection DLL serves for it. The dialog's buttons (main_mc.main_dlg: Auto Duel at y 180, Create Duel at 220,
// both the exported m_btn02) move apart for a third between them; pressing it closes the menu as its Cancel does and the
// map then shows the open tag duels (tag-hall; tools/mod/tag-lobby.h: YO3TagMenu, YO3TagOpen).
#include "shared/words.as"
var yo3Menu = _root.createEmptyMovieClip("yo3TagWatch", 9100);
yo3Menu.ticks = 0;
yo3Menu.open = 0;
_root.yo3TagOpen = function (n) {
    if (n == yo3Menu.open) {
        return;
    }
    yo3Menu.open = n;
    _root.main_mc.main_dlg.yo3Tag.label = _root.yo3TagLabel();
};
_root.yo3TagLabel = function () {
    return yo3Menu.open > 0 ? tr("Tag Duel ({0} open)", yo3Menu.open) : tr("Tag Duel");
};
_root.yo3TagPressed = function () {
    gfx.io.GameDelegate.call("YO3TagMenu", []);
    _root.main_mc.cancel();
};
yo3Menu.onEnterFrame = function () {
    // The dialog comes and goes with the menu's timeline (Auto Duel's and Create Duel's own dialogs take its place).
    var d = _root.main_mc.main_dlg;
    if (d == undefined || d.wait_entry == undefined || d.auto_search == undefined) {
        return;
    }
    if (d.yo3Tag == undefined) {
        // Sets _root.yo3Lang too, for the words below.
        gfx.io.GameDelegate.call("YO3TagOpen", []);
        d.auto_search._y = 170;
        d.wait_entry._y = 236;
        var b = d.attachMovie("m_btn02", "yo3Tag", d.getNextHighestDepth(), {_x: 26, _y: 203, label: _root.yo3TagLabel(),
            clickSound: "SE_CURSOR", overSound: "SE_FOCUS", helpText: tr("Two against two, or one against two: with friends, others online or the computer.")});
        b.addEventListener("click", _root, "yo3TagPressed");
    }
    if (++this.ticks % 10 == 0) {
        gfx.io.GameDelegate.call("YO3TagOpen", []);
    }
};
