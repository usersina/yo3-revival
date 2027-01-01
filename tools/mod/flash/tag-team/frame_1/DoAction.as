// The tag duel lobby (#97): the Tag Duel Hall's screen, put together from the game's own parts. This script is the whole timeline of a movie made on the
// player's machine from the game's own kaiba_main.swf (yo3_data::swf::with_timeline): its definitions, exports and
// classes stay, so Kaiba Corporation's character list is ours to place. The stage is the duel's versus screen
// (duel_janken.swf, loaded beside it: its background, portrait frames and name and deck plates), the Blue team on the
// left in cyan, the Red team on the right in pink, the same for everyone in the lobby: the word YOU moves, not the teams.
// Its title plate, team bars, buttons, dialogs and scroll bar are the kit's (shared/dialog.as, tools/mod/flash_kit.py),
// its LP the janken timer's digits, its stars Kaiba Corporation's, the swords between the teams the Championship's; what a
// thing does is said on the game's help line, as everywhere in the game.
// The map's movie (tag-hall) opens it (yo3_tag_team.swf) and passes on what the server tells (yo3Room,
// yo3Note, yo3Closed: crates/yo3-server/src/front/tag_lobby.rs says the words); every action here is asked of the
// server (ask), and the screen changes when it tells the room as it is then.
//
// The roster comes from the server through the connection DLL (YO3TagRoster: the lines of crates/yo3-server/src/tag.rs);
// outside the game (tools/mod/preview-flash.sh) the preview's own lines below stand in.
var screen = this;
var GD = _global.gfx.io.GameDelegate;
#include "shared/words.as"
#include "shared/npc-names.as"
var PREVIEW = "120|0|0|0|Yami Yugi|Dark Magic Attack\n121|0|1|0|Yami Yugi|The Reign of the Dark Magician Girl\n122|0|2|0|Yami Yugi|The Pharaoh's Deck\n"
    + "123|1|0|0|Seto Kaiba|Kaiba Corporation\n124|1|1|0|Seto Kaiba|Blue-Eyes Rampage\n125|1|2|0|Seto Kaiba|Ultimate Dragon\n"
    + "126|2|0|0|Joey Wheeler|Red-Eyes Gamble\n127|2|1|0|Joey Wheeler|Flame Swordsman\n128|2|2|0|Joey Wheeler|The Gambler\n"
    + "129|3|0|0|Mai Valentine|Harpie Ladies\n130|3|1|0|Mai Valentine|Amazoness\n131|3|2|0|Mai Valentine|Cyber Harpie\n"
    + "213|31|0|0|Weevil Underwood|Insect Swarm\n214|31|1|0|Weevil Underwood|Insect Queen's Hive\n215|31|2|0|Weevil Underwood|Parasite Paracide\n"
    + "216|32|0|0|Rex Raptor|Dinosaur Kingdom\n217|32|1|0|Rex Raptor|Jurassic Rage\n218|32|2|0|Rex Raptor|Black Tyranno\n"
    + "180|20|0|2|Jack Atlas|King of Turbo Duels\n181|20|1|2|Jack Atlas|Red Dragon Archfiend\n182|20|2|2|Jack Atlas|Scarlight\n"
    + "150|10|0|1|Jaden Yuki|Elemental HERO\n151|10|1|1|Jaden Yuki|Neos\n152|10|2|1|Jaden Yuki|Evil HERO\n"
    + "pair|31|32\npair|3|2\nchoice|121|125|129\nyou|TestPlayer1\n"
    + "turn|180\nbanlist|3|Unlimited\nbanlist|4|Traditional\nbanlist|19|Season 15\nbanlist|20|Season 16\nmine|20\nlp|8000\n";

// The roster: each character (slot) with its name, series and three decks (NPC ids and titles); the anime pairs.
var chars = {};
var order = [];
var pairs = [];
var youName = tr("You");
// Your deck: the name of one of your own decks (the game's deck store, through the DLL), the game's own last choice
// (cursor_deck_name, the roster's `mydeck` line) until you pick another.
var youDeck = "";
// The banlists you may pick for duels against the computer ({id, name}, the roster's `banlist` lines) and yours now
// (`mine`): your seat's Select Deck shows it and picks another; the characters' decks are never checked.
var banlists = [];
var myBanlist = 0;
var UNLIMITED = 3;
// Each player's LP at the start (the roster's `lp`: the server's start-lp), for the rules line.
var startLp = 8000;
// A turn's seconds in a duel among people (`turn`).
var turnSeconds = 0;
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
        } else if (f[0] == "turn") {
            turnSeconds = Number(f[1]);
        } else if (f[0] == "choice") {
            // The server puts the saved team in a new lobby itself.
        } else if (f.length >= 6) {
            var slot = Number(f[1]);
            if (chars[slot] == undefined) {
                chars[slot] = {slot: slot, name: npcName(slot, f[4]), series: Number(f[3]), ids: [], titles: []};
                order.push(slot);
            }
            chars[slot].ids[Number(f[2])] = Number(f[0]);
            chars[slot].titles[Number(f[2])] = f[5];
        }
    }
}
// The character and deck an NPC id is.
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
screen.yo3Roster = function (text) {
    setRoster(text);
    readRoom();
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
// The DLL's answer to YO3TagDuel: a text says why not, none that Kaiba Corporation opens for the duel.
screen.yo3Saved = function (text) {
    if (text != "") {
        started = false;
        screen.yo3Note(text);
        return;
    }
    closeScreen();
};
// This screen's end; the lobby itself stays (Back leaves it first).
function closeScreen() {
    if (holder != undefined) {
        closeDecks(-1);
    }
    GD.call("YO3TagShown", [false]);
    _root.yo3TeamOpen = false;
    screen.unloadMovie();
}

// The stage: the versus screen at its first frame, without its own timer, hands, frames and plates.
var stage = screen.createEmptyMovieClip("stage", 1);
stage.loadMovie("duel_janken.swf");
// Its own portrait frames (playerFlame0 cyan, playerFlame1 pink) are copied for the four seats, then hidden.
var hide = ["timeCounter", "yourHand", "myHand", "playerFlame0", "playerFlame1", "playerName0", "playerName1", "deckName0", "deckName1"];

// The seats: [side 0 Blue | 1 Red][0 | 1], the server's 0-3. `slot` is a character's, or YOU, a PERSON, INVITED (kept
// for `name`, who was asked) or EMPTY.
var YOU = -1;
var EMPTY = -2;
var PERSON = -3;
var INVITED = -4;
var seats = [[{slot: EMPTY}, {slot: EMPTY}], [{slot: EMPTY}, {slot: EMPTY}]];
var room = undefined;
var picking = undefined;
var FRAME = 126;
// The 1024x600 frame (Options -> Screen): the map's setH600 moved its menu to y 38 (main.swf), and this screen, loaded
// into the map, lays out in 600 pixels: the title, portraits and button smaller, the seats closer together (the name and
// deck plates keep their size: a scaled plate cuts its text off). (The preview: ?h600=1.)
var H600 = _root.bg_menu._y == 38 || screen.h600 == "1";
var HEIGHT = H600 ? 600 : 768;
// The layout: the title plate at the top left as on the game's screens, beside the map's emblem, then Back; the lobby's
// terms at the top of the middle; each team's bar over its seats (portrait, name and deck plates: 204 px at 100%); the LP
// and the swords in the middle; the status line and the main button between the lower seats, above the bottom bar (y 668;
// in 600 pixels the folded chat's tabs, y 545, and the seats stand below the map's clock, whose disc ends at y 108). S: the portraits' scale.
var S = H600 ? 0.8 : 1.12;
var L = H600
    ? {termY: 62, headerY: 98, seatY: [136, 348], hintY: 414, hintSize: 14, buttonY: 462, vsY: 262, vsScale: 80, digit: 0.75}
    : {termY: 84, headerY: 84, seatY: [122, 388], hintY: 490, hintSize: 16, buttonY: 552, vsY: 330, vsScale: 100, digit: 1};
// The game's own windows stay (its info window with the players, friends and news, and its chat): they fold to their tabs
// while the lobby is up (the DLL: YO3TagShown), a click opens them over it. Players are invited there, in Player
// Information (flash/present-send).
var CX = 512;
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
    parent.createTextField(name, depth, CX - 220, y, 440, (size + 6) * (lines == undefined ? 1 : lines) + 4);
    var t = parent[name];
    t.embedFonts = true;
    t.selectable = false;
    var f = new TextFormat();
    f.font = "$DefaultFont";
    f.size = size;
    f.color = color;
    f.align = "center";
    f.italic = italic == true;
    t.multiline = t.wordWrap = lines > 1;
    t.setNewTextFormat(f);
    t.filters = [new flash.filters.GlowFilter(0x05080C, 1, 3, 3, 6, 2)];
    return t;
}

