// The Tag Duel Hall's team screen (#97, the owner's sketch). This script is the whole timeline of a movie made on the
// player's machine from the game's own kaiba_main.swf (yo3_data::swf::with_timeline): its definitions, exports and
// classes stay, so Kaiba Corporation's character list is ours to place. The stage is the duel's versus screen
// (duel_janken.swf, loaded beside it: its background, portrait frames and name and deck plates), your team on the left
// in cyan, the opponents on the right in pink, as it sets the two duelists. The hall tile opens it (yo3_tag_team.swf).
//
// The roster comes from the server through the connection DLL (YO3TagRoster: the lines of crates/yo3-server/src/tag.rs);
// outside the game (tools/mod/preview-flash.sh) the preview's own lines below stand in.
var screen = this;
var GD = _global.gfx.io.GameDelegate;
var PREVIEW = "120|0|0|0|Yami Yugi|Dark Magic Attack\n121|0|1|0|Yami Yugi|The Reign of the Dark Magician Girl\n122|0|2|0|Yami Yugi|The Pharaoh's Deck\n"
    + "123|1|0|0|Seto Kaiba|Kaiba Corporation\n124|1|1|0|Seto Kaiba|Blue-Eyes Rampage\n125|1|2|0|Seto Kaiba|Ultimate Dragon\n"
    + "126|2|0|0|Joey Wheeler|Red-Eyes Gamble\n127|2|1|0|Joey Wheeler|Flame Swordsman\n128|2|2|0|Joey Wheeler|The Gambler\n"
    + "129|3|0|0|Mai Valentine|Harpie Ladies\n130|3|1|0|Mai Valentine|Amazoness\n131|3|2|0|Mai Valentine|Cyber Harpie\n"
    + "213|31|0|0|Weevil Underwood|Insect Swarm\n214|31|1|0|Weevil Underwood|Insect Queen's Hive\n215|31|2|0|Weevil Underwood|Parasite Paracide\n"
    + "216|32|0|0|Rex Raptor|Dinosaur Kingdom\n217|32|1|0|Rex Raptor|Jurassic Rage\n218|32|2|0|Rex Raptor|Black Tyranno\n"
    + "180|20|0|2|Jack Atlas|King of Turbo Duels\n181|20|1|2|Jack Atlas|Red Dragon Archfiend\n182|20|2|2|Jack Atlas|Scarlight\n"
    + "150|10|0|1|Jaden Yuki|Elemental HERO\n151|10|1|1|Jaden Yuki|Neos\n152|10|2|1|Jaden Yuki|Evil HERO\n"
    + "pair|31|32\npair|3|2\nchoice|121|125|129\nyou|TestPlayer1\n";

// The roster: each character (slot) with its name, series and three decks (NPC ids and titles); the anime pairs.
var chars = {};
var order = [];
var pairs = [];
var youName = "You";
// Your deck: the name of one of your own decks (the game's deck store, through the DLL), the game's own last choice
// (cursor_deck_name, the roster's `mydeck` line) until you pick another.
var youDeck = "";
var saved = undefined;
function setRoster(text) {
    chars = {};
    order = [];
    pairs = [];
    var lines = text.split("\n");
    for (var i = 0; i < lines.length; i++) {
        var f = lines[i].split("|");
        if (f[0] == "pair") {
            pairs.push([Number(f[1]), Number(f[2])]);
        } else if (f[0] == "you") {
            youName = f[1];
        } else if (f[0] == "mydeck") {
            youDeck = f[1];
        } else if (f[0] == "choice") {
            saved = [Number(f[1]), Number(f[2]), Number(f[3])];
        } else if (f.length >= 6) {
            var slot = Number(f[1]);
            if (chars[slot] == undefined) {
                chars[slot] = {slot: slot, name: f[4], series: Number(f[3]), ids: [], titles: []};
                order.push(slot);
            }
            chars[slot].ids[Number(f[2])] = Number(f[0]);
            chars[slot].titles[Number(f[2])] = f[5];
        }
    }
}
// A saved team (the roster's `choice` line: NPC ids) fills the seats.
function seatOf(id) {
    for (var i = 0; i < order.length; i++) {
        var c = chars[order[i]];
        for (var l = 0; l < 3; l++) {
            if (c.ids[l] == id) {
                return {slot: c.slot, level: l};
            }
        }
    }
    return {slot: EMPTY, level: 0};
}
function applySaved() {
    if (saved != undefined) {
        seats[1][0] = seatOf(saved[0]);
        seats[1][1] = seatOf(saved[1]);
        seats[0][1] = seatOf(saved[2]);
    }
}
screen.yo3Roster = function (text) {
    setRoster(text);
    applySaved();
    drawAll();
};

