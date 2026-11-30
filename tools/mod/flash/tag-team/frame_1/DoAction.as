// The Tag Duel Hall's team screen (#97). This script is the whole timeline of a movie made on the player's machine
// from the game's own kaiba_main.swf (yo3_data::swf::with_timeline): the game's definitions, exports and classes stay,
// this replaces its root timeline. So the screen is built from Kaiba Corporation's own parts (its character list and
// tabs, its info panel, its buttons), placed here by their export names. The hall tile (tools/mod/flash/tag-hall)
// loads it as `yo3_tag_team.swf` beside the game's movies (the connection DLL serves the launcher's copy).
var screen = this;
var GD = _global.gfx.io.GameDelegate;

// The game's parts, placed (first pass: the pipeline).
var info = screen.attachMovie("LeftMonitor", "info", 10, {_x: 0, _y: 47});
var picker = screen.attachMovie("RightMonitor", "picker", 11, {_x: 262, _y: 47});
var back = screen.attachMovie("ExitButton", "back", 12, {_x: 250, _y: 2});
var duel = screen.attachMovie("Button", "duel", 13, {_x: 820, _y: 520});

screen.onEnterFrame = function () {
    picker.setNpcType = function (type) {
        this.npcType = type;
        this.btnTagGroup.setSelectedButton(this["btnTag" + type]);
        this.setNpcList("Yami Yugi", 1, 120, 3, "Seto Kaiba", 2, 123, 3, "Joey Wheeler", 1, 126, 1, "Dartz", 3, 197, 3);
    };
    picker.npcType = -1;
    picker.setNpcType(0);
    GD.call("setHelpText", ["team screen: info " + typeof info + " picker " + typeof picker + " back " + typeof back + " duel " + typeof duel]);
    delete screen.onEnterFrame;
};