// The lobby's people whose faces are there: {avatar, file}, `file` + side (0 Blue) + expression a texture's name.
var avatars = [];
screen.yo3Faces = function (text) {
    avatars = [];
    var lines = text == undefined ? [] : text.split("\n");
    for (var i = 0; i < lines.length; i++) {
        var f = lines[i].split("|");
        if (f.length == 2) {
            avatars.push({avatar: f[0], file: f[1]});
        }
    }
    drawAll();
};
// The avatar's face as its side shows it, or undefined.
function faceOf(avatar, side) {
    for (var i = 0; i < avatars.length; i++) {
        if (avatar != undefined && avatar != "" && avatars[i].avatar == avatar) {
            return "img://" + avatars[i].file + side + "0";
        }
    }
    return undefined;
}
// A seat's portrait: the one the duel shows for them (its cockpit's 128 square face): a character's
// `data/face/np<slot>f0.png`; a person's their avatar's, once the game has rendered it (the DLL: tag-faces.h; img:// of a
// texture that isn't there breaks this movie, so only when it says so), the owner's silhouette until then; in a clip above the frame, masked to the
// frame's inside (the mask is on the clip, which loading leaves alone).
function pad3(n) {
    return (n < 10 ? "00" : (n < 100 ? "0" : "")) + n;
}
// `mirror`: a Blue character looks right, at the Red team (the game's faces all look left), as it does in the duel.
function portrait(name, depth, x, y, slot, mirror, avatar) {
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
    if ((slot == YOU || slot == PERSON) && avatar == undefined) {
        // The silhouette (110 px) centred in the frame.
        picture(face, "pic", 1, "you-silhouette", (FRAME - 110) / 2, (FRAME - 110) / 2);
    } else if (slot >= 0 || avatar != undefined) {
        var pic = face.createEmptyMovieClip("pic", 1);
        pic._x = 4;
        pic._y = 4;
        pic._xscale = pic._yscale = 100 * (FRAME - 8) / 128;
        if (mirror && avatar == undefined) {
            pic._xscale = -pic._xscale;
            pic._x = FRAME - 4;
        }
        // The mask is set once the picture has loaded: one set before a load does not survive it.
        var loader = new MovieClipLoader();
        loader.addListener({onLoadInit: function (target) {
            mask._visible = true;
            target.setMask(mask);
        }});
        loader.loadClip(avatar != undefined ? avatar : "../face/np" + pad3(slot) + "f0.png", pic);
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
    // The seat being picked for is bright while the picker is open; the others a little dimmed.
    var lit = picking == undefined || (picking[0] == side && picking[1] == index);
    // Drawn again only when something of it changed: a picture loaded anew flickers.
    var look = [seat.line, seat.slot, youDeck, order.length, lit, isHost(), room.phase, faceOf(seat.avatar, side)].join("/");
    if (look == drawn[side * 2 + index]) {
        return;
    }
    drawn[side * 2 + index] = look;
    var name = "seat" + side + index;
    var x = seatX(side);
    var y = seatY(index);
    var fx = frameX(side);
    var open = room.phase == "open";
    var c = seat.slot >= 0 ? chars[seat.slot] : undefined;
    var face = portrait(name, 1300 + side * 20 + index * 4, fx, y, seat.slot, side == 0, faceOf(seat.avatar, side));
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
    var label = c ? c.name : seat.name;
    var title = c ? c.titles[seat.level] : "";
    if (seat.slot == YOU) {
        title = youDeck != "" ? youDeck : tr("Choose your deck");
    } else if (seat.slot == PERSON) {
        title = seat.deck == "" ? tr("Choosing a deck...") : seat.deck == "-" ? tr("Deck chosen") : seat.deck;
    } else if (seat.slot == INVITED) {
        title = tr("Asked to join...");
    } else if (seat.slot == EMPTY) {
        label = tr("Empty seat");
    }
    setPlate(plate, label);
    setPlate(deck, title);
    deck._visible = seat.slot != EMPTY;
    frame._alpha = !lit ? 60 : seat.slot == EMPTY || seat.slot == INVITED || seat.state == "away" ? 55 : 100;
    face._alpha = seat.slot == INVITED || seat.state == "away" ? 45 : 100;
    plate._alpha = seat.slot == EMPTY ? 55 : 100;
    deco["badge" + side + index + "a"]._visible = seat.leads && seat.slot != EMPTY;
    deco["badge" + side + index + "b"]._visible = !seat.leads && seat.slot != EMPTY;
    // Your deck, or (the host) a computer's: the game's Select Deck.
    if (open && (seat.slot == YOU || c && isHost())) {
        deck.onRelease = function () {
            if (picking == undefined && holder == undefined) {
                openDecks(side, index);
            }
        };
        help(deck, seat.slot == YOU ? chooseHelp() : tr("Choose this computer's level by its deck."));
    }
    drawActions(side, index, open);
}
// Beside a seat's portrait: whether it leads its team (1st) or is its partner (2nd), whose it is, a person's level or a
// computer's by Kaiba Corporation's stars, and under them what one can do there, as the game's row buttons; across the
// portrait's foot how it stands (READY). Pointing at a move marks both seats (showMove).
function chooseHelp() {
    return isHost() ? tr("Choose your deck and the banlist.") : tr("Choose your deck.");
}
function drawActions(side, index, open) {
    var seat = seats[side][index];
    var n = side * 2 + index;
    var a = actions.createEmptyMovieClip("seat" + n, 1 + n);
    var F = FRAME * S;
    var px = frameX(side);
    var y = seatY(index);
    var color = side == 0 ? CYAN : PINK;
    // The column beside the portrait, towards the centre.
    var cw = PLATE - F - 8;
    var cx = side == 0 ? px + F + 8 : px - 8 - cw;
    var align = side == 0 ? "left" : "right";
    var rowY = Math.round(32 * S) + 6;
    var words = function (name, d, at, size, text) {
        var t = dialogText(a, name, d, cx, y + at, cw, size + 9, size, "#FFFFFF", text, align);
        t.filters = [new flash.filters.GlowFilter(0x05080C, 1, 3, 3, 6, 2)];
        return fitLine(t, size);
    };
    // Each new face on a seat flashes in.
    var who = [seat.slot, seat.slot < 0 ? seat.name : ""].join("/");
    if (faces[n] != undefined && faces[n] != who) {
        flashSeat(a, px, y, F);
    }
    faces[n] = who;
    var marks = a.createEmptyMovieClip("marks", 5);
    if (seat.slot >= 0) {
        // The computer's level, 1 to 3: each has a deck of its own. For the host a selector on the game's metal button: a star
        // sets the level (the server answers with the seat's new deck), and pointed at shows that level's deck on the plate.
        var c = chars[seat.slot];
        var setsLevel = open && isHost() && picking == undefined;
        var deckPlate = seatsLayer["seat" + side + index + "deck"];
        var stars = a.createEmptyMovieClip("stars", 3);
        var sw = 92;
        stars._x = side == 0 ? cx - 1 : cx + cw + 1 - sw;
        stars._y = y + rowY - (H600 ? 1 : 4);
        if (setsLevel) {
            bar(stars, "icon", 1, 0, 0, sw, 20, 20);
        }
        var lit = stars.createEmptyMovieClip("lit", 5);
        var light = function (level, bright) {
            lit.clear();
            for (var i = 0; i < 3; i++) {
                sign(lit, "star", 22 + i * 24, 15.5, 19, i > level ? 0x46526E : bright ? 0xFFF3B0 : 0xFFD24A);
            }
        };
        light(seat.level, false);
        for (var st = 0; setsLevel && st < 3; st++) {
            if (c.ids[st] == undefined) {
                continue;
            }
            var star = stars.createEmptyMovieClip("star" + st, 20 + st);
            rect(star, 10 + st * 24, 2, 24, 28, 0, 0);
            star.level = st;
            star.onRollOver = function () {
                GD.call("playSE", ["SE_FOCUS"]);
                light(this.level, true);
                setPlate(deckPlate, c.titles[this.level]);
                GD.call("setHelpText", [this.level == seat.level ? tr("Level {0} (now): {1}.", this.level + 1, c.titles[this.level]) : tr("Level {0}: {1}.", this.level + 1, c.titles[this.level])]);
            };
            star.onRollOut = star.onDragOut = function () {
                light(seat.level, false);
                setPlate(deckPlate, c.titles[seat.level]);
                GD.call("setHelpText", [""]);
            };
            star.onRelease = function () {
                GD.call("setHelpText", [""]);
                if (this.level != seat.level) {
                    GD.call("playSE", ["SE_DECIDE"]);
                    ask("npc|" + n + "|" + c.ids[this.level]);
                }
            };
        }
        chip(a, side, px, y, F, "robot", 2, SIGN, tr("{0}, played by the computer.", seat.name));
    } else if (seat.lv != undefined) {
        words("level", 2, rowY, H600 ? 13 : 15, "<b>" + tr("LV {0}", seat.lv) + "</b>");
        if (room.host == n) {
            chip(a, side, px, y, F, "crown", 3, 0xFFD24A, seat.slot == YOU ? tr("You host this lobby: the seats, the banlist and the start.") : tr("{0} hosts this lobby: the seats, the banlist and the start.", seat.name));
        }
        if (seat.state == "away") {
            sign(marks, "moon", px + F / 2, y + F / 2, 46 * S, 0xFFC874);
        } else if (seat.ask == "out") {
            // Asked to swap places: until they answer.
            sign(marks, "swap", px + F / 2, y + F / 2, 54 * S, 0xFFE08A);
        } else if (seat.state == "ready" && room.host != n) {
            band(a, px, y, F, 2, "check", tr("READY"));
        } else if (room.host != n && open) {
            band(a, px, y, F, 4, "clock", "");
        }
    } else if (seat.slot == INVITED) {
        sign(marks, "mail", px + F / 2, y + F / 2, 54 * S, 0xFFE08A);
    }
    if (picking != undefined || !open) {
        return;
    }
    // The buttons stand in a row at the portrait's foot, from it towards the centre.
    var made = 0;
    var button = function (glyph, help, act, move, plus) {
        var bx = side == 0 ? px + F + 7 + made * 42 : px - 47 - made * 42;
        var b = iconButton(a, "button" + made, 10 + made, bx, y + F - 33, glyph, pressed(act), help, plus);
        if (move) {
            moves(b, n);
        }
        made++;
    };
    var sit = function () {
        ask("sit|" + n);
    };
    if (seat.slot == EMPTY) {
        var free = a.createEmptyMovieClip("sit", 8);
        // An empty seat breathes: it can be taken. Pointed at, you are seen there already.
        var on = false;
        var paint = function () {
            free.clear();
            rect(free, px + 5 * S, y + 5 * S, F - 10 * S, F - 10 * S, color, on ? 30 : 10);
            icon(free, "person", px + F / 2, y + F / 2 + (on ? 0 : 10 * S), (on ? 84 : 60) * S, on ? 0xFFFFFF : color, on ? 90 : 28);
            if (!on) {
                icon(free, "sit", px + F / 2, y + 28 * S, 26 * S, 0xFFFFFF, 90);
            }
        };
        paint();
        var beat = 0;
        free.onEnterFrame = function () {
            beat += 0.1;
            this._alpha = on ? 100 : 78 + 22 * Math.sin(beat);
        };
        free.onRollOver = function () {
            on = true;
            paint();
            GD.call("playSE", ["SE_FOCUS"]);
            GD.call("setHelpText", [side == 0 ? tr("Sit here, on the Blue team.") : tr("Sit here, on the Red team.")]);
        };
        free.onRollOut = free.onDragOut = function () {
            on = false;
            paint();
            GD.call("setHelpText", [""]);
        };
        free.onRelease = function () {
            this.onRollOut();
            GD.call("playSE", ["SE_DECIDE"]);
            sit();
        };
        if (isHost()) {
            button("robot", tr("Add a computer: pick a character of the game to play here."), function () {
                openPicker(side, index);
            }, false, true);
        }
    } else if (seat.slot == YOU) {
        button("cards", chooseHelp(), function () {
            openDecks(side, index);
        });
    } else if (seat.slot >= 0) {
        button("swap", tr("Swap places: you sit here; {0} takes your seat, with its deck.", seat.name), sit, true);
        if (isHost()) {
            button("change", tr("Pick another character for the computer to play here."), function () {
                openPicker(side, index);
            });
        }
    } else if (seat.slot == PERSON && seat.state != "away") {
        if (seat.ask == "out") {
            button("undo", tr("You asked {0} to swap places. Take it back.", seat.name), sit);
        } else {
            button("swap", tr("Swap places: {0} is asked first; then you change places.", seat.name), sit, true);
        }
    }
    if (isHost() && seat.slot != YOU && seat.slot != EMPTY) {
        button("remove", seat.slot >= 0 ? tr("Take the computer out: the seat is empty again.") : seat.slot == INVITED ? tr("Take the invitation back.") : tr("Take {0} out of the lobby.", seat.name), function () {
            if (seat.slot == PERSON) {
                question(tr("Tag Duel"), tr("Take {0} out of the lobby?", escapeHtml(seat.name)), "", tr("Take out"), tr("Cancel"), function () {
                    ask("clear|" + n);
                });
            } else {
                ask("clear|" + n);
            }
        });
    }
}
function pressed(act) {
    return function () {
        GD.call("playSE", ["SE_CURSOR"]);
        actions.move.removeMovieClip();
        act();
    };
}
// A button that moves you to seat `n` marks both seats while it is pointed at.
function moves(b, n) {
    var over = b.onRollOver;
    var out = b.onRollOut;
    b.onRollOver = function () {
        over.apply(this);
        showMove(n);
    };
    b.onRollOut = b.onDragOut = b.onReleaseOutside = function () {
        out.apply(this);
        actions.move.removeMovieClip();
    };
    b.onUnload = function () {
        actions.move.removeMovieClip();
    };
}
var faces = [];
function flashSeat(a, x, y, F) {
    var f = a.createEmptyMovieClip("flash", 30);
    rect(f, x, y, F, F, 0xFFFFFF, 100);
    f._alpha = 85;
    f.onEnterFrame = function () {
        this._alpha -= 6;
        if (this._alpha <= 0) {
            this.removeMovieClip();
        }
    };
}
// A sign on the portrait's lower outer corner, on the game's small octagon (`f`: its colour); `said` on the help line.
function chip(a, side, x, y, F, glyph, f, colour, said) {
    var c = a.createEmptyMovieClip("chip", 7);
    var k = 1.35;
    c._x = (side == 0 ? x : x + F) - 12 * k;
    c._y = y + F - 17 * k;
    var o = piece(c, "sign", 1, 0, 0);
    o._xscale = o._yscale = 100 * k;
    o.gotoAndStop(f);
    sign(c.createEmptyMovieClip("mark", 2), glyph, 11.5 * k, 9 * k, 17, colour);
    c.useHandCursor = false;
    c.onRollOver = function () {
        GD.call("setHelpText", [said]);
    };
    c.onRollOut = c.onDragOut = function () {
        GD.call("setHelpText", [""]);
    };
}
// A band across the portrait's foot, right of the sign's corner: the middle of the game's list button in the state `f`,
// a sign and a word.
function band(a, x, y, F, f, glyph, text) {
    var b = a.createEmptyMovieClip("band", 6);
    var h = H600 ? 20 : 24;
    var top = y + F - h - 4 * S;
    piece(b, "row2", 1, x + 4 * S, top, F - 8 * S, h).gotoAndStop(f);
    var mark = b.createEmptyMovieClip("mark", 4);
    if (text == "") {
        sign(mark, glyph, x + F / 2, top + h / 2, h - 7, 0xC4CCD8);
        return;
    }
    var size = H600 ? 12 : 15;
    var t = dialogText(b, "t", 5, x, top + (H600 ? 0 : 1), F, 26, size, "#FFFFFF", "<b>" + text + "</b>");
    t.filters = [new flash.filters.GlowFilter(0x05080C, 1, 3, 3, 4, 2)];
    // Another language's word may be longer.
    t.wordWrap = false;
    var smaller = new TextFormat();
    while (t.textWidth + size + 6 > F - 10 * S && size > 8) {
        size--;
        smaller.size = size;
        t.setTextFormat(smaller);
        t._y += 0.7;
    }
    var ww = t.textWidth + size + 6;
    t._x = x + (F - ww) / 2 + size + 4;
    sign(mark, glyph, x + (F - ww) / 2 + size / 2, top + h / 2, size + 1, 0xFFFFFF);
}
// Who would sit where: your seat and seat `n`, both marked.
function showMove(n) {
    var m = actions.createEmptyMovieClip("move", 50);
    var both = [room.mine, n];
    for (var i = 0; i < 2; i++) {
        var x = frameX(both[i] >> 1);
        var y = seatY(both[i] & 1);
        var F = FRAME * S;
        m.lineStyle(3, 0xFFFFFF, 100);
        rect(m, x, y, F, F, 0xFFFFFF, 22);
        m.lineStyle();
        sign(m, "swap", x + F / 2, y + F / 2, 58 * S, 0xFFFFFF);
    }
    var beat = 0;
    m.onEnterFrame = function () {
        beat += 0.18;
        this._alpha = 75 + 25 * Math.sin(beat);
    };
}
function help(clip, text) {
    clip.onRollOver = function () {
        GD.call("playSE", ["SE_FOCUS"]);
        GD.call("setHelpText", [text]);
    };
    clip.onRollOut = clip.onDragOut = function () {
        GD.call("setHelpText", [""]);
    };
}

// The seats' layer: a clip of the loaded versus screen (its exports attach only inside it), made once it has loaded.
var seatsLayer;
var drawn = [];
function drawAll() {
    if (room == undefined) {
        return;
    }
    showButton();
    drawRules();
    drawHint();
    deco.you._visible = true;
    deco.you._x = frameX(room.mine >> 1) + 3 * S;
    deco.you._y = seatY(room.mine & 1) + 1;
    if (seatsLayer == undefined) {
        return;
    }
    for (var s = 0; s < 2; s++) {
        for (var i = 0; i < 2; i++) {
            drawSeat(s, i);
        }
    }
}

// What the server tells: the lobby as it is (lines of `|`-separated words).
function ask(words) {
    GD.call("YO3TagAsk", [words]);
}
function isHost() {
    return room != undefined && room.host == room.mine;
}
// Whether someone was invited and hasn't answered.
function asked() {
    for (var i = 0; i < 4; i++) {
        if (seats[i >> 1][i & 1].slot == INVITED) {
            return true;
        }
    }
    return false;
}
function people() {
    var n = 0;
    for (var i = 0; i < 4; i++) {
        var slot = seats[i >> 1][i & 1].slot;
        n += slot == YOU || slot == PERSON ? 1 : 0;
    }
    return n;
}
function taken() {
    var n = 0;
    for (var i = 0; i < 4; i++) {
        var slot = seats[i >> 1][i & 1].slot;
        n += slot == EMPTY || slot == INVITED ? 0 : 1;
    }
    return n;
}
var roomText = undefined;
// The deck's name as told to the server, and whether this game was told to take the match.
var toldDeck = undefined;
var going = false;
var started = false;
screen.yo3Room = function (text) {
    roomText = text;
    readRoom();
};
function readRoom() {
    // The roster first: it names the characters.
    if (roomText == undefined || order.length == 0) {
        return;
    }
    var lines = roomText.split("\n");
    var f = lines[0].split("|");
    var before = room;
    room = {id: f[1], phase: f[2], host: Number(f[3]), mine: Number(f[4]), open: f[5] == "1", banlist: Number(f[6]), lp: [Number(f[7]), Number(f[8])], cards: f[9] != "0"};
    f = lines[1].split("|");
    room.can = f[1] == "1";
    room.status = f[2];
    for (var i = 2; i < lines.length; i++) {
        f = lines[i].split("|");
        if (f[0] != "seat") {
            continue;
        }
        var n = Number(f[1]);
        var seat = {slot: EMPTY, level: 0, name: "", state: "", line: lines[i], leads: f[2] == "1"};
        if (f[3] == "npc") {
            var who = seatOf(Number(f[4]));
            seat.slot = who.slot;
            seat.level = who.level;
            seat.name = npcName(seat.slot, f[5]);
        } else if (f[3] == "invited") {
            seat.slot = INVITED;
            seat.name = f[4];
        } else if (f[3] == "person") {
            seat.slot = n == room.mine ? YOU : PERSON;
            seat.name = f[4];
            seat.lv = f[5];
            seat.state = f[6];
            seat.deck = f[7];
            seat.ask = f[8];
            seat.avatar = f[10];
        }
        seats[n >> 1][n & 1] = seat;
    }
    myBanlist = room.banlist;
    if (before.id != room.id) {
        toldDeck = undefined;
    }
    tellDeck();
    // What was open for a seat that isn't that any more, or for a lobby about to duel, closes.
    var stays = room.phase == "open";
    if (picking != undefined && (!stays || !isHost() || seats[picking[0]][picking[1]].slot < 0 && seats[picking[0]][picking[1]].slot != EMPTY)) {
        closePicker();
    }
    if (holder != undefined && (!stays || holderSeat.slot >= 0 && (!isHost() || seats[holderAt[0]][holderAt[1]].slot != holderSeat.slot))) {
        closeDecks(-1);
    }
    if (!stays) {
        closeQuestion();
    }
    if (room.phase == "starting" && !going) {
        // Every game takes the match, then says so (the DLL: YO3TagGo).
        going = true;
        GD.call("playSE", ["SE_DECIDE"]);
        GD.call("YO3TagGo", [youDeck]);
    } else if (room.phase == "open" && going) {
        going = false;
        GD.call("YO3TagStop", []);
    }
    askedToSwap();
    drawAll();
}
function tellDeck() {
    if (youDeck != toldDeck && room.phase == "open") {
        toldDeck = youDeck;
        ask("deck|" + youDeck);
    }
}
// Someone asks to swap places: their question stays until it is answered or taken back.
var asker = undefined;
function askedToSwap() {
    var from = undefined;
    for (var i = 0; i < 4 && from == undefined; i++) {
        if (seats[i >> 1][i & 1].ask == "in") {
            from = i;
        }
    }
    if (from == undefined) {
        if (asker != undefined) {
            asker = undefined;
            closeQuestion();
        }
        return;
    }
    var name = seats[from >> 1][from & 1].name;
    if (asker == name || holder != undefined) {
        return;
    }
    asker = name;
    GD.call("playSE", ["SE_DECIDE"]);
    question(tr("Swap places"), tr("{0} asks to swap places with you.", escapeHtml(name)), from < 2 ? tr("You would play on the Blue team.") : tr("You would play on the Red team."),
        tr("Swap"), tr("Stay here"), function () {
            asker = undefined;
            ask("swap|yes");
        }, function () {
            asker = undefined;
            ask("swap|no");
        });
}
// A question in a dialog: one line, a quieter one, two buttons.
function question(title, text, more, yes, no, onYes, onNo) {
    closeQuestion();
    var done = function (act) {
        return function () {
            closeQuestion();
            GD.call("playSE", [act == onYes ? "SE_DECIDE" : "SE_CANCEL"]);
            act();
        };
    };
    var note = openDialog(screen, "askDialog", 90, title, 400, 96, [{label: yes, act: done(onYes)}, {label: no, act: done(onNo)}], done(onNo));
    var ww = note.x1 - note.x0 - 20;
    fitLine(dialogText(note, "text", 60, note.x0 + 10, note.y0 + (more == "" ? 34 : 20), ww, 26, 16, "#000000", text, "center"), 16);
    fitLine(dialogText(note, "more", 61, note.x0 + 10, note.y0 + 50, ww, 26, 16, "#000000", more, "center"), 16);
}
function closeQuestion() {
    screen.askDialog.removeMovieClip();
}
// Why something wasn't done: in the status line's place for a while, or on the game's help line while the character list
// or a deck screen covers it.
var noteHelp = false;
var noteText = undefined;
var noteAt = 0;
screen.yo3Note = function (text) {
    noteText = text;
    noteAt = getTimer();
    if (picking != undefined || holder != undefined) {
        noteHelp = true;
        GD.call("setHelpText", [text]);
    }
    drawHint();
};
// Out of the lobby (taken out, or it is gone): back to the map.
screen.yo3Closed = function () {
    closeScreen();
};

#include "shared/dialog.as"
#include "shared/icons.as"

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
// Its rows' help is the lobby's, not Kaiba Corporation's (which tells of a "regulation Duel" and a right click), and a way
// out beside its heading; Escape and a click outside it close it too.
var PICK_HELP = tr("Click a character: the computer plays them here.");
picker.itemRollOver_npcList = function (event) {
    GD.call("setHelpText", [PICK_HELP]);
};
gameButton(picker, "pill", "yo3Cancel", 9000, 292, 14, 96, tr("Cancel"), function () {
    GD.call("playSE", ["SE_CANCEL"]);
    closePicker();
});
var pickerKeys = {onKeyDown: function () {
    if (Key.getCode() == Key.ESCAPE && picking != undefined) {
        closePicker();
    }
}};
Key.addListener(pickerKeys);
screen.onUnload = function () {
    Key.removeListener(pickerKeys);
};
// The list's heading (an unnamed text field: Kaiba Corporation's "Select an opponent.") says whose seat is being picked.
function setHeading(text) {
    for (var k in picker) {
        var t = picker[k];
        if (t instanceof TextField && t._y < 40) {
            t.text = text;
        }
    }
}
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
        setHeading(picking[0] == 0 ? tr("Blue team") : tr("Red team"));
    }
}

