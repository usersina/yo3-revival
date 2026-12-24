// The tag duel lobby (#97, the owner's design: tools/mod/art/tag-duel/): the Tag Duel Hall's screen. This script is the whole timeline of a movie made on the
// player's machine from the game's own kaiba_main.swf (yo3_data::swf::with_timeline): its definitions, exports and
// classes stay, so Kaiba Corporation's character list is ours to place. The stage is the duel's versus screen
// (duel_janken.swf, loaded beside it: its background, portrait frames and name and deck plates), the Blue team on the
// left in cyan, the Red team on the right in pink, the same for everyone in the lobby: the YOU tag moves, not the teams.
// The map's movie (tag-hall) opens it (yo3_tag_team.swf) and passes on what the server tells (yo3Room,
// yo3Note, yo3Closed: crates/yo3-server/src/front/tag_lobby.rs says the words); every action here is asked of the
// server (ask), and the screen changes when it tells the room as it is then.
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
    + "turn|180\nbanlist|3|Unlimited\nbanlist|4|Traditional\nbanlist|19|Season 15\nbanlist|20|Season 16\nmine|20\nlp|8000\n";

// The roster: each character (slot) with its name, series and three decks (NPC ids and titles); the anime pairs.
var chars = {};
var order = [];
var pairs = [];
var youName = "You";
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
                chars[slot] = {slot: slot, name: f[4], series: Number(f[3]), ids: [], titles: []};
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
// The layout (the owner's design, at the frame's 1x): the title and rules line at the top between the map's chrome bar
// and timer disc, each team's header under the disc, the seats (portrait, name and deck plates: 204 px at 100%), the
// hint and the Start Tag Duel button between the lower seats, above the bottom bar (y 668; in 600 pixels the folded
// chat's tabs, y 545). S: the portraits' and their badges' scale.
var S = H600 ? 0.8 : 1.12;
var L = H600
    ? {logoY: 40, logoScale: 70, termY: 110, headerY: 96, seatY: [136, 338], hintY: 446, hintSize: 14, buttonY: 484, buttonScale: 90, vsY: 290, vsScale: 80}
    : {logoY: 58, logoScale: 100, termY: 150, headerY: 98, seatY: [140, 396], hintY: 494, hintSize: 16, buttonY: 552, buttonScale: 112, vsY: 350, vsScale: 112};
// The game's own windows stay (its info window with the players, friends and news, and its chat): they fold to their tabs
// while the lobby is up (the DLL: YO3TagShown), a click opens them over it. Players are invited there, in Player
// Information (flash/present-send).
var CX = 512;
// Where the cards of what is pointed at stand: beside a seat, clear of its plates and its three buttons, and under the
// lobby's terms and their line.
var TIP_X = H600 ? 278 : 300;
var TERM_TIP_Y = L.termY + 43;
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

