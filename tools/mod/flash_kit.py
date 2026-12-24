"""The kit (tools/mod/flash/kit.swf): the game's own frames, title bars and buttons cut into pieces our screens put together
at any size (shared/dialog.as). The movie holds no picture: it names the bitmaps of the game's libraries (dlg_lib.swf,
lang_lib.swf, scroll_bar.swf, main_menubar.swf) with ImportAssets2 tags, as the game's own dialogs do, and cuts shapes
out of them. yo3-data puts these definitions into the tag duel lobby's movie (yo3_data::swf::with_library) and serves the
kit itself as data/gfx/yo3_kit.swf for the map's dialogs. Its ids start at FIRST, above every id of the game's movies.

Exports (kit_NAME, sprites with their origin at the top left; a button's piece has a frame per state: 1 normal, 2 pointed at,
3 pressed, 4 unusable):
  w1-w9         the metal window (w1 w2 w3 over w4 w5 w6 over w7 w8 w9; 16 px, the middle row 128 high)
  blue1-3, yellow1-3, red1-3  the title bar with its arcs (64, 16, 64 px; 32 high)
  trim1-3       the thin trim under the title and over the foot (64, 16, 64; 16 high)
  pill1-3       the dialogs' button (24, 16, 24; 24 high), row1-3 a list's (24, 16, 24; 24 high)
  plate1-2      a screen's title plate: the hatched blue (20 px, repeats) and its chrome end (124); 48 high
  icon1-3       a button for a sign: the bottom bar's (20, 2, 20; 32 high; the same four states)
  sign          a small octagon behind a sign (24 by 20; 1 green, 2 blue, 3 black)
  up, down      a scroll bar's arrows (16 by 16; 1 normal, 2 pointed at, 3 pressed), thumb1-3 its thumb (16 wide; 14, 8 and
                14 high), track its line (16 by 16)"""
import struct

FIRST = 20000