// The list's scrollbar and its rows' names, as in Kaiba Corporation (shared/npc-list.as).
#include "shared/npc-list.as"
var listKeeper = screen.createEmptyMovieClip("yo3ScrollWire", 52);
listKeeper.onEnterFrame = function () {
    yo3KeepNpcList(picker.npcList, picker.npcListScroll);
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
    GD.call("setHelpText", [""]);
    drawAll();
    slide(HIDDEN_Y, function () {
        picker._visible = false;
        showMiddle(true);
    });
}
function showMiddle(shown) {
    vs._visible = shown;
    rules._visible = lpLayer._visible = shown;
    hint._visible = shown;
    duel._visible = shown;
}
function pick(index) {
    var slot = picker.slots[index];
    if (slot == undefined) {
        return;
    }
    // Another character in a computer's place plays at the same level.
    var was = seats[picking[0]][picking[1]];
    var id = was.slot >= 0 ? chars[slot].ids[was.level] : undefined;
    ask("npc|" + (picking[0] * 2 + picking[1]) + "|" + (id == undefined ? chars[slot].ids[0] : id));
    GD.call("playSE", ["SE_CURSOR"]);
    closePicker();
}

var ticks = 0;
screen.onEnterFrame = function () {
    ticks++;
    if (ticks == 2) {
        // The preview's own roster and lobby (?lobby=NAME); in the game the server's.
        if (screen.preview == "1") {
            setRoster(PREVIEW);
            youDeck = "My Dragon Deck";
            screen.yo3Room(PREVIEW_ROOMS[screen.lobby == undefined ? "filling" : screen.lobby]);
        } else {
            roomText = _root.yo3Room;
            screen.yo3Faces(_root.yo3Faces);
        }
        GD.call("YO3TagRoster", []);
    }
    if (ticks == 3 && PREVIEW_OPEN) {
        openPicker(1, 1);
    }
    if (ticks == 30 && screen.hover != undefined) {
        // ?hover=SEAT.CLIP: that button pointed at.
        var at = screen.hover.split(".");
        actions["seat" + at[0]][at[1]].onRollOver();
    }
    if (ticks == 10 && screen.decks == "1") {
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
            lpLayer = stage.createEmptyMovieClip("yo3Lp", 1001);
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
        screen.onEnterFrame = here;
    }
};
// The server hears every few seconds that this screen is open: someone it doesn't hear is away.
var hereAt = getTimer();
function here() {
    if (getTimer() - hereAt > 4000) {
        hereAt = getTimer();
        ask("here");
    }
    if (noteText != undefined && getTimer() - noteAt > 5000) {
        noteText = undefined;
        if (noteHelp) {
            noteHelp = false;
            GD.call("setHelpText", [""]);
        }
        drawHint();
    }
}