// A seat's portrait: the one the duel shows for them (its cockpit's 128 square face): a character's
// `data/face/np<slot>f0.png`; yours the owner's silhouette (your avatar's own face is a texture the duel renders at its
// start, `game/face00`: absent on the map, and img:// of it breaks this movie), in a clip above the frame, masked to the
// frame's inside (the mask is on the clip, which loading leaves alone).
function pad3(n) {
    return (n < 10 ? "00" : (n < 100 ? "0" : "")) + n;
}
// `mirror`: a Blue character looks right, at the Red team (the game's faces all look left), as it does in the duel.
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
    if (slot == YOU || slot == PERSON) {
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
    // The seat being picked for is bright while the picker is open; the others a little dimmed.
    var lit = picking == undefined || (picking[0] == side && picking[1] == index);
    // Drawn again only when something of it changed: a picture loaded anew flickers.
    var look = [seat.line, seat.slot, youDeck, order.length, lit, isHost(), room.phase].join("/");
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
    var face = portrait(name, 1300 + side * 20 + index * 4, fx, y, seat.slot, side == 0);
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
        title = youDeck != "" ? youDeck : "Choose your deck";
    } else if (seat.slot == PERSON) {
        title = seat.deck == "" ? "Choosing a deck..." : seat.deck == "-" ? "Deck chosen" : seat.deck;
    } else if (seat.slot == INVITED) {
        title = "Asked to join...";
    } else if (seat.slot == EMPTY) {
        label = "Empty seat";
    }
    setPlate(plate, label);
    setPlate(deck, title);
    deck._visible = seat.slot != EMPTY;
    frame._alpha = !lit ? 60 : seat.slot == EMPTY || seat.slot == INVITED || seat.state == "away" ? 55 : 100;
    face._alpha = seat.slot == INVITED || seat.state == "away" ? 45 : 100;
    plate._alpha = seat.slot == EMPTY ? 55 : 100;
    var lead = seat.leads;
    deco["badge" + side + index + "a"]._visible = lead && seat.slot != EMPTY;
    deco["badge" + side + index + "b"]._visible = !lead && seat.slot != EMPTY;
    // Your deck, or (the host) a computer's: the game's Select Deck.
    if (open && (seat.slot == YOU || c && isHost())) {
        deck.onRelease = function () {
            if (picking == undefined && holder == undefined) {
                openDecks(side, index);
            }
        };
        help(deck, seat.slot == YOU ? "Choose your deck" + (isHost() ? " and the banlist." : ".") : "Choose this computer's level by its deck.");
    }
    drawActions(side, index, open);
}
// What sits on a seat, by signs on its portrait (a robot for a computer, a crown for the host, a moon for someone away,
// a green band once ready), and what one can do there: round chrome buttons beside it, each with a card that says it when
// pointed at (tip). Pointing at a move shows it: who would sit where (showMove).
var BTN = 18;
function drawActions(side, index, open) {
    var seat = seats[side][index];
    var n = side * 2 + index;
    var a = actions.createEmptyMovieClip("seat" + n, 1 + n);
    var F = FRAME * S;
    var px = frameX(side);
    var y = seatY(index);
    var color = side == 0 ? CYAN : PINK;
    // The first button's middle, next to the portrait, and the way the others go: towards the centre.
    var way = side == 0 ? 1 : -1;
    var bx = (side == 0 ? px + F + 9 : px - 9) + way * BTN;
    var by = y + F - BTN - 3;
    var words = function (text, colour) {
        var w = PLATE - F - 10;
        var t = dialogText(a, "words", 1, side == 0 ? px + F + 9 : px - 9 - w, y + 32 * S + 5, w, 22, 15, colour, "<b>" + text + "</b>", side == 0 ? "left" : "right");
        t.filters = [new flash.filters.GlowFilter(0x05080C, 1, 3, 3, 6, 2)];
    };
    // Each new face on a seat flashes in.
    var who = [seat.slot, seat.slot < 0 ? seat.name : ""].join("/");
    if (faces[n] != undefined && faces[n] != who) {
        flashSeat(a, px, y, F);
    }
    faces[n] = who;
    var marks = a.createEmptyMovieClip("marks", 5);
    if (seat.slot >= 0) {
        // The computer's level, 1 to 3, as stars; the host's change it: a star brings the character's deck of that level.
        var c = chars[seat.slot];
        var setsLevel = open && isHost() && picking == undefined;
        var starX = side == 0 ? px + F + 19 : px - 63;
        var starY = y + 32 * S + 15;
        var stars = function (lit, bright) {
            marks.clear();
            for (var i = 0; i < 3; i++) {
                icon(marks, "star", starX + i * 22, starY, 20, i <= lit ? (bright ? 0xFFF0A8 : 0xFFD24A) : 0x3B4C66);
            }
        };
        stars(seat.level, false);
        for (var st = 0; setsLevel && st < 3; st++) {
            var star = a.createEmptyMovieClip("star" + st, 20 + st);
            rect(star, starX + st * 22 - 11, starY - 14, 22, 28, 0, 0);
            star.level = st;
            star.onRollOver = function () {
                GD.call("playSE", ["SE_FOCUS"]);
                stars(this.level, true);
                tip("Level " + (this.level + 1) + (this.level == seat.level ? " (now)" : ""), "Deck: " + c.titles[this.level], starX + this.level * 22, starY, undefined,
                    [starX - 12, starY - 16, starX + 56, starY + 16], this.onRollOut, n);
            };
            star.onRollOut = star.onDragOut = function () {
                stars(seat.level, false);
                untip();
            };
            star.onRelease = function () {
                untip();
                if (this.level != seat.level && c.ids[this.level] != undefined) {
                    GD.call("playSE", ["SE_DECIDE"]);
                    ask("npc|" + n + "|" + c.ids[this.level]);
                }
            };
        }
        chip(a, n, px, y, F, "robot", 0xDFF6FF, "Computer, level " + (seat.level + 1), "The computer plays " + seat.name + " here.");
    } else if (seat.lv != undefined) {
        words("LV " + seat.lv + (room.host == n ? "  <font color=\"#FFD24A\">HOST</font>" : ""), "#DCE8F4");
        if (room.host == n) {
            chip(a, n, px, y, F, "crown", 0xFFD24A, "Host", (seat.slot == YOU ? "You lead" : seat.name + " leads") + " this lobby: seats, banlist and the start.");
        }
        if (seat.state == "away") {
            icon(marks, "moon", px + F / 2, y + F / 2, 46 * S, 0xFFC874, 95);
        } else if (seat.ask == "out") {
            // Asked to swap places: until they answer.
            icon(marks, "swap", px + F / 2, y + F / 2 - 8 * S, 50 * S, 0xFFE08A, 95);
            band(a, px, y, F, 0x8A6A1C, "clock", "ASKED");
        } else if (seat.state == "ready" && room.host != n) {
            band(a, px, y, F, 0x1F8A4C, "check", "READY");
        } else if (room.host != n && open) {
            band(a, px, y, F, 0x3A4A66, "clock", "NOT READY");
        }
    } else if (seat.slot == INVITED) {
        icon(marks, "mail", px + F / 2, y + F / 2, 50 * S, 0xFFE08A, 95);
    }
    if (picking != undefined) {
        return;
    }
    var sit = function () {
        ask("sit|" + n);
    };
    // A taken seat's buttons come up while it is pointed at; an empty one's stay.
    var tools = a.createEmptyMovieClip("tools", 9);
    if (seat.slot != EMPTY) {
        tools._alpha = 0;
        tools._visible = false;
        var x0 = side == 0 ? px : px + F - PLATE;
        tools.onEnterFrame = function () {
            var over = pointed([x0, y, x0 + PLATE, y + F + 76]);
            if (screen.hover != undefined && screen.hover.split(".")[0] == String(n)) {
                over = true;
            }
            this._alpha = Math.max(0, Math.min(100, this._alpha + (over ? 25 : -25)));
            this._visible = this._alpha > 0;
        };
    }
    var made = 0;
    var button = function (glyph, plus, title, text, act, warm, move) {
        roundButton(tools, "button" + made, 10 + made, bx + way * made * (BTN * 2 + 5), by, BTN, glyph, plus, title, text, act, warm, move ? n : undefined, n);
        made++;
    };
    if (seat.slot == EMPTY) {
        var free = a.createEmptyMovieClip("sit", 8);
        // An empty seat breathes: it can be taken. Pointed at, you are seen there already.
        var paint = function (over) {
            free.clear();
            rect(free, px + 5 * S, y + 5 * S, F - 10 * S, F - 10 * S, color, over ? 30 : 10);
            icon(free, "person", px + F / 2, y + F / 2 + (over ? 0 : 10 * S), (over ? 84 : 60) * S, over ? 0xFFFFFF : color, over ? 90 : 28);
            if (!over) {
                icon(free, "sit", px + F / 2, y + 28 * S, 26 * S, 0xFFFFFF, 90);
            }
        };
        if (open) {
            paint(false);
            var beat = 0;
            free.onEnterFrame = function () {
                beat += 0.1;
                this._alpha = over ? 100 : 78 + 22 * Math.sin(beat);
            };
            var over = false;
            free.onRollOver = function () {
                over = true;
                GD.call("playSE", ["SE_FOCUS"]);
                paint(true);
                tip("Sit here", "You move to this seat" + (side != room.mine >> 1 ? ", on the " + (side == 0 ? "Blue" : "Red") + " team." : "."), px + F / 2, y + F / 2, undefined, [px, y, px + F, y + F], this.onRollOut, n);
            };
            free.onRollOut = free.onDragOut = function () {
                over = false;
                paint(false);
                untip();
            };
            free.onRelease = function () {
                GD.call("playSE", ["SE_DECIDE"]);
                untip();
                sit();
            };
        }
        if (open && isHost()) {
            button("robot", true, "Add a computer", "Pick a character of the game to play here.", function () {
                openPicker(side, index);
            });
        }
        return;
    }
    if (!open) {
        return;
    }
    if (seat.slot >= 0) {
        button("swap", false, "Swap places", "You sit here; " + seat.name + " takes your seat, with its deck.", sit, false, true);
        if (isHost()) {
            button("change", false, "Another character", "Pick who the computer plays here.", function () {
                openPicker(side, index);
            });
        }
    } else if (seat.slot == PERSON && seat.state != "away") {
        if (seat.ask == "out") {
            button("undo", false, "Take it back", "You asked " + seat.name + " to swap places. Waiting for the answer...", sit);
        } else {
            button("swap", false, "Ask to swap", seat.name + " is asked first; then you change places.", sit, false, true);
        }
    }
    if (isHost() && seat.slot != YOU) {
        button("remove", false, seat.slot >= 0 ? "Remove the computer" : seat.slot == INVITED ? "Take the invitation back" : "Take out of the lobby", "The seat is empty again.", function () {
            if (seat.slot == PERSON) {
                question("Tag Duel", "Take <b>" + escapeHtml(seat.name) + "</b> out of the lobby?", "", "Take out", "Cancel", function () {
                    ask("clear|" + n);
                });
            } else {
                ask("clear|" + n);
            }
        }, true);
    }
}
var faces = [];
// Whether the pointer is in a box. This movie's own mouse stands still while the pointer is on the game's windows over it,
// so the DLL says where it is (yo3Pointer, with the lobby's news: -1 on those windows).
function pointed(box) {
    var x = _root.yo3PointerX != undefined ? _root.yo3PointerX : screen._xmouse;
    var y = _root.yo3PointerX != undefined ? _root.yo3PointerY : screen._ymouse;
    return x >= box[0] && x <= box[2] && y >= box[1] && y <= box[3];
}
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
// A round sign on the portrait's lower outer corner.
function chip(a, n, x, y, F, glyph, colour, title, text) {
    var r = 15;
    var side = n >> 1;
    var c = a.createEmptyMovieClip("chip", 7);
    c._x = side == 0 ? x + 12 : x + F - 12;
    c._y = y + F - 12;
    chromeDisc(c, 0, 0, r, "normal", 0);
    icon(c, glyph, 0, 0, 19, colour);
    c.useHandCursor = false;
    c.onRollOver = function () {
        tip(title, text, this._x, this._y, undefined, [this._x - r, this._y - r, this._x + r, this._y + r], undefined, n);
    };
    c.onRollOut = c.onDragOut = untip;
}
// A band across the portrait's foot, right of the sign's corner.
function band(a, x, y, F, colour, glyph, text) {
    var b = a.createEmptyMovieClip("band", 6);
    var h = 22;
    var top = y + F - h - 4;
    vertical(b, x + 4, top, F - 8, h, [mix(colour, 0xFFFFFF, 0.35), colour, mix(colour, 0, 0.3)], [0, 0.5, 1]);
    b.moveTo(x + 4, top);
    b.lineTo(x + F - 4, top);
    b.lineTo(x + F - 4, top + h);
    b.lineTo(x + 4, top + h);
    b.endFill();
    var half = (text.length > 6 ? 48 : 32) * (H600 ? 0.85 : 1);
    icon(b, glyph, x + F / 2 - half, top + h / 2, 15, 0xFFFFFF);
    dialogText(b, "t", 1, x + F / 2 - half + (H600 ? 9 : 12), top + (H600 ? 3 : 1), 100, 20, H600 ? 11 : 14, "#FFFFFF", "<b>" + text + "</b>");
}
// A round chrome button with a glyph (`plus`: a small plus at its shoulder), its card (beside seat `n`; under the
// lobby's terms without one), and for a move its preview.
function roundButton(parent, name, depth, cx, cy, r, glyph, plus, title, text, act, warm, move, n) {
    var b = parent.createEmptyMovieClip(name, depth);
    b._x = cx;
    b._y = cy;
    var paint = function (state) {
        b.clear();
        chromeDisc(b, 0, 0, r, state, GLOW, warm);
        icon(b, glyph, plus ? -2 : 0, plus ? 1 : 0, r * (plus ? 1 : 1.12), 0xFFFFFF, state == "normal" ? 90 : 100);
        if (plus) {
            b.beginFill(0x2FA866, 100);
            disc(b, r * 0.62, -r * 0.62, r * 0.42);
            b.endFill();
            icon(b, "plus", r * 0.62, -r * 0.62, r * 0.6, 0xFFFFFF);
        }
        b._xscale = b._yscale = state == "hover" ? 112 : 100;
    };
    paint("normal");
    b.useHandCursor = act != undefined;
    b.onRollOver = function () {
        if (act != undefined) {
            GD.call("playSE", ["SE_FOCUS"]);
            paint("hover");
        }
        tip(title, text, cx, n == undefined ? TERM_TIP_Y : cy, 0, [cx - r - 6, cy - r - 6, cx + r + 6, cy + r + 6], b.onRollOut, n);
        if (move != undefined) {
            showMove(move);
        }
    };
    b.onRollOut = b.onDragOut = function () {
        paint("normal");
        untip();
    };
    b.onPress = function () {
        paint(act != undefined ? "pressed" : "normal");
    };
    b.onRelease = function () {
        if (act == undefined) {
            return;
        }
        GD.call("playSE", ["SE_CURSOR"]);
        untip();
        paint("normal");
        act();
    };
    b.onUnload = untip;
    return b;
}
// The card of what is pointed at: its name and a line about it, over x, y; `down` pixels under it when given, or when there
// is no room above.
// `box` and `out`: what is pointed at, and its own leaving when the pointer went without the game telling.
// `n`: something of that seat: the card stands beside the seat, in the free middle, level with it, so it covers neither
// the seat's own plates and signs nor its team's header, and keeps off the terms, the LP plates and the status line.
function tip(title, text, x, y, down, box, out, n) {
    untip();
    var t = screen.createEmptyMovieClip("tipCard", 95);
    var shownAt = getTimer();
    t.onEnterFrame = function () {
        if (_root.yo3PointerX != undefined && getTimer() - shownAt > 400 && !pointed(box)) {
            out == undefined ? untip() : out();
        }
    };
    dialogText(t, "title", 2, 12, 6, 300, 22, 15, "#FFFFFF", "<b>" + escapeHtml(title) + "</b>").wordWrap = false;
    var more = dialogText(t, "more", 3, 12, 26, 216, 60, 13, "#BFE3F7", escapeHtml(text));
    var w = Math.max(t.title.textWidth, more.textWidth) + 30;
    var h = 26 + more.textHeight + 12;
    var left = Math.max(8, Math.min(x - w / 2, 1016 - w));
    var top = y - h - 10;
    var under = down != undefined || top < 8;
    if (under) {
        top = y + (down == undefined ? 50 : down);
    }
    var beside = n != undefined;
    var side = n >> 1;
    if (beside) {
        under = true;
        left = side == 0 ? TIP_X : 1024 - TIP_X - w;
        top = (n & 1) == 0 ? Math.max(TERM_TIP_Y, Math.min(y - h / 2, L.vsY - LP_H / 2 - 8 - h)) : Math.max(L.vsY + LP_H / 2 + 8, Math.min(y - h / 2, L.hintY - 4 - h));
    }
    t._x = Math.round(left);
    t._y = Math.round(top);
    t.beginFill(0x000000, 40);
    rounded(t, 2, 3, w, h, 6);
    t.endFill();
    t.lineStyle(1.5, GLOW, 100);
    t.beginFill(0x071B33, 96);
    rounded(t, 0, 0, w, h, 6);
    t.endFill();
    t.lineStyle();
    if (beside) {
        var ay = Math.max(12, Math.min(y - top, h - 12));
        var edge = side == 0 ? 0 : w;
        var way = side == 0 ? -7 : 7;
        t.beginFill(GLOW, 100);
        t.moveTo(edge, ay - 7);
        t.lineTo(edge, ay + 7);
        t.lineTo(edge + way, ay);
        t.lineTo(edge, ay - 7);
        t.endFill();
    }
    if (!under) {
        var ax = Math.max(12, Math.min(x - left, w - 12));
        t.beginFill(GLOW, 100);
        t.moveTo(ax - 7, h);
        t.lineTo(ax + 7, h);
        t.lineTo(ax, h + 7);
        t.endFill();
    }
}
function untip() {
    screen.tipCard.removeMovieClip();
    actions.move.removeMovieClip();
}
// Who would sit where: arrows over your seat and seat `n`, both lit.
function showMove(n) {
    var m = actions.createEmptyMovieClip("move", 50);
    var both = [room.mine, n];
    for (var i = 0; i < 2; i++) {
        var side = both[i] >> 1;
        var x = frameX(side);
        var y = seatY(both[i] & 1);
        var F = FRAME * S;
        rect(m, x + 4 * S, y + 4 * S, F - 8 * S, F - 8 * S, 0x04101F, 55);
        m.lineStyle(3, 0xFFFFFF, 90);
        m.moveTo(x, y);
        m.lineTo(x + F, y);
        m.lineTo(x + F, y + F);
        m.lineTo(x, y + F);
        m.lineTo(x, y);
        m.lineStyle();
        icon(m, "swap", x + F / 2, y + F / 2, 58 * S, 0xFFFFFF, 95);
    }
    var beat = 0;
    m.onEnterFrame = function () {
        beat += 0.18;
        this._alpha = 82 + 18 * Math.sin(beat);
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
    room = {id: f[1], phase: f[2], host: Number(f[3]), mine: Number(f[4]), open: f[5] == "1", banlist: Number(f[6]), lp: [Number(f[7]), Number(f[8])]};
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
            seat.name = f[5];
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
    question("Swap places?", "<b>" + escapeHtml(name) + "</b> asks to swap places with you.", "You would play on the " + (from < 2 ? "Blue" : "Red") + " team.",
        "Swap", "Stay here", function () {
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
    var note = openDialog(screen, "askDialog", 90, title, 440, 176, done(onNo));
    var ww = note.x1 - note.x0;
    dialogText(note, "text", 7, note.x0, note.y0, ww, 26, 16, "#1B2130", text);
    dialogText(note, "more", 8, note.x0, note.y0 + 28, ww, 24, 13, "#4D5566", more);
    noteButton(note, "yes", 10, note.x1 - 120, note.y1 - 34, 120, 34, yes, true).onRelease = done(onYes);
    noteButton(note, "no", 11, note.x1 - 120 - 8 - 120, note.y1 - 34, 120, 34, no, false).onRelease = done(onNo);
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
var PICK_HELP = "Click a character: the computer plays them here.";
picker.itemRollOver_npcList = function (event) {
    GD.call("setHelpText", [PICK_HELP]);
};
noteButton(picker, "yo3Cancel", 9000, 296, 12, 92, 28, "Cancel", false, false, 13).onRelease = function () {
    GD.call("playSE", ["SE_CANCEL"]);
    closePicker();
};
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
var SEAT_NAMES = [["Blue team", "Blue team"], ["Red team", "Red team"]];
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
    deco.logo._visible = rules._visible = shown;
    deco.lp0._visible = deco.lp1._visible = shown;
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
        }
        GD.call("YO3TagRoster", []);
    }
    if (ticks == 3 && PREVIEW_OPEN) {
        openPicker(1, 1);
    }
    if (ticks == 30 && screen.hover != undefined) {
        // ?hover=SEAT.CLIP: that button pointed at.
        var at = screen.hover.split(".");
        (at[1] == "sit" ? actions["seat" + at[0]].sit : actions["seat" + at[0]].tools[at[1]]).onRollOver();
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

// VS between the teams while no picker is open: the game's font, large and slanted, V in your team's cyan and S in the
// opponents' pink, a dark outline and a soft white glow (Flash's own filters), with ?vs=font; else, as the owner's
// reference has it, the owner's VS picture.
var VS_ART = screen.vs != "font";
var vs = screen.createEmptyMovieClip("vs", 40);
if (VS_ART) {
    picture(vs, "art", 1, "vs", CX - 80 * L.vsScale / 100, L.vsY - 44 * L.vsScale / 100, L.vsScale);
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
picture(deco, "logo", 1, "tag-duel-logo", CX - 210 * L.logoScale / 100, L.logoY, L.logoScale);
// The lobby's terms under the title, bars of signs with their words (drawRules).
var rules = deco.createEmptyMovieClip("rules", 2);
picture(deco, "header0", 3, "team-header-blue", seatX(0) + 1, L.headerY);
picture(deco, "header1", 4, "team-header-red", seatX(1) + 1, L.headerY);
for (var side = 0; side < 2; side++) {
    var color = side == 0 ? CYAN : PINK;
    var fx = frameX(side);
    // The badge (the owner's reference) just under the frame's top edge, from 10 px inside its inner side out towards
    // the centre.
    var bx = side == 0 ? fx + (FRAME - 10) * S : fx - 62 * S;
    var by = 5 * S;
    for (var index = 0; index < 2; index++) {
        // Both badges of a seat: who leads changes with who sits where.
        tint(picture(deco, "badge" + side + index + "a", 10 + side * 2 + index, "order-1st-neutral", bx, seatY(index) + by, 100 * S), color);
        tint(picture(deco, "badge" + side + index + "b", 14 + side * 2 + index, "order-2nd-neutral", bx, seatY(index) + by, 100 * S), color);
        deco["badge" + side + index + "a"]._visible = deco["badge" + side + index + "b"]._visible = false;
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
// The YOU tag inside your frame's top left corner, wherever you sit.
picture(deco, "you", 30, "you-tag", 0, 0, 100 * S);
deco.you._visible = false;
var hint = caption(deco, "hint", 31, L.hintY, L.hintSize, 0xE6F0FA, true, 3);
// The status line: what the start waits for (the server's words), or why something wasn't done.
function drawHint() {
    // The duel's first moments are its start for who sees this screen.
    var text = going ? "The duel is starting..." : room.status;
    var mine = seats[room.mine >> 1][room.mine & 1];
    if (!isHost() && room.phase == "open") {
        if (room.can) {
            text = "Waiting for " + seats[room.host >> 1][room.host & 1].name + " to start the duel.";
        } else if (mine.state != "ready" && taken() > 2) {
            text = "Choose your deck, then press Ready.";
        }
    } else if (room.phase == "open" && people() == 1 && taken() < 3 && !asked()) {
        text = "Invite players from the player list (bottom left),\nor add a computer.";
    }
    hint.text = noteText != undefined ? noteText : text == undefined ? "" : text;
    hint.textColor = noteText != undefined ? 0xFFD24A : room.can ? 0x9CF5A6 : 0xE6F0FA;
}
// Each team's LP beside the VS on a slanted plate of its colour; golden, with a "x2", when a team plays alone.
var LP_W = H600 ? 112 : 118;
var LP_H = H600 ? 32 : 40;
function drawLp(side) {
    var lp = room.lp[side];
    var twice = lp > Math.min(room.lp[0], room.lp[1]);
    var p = deco.createEmptyMovieClip("lp" + side, 33 + side);
    p._visible = picking == undefined && holder == undefined;
    var color = twice ? 0xFFD24A : side == 0 ? CYAN : PINK;
    var gap = 88 * L.vsScale / 100 + 8;
    var x = side == 0 ? CX - gap - LP_W : CX + gap;
    var y = L.vsY - LP_H / 2;
    var lean = side == 0 ? 10 : -10;
    p.lineStyle(2, color, 100);
    vertical(p, x, y, LP_W, LP_H, [0x1B3358, 0x0A1730], [0, 1]);
    p.moveTo(x + lean, y);
    p.lineTo(x + LP_W + lean, y);
    p.lineTo(x + LP_W - lean, y + LP_H);
    p.lineTo(x - lean, y + LP_H);
    p.lineTo(x + lean, y);
    p.endFill();
    p.lineStyle();
    var size = H600 ? 18 : 23;
    var hex = "#" + color.toString(16);
    dialogText(p, "t", 1, x, y + (LP_H - size - 8) / 2, LP_W, size + 10, size, "#FFFFFF", "<b><i>" + lp + "</i></b> <font size=\"" + Math.round(size * 0.6) + "\" color=\"" + hex + "\"><b>LP</b></font>", "center");
    if (twice) {
        var badge = p.createEmptyMovieClip("twice", 2);
        badge._x = side == 0 ? x + 4 : x + LP_W - 4;
        badge._y = y;
        badge.beginFill(0xFFD24A, 100);
        disc(badge, 0, 0, 14);
        badge.endFill();
        dialogText(badge, "t", 1, -14, -11, 28, 22, 14, "#2A1C00", "<b>x2</b>", "center");
        badge.useHandCursor = false;
        badge.onRollOver = function () {
            tip("One against two", "Playing alone, this team starts with twice the LP.", this._x, this._y - 14, undefined, [this._x - 15, this._y - 15, this._x + 15, this._y + 15]);
        };
        badge.onRollOut = badge.onDragOut = untip;
    }
}
// The lobby's terms under its name, as signs whose cards say them: the clock (none for one person against computers), the banlist
// (the characters' decks are never checked) and who may join, the last two the host's to change.
var rulesLook = undefined;
function drawRules() {
    var clock = (people() > 1 || asked()) && turnSeconds != 0;
    var list = banlistName(room.banlist);
    var look = [clock, list, room.open, isHost(), room.phase, room.lp].join("/");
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
    var term = function (i, glyph, title, more, act) {
        roundButton(rules, "term" + i, 1 + i, CX + (i - 1) * 46, L.termY, 18, glyph, false, title, more, act, false, undefined);
    };
    term(0, "clock", clock ? turnSeconds + " seconds a turn" : "No time limit", clock ? "Every duelist has this long for each of their turns." : "Against the computer alone nobody is in a hurry.");
    var line = caption(rules, "line", 9, L.termY + 20, 13, 0xDCE8F4, false, 1);
    line.text = (clock ? turnSeconds + " s a turn" : "No time limit") + "  -  " + (list != "" ? list : "No banlist") + "  -  " + (room.open ? "Open" : "Invite only");
    term(1, "list", "Banlist: " + (list != "" ? list : "none"), "Every player's deck follows it." + (free ? " Click to choose another, above your deck." : ""), free ? function () {
        openDecks(room.mine >> 1, room.mine & 1);
    } : undefined);
    term(2, room.open ? "globe" : "lock", room.open ? "Open to everyone" : "Only by invitation",
        (room.open ? "Others find this lobby under Duel, Tag Duel and can join." : "Invite players from the player list.") + (free ? " Click to change it." : ""), free ? function () {
            ask("open|" + (room.open ? "0" : "1"));
        } : undefined);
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
// Right of the map's emblem, which another of the game's movies draws over the top left corner.
var back = screen.attachMovie("ExitButton", "back", 60, {_x: 76, _y: 6});
back.addEventListener("click", function () {
    if (taken() > 1 || asked()) {
        question("Tag Duel", "Leave this lobby?", people() < 2 ? (asked() ? "It closes, and the invitation is off." : "It closes, and its computers go with it.")
            : isHost() ? "The next player leads it." : "The others stay in it.", "Leave", "Stay", leave);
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
// The main button (the owner's: a picture a state, in one place): the host's Start Tag Duel, disabled until the server
// says the lobby can start; the others' Ready and Cancel Ready.
var duel = screen.createEmptyMovieClip("duel", 61);
var BUTTON_KINDS = ["start-tag-duel", "ready", "ready-cancel"];
var BUTTON_STATES = ["normal", "hover", "pressed", "disabled"];
duel._x = CX - 128 * L.buttonScale / 100;
duel._y = L.buttonY;
duel._xscale = duel._yscale = L.buttonScale;
for (var k = 0; k < BUTTON_KINDS.length; k++) {
    for (var b = 0; b < BUTTON_STATES.length - (k > 0 ? 1 : 0); b++) {
        picture(duel, "b" + k + b, 1 + k * 4 + b, BUTTON_KINDS[k] + "-" + BUTTON_STATES[b], 0, 0);
    }
}
// Its hit box: the face inside the canvas's margin, the same in every state.
duel.beginFill(0, 0);
duel.moveTo(8, 4);
duel.lineTo(248, 4);
duel.lineTo(248, 44);
duel.lineTo(8, 44);
duel.endFill();
function usableButton() {
    return room != undefined && room.phase == "open" && !started && (!isHost() || room.can);
}
function showButton() {
    var able = usableButton();
    var kind = isHost() ? 0 : seats[room.mine >> 1][room.mine & 1].state == "ready" ? 2 : 1;
    // A guest's button has no disabled picture: the start's, which says what is happening.
    var state = !able ? 3 : duel.down ? 2 : duel.over ? 1 : 0;
    var shown = room == undefined ? "b03" : "b" + (able ? kind : 0) + state;
    for (var k = 0; k < BUTTON_KINDS.length; k++) {
        for (var b = 0; b < BUTTON_STATES.length; b++) {
            duel["b" + k + b]._visible = "b" + k + b == shown;
        }
    }
    duel.useHandCursor = able;
}
duel.onRollOver = function () {
    this.over = true;
    if (usableButton()) {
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
    if (room == undefined || room.phase != "open" || started) {
        return;
    }
    if (!isHost()) {
        var wasReady = seats[room.mine >> 1][room.mine & 1].state == "ready";
        GD.call("playSE", [wasReady ? "SE_CANCEL" : "SE_DECIDE"]);
        ask("ready|" + (wasReady ? "0" : "1") + "|" + youDeck);
        return;
    }
    if (!room.can) {
        GD.call("playSE", ["SE_CANCEL"]);
        screen.yo3Note(room.status);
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
};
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
    holderAt = [side, index];
    holderTitle = holderSeat.slot == YOU ? youName + "'s Deck" : chars[holderSeat.slot].name + "'s Deck";
    // The game's card window shows the card under the pointer, as it does at the game's own Select Deck.
    GD.call("YO3TagCardWindow", [true]);
    GD.call("playSE", ["SE_DECIDE"]);
    gameCall = _global.gfx.io.GameDelegate.call;
    _global.gfx.io.GameDelegate.call = holderCall;
    holder = screen.createEmptyMovieClip("holder", 70);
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
    noteButton(holder, "yo3Cancel", 9005, ok._x + gap - 4, ok._y - 3, 116, 32, "Cancel", false, false, 14).onRelease = function () {
        gameCall.apply(_global.gfx.io.GameDelegate, ["playSE", ["SE_CANCEL"]]);
        closeDecks(-1);
    };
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
    return id == UNLIMITED ? "Unlimited" : "";
}
var BANLIST_ROWS = 12;
var BANLIST_ROW = 24;
var BANLIST_BAR = 16;
function banlistBox() {
    var yours = holderSeat.slot == YOU;
    holder.regName = banlistName(myBanlist);
    // The lobby's banlist is its host's to choose.
    if (!yours || banlists.length == 0 || !isHost()) {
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
        gameCall.apply(_global.gfx.io.GameDelegate, ["setHelpText", ["The banlist of this tag duel: click to choose another."]]);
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
    holder = undefined;
    GD.call("YO3TagCardWindow", [false]);
    showMiddle(true);
    actions._visible = true;
    askedToSwap();
    drawAll();
}
// The preview has no server: its own decks stand in (?decks=1 opens the first opponent's at once).
var PREVIEW_DECKS_ONLY = screen.preview == "1";
