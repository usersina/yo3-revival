// The Tag Duel Hall's team screen (#97, the owner's design: tools/mod/art/tag-duel/). This script is the whole timeline of a movie made on the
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
    + "pair|31|32\npair|3|2\nchoice|121|125|129\nyou|TestPlayer1\n"
    + "banlist|3|Unlimited\nbanlist|4|Traditional\nbanlist|19|Season 15\nbanlist|20|Season 16\nmine|20\nlp|8000\n";

// The roster: each character (slot) with its name, series and three decks (NPC ids and titles); the anime pairs.
var chars = {};
var order = [];
var pairs = [];
var youName = "You";
// Your deck: the name of one of your own decks (the game's deck store, through the DLL), the game's own last choice
// (cursor_deck_name, the roster's `mydeck` line) until you pick another.
var youDeck = "";
var saved = undefined;
// The banlists you may pick for duels against the computer ({id, name}, the roster's `banlist` lines) and yours now
// (`mine`): your seat's Select Deck shows it and picks another; the characters' decks are never checked (Unlimited).
var banlists = [];
var myBanlist = 0;
var UNLIMITED = 3;
// Each player's LP at the start (the roster's `lp`: the server's start-lp), for the rules line.
var startLp = 8000;
function setRoster(text) {
    chars = {};
    order = [];
    pairs = [];
    banlists = [];
    var lines = text.split("\n");
    for (var i = 0; i < lines.length; i++) {
        var f = lines[i].split("|");
        if (f[0] == "pair") {
            pairs.push([Number(f[1]), Number(f[2])]);
        } else if (f[0] == "you") {
            youName = f[1];
        } else if (f[0] == "mydeck") {
            youDeck = f[1];
        } else if (f[0] == "banlist") {
            banlists.push({id: Number(f[1]), name: f[2]});
        } else if (f[0] == "mine") {
            myBanlist = Number(f[1]);
        } else if (f[0] == "lp") {
            startLp = Number(f[1]);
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
// into the map, lays out in 600 pixels: the title, portraits and button smaller, the seats closer together (the name and
// deck plates keep their size: a scaled plate cuts its text off). (The preview: ?h600=1.)
var H600 = _root.bg_menu._y == 38 || screen.h600 == "1";
var HEIGHT = H600 ? 600 : 768;
// The layout (the owner's design, at the frame's 1x): the title and rules line at the top between the map's chrome bar
// and timer disc, each team's header under the disc, the seats (portrait, name and deck plates: 204 px at 100%), the
// hint and the Start Tag Duel button between the lower seats, above the bottom bar (y 668; in 600 pixels the folded
// chat's tabs, y 545). S: the portraits' and their badges' scale.
var S = H600 ? 0.8 : 1;
var L = H600
    ? {logoY: 40, logoScale: 70, rulesY: 86, rulesSize: 13, headerY: 96, seatY: [136, 338], hintY: 466, hintSize: 14, buttonY: 492, buttonScale: 90, vsY: 327, vsScale: 80}
    : {logoY: 64, logoScale: 100, rulesY: 125, rulesSize: 17, headerY: 96, seatY: [136, 382], hintY: 544, hintSize: 16, buttonY: 598, buttonScale: 112, vsY: 417, vsScale: 100};
// A seat's name plate's top, under its portrait frame (the deck plate 38 px lower, 32 high).
function nameY(index) {
    return seatY(index) + FRAME * S + 6;
}
var PLATE = 250;
var CYAN = 0x60DFF1;
var PINK = 0xF18CA6;
function seatX(side) {
    return side == 0 ? 20 : 1024 - 20 - PLATE;
}
function seatY(index) {
    return L.seatY[index];
}
// A seat's portrait frame's top left.
function frameX(side) {
    return side == 0 ? seatX(0) : seatX(1) + PLATE - FRAME * S;
}

// A picture of ours (tools/mod/art/tag-duel/: the launcher writes them beside this movie as yo3_NAME.png and the DLL
// serves them) in a holder clip, which keeps its place, scale and tint while the picture loads into it.
function picture(parent, name, depth, file, x, y, scale) {
    var holder = parent.createEmptyMovieClip(name, depth);
    holder._x = x;
    holder._y = y;
    holder._xscale = holder._yscale = scale == undefined ? 100 : scale;
    holder.createEmptyMovieClip("pic", 1).loadMovie("yo3_" + file + ".png");
    return holder;
}
// A neutral picture tinted to a team: its colours multiplied by the team's (the dark lettering stays dark).
function tint(clip, rgb) {
    new Color(clip).setTransform({ra: (rgb >> 16 & 255) * 100 / 255, ga: (rgb >> 8 & 255) * 100 / 255, ba: (rgb & 255) * 100 / 255, aa: 100, rb: 0, gb: 0, bb: 0, ab: 0});
}
// A line of text of ours: the game's font, centred, light with a dark outline as the game's captions.
function caption(parent, name, depth, y, size, color, italic, lines) {
    parent.createTextField(name, depth, 280, y, 464, (size + 6) * (lines == undefined ? 1 : lines) + 4);
    var t = parent[name];
    t.embedFonts = true;
    t.selectable = false;
    var f = new TextFormat();
    f.font = "$DefaultFont";
    f.size = size;
    f.color = color;
    f.align = "center";
    f.italic = italic == true;
    t.multiline = lines > 1;
    t.setNewTextFormat(f);
    t.filters = [new flash.filters.GlowFilter(0x05080C, 1, 3, 3, 6, 2)];
    return t;
}

// A seat's portrait: the one the duel shows for them (its cockpit's 128 square face): a character's
// `data/face/np<slot>f0.png`; yours the owner's silhouette (your avatar's own face is a texture the duel renders at its
// start, `game/face00`: absent on the map, and img:// of it breaks this movie), in a clip above the frame, masked to the
// frame's inside (the mask is on the clip, which loading leaves alone).
function pad3(n) {
    return (n < 10 ? "00" : (n < 100 ? "0" : "")) + n;
}
// `mirror`: your partner looks right, at the opponents (the game's faces all look left), as it does in the duel.
function portrait(name, depth, x, y, slot, mirror) {
    var face = stage.createEmptyMovieClip(name + "face", depth);
    face._x = x;
    face._y = y;
    face._xscale = face._yscale = 100 * S;
    // An invisible fill the frame's size: an empty seat has no picture, and a clip without one takes no clicks.
    face.beginFill(0, 0);
    face.moveTo(0, 0);
    face.lineTo(FRAME, 0);
    face.lineTo(FRAME, FRAME);
    face.lineTo(0, FRAME);
    face.endFill();
    var mask = stage.createEmptyMovieClip(name + "mask", depth + 1);
    var inset = 4 * S;
    mask.beginFill(0, 100);
    mask.moveTo(x + inset, y + inset);
    mask.lineTo(x + FRAME * S - inset, y + inset);
    mask.lineTo(x + FRAME * S - inset, y + FRAME * S - inset);
    mask.lineTo(x + inset, y + FRAME * S - inset);
    mask.endFill();
    mask._visible = false;
    if (slot == YOU) {
        // The silhouette (110 px) centred in the frame.
        picture(face, "pic", 1, "you-silhouette", (FRAME - 110) / 2, (FRAME - 110) / 2);
    } else if (slot >= 0) {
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
        loader.loadClip("../face/np" + pad3(slot) + "f0.png", pic);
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
    var fx = frameX(side);
    var face = portrait(name, 1300 + side * 20 + index * 4, fx, y, seat.slot, side == 0 && index == 1);
    var frame = stage["playerFlame" + side].duplicateMovieClip(name + "frame", 1100 + side * 10 + index * 4);
    var plate = seatsLayer.attachMovie("PlayerName" + side, name + "name", 201 + side * 10 + index * 4);
    var deck = seatsLayer.attachMovie("DeckName" + side, name + "deck", 202 + side * 10 + index * 4);
    frame._x = fx;
    frame._y = y;
    frame._xscale = frame._yscale = 100 * S;
    frame._visible = true;
    plate._x = x;
    plate._y = nameY(index);
    deck._x = x;
    deck._y = nameY(index) + 38;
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
    deco["badge" + side + index]._alpha = lit ? 100 : 60;
}

// The seats' layer: a clip of the loaded versus screen (its exports attach only inside it), made once it has loaded.
var seatsLayer;
function ready() {
    return seats[1][0].slot >= 0 && seats[1][1].slot >= 0 && seats[0][1].slot >= 0;
}
function drawAll() {
    // Start Tag Duel only once both opponents and your partner are chosen.
    showButton();
    drawRules();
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

// The list's scrollbar, as in Kaiba Corporation (kaiba-tag): RightMonitor places one beside the list (npcListScroll, a
// CLIK ScrollBar) but hides it and never gives it to the list. Once both are built it is wired, and shown while the
// series has more characters than the list's rows.
var scrollWire = screen.createEmptyMovieClip("yo3ScrollWire", 52);
scrollWire.onEnterFrame = function () {
    var list = picker.npcList;
    var bar = picker.npcListScroll;
    if (list == undefined || bar == undefined || !list.initialized || !bar.initialized) {
        return;
    }
    if (list.scrollBar == undefined) {
        list.scrollBar = bar;
    }
    var rows = list.dataProvider.length;
    bar._visible = rows != undefined && rows > list.totalRenderers;
};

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
    // The picker's list covers the middle: the VS, the title and rules line, which show through its heading, and in 600
    // pixels the hint and the button, which its foot reaches.
    showMiddle(false);
    drawAll();
    slide(PICKER_Y);
}
function closePicker() {
    picking = undefined;
    drawAll();
    slide(HIDDEN_Y, function () {
        picker._visible = false;
        showMiddle(true);
    });
}
function showMiddle(shown) {
    vs._visible = shown;
    deco.logo._visible = shown;
    rules._visible = shown;
    hint._visible = shown;
    duel._visible = shown;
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
// opponents' pink, a dark outline and a soft white glow (Flash's own filters), with ?vs=font; else, as the owner's
// reference has it, the owner's VS picture.
var VS_ART = screen.vs != "font";
var vs = screen.createEmptyMovieClip("vs", 40);
if (VS_ART) {
    picture(vs, "art", 1, "vs", 512 - 80 * L.vsScale / 100, L.vsY - 44 * L.vsScale / 100, L.vsScale);
} else {
    vs.createTextField("t", 1, 362, L.vsY - 57, 300, 110);
    vs.t.embedFonts = true;
    vs.t.selectable = false;
    vs.t.html = true;
    vs.t.htmlText = "<p align=\"center\"><font face=\"$DefaultFont\" size=\"" + Math.round(96 * S) + "\"><b><i><font color=\"#7FD0F4\">V</font><font color=\"#F08A96\">S</font></i></b></font></p>";
    vs.filters = [new flash.filters.GlowFilter(0x05080C, 1, 6, 6, 8, 2), new flash.filters.GlowFilter(0xFFFFFF, 0.55, 18, 18, 2, 2)];
}

// The design's pieces around the seats (above the versus screen, under the picker): the title, the rules line, the
// teams' headers, each seat's order badge (1st: the leader, who opens for the team; 2nd: the partner) on its frame's top
// edge at the corner facing the centre, the YOU tag on your seat's top left corner, the partner links and the hint.
var deco = screen.createEmptyMovieClip("deco", 30);
picture(deco, "logo", 1, "tag-duel-logo", 512 - 210 * L.logoScale / 100, L.logoY, L.logoScale);
var rules = caption(deco, "rules", 2, L.rulesY, L.rulesSize, 0xF2F8FF, false, 2);
picture(deco, "header0", 3, "team-header-your", seatX(0) + 1, L.headerY);
picture(deco, "header1", 4, "team-header-opponents", seatX(1) + 1, L.headerY);
for (var side = 0; side < 2; side++) {
    var color = side == 0 ? CYAN : PINK;
    var fx = frameX(side);
    // The badge (the owner's reference) just under the frame's top edge, from 10 px inside its inner side out towards
    // the centre.
    var bx = side == 0 ? fx + (FRAME - 10) * S : fx - 62 * S;
    var by = 5 * S;
    for (var index = 0; index < 2; index++) {
        tint(picture(deco, "badge" + side + index, 10 + side * 2 + index, index == 0 ? "order-1st-neutral" : "order-2nd-neutral",
            bx, seatY(index) + by, 100 * S), color);
    }
    // One bracket, mirrored between teams: from under the 1st seat's deck plate (38 below the name plate, 32 high), at the
    // portrait's middle, to the top of the 2nd seat's badge, a square node at each attached end.
    var x0 = fx + FRAME * S / 2;
    var cx = bx + 36 * S;
    var y0 = nameY(0) + 38 + 32 + 1;
    var y1 = seatY(1) + by;
    var mid = Math.round((y0 + y1) / 2);
    var link = deco.createEmptyMovieClip("link" + side, 20 + side);
    link.lineStyle(2, color, 90);
    link.moveTo(x0, y0);
    link.lineTo(x0, mid);
    link.lineTo(cx, mid);
    link.lineTo(cx, y1);
    var joints = [[x0, y0], [cx, y1]];
    link.lineStyle();
    for (var j = 0; j < joints.length; j++) {
        link.beginFill(color, 100);
        link.moveTo(joints[j][0] - 3, joints[j][1] - 3);
        link.lineTo(joints[j][0] + 3, joints[j][1] - 3);
        link.lineTo(joints[j][0] + 3, joints[j][1] + 3);
        link.lineTo(joints[j][0] - 3, joints[j][1] + 3);
        link.endFill();
    }
}
// The YOU tag inside your frame's top left corner.
picture(deco, "you", 30, "you-tag", frameX(0) + 3 * S, seatY(0) + 1, 100 * S);
var hint = caption(deco, "hint", 31, L.hintY, L.hintSize, 0xE6F0FA, true);
hint.text = "Partners swap in on their team's turns.";
// The rules line: no clock against the computer, your own banlist (the characters' decks are never checked) and the LP.
function drawRules() {
    var name = banlistName(myBanlist);
    rules.text = "No time limit  ·  Your banlist: " + (name != "" ? name : "-") + "\n" + startLp + " LP";
    // Every line centred (the new format applies to the first only once the text has a line break).
    rules.setTextFormat(rules.getNewTextFormat());
}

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
// Start Tag Duel (the owner's button: its four pictures in one place, the one for the state shown), disabled until both
// opponents and your partner are chosen.
var duel = screen.createEmptyMovieClip("duel", 61);
var BUTTON_STATES = ["normal", "hover", "pressed", "disabled"];
duel._x = 512 - 128 * L.buttonScale / 100;
duel._y = L.buttonY;
duel._xscale = duel._yscale = L.buttonScale;
for (var b = 0; b < BUTTON_STATES.length; b++) {
    picture(duel, BUTTON_STATES[b], b + 1, "start-tag-duel-" + BUTTON_STATES[b], 0, 0);
}
// Its hit box: the face inside the canvas's margin, the same in every state.
duel.beginFill(0, 0);
duel.moveTo(8, 4);
duel.lineTo(248, 4);
duel.lineTo(248, 44);
duel.lineTo(8, 44);
duel.endFill();
function showButton() {
    var state = !ready() ? "disabled" : duel.down ? "pressed" : duel.over ? "hover" : "normal";
    for (var b = 0; b < BUTTON_STATES.length; b++) {
        duel[BUTTON_STATES[b]]._visible = BUTTON_STATES[b] == state;
    }
    duel.useHandCursor = ready();
}
duel.onRollOver = function () {
    this.over = true;
    if (ready()) {
        GD.call("playSE", ["SE_FOCUS"]);
    }
    showButton();
};
duel.onRollOut = function () {
    this.over = false;
    this.down = false;
    showButton();
};
duel.onPress = function () {
    this.down = true;
    showButton();
};
duel.onReleaseOutside = function () {
    this.over = false;
    this.down = false;
    showButton();
};
duel.onRelease = function () {
    this.down = false;
    showButton();
    var a = seats[1][0];
    var b = seats[1][1];
    var p = seats[0][1];
    if (a.slot < 0 || b.slot < 0 || p.slot < 0) {
        GD.call("playSE", ["SE_CANCEL"]);
        GD.call("setHelpText", ["Choose both opponents and your partner first."]);
        return;
    }
    GD.call("playSE", ["SE_DECIDE"]);
    // The seats saved, then Kaiba Corporation opens with the leader picked (tools/mod/tag-hall.h).
    // The names follow for the janken's strips (each partner under its leader's name).
    // Your deck's name last: the game's Select Deck after the talk starts on it and confirms it (the DLL).
    GD.call("YO3TagDuel", [chars[a.slot].ids[a.level], chars[b.slot].ids[b.level], chars[p.slot].ids[p.level], chars[a.slot].series,
        chars[a.slot].name, chars[b.slot].name, chars[p.slot].name, youDeck]);
};
showButton();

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
            // A fourth field: the copies your banlist allows (your own decks), else none limited.
            d[f[0]].push({row: Number(f[1]), fname: f[2], kin: f.length > 3 ? Number(f[3]) : 3});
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
        // (id, num, fname, kin, use): num the card's row (0 none; CardSelect shows it), kin the copies allowed (3 none
        // marked, 2 semi-limited, 1 limited, 0 forbidden), use 1.
        return f == undefined ? [i, 0, "", 3, 0] : [i, f.row, f.fname, f.kin, 1];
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
        // Not for a card under the banlists' list: the pointer is on the list, not the card.
        if (params[0] > 0 && !overBanlists()) {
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
        if (holder.yo3Loaded) {
            // Your decks again under another banlist: the deck shown is redrawn with its marks.
            holder.HolderUpDate(holder.selnum);
        } else {
            holder.loadMovie("deck_holder_d.swf");
        }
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
            holder.yo3Loaded = true;
            this.onEnterFrame = holdOpen;
        } else if (waited > 300) {
            delete this.onEnterFrame;
            closeDecks(-1);
        }
    };
    if (PREVIEW_DECKS_ONLY) {
        screen.yo3Decks(PREVIEW_DECKS);
    } else if (holderSeat.slot == YOU) {
        // Your own decks, from the game's deck store (the DLL: YO3TagMyDecks), answered as yo3Decks too, each card
        // marked by your banlist.
        GD.call("YO3TagMyDecks", [myBanlist]);
    } else {
        GD.call("YO3TagDecks", [holderSeat.slot]);
    }
}
// No time limit: the game's countdown (sprite 97, a clip with the counter tcnt, which picks the deck when _root.lastTime
// reaches 0) shows 0 over a full bar, and lastTime stays full so nothing is picked for you.
function holdOpen() {
    holder.lastTime = 30;
    // Its heading ("Deck Holder") names whose decks these are.
    for (var t in holder) {
        if (holder[t] instanceof TextField && holder[t]._y < 30 && holder[t].text != holderTitle) {
            holder[t].text = holderTitle;
        }
    }
    // The header right of the title holds the banlist's box (530-777: yours, or Unlimited for a character) and the
    // countdown's (778-1018).
    if (holder.mc_bg != undefined && holder.yo3Banlist == undefined) {
        holder.yo3Banlist = true;
        banlistBox();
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
            stopCountdown(c);
        }
        for (var j in c) {
            if (typeof c[j] == "movieclip" && c[j].tcnt != undefined) {
                stopCountdown(c[j]);
            }
        }
    }
}
// The banlist's box: its text (the holder's regName) names your banlist on your seat, which a click changes from a list
// below it (YO3TagBanlist: your own for duels against the computer from now, as Edit Deck's Change Regulations), and
// Unlimited on a character's, which can't be changed (their decks are never checked).
function banlistName(id) {
    for (var i = 0; i < banlists.length; i++) {
        if (banlists[i].id == id) {
            return banlists[i].name;
        }
    }
    return id == UNLIMITED ? "Unlimited" : "";
}
var BANLIST_ROWS = 12;
var BANLIST_ROW = 24;
var BANLIST_BAR = 16;
function banlistBox() {
    var yours = holderSeat.slot == YOU;
    holder.regName = banlistName(yours ? myBanlist : UNLIMITED);
    if (!yours || banlists.length == 0) {
        return;
    }
    var hit = holder.createEmptyMovieClip("yo3BanlistHit", 9010);
    hit.beginFill(0xFFFFFF, 0);
    hit.moveTo(530, 3);
    hit.lineTo(777, 3);
    hit.lineTo(777, 35);
    hit.lineTo(530, 35);
    hit.lineTo(530, 3);
    hit.endFill();
    hit.onRollOver = function () {
        this._parent.yo3BanlistHover._visible = true;
        gameCall.apply(_global.gfx.io.GameDelegate, ["setHelpText", ["Your banlist for duels against the computer: click to choose another."]]);
    };
    hit.onRollOut = hit.onReleaseOutside = function () {
        this._parent.yo3BanlistHover._visible = false;
        gameCall.apply(_global.gfx.io.GameDelegate, ["setHelpText", [""]]);
    };
    hit.onRelease = function () {
        gameCall.apply(_global.gfx.io.GameDelegate, ["playSE", ["SE_CURSOR"]]);
        if (holder.yo3BanlistList == undefined) {
            openBanlists();
        } else {
            holder.yo3BanlistList.removeMovieClip();
        }
    };
    var glow = holder.createEmptyMovieClip("yo3BanlistHover", 9009);
    glow.lineStyle(2, 0x66CCFF, 100);
    glow.moveTo(560, 6);
    glow.lineTo(774, 6);
    glow.lineTo(774, 32);
    glow.lineTo(560, 32);
    glow.lineTo(560, 6);
    glow._visible = false;
}
function banlistText(clip, name, x, y, w, text, color) {
    clip.createTextField(name, clip.getNextHighestDepth(), x, y, w, BANLIST_ROW);
    var t = clip[name];
    t.embedFonts = true;
    t.selectable = false;
    var f = new TextFormat();
    f.font = "$DefaultFont";
    f.size = 14;
    f.color = color;
    t.setNewTextFormat(f);
    t.text = text;
    return t;
}
function openBanlists() {
    var list = holder.createEmptyMovieClip("yo3BanlistList", 9020);
    list.first = 0;
    for (var i = 0; i < banlists.length; i++) {
        if (banlists[i].id == myBanlist) {
            list.first = clampFirst(i - Math.floor(BANLIST_ROWS / 2));
        }
    }
    drawBanlists(list);
    list.wheel = {onMouseWheel: function (delta) {
        scrollBanlists(delta > 0 ? -1 : 1);
    }};
    Mouse.addListener(list.wheel);
    // A press anywhere but the list or the box closes it, as a drop-down does (the box toggles it itself).
    list.press = {onMouseDown: function () {
        var l = holder.yo3BanlistList;
        if (l == undefined || overBanlists()) {
            return;
        }
        var x = holder._xmouse;
        var y = holder._ymouse;
        if (!(x >= 560 && x <= 774 && y >= 6 && y <= 32)) {
            l.removeMovieClip();
        }
    }, onMouseMove: function () {
        // The thumb follows the pointer while it is held, wherever the pointer goes.
        var l = holder.yo3BanlistList;
        if (l == undefined || l.drag == undefined) {
            return;
        }
        var step = l.drag.track / (banlists.length - BANLIST_ROWS);
        var first = clampFirst(l.drag.first + Math.round((holder._ymouse - l.drag.y) / step));
        if (first != l.first) {
            l.first = first;
            drawBanlists(l);
        }
    }, onMouseUp: function () {
        var l = holder.yo3BanlistList;
        if (l != undefined) {
            l.drag = undefined;
            l.repeat = undefined;
        }
    }};
    Mouse.addListener(list.press);
    // Escape closes it.
    list.keys = {onKeyDown: function () {
        if (Key.getCode() == Key.ESCAPE) {
            holder.yo3BanlistList.removeMovieClip();
        }
    }};
    Key.addListener(list.keys);
    // An arrow held down keeps scrolling: after a short wait, a row every other frame.
    list.onEnterFrame = function () {
        if (this.repeat == undefined) {
            return;
        }
        this.repeat.frames++;
        if (this.repeat.frames > 12 && this.repeat.frames % 2 == 0) {
            scrollBanlists(this.repeat.by);
        }
    };
    list.onUnload = function () {
        Mouse.removeListener(this.wheel);
        Mouse.removeListener(this.press);
        Key.removeListener(this.keys);
    };
}
function clampFirst(first) {
    return Math.max(0, Math.min(first, banlists.length - BANLIST_ROWS));
}
function scrollBanlists(by) {
    var l = holder.yo3BanlistList;
    if (l == undefined) {
        return;
    }
    var first = clampFirst(l.first + by);
    if (first != l.first) {
        l.first = first;
        drawBanlists(l);
    }
}
// The pointer is on the open banlists' list (its box as drawn: list.x0..x1, y0..y1 in the holder's coordinates).
function overBanlists() {
    var l = holder.yo3BanlistList;
    if (l == undefined) {
        return false;
    }
    var x = holder._xmouse;
    var y = holder._ymouse;
    return x >= l.x0 && x <= l.x1 && y >= l.y0 && y <= l.y1;
}
function box(clip, x0, y0, x1, y1, color, alpha) {
    clip.beginFill(color, alpha);
    clip.moveTo(x0, y0);
    clip.lineTo(x1, y0);
    clip.lineTo(x1, y1);
    clip.lineTo(x0, y1);
    clip.lineTo(x0, y0);
    clip.endFill();
}
function triangle(clip, cx, cy, up, color) {
    clip.beginFill(color, 100);
    clip.moveTo(cx - 4, cy + 2 * up);
    clip.lineTo(cx + 4, cy + 2 * up);
    clip.lineTo(cx, cy - 2 * up);
    clip.lineTo(cx - 4, cy + 2 * up);
    clip.endFill();
}
// A row's look: the current banlist filled and checked, the one under the pointer lit.
function paintRow(row) {
    var bg = row.bg;
    bg.clear();
    var mine = row.banlist.id == myBanlist;
    if (mine || row.hot) {
        box(bg, row.x0, row.y0, row.x1, row.y0 + BANLIST_ROW, row.hot ? 0x4AA8DD : 0x2A7FB0, row.hot ? 70 : 60);
    }
    row.t.textColor = row.hot || mine ? 0xFFFFFF : 0xCCE6FF;
    row.check._visible = mine;
}
// The list is built once (drawBanlists) and only refreshed as it scrolls (refreshBanlists): a button rebuilt while
// it is pressed loses the press, and a row rebuilt under the pointer its hover.
function drawBanlists(list) {
    if (list.built) {
        refreshBanlists(list);
        return;
    }
    list.built = true;
    var shown = Math.min(BANLIST_ROWS, banlists.length);
    var scrolls = banlists.length > BANLIST_ROWS;
    var x0 = 558;
    var x1 = 776;
    var y0 = 35;
    // Rows 3 pixels inside the 2-pixel border; the scrollbar, when there is more, along the right.
    var h = shown * BANLIST_ROW + 6;
    var top = y0 + 3;
    var bottom = top + shown * BANLIST_ROW;
    var bx1 = x1 - 3;
    var bx0 = bx1 - BANLIST_BAR;
    var rx1 = scrolls ? bx0 - 2 : x1 - 3;
    list.x0 = x0;
    list.x1 = x1;
    list.y0 = y0;
    list.y1 = y0 + h;
    list.shown = shown;
    list.lineStyle(2, 0x66CCFF, 100);
    // Opaque: the cards and the deck's counts behind it don't show through the names.
    list.beginFill(0x001A33, 100);
    list.moveTo(x0, y0);
    list.lineTo(x1, y0);
    list.lineTo(x1, y0 + h);
    list.lineTo(x0, y0 + h);
    list.lineTo(x0, y0);
    list.endFill();
    list.lineStyle();
    for (var r = 0; r < shown; r++) {
        var row = list.createEmptyMovieClip("row" + r, 10 + r);
        row.x0 = x0 + 3;
        row.x1 = rx1;
        row.y0 = top + r * BANLIST_ROW;
        row.createEmptyMovieClip("bg", 1);
        // The whole row takes the pointer, not only its text.
        box(row, row.x0, row.y0, row.x1, row.y0 + BANLIST_ROW, 0, 0);
        if (r > 0) {
            row.lineStyle(1, 0x1E4A6E, 100);
            row.moveTo(row.x0 + 4, row.y0);
            row.lineTo(row.x1 - 4, row.y0);
            row.lineStyle();
        }
        banlistText(row, "t", x0 + 10, row.y0 + 2, rx1 - x0 - 34, "", 0xCCE6FF);
        // A check mark at the row's end for the current banlist.
        var check = row.createEmptyMovieClip("check", 5);
        var cx = row.x1 - 16;
        var cy = row.y0 + BANLIST_ROW / 2;
        check.lineStyle(2, 0xFFFFFF, 100);
        check.moveTo(cx - 5, cy);
        check.lineTo(cx - 1, cy + 4);
        check.lineTo(cx + 6, cy - 4);
        row.onRollOver = function () {
            this.hot = true;
            paintRow(this);
        };
        row.onRollOut = row.onReleaseOutside = function () {
            this.hot = false;
            paintRow(this);
        };
        row.onRelease = function () {
            chooseBanlist(this.banlist.id);
        };
    }
    if (scrolls) {
        // The scrollbar: an arrow button at each end, the track between them and the thumb, its size the share shown.
        var bar = list.createEmptyMovieClip("bar", 100);
        box(bar, bx0, top, bx1, bottom, 0x0A2740, 100);
        var trackTop = top + BANLIST_BAR;
        var trackH = bottom - BANLIST_BAR - trackTop;
        var thumbH = Math.max(24, Math.round(trackH * BANLIST_ROWS / banlists.length));
        list.bar = {trackTop: trackTop, travel: trackH - thumbH};
        var track = bar.createEmptyMovieClip("track", 1);
        box(track, bx0, trackTop, bx1, trackTop + trackH, 0, 0);
        track.onPress = function () {
            // A page towards the pointer.
            var l = holder.yo3BanlistList;
            scrollBanlists(holder._ymouse < l.bar.trackTop + l.thumb._y ? 1 - BANLIST_ROWS : BANLIST_ROWS - 1);
        };
        var thumb = bar.createEmptyMovieClip("thumb", 2);
        thumb.paint = function (color) {
            this.clear();
            box(this, bx0 + 2, trackTop, bx1 - 2, trackTop + thumbH, color, 100);
        };
        thumb.paint(0x5AB4E6);
        list.thumb = thumb;
        thumb.onRollOver = function () {
            this.paint(0x8AD2FF);
        };
        thumb.onRollOut = function () {
            if (holder.yo3BanlistList.drag == undefined) {
                this.paint(0x5AB4E6);
            }
        };
        thumb.onPress = function () {
            var l = holder.yo3BanlistList;
            l.drag = {y: holder._ymouse, first: l.first, track: l.bar.travel};
            this.paint(0x9ADCFF);
        };
        thumb.onRelease = function () {
            this.paint(0x8AD2FF);
        };
        thumb.onReleaseOutside = function () {
            this.paint(0x5AB4E6);
        };
        list.arrows = [];
        var ends = [[top, -1], [bottom - BANLIST_BAR, 1]];
        for (var a = 0; a < 2; a++) {
            var btn = bar.createEmptyMovieClip("arrow" + a, 3 + a);
            var ay = ends[a][0];
            btn.by = ends[a][1];
            box(btn, bx0, ay, bx1, ay + BANLIST_BAR, 0x1F4F78, 100);
            btn.tri = btn.createEmptyMovieClip("tri", 1);
            btn.cx = (bx0 + bx1) / 2;
            btn.cy = ay + BANLIST_BAR / 2;
            btn.onPress = function () {
                scrollBanlists(this.by);
                holder.yo3BanlistList.repeat = {by: this.by, frames: 0};
            };
            btn.onRelease = btn.onReleaseOutside = function () {
                holder.yo3BanlistList.repeat = undefined;
            };
            list.arrows.push(btn);
        }
    }
    refreshBanlists(list);
}
function refreshBanlists(list) {
    for (var r = 0; r < list.shown; r++) {
        var row = list["row" + r];
        row.banlist = banlists[list.first + r];
        row.t.text = row.banlist.name;
        paintRow(row);
    }
    if (list.thumb == undefined) {
        return;
    }
    var last = banlists.length - BANLIST_ROWS;
    list.thumb._y = Math.round(list.bar.travel * list.first / last);
    for (var a = 0; a < 2; a++) {
        var btn = list.arrows[a];
        var enabled = btn.by < 0 ? list.first > 0 : list.first < last;
        btn.tri.clear();
        triangle(btn.tri, btn.cx, btn.cy, -btn.by, enabled ? 0xBFE8FF : 0x4F7A99);
    }
}
function chooseBanlist(id) {
    holder.yo3BanlistList.removeMovieClip();
    gameCall.apply(_global.gfx.io.GameDelegate, ["playSE", ["SE_DECIDE"]]);
    if (id == myBanlist) {
        return;
    }
    myBanlist = id;
    holder.regName = banlistName(id);
    drawRules();
    gameCall.apply(_global.gfx.io.GameDelegate, ["YO3TagBanlist", [id]]);
    // Your decks' marks under it.
    if (PREVIEW_DECKS_ONLY) {
        return;
    }
    gameCall.apply(_global.gfx.io.GameDelegate, ["YO3TagMyDecks", [id]]);
}
function stopCountdown(clock) {
    if (clock.yo3Stopped) {
        return;
    }
    clock.yo3Stopped = true;
    clock.onEnterFrame = function () {
        this.tcnt.number = 0;
        this.tbar.tbm._x = 0;
    };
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