// VS between the teams while no picker is open (the owner's picture).
var vs = screen.createEmptyMovieClip("vs", 40);
picture(vs, "art", 1, "vs", CX - 80 * L.vsScale / 100, L.vsY - 44 * L.vsScale / 100, L.vsScale);
// Around the seats (above the versus screen, under the picker): the title plate, each team's bar, the partners' links and
// the status line.
var deco = screen.createEmptyMovieClip("deco", 30);
var plate = screen.createEmptyMovieClip("plate", 59);
var PLATE_X = 68;
var PLATE_W = 250;
for (var tile = PLATE_X; tile < PLATE_X + PLATE_W - 124; tile += 20) {
    piece(plate, "plate1", tile, tile, 0);
}
piece(plate, "plate2", 2000, PLATE_X + PLATE_W - 124, 0);
// The map's frame covers the plate's top 14 px at the left.
fitLine(dialogText(plate, "t", 2001, PLATE_X + 10, 13, 200, 32, 22, "#FFFFFF", "<b><i>" + tr("TAG DUEL") + "</i></b>"), 22).filters = [new flash.filters.GlowFilter(0x0A2A8C, 1, 4, 4, 10, 2)];
// The plates' lettering is drawn in English (tools/mod/art/tag-duel/make-plates.py); in the game's other languages the word
// is written over a blank one.
var DRAWN_WORDS = tr("READY") == "READY";
function plateWord(parent, name, depth, x, y, w, h, size, text, colour, glow) {
    var t = fitLine(dialogText(parent, name, depth, x, y, w, size + 14, size, colour, "<b><i>" + text + "</i></b>", "center"), size);
    t._y = y + (h - t.textHeight) / 2 - 3;
    t.filters = [new flash.filters.GlowFilter(glow, 1, 4, 4, 8, 2)];
}
var rules = screen.createEmptyMovieClip("rules", 36);
var lpLayer;
for (var side = 0; side < 2; side++) {
    var color = side == 0 ? CYAN : PINK;
    picture(deco, "header" + side, 100 + side, (DRAWN_WORDS ? "plate-" : "plate-blank-") + (side == 0 ? "blue" : "red"), seatX(side), L.headerY);
    if (!DRAWN_WORDS) {
        plateWord(deco, "headerWord" + side, 102 + side, seatX(side) + (side == 0 ? 52 : 38), L.headerY, PLATE - 90, 32, 16, side == 0 ? tr("BLUE TEAM") : tr("RED TEAM"), "#FFFFFF", side == 0 ? 0x070B1C : 0x3A0816);
    }
    // Each seat's order (1st: the leader, who opens for the team; 2nd: the partner), on a ribbon from the frame's inner side
    // towards the centre: both of a seat, as who leads changes with who sits where.
    for (var index = 0; index < 2; index++) {
        for (var o = 0; o < 2; o++) {
            tint(picture(deco, "badge" + side + index + (o == 0 ? "a" : "b"), 10 + side * 2 + index + o * 4, o == 0 ? "order-1st-neutral" : "order-2nd-neutral",
                side == 0 ? frameX(0) + (FRAME - 10) * S : frameX(1) - 62 * S, seatY(index) + 5 * S, 100 * S), color);
            deco["badge" + side + index + (o == 0 ? "a" : "b")]._visible = false;
        }
    }
    // From under the 1st seat's deck plate (38 below the name plate, 32 high) to the 2nd's portrait, a node at each end.
    var lx = frameX(side) + FRAME * S / 2;
    var y0 = nameY(0) + 38 + 32 + 1;
    var y1 = seatY(1) - 1;
    var link = deco.createEmptyMovieClip("link" + side, 20 + side);
    rect(link, lx - 1, y0, 2, y1 - y0, color, 90);
    rect(link, lx - 3, y0 - 3, 6, 6, color, 100);
    rect(link, lx - 3, y1 - 3, 6, 6, color, 100);
}
// YOU, inside your frame's top left corner, wherever you sit.
picture(deco, "you", 30, "you-tag", 0, 0, 100 * S);
deco.you._visible = false;
var hint = caption(deco, "hint", 131, L.hintY, L.hintSize, 0xE6F0FA, true, 3);
// The status line: what the start waits for (the server's words), or why something wasn't done.
function drawHint() {
    // The duel's first moments are its start for who sees this screen.
    var text = going ? tr("The duel is starting...") : room.status;
    var mine = seats[room.mine >> 1][room.mine & 1];
    if (!isHost() && room.phase == "open") {
        if (room.can) {
            text = tr("Waiting for {0} to start the duel.", seats[room.host >> 1][room.host & 1].name);
        } else if (mine.state != "ready" && taken() > 2) {
            text = tr("Choose your deck, then press Ready.");
        }
    } else if (room.phase == "open" && people() == 1 && taken() < 3 && !asked()) {
        text = tr("Invite players from the player list (bottom left),\nor add a computer.");
    }
    hint.text = noteText != undefined ? noteText : text == undefined ? "" : text;
    hint.textColor = noteText != undefined ? 0xFFD24A : room.can ? 0x9CF5A6 : 0xE6F0FA;
}
// Each team's LP beside the swords, in the janken timer's glowing digits: pink for Red, golden when a team plays alone and
// starts with twice as much.
var LP_INKS = {pink: {ra: 40, ga: 45, ba: 60, aa: 100, rb: 150, gb: 10, bb: 30, ab: 0}, gold: {ra: 30, ga: 70, ba: 20, aa: 100, rb: 178, gb: 50, bb: 10, ab: 0}};
function drawLp(side) {
    var lp = String(room.lp[side]);
    var twice = room.lp[side] > Math.min(room.lp[0], room.lp[1]);
    var p = lpLayer.createEmptyMovieClip("lp" + side, 1 + side);
    var k = L.digit * (lp.length > 4 ? 0.85 : 1);
    // A digit's picture is 40 by 56 with its glow, 30 apart.
    var step = 29 * k;
    var ww = step * lp.length;
    var mid = side == 0 ? CX - (H600 ? 128 : 160) : CX + (H600 ? 128 : 160);
    var digits = p.createEmptyMovieClip("digits", 1);
    for (var i = 0; i < lp.length; i++) {
        var one = digits.attachMovie("TimeCounterFont", "n" + i, 1 + i);
        one.gotoAndStop(Number(lp.charAt(i)) * 2 + 1);
        one._xscale = one._yscale = 100 * k;
        var b = one.getBounds(digits);
        one._x += mid - ww / 2 + i * step - 5 * k - b.xMin;
        one._y += L.vsY - 28 * k - b.yMin;
    }
    if (twice || side == 1) {
        new Color(digits).setTransform(twice ? LP_INKS.gold : LP_INKS.pink);
    }
    var t = dialogText(p, "t", 2, mid - 75, L.vsY + 24 * k, 150, 22, 14, twice ? "#FFD24A" : side == 0 ? "#8FE9F7" : "#F7A9BC", twice ? "<b>LP x2</b>" : "<b>LP</b>", "center");
    t.filters = [new flash.filters.GlowFilter(0x05080C, 1, 3, 3, 6, 2)];
}
// The lobby's terms: the clock (none for one person against computers: said when that is what would start now), the banlist (the characters' decks are never
// checked), who may join and whether partners see each other's cards. All but the clock are buttons for the host.
var rulesLook = undefined;
function drawRules() {
    if (lpLayer == undefined) {
        return;
    }
    var clock = (people() > 1 || room.phase == "open" && !room.can) && turnSeconds != 0;
    var list = banlistName(room.banlist);
    var look = [clock, list, room.open, room.cards, isHost(), room.phase, room.lp].join("/");
    if (look == rulesLook) {
        return;
    }
    rulesLook = look;
    drawLp(0);
    drawLp(1);
    for (var k in rules) {
        rules[k].removeMovieClip();
    }
    var free = isHost() && room.phase == "open";
    // Each a sign and its value; the banlist, the lock and the eye are the host's buttons.
    var items = [{glyph: "clock", label: clock ? tr("{0} s", turnSeconds) : tr("No limit"), w: H600 ? 84 : 92},
        {glyph: "list", label: list != "" ? list : tr("No banlist"), w: H600 ? 146 : 158, help: tr("The banlist every player's deck follows."), click: tr("Click to see its cards or choose another."), act: function () {
            banlistsWanted = true;
            openDecks(room.mine >> 1, room.mine & 1);
        }},
        {glyph: room.open ? "globe" : "lock", label: room.open ? tr("Open@lobby") : tr("Invite only"), w: H600 ? 112 : 122,
            help: room.open ? tr("Open to everyone: others find this lobby under Duel, Tag Duel.") : tr("Only invited players can join."),
            click: room.open ? tr("Click for invitations only.") : tr("Click to open it to everyone."), act: function () {
                ask("open|" + (room.open ? "0" : "1"));
            }},
        {glyph: room.cards ? "eye" : "eyeOff", label: room.cards ? tr("Shown") : tr("Hidden"), w: H600 ? 84 : 92,
            help: room.cards ? tr("Partners see each other's hand and Extra Deck.") : tr("Partners can't see each other's hand and Extra Deck."),
            click: room.cards ? tr("Click to hide them.") : tr("Click to show them."), act: function () {
                ask("cards|" + (room.cards ? "0" : "1"));
            }}];
    var x = CX + 3;
    for (var i = 0; i < items.length; i++) {
        x -= (items[i].w + 6) / 2;
    }
    for (var i = 0; i < items.length; i++) {
        var it = items[i];
        if (free && it.act != undefined) {
            iconButton(rules, "term" + i, 1 + i, x, L.termY, it.glyph, pressed(it.act), it.help + " " + it.click, false, escapeHtml(it.label), it.w);
        } else {
            var c = rules.createEmptyMovieClip("term" + i, 1 + i);
            sign(c, it.glyph, x + 20, L.termY + 16, 19, SIGN);
            var t = dialogText(c, "label", 1, x + 34, L.termY + 5, it.w - 40, 24, 14, "#FFFFFF", escapeHtml(it.label));
            t.filters = [new flash.filters.GlowFilter(SIGN_EDGE, 1, 3, 3, 6, 2)];
            fitLine(t, 14);
            if (it.help != undefined) {
                // Without the host's click.
                help(c, it.help);
            }
        }
        x += it.w + 6;
    }
}