// The map stays under the screen: a clear blocker takes the clicks that land on no part of it.
var blocker = screen.createEmptyMovieClip("blocker", 0);
blocker.beginFill(0, 0);
blocker.moveTo(0, 0);
blocker.lineTo(1024, 0);
blocker.lineTo(1024, 768);
blocker.lineTo(0, 768);
blocker.endFill();
blocker.onRelease = function () {
    if (picking != undefined) {
        closePicker();
    }
};
blocker.useHandCursor = false;
_root.yo3TeamOpen = true;
GD.call("YO3TagShown", [true]);
screen.yo3Saved = function (text) {
    if (text != "") {
        GD.call("setHelpText", [text]);
        return;
    }
    GD.call("YO3TagShown", [false]);
    _root.yo3TeamOpen = false;
    screen.unloadMovie();
};

// The stage: the versus screen at its first frame, without its own timer, hands, frames and plates.
var stage = screen.createEmptyMovieClip("stage", 1);
stage.loadMovie("duel_janken.swf");
// Its own portrait frames (playerFlame0 cyan, playerFlame1 pink) are copied for the four seats, then hidden.
var hide = ["timeCounter", "yourHand", "myHand", "playerFlame0", "playerFlame1", "playerName0", "playerName1", "deckName0", "deckName1"];

// The seats: [side 0 yours | 1 theirs][0 | 1]. Yours: you (your deck: the game's Select Deck) and your partner. A seat
// is a character (slot) and its deck (level), YOU, or EMPTY until chosen.
var YOU = -1;
var EMPTY = -2;
var seats = [[{slot: YOU, level: 0}, {slot: EMPTY, level: 0}], [{slot: EMPTY, level: 0}, {slot: EMPTY, level: 0}]];
var picking = undefined;
var FRAME = 126;
// The 1024x600 frame (Options -> Screen): the map's setH600 moved its menu to y 38 (main.swf), and this screen, loaded
// into the map, lays out in 600 pixels: the seats closer together, Duel and VS higher. (The preview: ?h600=1.)
var H600 = _root.bg_menu._y == 38 || screen.h600 == "1";
var HEIGHT = H600 ? 600 : 768;
function seatX(side) {
    return side == 0 ? 20 : 1024 - 20 - 250;
}
// Low on the screen, clear of the chrome bar and its timer disc at the top (the owner's choice: the chat window over
// the bottom can be folded away); the lower seat's plates end just above the bottom bar (y 680).
// The upper seats (portrait, name and deck plates together) higher, the lower ones low (the owner's markup).
// In 600 pixels: below the timer disc (y 100) and above the bottom bar (y 555).
function seatY(index) {
    if (H600) {
        return index == 0 ? 100 : 330;
    }
    return index == 0 ? 130 : 380;
}

