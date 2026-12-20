// The game's character list (kaiba_main.swf's RightMonitor: npcList, a CLIK ScrollingList of NpcListEntry rows, and
// npcListScroll, its CLIK ScrollBar), kept right on every frame. Shared by the screens that show it: Kaiba Corporation
// (kaiba-tag) and the Tag Duel Hall's character picker (tag-team), each of which includes this file (make-flash.py
// puts it in place of the #include line) and calls yo3KeepNpcList(list, bar) from a clip's onEnterFrame.
//
// The scrollbar: the movie places one beside the list but hides it and never gives it to the list. It is wired, and
// shown while the list has more rows than it shows; the keyboard stays off, as the game has it. ScrollBar declares
// pageScrollSize with no value and clears it while it builds itself, and the list's wheel moves by
// delta * pageScrollSize: undefined made the scroll position NaN and emptied the list. Setting it to 1 once a frame
// was not enough (#147): it is cleared again as the list scrolls, and a fast wheel sends several notches within one
// frame, the next of which read it undefined (logged live, 2026-12-20: "pageScrollSize undefined" mid-burst, then NaN).
// So the bar's pageScrollSize is a property that reads 1 whenever it would be missing, and a scroll position that is
// not a number anyway is put back at the top.
//
// The rows' names (#135): each row state's frames (up, over, down, selected_*, disabled) place a new text field whose
// authored text is "Npc Name", and the row writes the character's name into it after each state change. Players saw
// that placeholder for about a second on a row after hovering or clicking rows of the list. A row whose frame, text
// field or name changed since the last frame gets the name written again (cleared first, so the text is laid
// out afresh), and so does a row whose text was changed by anything else. The text is compared with what the field held
// right after our own write, not with the name, so a name the field stores differently isn't rewritten every frame.
function yo3KeepNpcList(list, bar) {
    if (list == undefined || bar == undefined || !list.initialized || !bar.initialized) {
        return;
    }
    if (list.scrollBar == undefined) {
        list.scrollBar = bar;
    }
    if (bar.yo3Steps != true || bar.pageScrollSize == undefined) {
        var steps = bar.pageScrollSize;
        delete bar.pageScrollSize;
        bar.yo3StepSize = steps;
        bar.addProperty("pageScrollSize", function () {
            return this.yo3StepSize == undefined || isNaN(this.yo3StepSize) ? 1 : this.yo3StepSize;
        }, function (value) {
            this.yo3StepSize = value;
        });
        bar.yo3Steps = true;
    }
    if (isNaN(list._scrollPosition) || isNaN(bar.position)) {
        list._scrollPosition = 0;
        bar.position = 0;
        list.invalidateData();
    }
    var rows = list.dataProvider.length;
    bar._visible = rows != undefined && rows > list.totalRenderers;
    for (var i = 0; i < list.renderers.length; i++) {
        var row = list.renderers[i];
        var name = row.data.label;
        if (!row._visible || name == undefined || row.textField == undefined) {
            continue;
        }
        if (row.yo3Frame != row._currentframe || row.yo3Field != row.textField || row.yo3Name != name
                || row.textField.text != row.yo3Shown) {
            row.textField.text = "";
            row.textField.text = name;
            row.yo3Frame = row._currentframe;
            row.yo3Field = row.textField;
            row.yo3Name = name;
            row.yo3Shown = row.textField.text;
        }
    }
}