// The preview's lobbies.
var PREVIEW_ROOMS = {
    filling: "room|7|open|0|0|1|20|8000|8000\nstatus|0|Fill one more seat: a tag duel takes three or four.\nseat|0|1|person|Sina|12|waiting|My Dragon Deck|-\nseat|1|0|empty\nseat|2|1|person|Marik_99|9|ready|-|-\nseat|3|0|empty\n",
    full: "room|7|open|0|0|0|20|8000|8000\nstatus|1|Ready to start.\nseat|0|1|person|Sina|12|waiting|My Dragon Deck|-\nseat|1|0|npc|121|Yami Yugi\nseat|2|1|person|Marik_99|9|ready|-|-\nseat|3|0|npc|125|Seto Kaiba\n",
    lone: "room|7|open|0|0|1|20|16000|8000\nstatus|1|Ready: Blue duels alone, with 16000 LP.\nseat|0|1|person|Sina|12|waiting|My Dragon Deck|-\nseat|1|0|empty\nseat|2|1|person|Marik_99|9|ready|-|-\nseat|3|0|npc|125|Seto Kaiba\n",
    guest: "room|7|open|0|2|1|20|8000|8000\nstatus|0|Waiting for Sina to press Ready.\nseat|0|1|person|Kuriboss|31|waiting|-|in\nseat|1|0|npc|121|Yami Yugi\nseat|2|1|person|Sina|12|waiting|My Dragon Deck|-\nseat|3|0|person|Tea|4|away||-\n",
    invited: "room|7|open|0|0|0|20|8000|8000\nstatus|0|The Red team needs a duelist or a computer.\nseat|0|1|person|Sina|12|waiting|My Dragon Deck|-\nseat|1|0|invited|Kuriboss\nseat|2|1|empty\nseat|3|0|empty\n"
};