// A seat's portrait: the one the duel shows for them (its cockpit's 128 square face): a character's
// `data/face/np<slot>f0.png`; yours the game's generic duelist `data/face/av0000.png` (your avatar's own face is a
// texture the duel renders at its start, `game/face00`: absent on the map, and img:// of it breaks this movie), in a
// clip above the frame, masked to the frame's inside (the mask is on the clip, which loading leaves alone).
function pad3(n) {
    return (n < 10 ? "00" : (n < 100 ? "0" : "")) + n;
}
// `mirror`: your partner looks right, at the opponents (the game's faces all look left), as it does in the duel.
function portrait(name, depth, x, y, slot, mirror) {
    var face = stage.createEmptyMovieClip(name + "face", depth);
    face._x = x;
    face._y = y;
    // An invisible fill the frame's size: an empty seat has no picture, and a clip without one takes no clicks.
    face.beginFill(0, 0);
    face.moveTo(0, 0);
    face.lineTo(FRAME, 0);
    face.lineTo(FRAME, FRAME);
    face.lineTo(0, FRAME);
    face.endFill();
    var mask = stage.createEmptyMovieClip(name + "mask", depth + 1);
    mask.beginFill(0, 100);
    mask.moveTo(x + 4, y + 4);
    mask.lineTo(x + FRAME - 4, y + 4);
    mask.lineTo(x + FRAME - 4, y + FRAME - 4);
    mask.lineTo(x + 4, y + FRAME - 4);
    mask.endFill();
    mask._visible = false;
    if (slot >= 0 || slot == YOU) {
        var pic = face.createEmptyMovieClip("pic", 1);
        pic._x = 4;
        pic._y = 4;
        pic._xscale = pic._yscale = 100 * (FRAME - 8) / 128;
        if (mirror) {
            pic._xscale = -pic._xscale;
            pic._x = FRAME - 4;
        }
        // The mask is set once the picture has loaded: one set before a load does not survive it.
        var loader = new MovieClipLoader();
        loader.addListener({onLoadInit: function (target) {
            mask._visible = true;
            target.setMask(mask);
        }});
        loader.loadClip(slot == YOU ? "../face/av0000.png" : "../face/np" + pad3(slot) + "f0.png", pic);
    }
    return face;
}

function setPlate(plate, text) {
    for (var k in plate) {
        var t = plate[k];
        if (typeof t == "object" && t.text != undefined) {
            t.text = text;
            var format = t.getTextFormat();
            if (t.yo3Size == undefined) {
                t.yo3Size = format.size;
            }
            format.size = t.yo3Size;
            t.setTextFormat(format);
            while (t.textWidth > t._width - 8 && format.size > 9) {
                format.size--;
                t.setTextFormat(format);
            }
        }
    }
}

function drawSeat(side, index) {
    var seat = seats[side][index];
    var name = "seat" + side + index;
    var x = seatX(side);
    var y = seatY(index);
    var frameX = side == 0 ? x : x + 250 - FRAME;
    var frameY = y;
    var face = portrait(name, 1300 + side * 20 + index * 4, frameX, frameY, seat.slot, side == 0 && index == 1);
    var frame = stage["playerFlame" + side].duplicateMovieClip(name + "frame", 1100 + side * 10 + index * 4);
    var plate = seatsLayer.attachMovie("PlayerName" + side, name + "name", 201 + side * 10 + index * 4);
    var deck = seatsLayer.attachMovie("DeckName" + side, name + "deck", 202 + side * 10 + index * 4);
    frame._x = frameX;
    frame._y = frameY;
    frame._visible = true;
    plate._x = x;
    plate._y = y + FRAME + 6;
    deck._x = x;
    deck._y = y + FRAME + 44;
    var c = seat.slot >= 0 ? chars[seat.slot] : undefined;
    var label = c ? c.name : (side == 1 ? "Choose opponent" : "Choose partner");
    var title = c ? c.titles[seat.level] : "";
    if (seat.slot == YOU) {
        label = youName;
        title = youDeck != "" ? youDeck : "Choose your deck";
    }
    setPlate(plate, label);
    setPlate(deck, title);
    deck.onRelease = function () {
        if (seat.slot < 0 && seat.slot != YOU) {
            openPicker(side, index);
            return;
        }
        if ((seat.slot >= 0 || seat.slot == YOU) && picking == undefined && holder == undefined) {
            openDecks(side, index);
        }
    };
    face.onRelease = plate.onRelease = function () {
        openPicker(side, index);
    };
    // The seat being picked for is bright while the picker is open; the others a little dimmed.
    var lit = picking == undefined || (picking[0] == side && picking[1] == index);
    frame._alpha = lit ? 100 : 60;
}