class Bits:
    def __init__(self):
        self.s = ""

    def u(self, v, n):
        self.s += format(v, "0%db" % n) if n else ""
        return self

    def i(self, v, n):
        return self.u(v & (1 << n) - 1, n)

    def bytes(self):
        s = self.s + "0" * (-len(self.s) % 8)
        return int(s, 2).to_bytes(len(s) // 8, "big") if s else b""


def tag(code, body):
    if len(body) < 63:
        return struct.pack("<H", code << 6 | len(body)) + body
    return struct.pack("<HI", code << 6 | 0x3F, len(body)) + body


def rect(x0, x1, y0, y1):
    n = 18
    return Bits().u(n, 5).i(x0, n).i(x1, n).i(y0, n).i(y1, n).bytes()


class Kit:
    def __init__(self):
        self.next = FIRST
        self.out = b""
        self.pics = {}

    def id(self):
        self.next += 1
        return self.next - 1

    def use(self, library, name):
        """The id of a symbol of a game's movie, imported once."""
        if (library, name) not in self.pics:
            n = self.pics[library, name] = self.id()
            self.out += tag(71, library.encode() + b"\0" + bytes([1, 0]) + struct.pack("<HH", 1, n) + name.encode() + b"\0")
        return self.pics[library, name]

    def cut(self, picture, x, y, w, h):
        """A rectangle w by h at 0,0 showing `picture` from x,y (unsmoothed, as the game's own shapes)."""
        n = self.id()
        m = Bits().u(1, 1).u(22, 5).i(20 << 16, 22).i(20 << 16, 22).u(0, 1).u(15, 5).i(-x * 20, 15).i(-y * 20, 15).bytes()
        body = struct.pack("<H", n) + rect(0, w * 20, 0, h * 20) + bytes([1, 0x43]) + struct.pack("<H", picture) + m + b"\0"
        s = Bits().u(1, 4).u(0, 4)
        # One fill, no line: fill style 1 from the first corner, then the four sides.
        s.u(0, 1).u(0b00101, 5).u(1, 5).i(0, 1).i(0, 1).u(1, 1)
        for dx, dy in ((w, 0), (0, h), (-w, 0), (0, -h)):
            s.u(0b11, 2).u(14, 4).u(0, 1).u(1 if dy else 0, 1).i((dx or dy) * 20, 16)
        s.u(0, 6)
        self.out += tag(2, body + s.bytes())
        return n

    def sprite(self, name, frames):
        """An exported sprite: a list of frames, each a list of (character, x[, y[, how many times as wide]])."""
        n = self.id()
        body = struct.pack("<HH", n, len(frames))
        for f, placed in enumerate(frames):
            for d, (what, x, *more) in enumerate(placed):
                if f == 0:
                    y, wide = (more + [0, 1])[:2] if len(more) != 1 else (more[0], 1)
                    m = Bits().u(1, 1).u(22, 5).i(wide << 16, 22).i(1 << 16, 22).u(0, 1).u(16, 5).i(x * 20, 16).i(y * 20, 16).bytes()
                    body += tag(26, struct.pack("<BHH", 0x06, d + 1, what) + m)
                else:
                    body += tag(26, struct.pack("<BHH", 0x03, d + 1, what))
            body += tag(12, b"\x07\x00") + tag(1, b"")  # stop
        self.out += tag(39, body + tag(0, b""))
        self.export(n, name)

    def export(self, n, name):
        self.out += tag(56, struct.pack("<HH", 1, n) + b"kit_" + name.encode() + b"\0")


def movie():
    k = Kit()
    dlg = lambda name: k.use("dlg_lib.swf", name)
    for i in range(1, 10):
        k.sprite("w%d" % i, [[(k.cut(dlg("window_0%d" % i), 0, 0, 16, 128 if 4 <= i <= 6 else 16), 0)]])
    for name, prefix in (("blue", "titlebar_0"), ("yellow", "titlebar_yellow_0"), ("red", "titlebar_red_0")):
        for i, w in ((1, 64), (2, 16), (3, 64)):
            k.sprite("%s%d" % (name, i), [[(k.cut(dlg(prefix + str(i)), 0, 0, w, 32), 0)]])
    for i, w in ((1, 64), (2, 16), (3, 64)):
        k.sprite("trim%d" % i, [[(k.cut(dlg("border_0%d" % i), 0, 0, w, 16), 0)]])
    for name, picture, pitch in (("pill", "bmp_btn_02", 32), ("row", "bmp_btn_03", 24)):
        for i, x, w in ((1, 0, 24), (2, 24, 16), (3, 40, 24)):
            k.sprite("%s%d" % (name, i), [[(k.cut(dlg(picture), x, pitch * s, w, 24), 0)] for s in range(4)])
    # The bottom bar's button (the Duel Menu's): its ends without the picture between them; lit, and black with red lamps.
    bar = k.use("main_menubar.swf", "btn_duel.png")
    for i, x, w in ((1, 0, 20), (2, 20, 2), (3, 96, 20)):
        k.sprite("icon%d" % i, [[(k.cut(bar, x + 122 * s, 0, w, 32), 0)] for s in (0, 1, 2, 2)])
    k.sprite("sign", [[(k.cut(dlg("bmp_btn_06"), 0, y, 24, 20), 0)] for y in (0, 20, 40)])
    shop = k.use("lang_lib.swf", "shop_title.png")
    # The hatch repeats every 5 px; no language's word reaches x 119.
    hatch = k.cut(shop, 120, 0, 5, 47)
    k.sprite("plate1", [[(hatch, x) for x in (0, 5, 10, 15)]])
    k.sprite("plate2", [[(k.cut(shop, 125, 0, 124, 47), 0)]])
    for name, first_pic in (("up", 3), ("down", 6)):
        k.sprite(name, [[(k.cut(k.use("scroll_bar.swf", "sbc%02d.png" % (first_pic + s)), 0, 0, 16, 16), 0)] for s in range(3)])
    for i, y, h in ((1, 0, 14), (2, 28, 8), (3, 50, 14)):
        k.sprite("thumb%d" % i, [[(k.cut(k.use("scroll_bar.swf", "sbc%02d.png" % s), 0, y, 16, h), 0)] for s in range(3)])
    k.sprite("track", [[(k.cut(k.use("scroll_bar.swf", "sbc15.png"), 0, 0, 16, 16), 0)]])
    # The game's font, for the texts of a dialog made in the kit's own movie: a field that uses it, so it is loaded.
    font = k.use("gfxfontlib.swf", "$DefaultFont")
    k.out += tag(37, struct.pack("<H", k.id()) + rect(0, 2000, 0, 400) + bytes([0x01, 0x01]) + struct.pack("<HH", font, 280) + b"\0")
    body = rect(0, 1024 * 20, 0, 768 * 20) + struct.pack("<HH", 30 << 8, 1)
    body += tag(69, struct.pack("<I", 0)) + k.out + tag(1, b"") + tag(0, b"")
    return b"FWS" + bytes([8]) + struct.pack("<I", 8 + len(body)) + body
