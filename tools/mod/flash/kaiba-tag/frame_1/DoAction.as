// Kaiba Corporation with the Tag Duel Hall's start (#97). This script follows the game's own first-frame script in a
// copy of kaiba_main.swf made on the player's machine (yo3_data::swf::with_script), which the connection DLL serves in
// place of the game's: apart from the list's scrollbar (below), the screen is unchanged until the hall's Duel asks for
// a duel. Then the DLL calls yo3TagPick
// with the leader (an NPC id: character and level) and its series as the game opens the character list
// (showNpcSelect): the leader's tab, row and level are chosen as a click on the row would, and the game's own flow
// goes on (the leader's lines, Start Duel?, Select Deck, the janken). The server makes that duel a tag duel with the
// partners the hall saved (crates/yo3-server/src/tag.rs).
var kc = this;
// The character list's scrollbar (the release plan: the wheel scrolled the list, but nothing on screen said there were
// more than 10 rows). The movie places one beside the list (rightMonitor.npcListScroll, a CLIK ScrollBar) but hides it
// and never gives it to the list (npcList.scrollBar). Once both are built it is wired, and shown while the list has
// more rows than it shows; the keyboard stays off, as the game has it.
var scrollWire = kc.createEmptyMovieClip("yo3ScrollWire", 31002);
scrollWire.onEnterFrame = function () {
    var rm = kc.selectMonitor.rightMonitor;
    var list = rm.npcList;
    var bar = rm.npcListScroll;
    if (list == undefined || bar == undefined || !list.initialized || !bar.initialized) {
        return;
    }
    if (list.scrollBar == undefined) {
        list.scrollBar = bar;
    }
    var rows = list.dataProvider.length;
    bar._visible = rows != undefined && rows > list.totalRenderers;
};
// (The leader speaks as the game's 3D model, drawn natively one at a time: the partner can't stand beside them here.)
// A tag duel from the hall skips the host's greeting (Zigzix): the DLL calls this right after the game's showAkutsu,
// and the game goes on as when his lines end (waitNotify), on to the character list.
kc.yo3TagSkipHost = function () {
    kc.akutsu.removeEventListener("shown", kc, "shown_akutsu");
    // His entrance animation shows him again: he stays hidden while this screen is open.
    var keep = kc.createEmptyMovieClip("yo3HostAway", 31001);
    keep.onEnterFrame = function () {
        kc.akutsu._visible = false;
    };
    kc.waitNotify();
};
kc.yo3TagPick = function (leader, series, partner) {
    var rm = kc.selectMonitor.rightMonitor;
    var slot = Math.floor((leader - 120) / 3);
    var level = (leader - 120) % 3;
    rm.setNpcType(series);
    var tries = 0;
    var watch = kc.createEmptyMovieClip("yo3TagWatch", 31000);
    // The list comes from the game a moment after the tab changes (getNpcList): its rows are found each frame.
    watch.onEnterFrame = function () {
        tries++;
        var list = rm.npcList.dataProvider;
        for (var i = 0; list != undefined && i < list.length; i++) {
            if (Math.floor((list[i].npcId - 120) / 3) == slot) {
                rm.npcIndex = i;
                rm.npcId = list[i].npcId;
                rm.npcList.selectedIndex = i;
                kc.decideNpc_rightMonitor({npcType: series, npcIndex: i, npcId: list[i].npcId, npcLevel: level});
                delete this.onEnterFrame;
                return;
            }
        }
        if (tries > 90) {
            delete this.onEnterFrame;
        }
    };
};

// After a tag duel of the hall's, its leader's lines over: back to the map (as the screen's exit button), where the hall
// opens again. The DLL calls this when the game opens the character list for a rematch.
kc.yo3TagLeave = function () {
    kc.selectMonitor._visible = false;
    _global.gfx.io.GameDelegate.call("exit", []);
};