// The preview (tools/mod/preview-flash.sh) opens the picker when its page's address asks (?open=1, a flashvar).
var PREVIEW_OPEN = screen.open == "1";

// Back (Kaiba Corporation's arrow) and Duel (its button).
// Right of the title plate, as on the game's own screens.
var back = screen.attachMovie("ExitButton", "back", 60, {_x: PLATE_X + PLATE_W + 2, _y: 1});
back.addEventListener("click", function () {
    if (taken() > 1 || asked()) {
        question(tr("Tag Duel"), tr("Leave this lobby?"), people() < 2 ? (asked() ? tr("It closes, and the invitation is off.") : tr("It closes, and its computers go with it."))
            : isHost() ? tr("The next player leads it.") : tr("The others stay in it."), tr("Leave"), tr("Stay"), leave);
        return;
    }
    GD.call("playSE", ["SE_CANCEL"]);
    leave();
});
function leave() {
    if (going) {
        GD.call("YO3TagStop", []);
    }
    ask("leave");
    closeScreen();
}
// The main button: the host's Start Tag Duel, unusable until the server says the lobby can start; the others' Ready and
// Cancel Ready.
// The plates are pictures of ours (tools/mod/art/tag-duel/make-plates.py), one a state, all loaded at the start so that
// pointing at it shows the lit one at once.
var DUEL_W = 340;
var duel = screen.createEmptyMovieClip("duel", 61);
duel._x = CX - DUEL_W / 2;
duel._y = L.buttonY;
var FACES = ["normal", "hover", "pressed", "disabled"];
var PLATES = ["start", "ready", "cancel"];
for (var w = 0; w < PLATES.length; w++) {
    for (var f = 0; f < FACES.length; f++) {
        picture(duel, PLATES[w] + "-" + FACES[f], 1 + w * 4 + f, "plate-" + (DRAWN_WORDS ? PLATES[w] : "blank") + "-" + FACES[f], 0, 0)._visible = false;
    }
}
if (!DRAWN_WORDS) {
    var WORDS = [tr("START TAG DUEL"), tr("READY"), tr("CANCEL READY")];
    for (var w = 0; w < WORDS.length; w++) {
        for (var f = 0; f < 2; f++) {
            plateWord(duel, PLATES[w] + "Word" + f, 20 + w * 2 + f, 36, 0, DUEL_W - 72, 60, 26, WORDS[w], f == 0 ? "#FFFFFF" : "#7A818B", 0x070B1C);
            duel[PLATES[w] + "Word" + f]._visible = false;
        }
    }
}
duel.words = "start";
duel.usable = false;
duel.over = duel.down = false;
duel.shown = undefined;
duel.paint = function () {
    var face = this.words + "-" + (!this.usable ? "disabled" : this.down ? "pressed" : this.over ? "hover" : "normal");
    if (face != this.shown) {
        this[this.shown]._visible = false;
        this[face]._visible = true;
        this[this.wordShown]._visible = false;
        this.wordShown = this.words + "Word" + (this.usable ? 0 : 1);
        this[this.wordShown]._visible = true;
        this.shown = face;
        this.useHandCursor = this.usable;
    }
};
duel.onRollOver = function () {
    this.over = true;
    if (this.usable) {
        GD.call("playSE", ["SE_FOCUS"]);
    }
    this.paint();
};
duel.onRollOut = duel.onDragOut = duel.onReleaseOutside = function () {
    this.over = this.down = false;
    this.paint();
};
duel.onPress = function () {
    this.down = true;
    this.paint();
};
duel.onRelease = function () {
    this.down = false;
    this.paint();
    if (this.usable) {
        mainPressed();
    }
};
function usableButton() {
    return room != undefined && room.phase == "open" && !started && (!isHost() || room.can);
}
function showButton() {
    var able = usableButton();
    var ready = seats[room.mine >> 1][room.mine & 1].state == "ready";
    // Unusable as a guest: the duel is starting.
    duel.words = isHost() || room == undefined || !able ? "start" : ready ? "cancel" : "ready";
    duel.usable = able;
    duel.paint();
}
function mainPressed() {
    if (room == undefined || room.phase != "open" || started) {
        return;
    }
    if (!isHost()) {
        var wasReady = seats[room.mine >> 1][room.mine & 1].state == "ready";
        GD.call("playSE", [wasReady ? "SE_CANCEL" : "SE_DECIDE"]);
        ask("ready|" + (wasReady ? "0" : "1") + "|" + youDeck);
        return;
    }
    GD.call("playSE", ["SE_DECIDE"]);
    if (people() > 1 || taken() < 4) {
        ask("start|" + youDeck);
        return;
    }
    // Alone with three computers: Kaiba Corporation's duel, with its talk and no clock (tools/mod/tag-hall.h).
    // The seats saved, then it opens with the leader picked. Your deck's name last: the game's Select Deck after the talk
    // starts on it and confirms it.
    started = true;
    ask("gone"); // nobody joins in the computers' places meanwhile
    var a = seats[1 - (room.mine >> 1)][0];
    var b = seats[1 - (room.mine >> 1)][1];
    var p = seats[room.mine >> 1][1 - (room.mine & 1)];
    GD.call("YO3TagDuel", [chars[a.slot].ids[a.level], chars[b.slot].ids[b.level], chars[p.slot].ids[p.level], chars[a.slot].series, youDeck]);
}
showButton();
// The seats' words and buttons, above the versus screen and the design's pieces, under the picker.
var actions = screen.createEmptyMovieClip("actions", 35);