// The seats' layer: a clip of the loaded versus screen (its exports attach only inside it), made once it has loaded.
var seatsLayer;
function ready() {
    return seats[1][0].slot >= 0 && seats[1][1].slot >= 0 && seats[0][1].slot >= 0;
}
function drawAll() {
    // Duel only once both opponents and your partner are chosen.
    duel.disabled = !ready();
    if (seatsLayer == undefined) {
        return;
    }
    for (var s = 0; s < 2; s++) {
        for (var i = 0; i < 2; i++) {
            drawSeat(s, i);
        }
    }
}

// The picker: Kaiba Corporation's list and tabs, fed with the roster instead of the game's calls.
var picker = screen.attachMovie("RightMonitor", "picker", 50, {_x: 312, _y: 60});
// Only its list and tabs: its hexagon panel (to the right of the list) is Kaiba Corporation's model stand, its dark
// bar on the left the edge of Kaiba Corporation's screen.
var pickerMask = screen.createEmptyMovieClip("pickerMask", 51);
pickerMask.beginFill(0, 100);
pickerMask.moveTo(326, 60);
pickerMask.lineTo(712, 60);
pickerMask.lineTo(712, (H600 ? 550 : 560));
pickerMask.lineTo(326, (H600 ? 550 : 560));
pickerMask.endFill();
picker.setMask(pickerMask);
// The list's heading (an unnamed text field: Kaiba Corporation's "Select an opponent.") says whose seat is being picked.
function setHeading(text) {
    for (var k in picker) {
        var t = picker[k];
        if (t instanceof TextField && t._y < 40) {
            t.text = text;
        }
    }
}
var SEAT_NAMES = [["You", "Your partner"], ["1st opponent", "2nd opponent"]];
function showSeries(series) {
    var args = [];
    picker.slots = [];
    for (var i = 0; i < order.length; i++) {
        var c = chars[order[i]];
        if (c.series == series) {
            args.push(c.name, 3, c.ids[0], 3);
            picker.slots.push(c.slot);
        }
    }
    picker.npcType = series;
    picker.btnTagGroup.setSelectedButton(picker["btnTag" + series]);
    picker.setNpcList.apply(picker, args);
    if (picking != undefined) {
        setHeading(SEAT_NAMES[picking[0]][picking[1]]);
    }
}

// The picker comes up from below for a seat, as Kaiba Corporation's slides in (SelectMonitor: 0.4 s), and goes back
// down once a character is picked, or on a click outside it.
var PICKER_Y = 60;
var HIDDEN_Y = HEIGHT;
picker._y = HIDDEN_Y;
picker._visible = false;
pickerMask._visible = false;
function slide(to, then) {
    var from = picker._y;
    var frames = 0;
    picker.onEnterFrame = function () {
        frames++;
        var k = Math.min(1, frames / 12);
        var e = 1 - (1 - k) * (1 - k) * (1 - k);
        this._y = from + (to - from) * e;
        pickerMask._y = this._y - PICKER_Y;
        if (k >= 1) {
            delete this.onEnterFrame;
            if (then) {
                then();
            }
        }
    };
}
function openPicker(side, index) {
    if (seats[side][index].slot == YOU) {
        return;
    }
    picking = [side, index];
    GD.call("playSE", ["SE_FOCUS"]);
    var c = chars[seats[side][index].slot];
    showSeries(c ? c.series : 0);
    picker._visible = true;
    vs._visible = false;
    drawAll();
    slide(PICKER_Y);
}
function closePicker() {
    picking = undefined;
    drawAll();
    slide(HIDDEN_Y, function () {
        picker._visible = false;
        vs._visible = true;
    });
}
function pick(index) {
    var slot = picker.slots[index];
    if (slot == undefined) {
        return;
    }
    seats[picking[0]][picking[1]] = {slot: slot, level: 0};
    GD.call("playSE", ["SE_CURSOR"]);
    closePicker();
}

