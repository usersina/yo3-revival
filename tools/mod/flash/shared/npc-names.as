// A character's name in the game's language: one of the game's 25 by its slot (_root.yo3NpcNames, which the connection DLL
// sets before the movie loads: tools/mod/tag-hall.h), another by the name the server gave.
function npcName(slot, name) {
    var own = _root.yo3NpcNames.split("\n")[slot];
    return own == undefined || own == "" ? name : own;
}