// A computer seat's deck: the game's Select Deck (deck_holder_d.swf, as the game shows it before a duel), listing that
// character's three decks with their cards. Its calls to the game (GameDelegate.call, a shared class's static function)
// are answered here from the server's list (YO3TagDecks: crates/yo3-server/src/tag.rs `decks`) while it is open; OK
// sets the seat's deck. Outside the game the preview's own deck stands in.
var PREVIEW_DECKS = "deck|0|Dark Magic Attack\nm|1|4041_1\nm|1|4041_1\nm|2|4007_1\nm|3|4044_1\nm|4|4096_1\ne|5|4183_1\ncount|5|2|2|0|1|0|1|1|0|0\n"
    + "deck|1|Black Magic Ritual\nm|2|4007_1\ncount|1|0|1|0|0|0|0|0|0|0\n"
    + "deck|2|The Pharaoh's Deck\nm|4|4096_1\ncount|1|0|0|0|1|0|0|0|0|0\n";
var holder = undefined;
var deckTop = undefined;
var holderSeat = undefined;
var holderAt = undefined;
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
        } else if (d != undefined && f[0] == "bad") {
            // No duel takes it (its sizes): listed with why, and OK stays with the list.
            d.bad = f[1];
        } else if (d != undefined && f[0] == "count") {
            for (var k = 1; k < f.length; k++) {
                d.count.push(Number(f[k]));
            }
        }
    }
}
// Why the deck shown can't be used, in the help line; the line is cleared for one that can.
function sayWhy(d) {
    GD.call("setHelpText", [d.bad == undefined ? "" : tr("\"{0}\" can't be used: {1}", d.title, d.bad)]);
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
        sayWhy(holderDecks[params[0]]);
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
    if (regs != undefined && regsCall(name, params, scope, callBack)) {
        return;
    }
    if (name == "HolderOk") {
        var sel = params[0];
        if (sel >= 0 && holderDecks[sel].bad != undefined) {
            GD.call("playSE", ["SE_CANCEL"]);
            sayWhy(holderDecks[sel]);
            // Its OK turned itself off before asking.
            holder.okbtn.enabled = true;
            return;
        }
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
    holderAt = [side, index];
    holderTitle = tr("{0}'s Deck", holderSeat.slot == YOU ? youName : chars[holderSeat.slot].name);
    // The game's card window shows the card under the pointer, as it does at the game's own Select Deck.
    GD.call("YO3TagCardWindow", [true]);
    GD.call("playSE", ["SE_DECIDE"]);
    gameCall = _global.gfx.io.GameDelegate.call;
    _global.gfx.io.GameDelegate.call = holderCall;
    holder = screen.createEmptyMovieClip("holder", 70);
    // What we add to it: the kit's pieces attach only in this movie, not in the holder's.
    deckTop = screen.createEmptyMovieClip("deckTop", 72);
    // Its scripts say _root for their own timeline.
    holder._lockroot = true;
    showMiddle(false);
    actions._visible = false;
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
            // The game's one number that wraps: a Side Deck of 15 read "1", its 5 on a second line out of sight.
            holder.side_counter.multiline = holder.side_counter.wordWrap = false;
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
    // The header right of the title holds the banlist's box (530-777: the lobby's) and the
    // countdown's (778-1018).
    if (holder.mc_bg != undefined && holder.yo3Banlist == undefined) {
        holder.yo3Banlist = true;
        banlistBox();
        cancelButton();
        if (banlistsWanted && isHost() && banlists.length > 0) {
            openBanlists();
        }
        banlistsWanted = false;
    }
    fitDeckNames();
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
// A deck's name on one line of its row, smaller when it is long (the row's field breaks it, and hides the rest).
function fitDeckNames() {
    for (var r = 0; r < 17; r++) {
        var row = holder["dh0" + r];
        for (var k in row) {
            var t = row[k];
            if (!(t instanceof TextField) || t.text == "") {
                continue;
            }
            t.wordWrap = false;
            // A deck that can't be used is red in the list.
            var bad = holderDecks[row.num + holder.hsb.position].bad != undefined;
            if (bad || row.yo3Bad) {
                row.yo3Bad = bad;
                t.textColor = bad ? 0xFF6060 : 0xFFFFFF;
            }
            var format = t.getTextFormat();
            while (t.textWidth > t._width - 6 && format.size > 9) {
                format.size--;
                t.setTextFormat(format);
            }
        }
    }
}
// Out without choosing: beside the OK, which moves over for it (the game's own has none, as its countdown picks).
function cancelButton() {
    var ok = holder.okbtn;
    var gap = 62;
    gameButton(deckTop, "pill", "yo3Cancel", 5, ok._x + gap, ok._y, 108, tr("Cancel"), function () {
        GD.call("playSE", ["SE_CANCEL"]);
        closeDecks(-1);
    });
    for (var k in holder) {
        var t = holder[k];
        if (t instanceof TextField && t._y > ok._y && t._y < ok._y + 20 && t._x < 500) {
            t._x -= gap;
        }
    }
    ok._x -= gap;
}
// The banlist's box: its text (the holder's regName) names your banlist on your seat, which a click changes from a list
// below it (YO3TagBanlist: your own for duels against the computer from now, as Edit Deck's Change Regulations). On a
// character's it names the lobby's too, though their decks are never checked, as its help says.
function banlistName(id) {
    for (var i = 0; i < banlists.length; i++) {
        if (banlists[i].id == id) {
            return banlists[i].name;
        }
    }
    return id == UNLIMITED ? tr("Unlimited") : "";
}
function banlistBox() {
    var yours = holderSeat.slot == YOU;
    holder.regName = banlistName(myBanlist);
    // The lobby's banlist is its host's to choose.
    if (!yours || banlists.length == 0 || !isHost()) {
        return;
    }
    var hit = deckTop.createEmptyMovieClip("hit", 1);
    rect(hit, 530, 3, 247, 32, 0xFFFFFF, 0);
    hit.onRollOver = function () {
        GD.call("setHelpText", [tr("The banlist of this tag duel: click to see its cards or choose another.")]);
    };
    hit.onRollOut = hit.onReleaseOutside = function () {
        GD.call("setHelpText", [""]);
    };
    hit.onRelease = function () {
        GD.call("playSE", ["SE_CURSOR"]);
        openBanlists();
    };
}

// The banlists: the game's own window for them, Edit Deck's Change Regulations (deck_edit_reg.swf), over the deck screen
// and answered here as the deck screen is: its list of names (OfsRegCount, OfsRegFile), the one pressed (OfsRegRead), its
// cards by copies allowed (RegModeSet: the tab's; the server's, by YO3TagBanlistCards) and its Confirm or Cancel
// (ExitRegDisp). Evidence: docs/client-internals.md, "The tag duel lobby".
var regs = undefined;
var regsPicked = 0;
var regsCards = undefined;
var regsMode = 0;
var regsTop = 0;
var banlistsWanted = false;
var REG_ROWS = 15;
var REG_CARDS = 15;
var REG_LINES = 6;
function openBanlists() {
    if (regs != undefined) {
        return;
    }
    regsPicked = myBanlist;
    regsCards = undefined;
    regs = screen.createEmptyMovieClip("regs", 80);
    regs._lockroot = true;
    regs._visible = false;
    var waited = 0;
    var watcher = screen.createEmptyMovieClip("regsWatch", 81);
    watcher.onEnterFrame = function () {
        waited++;
        if (regs._totalframes > 1 && regs.getBytesLoaded() >= regs.getBytesTotal() && regs._currentframe >= 2 && regs.OfsRegCount != undefined) {
            if (_global.gfx.io.GameDelegate.call != holderCall) {
                gameCall = _global.gfx.io.GameDelegate.call;
                _global.gfx.io.GameDelegate.call = holderCall;
            }
            if (H600 && regs.canbtn != undefined) {
                // Its Cancel stands on the folded chat's tabs there.
                regs.canbtn._y -= 10;
            }
            regs.OfsRegCount(banlists.length);
            // The one in force in sight.
            var at = 0;
            for (var i = 0; i < banlists.length; i++) {
                if (banlists[i].id == regsPicked) {
                    at = Math.max(0, Math.min(i - 7, banlists.length - REG_ROWS));
                }
            }
            regs.fscroll.position = at;
            regs.flist_top = at;
            regs.OfsListSet();
            regs._visible = true;
            deckTop._visible = false;
            askBanlistCards();
            delete this.onEnterFrame;
        } else if (waited > 300) {
            closeBanlists();
        }
    };
    regs.loadMovie("deck_edit_reg.swf");
}
function closeBanlists() {
    if (regs == undefined) {
        return;
    }
    screen.regsWatch.removeMovieClip();
    regs.unloadMovie();
    regs.removeMovieClip();
    regs = undefined;
    deckTop._visible = true;
}
function askBanlistCards() {
    if (PREVIEW_DECKS_ONLY) {
        screen.yo3BanlistCards("default|3\n0|1|4007_1\n1|2|4041_1\n2|3|4035_1\n");
    } else {
        gameCall.apply(_global.gfx.io.GameDelegate, ["YO3TagBanlistCards", [regsPicked]]);
    }
}
screen.yo3BanlistCards = function (text) {
    regsCards = [[], [], [], []];
    var usual = 3;
    var lines = text.split("\n");
    for (var i = 0; i < lines.length; i++) {
        var f = lines[i].split("|");
        if (f[0] == "default") {
            usual = Number(f[1]);
        } else if (f.length == 3) {
            regsCards[Number(f[0])].push({row: Number(f[1]), fname: f[2]});
        }
    }
    // The window's tabs: forbidden, limited and semi-limited (0), or for a list that names what is allowed, one, two and
    // three copies. It then asks for its first tab's cards.
    regs.RegTypeSet(usual == 0 ? 1 : 0);
};
function showBanlistCards() {
    var list = regsCards == undefined ? [] : regsCards[regsMode];
    for (var i = 0; i < REG_CARDS * REG_LINES; i++) {
        var card = list[regsTop * REG_CARDS + i];
        if (card == undefined) {
            regs.CardHide(i);
        } else {
            regs.CardDisp(i, card.row, card.fname, 0);
        }
    }
}
// The window's calls; true when it was one of them.
function regsCall(name, params, scope, callBack) {
    switch (name) {
    case "OfsRegCount":
        scope[callBack](banlists.length);
        return true;
    case "OfsRegFile":
        var b = banlists[params[1]];
        if (params[0] == 0) {
            // The row it knows as pressed is one of those on screen.
            regs.selnum = -1;
        }
        if (b == undefined) {
            scope[callBack](params[0], -1, "", false);
        } else {
            scope[callBack](params[0], b.id, b.name, b.id == regsPicked);
        }
        return true;
    case "OfsRegRead":
        regsPicked = params[0];
        askBanlistCards();
        return true;
    case "RegModeSet":
        regsMode = params[0];
        regsTop = 0;
        regs.CardAllHide();
        var lines = regsCards == undefined ? 0 : Math.ceil(regsCards[regsMode].length / REG_CARDS);
        regs.ScrollSet(Math.max(0, lines - REG_LINES), 0, 0);
        showBanlistCards();
        return true;
    case "CardScroll":
        regsTop = Math.max(0, Math.round(params[0]));
        showBanlistCards();
        return true;
    case "ExitRegDisp":
        var picked = regsPicked;
        closeBanlists();
        if (params[0]) {
            chooseBanlist(picked);
        }
        return true;
    case "CardSelect":
        // (row, pointed at or left).
        if (params[1] == 1 && params[0] > 0) {
            gameCall.apply(_global.gfx.io.GameDelegate, ["YO3TagCard", [params[0]]]);
        }
        return true;
    }
    return false;
}
function chooseBanlist(id) {
    if (id == myBanlist) {
        return;
    }
    myBanlist = id;
    holder.regName = banlistName(id);
    gameCall.apply(_global.gfx.io.GameDelegate, ["YO3TagBanlist", [id]]);
    gameCall.apply(_global.gfx.io.GameDelegate, ["YO3TagAsk", ["banlist|" + id]]);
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
    closeBanlists();
    banlistsWanted = false;
    _global.gfx.io.GameDelegate.call = gameCall;
    if (holderSeat.slot == YOU) {
        if (sel >= 0 && sel < holderDecks.length) {
            youDeck = holderDecks[sel].title;
            tellDeck();
        }
    } else if (sel >= 0 && sel < 3) {
        ask("npc|" + (holderAt[0] * 2 + holderAt[1]) + "|" + chars[holderSeat.slot].ids[sel]);
    }
    screen.holderWatch.removeMovieClip();
    holder.unloadMovie();
    holder.removeMovieClip();
    deckTop.removeMovieClip();
    holder = undefined;
    GD.call("YO3TagCardWindow", [false]);
    showMiddle(true);
    actions._visible = true;
    askedToSwap();
    drawAll();
}
// The preview has no server: its own decks stand in (?decks=1 opens the first opponent's at once).
var PREVIEW_DECKS_ONLY = screen.preview == "1";