var ticks = 0;
screen.onEnterFrame = function () {
    ticks++;
    if (ticks == 2) {
        setRoster(PREVIEW);
        // The preview's own team (its `choice` line); in the game the server's roster says.
        if (screen.preview == "1") {
            applySaved();
        } else {
            saved = undefined;
        }
        GD.call("YO3TagRoster", []);
    }
    if (ticks == 3 && PREVIEW_OPEN) {
        openPicker(1, 0);
    }
    if (ticks == 10 && screen.decks == "1") {
        seats[1][0] = {slot: 0, level: 1};
        drawAll();
        openDecks(1, 0);
    }
    var loaded = stage._totalframes > 1 && stage.getBytesLoaded() >= stage.getBytesTotal();
    if (loaded) {
        stage.stop();
        for (var h = 0; h < hide.length; h++) {
            stage[hide[h]]._visible = false;
        }
        if (seatsLayer == undefined) {
            seatsLayer = stage.createEmptyMovieClip("yo3Seats", 1000);
            drawAll();
        }
    }
    if (ticks == 4) {
        picker.setNpcType = function (type) {
            showSeries(type);
        };
        picker.itemClick_npcList = function (event) {
            pick(event.index);
        };
        picker.itemDoubleClick_npcList = function (event) {
        };
    }
    if (ticks > 40 && seatsLayer != undefined) {
        delete screen.onEnterFrame;
    }
};

// VS between the teams while no picker is open: the game's font, large and slanted, V in your team's cyan and S in the
// opponents' pink, a dark outline and a soft white glow (Flash's own filters).
var vs = screen.createEmptyMovieClip("vs", 40);
vs.createTextField("t", 1, 362, H600 ? 255 : 360, 300, 110);
vs.t.embedFonts = true;
vs.t.selectable = false;
vs.t.html = true;
vs.t.htmlText = "<p align=\"center\"><font face=\"$DefaultFont\" size=\"96\"><b><i><font color=\"#7FD0F4\">V</font><font color=\"#F08A96\">S</font></i></b></font></p>";
vs.filters = [new flash.filters.GlowFilter(0x05080C, 1, 6, 6, 8, 2), new flash.filters.GlowFilter(0xFFFFFF, 0.55, 18, 18, 2, 2)];

// The preview (tools/mod/preview-flash.sh) opens the picker when its page's address asks (?open=1, a flashvar).
var PREVIEW_OPEN = screen.open == "1";

// Back (Kaiba Corporation's arrow) and Duel (its button).
// Right of the map's emblem, which another of the game's movies draws over the top left corner.
var back = screen.attachMovie("ExitButton", "back", 60, {_x: 76, _y: 6});
back.addEventListener("click", function () {
    GD.call("playSE", ["SE_CANCEL"]);
    GD.call("YO3TagShown", [false]);
    _root.yo3TeamOpen = false;
    screen.unloadMovie();
});
var duel = screen.attachMovie("Button", "duel", 61, {_x: 432, _y: H600 ? 505 : 630});
duel.label = "Duel";
duel._xscale = 140;
duel._yscale = 140;
duel.addEventListener("click", function () {
    var a = seats[1][0];
    var b = seats[1][1];
    var p = seats[0][1];
    if (a.slot < 0 || b.slot < 0 || p.slot < 0) {
        GD.call("playSE", ["SE_CANCEL"]);
        GD.call("setHelpText", ["Choose both opponents and your partner first."]);
        return;
    }
    // The seats saved, then Kaiba Corporation opens with the leader picked (tools/mod/tag-hall.h).
    // The names follow for the janken's strips (each partner under its leader's name).
    // Your deck's name last: the game's Select Deck after the talk starts on it and confirms it (the DLL).
    GD.call("YO3TagDuel", [chars[a.slot].ids[a.level], chars[b.slot].ids[b.level], chars[p.slot].ids[p.level], chars[a.slot].series,
        chars[a.slot].name, chars[b.slot].name, chars[p.slot].name, youDeck]);
});

// A computer seat's deck: the game's Select Deck (deck_holder_d.swf, as the game shows it before a duel), listing that
// character's three decks with their cards. Its calls to the game (GameDelegate.call, a shared class's static function)
// are answered here from the server's list (YO3TagDecks: crates/yo3-server/src/tag.rs `decks`) while it is open; OK
// sets the seat's deck. Outside the game the preview's own deck stands in.
var PREVIEW_DECKS = "deck|0|Dark Magic Attack\nm|1|4041_1\nm|1|4041_1\nm|2|4007_1\nm|3|4044_1\nm|4|4096_1\ne|5|4183_1\ncount|5|2|2|0|1|0|1|1|0|0\n"
    + "deck|1|Black Magic Ritual\nm|2|4007_1\ncount|1|0|1|0|0|0|0|0|0|0\n"
    + "deck|2|The Pharaoh's Deck\nm|4|4096_1\ncount|1|0|0|0|1|0|0|0|0|0\n";
var holder = undefined;
var holderSeat = undefined;
var holderDecks = [];
var gameCall = undefined;
function setDecks(text) {
    holderDecks = [];
    var d = undefined;
    var lines = text.split("\n");
    for (var i = 0; i < lines.length; i++) {
        var f = lines[i].split("|");
        if (f[0] == "deck") {
            d = {title: f[2], m: [], e: [], s: [], count: []};
            holderDecks.push(d);
        } else if (d != undefined && (f[0] == "m" || f[0] == "e" || f[0] == "s")) {
            d[f[0]].push({row: Number(f[1]), fname: f[2]});
        } else if (d != undefined && f[0] == "count") {
            for (var k = 1; k < f.length; k++) {
                d.count.push(Number(f[k]));
            }
        }
    }
}
// The answers, by the call's name: what the game's own deck holder would give for that character's decks.
function holderAnswer(name, params) {
    var d = holderDecks[holder.selnum];
    var card = function (list, i) {
        var f = d == undefined ? undefined : list == "m" ? d.m[i] : list == "e" ? d.e[i] : d.s[i];
        // (id, num, fname, kin, use): num the card's row (0 none; CardSelect shows it), kin 3 unlimited, use 1.
        return f == undefined ? [i, 0, "", 3, 0] : [i, f.row, f.fname, 3, 1];
    };
    switch (name) {
    case "HolderCount":
        // The seat's deck is the one shown first.
        holder.selnum = holderSeat.level;
        if (holderSeat.slot == YOU) {
            holder.selnum = 0;
            for (var y = 0; y < holderDecks.length; y++) {
                if (holderDecks[y].title == youDeck) {
                    holder.selnum = y;
                }
            }
        }
        return [holderDecks.length];
    case "HolderList":
        return [params[0], params[1], holderDecks[params[1]].title];
    case "HolderIdSet":
        return [""];
    case "PrevMainDeckGet":
        return card("m", params[0]);
    case "PrevExtrDeckGet":
        return card("e", params[0]);
    case "PrevSideDeckGet":
        return card("s", params[0]);
    case "PrevMainCountGet":
        return d == undefined ? [0, 0, 0, 0, 0, 0] : d.count.slice(0, 6);
    case "PrevExtrCountGet":
        return d == undefined ? [0, 0, 0] : d.count.slice(6, 9);
    case "PrevSideCountGet":
        return d == undefined ? [0] : [d.count[9]];
    }
    return undefined;
}
function holderCall(name, params, scope, callBack) {
    if (name == "HolderOk") {
        var sel = params[0];
        closeDecks(sel);
        return;
    }
    // The card under the pointer goes to the game's card window (the DLL: YO3TagCard); a deck comment there is none.
    if (name == "CardSelect") {
        if (params[0] > 0) {
            gameCall.apply(_global.gfx.io.GameDelegate, ["YO3TagCard", [params[0]]]);
        }
        return;
    }
    if (name == "DispDeckComment") {
        return;
    }
    var answer = holderAnswer(name, params);
    if (answer == undefined) {
        gameCall.apply(_global.gfx.io.GameDelegate, arguments);
        return;
    }
    if (scope != undefined && callBack != undefined) {
        scope[callBack].apply(scope, answer);
    }
}
screen.yo3Decks = function (text) {
    setDecks(text);
    if (holder != undefined && holderDecks.length > 0) {
        holder.loadMovie("deck_holder_d.swf");
    }
};
var holderTitle = "";
function openDecks(side, index) {
    holderSeat = seats[side][index];
    holderTitle = holderSeat.slot == YOU ? youName + "'s Deck" : chars[holderSeat.slot].name + "'s Deck";
    // The game's card window shows the card under the pointer, as it does at the game's own Select Deck.
    GD.call("YO3TagCardWindow", [true]);
    GD.call("playSE", ["SE_DECIDE"]);
    gameCall = _global.gfx.io.GameDelegate.call;
    _global.gfx.io.GameDelegate.call = holderCall;
    holder = screen.createEmptyMovieClip("holder", 70);
    // Its scripts say _root for their own timeline.
    holder._lockroot = true;
    vs._visible = false;
    var waited = 0;
    var watcher = screen.createEmptyMovieClip("holderWatch", 71);
    watcher.onEnterFrame = function () {
        waited++;
        // Loaded and stopped at its list (frame 2): HolderUpDate shows the seat's deck, as the game starts it.
        if (holder._totalframes > 1 && holder.getBytesLoaded() >= holder.getBytesTotal() && holder._currentframe >= 2) {
            // The movie brings the class too (defined only where it was missing, as compiled classes are): the call is
            // wrapped once more in case it was.
            if (_global.gfx.io.GameDelegate.call != holderCall) {
                gameCall = _global.gfx.io.GameDelegate.call;
                _global.gfx.io.GameDelegate.call = holderCall;
            }
            holder.HolderUpDate(holder.selnum != undefined ? holder.selnum : holderSeat.level);
            this.onEnterFrame = holdOpen;
        } else if (waited > 300) {
            delete this.onEnterFrame;
            closeDecks(-1);
        }
    };
    if (PREVIEW_DECKS_ONLY) {
        screen.yo3Decks(PREVIEW_DECKS);
    } else if (holderSeat.slot == YOU) {
        // Your own decks, from the game's deck store (the DLL: YO3TagMyDecks), answered as yo3Decks too.
        GD.call("YO3TagMyDecks", []);
    } else {
        GD.call("YO3TagDecks", [holderSeat.slot]);
    }
}
// No time limit: the game's countdown (a clip with the counter tcnt, which picks the deck at 0) stays full and hidden.
function holdOpen() {
    holder.lastTime = 30;
    // Its heading ("Deck Holder") names whose decks these are.
    for (var t in holder) {
        if (holder[t] instanceof TextField && holder[t]._y < 30 && holder[t].text != holderTitle) {
            holder[t].text = holderTitle;
        }
    }
    // HolderUpDate's play() from another movie's call can leave it at its "load" frame: it goes on to the list.
    if (holder._currentframe == 3) {
        holder.play();
    }
    for (var k in holder) {
        var c = holder[k];
        if (typeof c != "movieclip") {
            continue;
        }
        if (c.tcnt != undefined) {
            c._visible = false;
        }
        for (var j in c) {
            if (typeof c[j] == "movieclip" && c[j].tcnt != undefined) {
                c[j]._visible = false;
            }
        }
    }
}
function closeDecks(sel) {
    if (holder == undefined) {
        return;
    }
    _global.gfx.io.GameDelegate.call = gameCall;
    if (holderSeat.slot == YOU) {
        if (sel >= 0 && sel < holderDecks.length) {
            youDeck = holderDecks[sel].title;
        }
    } else if (sel >= 0 && sel < 3) {
        holderSeat.level = sel;
    }
    screen.holderWatch.removeMovieClip();
    holder.unloadMovie();
    holder.removeMovieClip();
    holder = undefined;
    GD.call("YO3TagCardWindow", [false]);
    vs._visible = true;
    drawAll();
}
// The preview has no server: its own decks stand in (?decks=1 opens the first opponent's at once).
var PREVIEW_DECKS_ONLY = screen.preview == "1";
