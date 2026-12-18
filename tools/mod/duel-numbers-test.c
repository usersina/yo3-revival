/* The infinite ATK display (duel-numbers-logic.h), without the game: which setProp calls are rewritten and how. */
#include <assert.h>
#include <stdio.h>
#include "duel-numbers-logic.h"

static Yo3Gfx text(const char *s) { Yo3Gfx v = {0}; v.type = 4; v.v.text = s; return v; }
static Yo3Gfx num(double n) { Yo3Gfx v = {0}; v.type = 3; v.v.number = n; return v; }

int main(void) {
    Yo3Gfx out[8]; char texts[8][16]; Yo3Gfx before[3]; char before_text[16];
    Yo3NumbersState st = {0};
#define REWRITE(args, n) yo3_numbers_rewrite(&st, "call", args, n, out, texts, 8, before, before_text)
    /* An infinite ATK (prop 6) and DEF (7) become "∞". */
    Yo3Gfx atk[] = {text("setProp"), num(6), num(9999999), num(0), num(0), num(0)};
    assert(REWRITE(atk, 6) == (YO3_NUMBERS_OUT | YO3_NUMBERS_BEFORE));
    assert(out[2].type == 4 && !strcmp(out[2].v.text, "\xe2\x88\x9e"));
    assert(out[1].type == 3 && out[1].v.number == 6 && out[3].type == 3);
    /* ... after its original, sent first: over an original of 0, "!" (below every text: blue). */
    assert(before[1].v.number == 4 && before[2].type == 4 && !strcmp(before[2].v.text, "!") && !strcmp(yo3_gfx_string(&before[0]), "setProp"));
    Yo3Gfx def[] = {text("setProp"), num(7), num(10000000)};
    assert(REWRITE(def, 3) && !strcmp(out[2].v.text, yo3_infinity) && before[1].v.number == 5);
    /* A finite ATK above the five digits: short, rounded down. 99,999 itself is a number. */
    char s[16];
    yo3_numbers_short(100000, s); assert(!strcmp(s, "100k"));
    yo3_numbers_short(123999, s); assert(!strcmp(s, "123k"));
    yo3_numbers_short(999999, s); assert(!strcmp(s, "999k"));
    yo3_numbers_short(1000000, s); assert(!strcmp(s, "1000k"));
    yo3_numbers_short(1599999, s); assert(!strcmp(s, "1599k"));
    yo3_numbers_short(9999998, s); assert(!strcmp(s, "9999k"));
    yo3_numbers_short(19999998, s); assert(!strcmp(s, yo3_infinity));
    Yo3NumbersState fresh = {0}; st = fresh;
    Yo3Gfx edge[] = {text("setProp"), num(6), num(99999)};
    assert(!REWRITE(edge, 3));
    /* An ordinary ATK goes as it came, its original as decimal text (compared as numbers). */
    Yo3Gfx org[] = {text("setProp"), num(4), num(4000)};
    assert(REWRITE(org, 3) == YO3_NUMBERS_OUT && out[2].type == 4 && !strcmp(out[2].v.text, "4000"));
    Yo3Gfx plain[] = {text("setProp"), num(6), num(4000)};
    assert(!REWRITE(plain, 3));
    Yo3Gfx negative[] = {text("setProp"), num(5), num(-2)};
    assert(REWRITE(negative, 3) && !strcmp(out[2].v.text, "-2"));
    /* Numerronia: 100,000 over 100,000 is white (the same text both), halved to 50,000 a number again, and its original
     * decimal again before it; over 4000, blue; under an original of 200,000, red (the text with "~" after it). */
    Yo3Gfx org_big[] = {text("setProp"), num(4), num(100000)};
    assert(!strcmp((REWRITE(org_big, 3), out[2].v.text), "100000"));
    Yo3Gfx big[] = {text("setProp"), num(6), num(100000)};
    assert(REWRITE(big, 3) == (YO3_NUMBERS_OUT | YO3_NUMBERS_BEFORE) && !strcmp(out[2].v.text, "100k") && !strcmp(before[2].v.text, "100k"));
    Yo3Gfx half[] = {text("setProp"), num(6), num(50000)};
    assert(REWRITE(half, 3) == YO3_NUMBERS_BEFORE && !strcmp(before[2].v.text, "100000"));
    assert(!REWRITE(half, 3)); /* still a number: nothing to send again */
    assert(REWRITE(org, 3) && !strcmp(out[2].v.text, "4000"));
    assert(REWRITE(big, 3) && !strcmp(before[2].v.text, "!"));
    Yo3Gfx org_bigger[] = {text("setProp"), num(4), num(200000)};
    assert(REWRITE(org_bigger, 3) && !strcmp(out[2].v.text, "100k~")); /* an original while the ATK is text: compared */
    /* ∞ over an ∞ original: white (every ∞ is one value). */
    Yo3Gfx org_inf[] = {text("setProp"), num(4), num(19999998)};
    assert(REWRITE(org_inf, 3) && !strcmp(out[2].v.text, "100k~")); /* 100k under it: red */
    assert(REWRITE(atk, 6) && !strcmp(before[2].v.text, yo3_infinity));
    /* The movie's string comparison gives the numbers' order for each choice. */
    assert(strcmp("!", "100k") < 0 && strcmp("!", yo3_infinity) < 0 && strcmp("100k~", "100k") > 0);
    /* Other props, other methods, other invokes, a method by reference (0x44), short or too long calls. */
    Yo3Gfx position[] = {text("setProp"), num(0), num(9999999), num(5)};
    assert(!REWRITE(position, 4));
    Yo3Gfx other[] = {text("setLp"), num(6), num(9999999)};
    assert(!REWRITE(other, 3));
    assert(!yo3_numbers_rewrite(&st, "respond", atk, 6, out, texts, 8, before, before_text));
    const char *name = "setProp"; Yo3Gfx ref = {0}; ref.type = 0x44; ref.v.ref = &name;
    Yo3Gfx by_ref[] = {ref, num(6), num(9999999)};
    assert(REWRITE(by_ref, 3) && !strcmp(out[2].v.text, yo3_infinity));
    assert(!REWRITE(atk, 2));
    assert(!yo3_numbers_rewrite(&st, "call", atk, 6, out, texts, 4, before, before_text));
    Yo3Gfx textual[] = {text("setProp"), num(6), text("12")};
    assert(!REWRITE(textual, 3));
    Yo3Gfx counting[] = {text("setProp"), num(6), num(9999988)};
    /* Each zone's card info keeps its own: Numerronia's DEF as text in zone 0 leaves zone 1's original DEF decimal. */
    Yo3NumbersState states[2][YO3_NUMBERS_ZONES] = {0}; Yo3NumbersState *pick = NULL;
    Yo3Gfx zone0[] = {text("setCurrent"), num(0), num(0)}, zone1[] = {text("setCurrent"), num(1), num(0)};
    assert(yo3_numbers_current("call", zone0, 3, states, &pick) && pick == &states[0][0]);
    Yo3Gfx big_def[] = {text("setProp"), num(7), num(100000)};
    assert(yo3_numbers_rewrite(pick, "call", big_def, 3, out, texts, 8, before, before_text));
    assert(yo3_numbers_current("call", zone1, 3, states, &pick) && pick == &states[1][0]);
    Yo3Gfx org_def[] = {text("setProp"), num(5), num(100)};
    assert(yo3_numbers_rewrite(pick, "call", org_def, 3, out, texts, 8, before, before_text) && !strcmp(out[2].v.text, "100"));
    Yo3Gfx far[] = {text("setCurrent"), num(2), num(0)}, wide[] = {text("setCurrent"), num(0), num(YO3_NUMBERS_ZONES)};
    assert(!yo3_numbers_current("call", far, 3, states, &pick) && !yo3_numbers_current("call", wide, 3, states, &pick));
    /* The field each setProp sets, and whether it shows "∞". */
    const char *path = NULL; int infinite = -1;
    assert(yo3_numbers_field("call", atk, 6, &path, &infinite) && !strcmp(path, "_root.current.txAtk") && infinite == 1);
    assert(yo3_numbers_field("call", plain, 3, &path, &infinite) && !strcmp(path, "_root.current.txAtk") && infinite == 0);
    assert(yo3_numbers_field("call", def, 3, &path, &infinite) && !strcmp(path, "_root.current.txDef") && infinite == 1);
    assert(yo3_numbers_field("call", counting, 3, &path, &infinite) && infinite == 0); /* "9999k" at the digits' size */
    assert(!yo3_numbers_field("call", org, 3, &path, &infinite) && !yo3_numbers_field("call", position, 4, &path, &infinite));
    assert(!yo3_numbers_field("call", other, 3, &path, &infinite) && !yo3_numbers_field("respond", atk, 6, &path, &infinite));
    /* Scaled up from 100 and back: the middle stays where it was. */
    Yo3Place up = yo3_numbers_place(10, 20, 40, 14, 100, 140);
    assert(up.x == 10 + 20 - 28 && up.y == 20 + 7 - 9.8);
    Yo3Place back = yo3_numbers_place(up.x, up.y, 56, 19.6, 140, 100);
    assert(back.x > 9.999 && back.x < 10.001 && back.y > 19.999 && back.y < 20.001);
    Yo3Place same = yo3_numbers_place(10, 20, 40, 14, 100, 100);
    assert(same.x == 10 && same.y == 20);
    /* setLp (player, LP, colour): recognised with its player and LP; anything else not. */
    unsigned player = 9; double lp = -1;
    Yo3Gfx set_lp[] = {text("setLp"), num(1), num(100000), num(0)};
    assert(yo3_lp_call("call", set_lp, 4, &player, &lp) && player == 1 && lp == 100000);
    Yo3Gfx set_lp_small[] = {text("setLp"), num(0), num(8000)};
    assert(yo3_lp_call("call", set_lp_small, 3, &player, &lp) && player == 0 && lp == 8000);
    Yo3Gfx set_lp_bad[] = {text("setLp"), num(2), num(8000)};
    assert(!yo3_lp_call("call", set_lp_bad, 3, &player, &lp));
    Yo3Gfx set_lp_color[] = {text("setLpColor"), num(0), num(1)};
    assert(!yo3_lp_call("call", set_lp_color, 3, &player, &lp) && !yo3_lp_call("respond", set_lp, 4, &player, &lp));
    assert(!yo3_lp_call("call", set_lp, 2, &player, &lp) && !yo3_lp_call("call", atk, 6, &player, &lp));
    /* The picture at a quarter of its pixels (116x56 shows 29x14, a digit's height), centred on the digits by the
     * counter's anchor; a counter scaled 200% shows it at half its pixels. */
    Yo3PicPlace pic = yo3_lp_infinity_place("center", 32, 27, 13, 14, 4, 116, 56, 1);
    assert(pic.scale == 25 && pic.y == 27 && pic.x == 32 - 14.5);
    pic = yo3_lp_infinity_place("right", 100, 10, 13, 14, 4, 116, 56, 1);
    assert(pic.x == 100 - 26 - 14.5 && pic.y == 10);
    pic = yo3_lp_infinity_place("left", 100, 10, 13, 14, 4, 116, 56, 1);
    assert(pic.x == 100 + 26 - 14.5);
    assert(yo3_lp_infinity_place(NULL, 32, 27, 13, 14, 4, 116, 56, 1).x == 32 - 14.5);
    pic = yo3_lp_infinity_place("center", 32, 27, 26, 28, 4, 116, 56, 2);
    assert(pic.scale == 50 && pic.x == 32 - 29 && pic.y == 27);
    /* A picture with room around the sign (160x64) is shown at a quarter too, its middle on the digits' middle. */
    pic = yo3_lp_infinity_place("center", 32, 27, 13, 14, 4, 160, 64, 1);
    assert(pic.scale == 25 && pic.x == 12 && pic.y == 26);
    /* The damage pop-up's calls, and its ∞ from a showDamage of ±100,000 or more to the next showDamage or hideDamage. */
    double change = 0;
    Yo3Gfx show_loss[] = {text("showDamage"), num(1), num(-100000), num(300), num(200)};
    assert(yo3_damage_call("call", show_loss, 5, &player, &change) == 1 && player == 1 && change == -100000);
    Yo3Gfx set_left[] = {text("setDamage"), num(0), num(38682)};
    assert(yo3_damage_call("call", set_left, 3, &player, &change) == 2 && player == 0 && change == 38682);
    Yo3Gfx hide[] = {text("hideDamage"), num(1)};
    assert(yo3_damage_call("call", hide, 2, &player, &change) == 3 && player == 1 && change == 0);
    assert(!yo3_damage_call("call", set_lp, 4, &player, &change) && !yo3_damage_call("respond", show_loss, 5, &player, &change));
    Yo3Gfx show_bad[] = {text("showDamage"), num(2), num(-100000)};
    assert(!yo3_damage_call("call", show_bad, 3, &player, &change) && !yo3_damage_call("call", show_loss, 2, &player, &change));
    assert(yo3_damage_infinity(0, 1, -100000) == -1 && yo3_damage_infinity(0, 1, 100000) == 1);
    assert(yo3_damage_infinity(0, 1, -99999) == 0 && yo3_damage_infinity(1, 1, 500) == 0);
    assert(yo3_damage_infinity(-1, 2, 38682) == -1 && yo3_damage_infinity(0, 2, 38682) == 0);
    assert(yo3_damage_infinity(-1, 3, 0) == 0 && yo3_damage_infinity(1, 3, 0) == 0);
    /* The card panel's ATK/DEF line: a number of 9,999,999 or more becomes ∞, the rest stays (the HTML too). */
    char panel[64];
    assert(yo3_panel_infinity("ATK 19999998/DEF 0", panel, sizeof panel) && !strcmp(panel, "ATK \xe2\x88\x9e/DEF 0"));
    assert(yo3_panel_infinity("<font color=\"#20c820\">ATK 9999999</font>/DEF 19999998", panel, sizeof panel)
        && !strcmp(panel, "<font color=\"#20c820\">ATK \xe2\x88\x9e</font>/DEF \xe2\x88\x9e"));
    assert(!yo3_panel_infinity("ATK 2000/DEF 100", panel, sizeof panel) && !strcmp(panel, "ATK 2000/DEF 100"));
    assert(yo3_panel_infinity("ATK 9999998/DEF ?", panel, sizeof panel) && !strcmp(panel, "ATK 9999k/DEF ?"));
    /* Numerronia: both short; a colour's six digits stay as they are. */
    assert(yo3_panel_infinity("ATK 100000/DEF 100000", panel, sizeof panel) && !strcmp(panel, "ATK 100k/DEF 100k"));
    assert(yo3_panel_infinity("<font color=\"#200000\">ATK 150000</font>/DEF 99999", panel, sizeof panel)
           && !strcmp(panel, "<font color=\"#200000\">ATK 150k</font>/DEF 99999"));
    assert(!yo3_panel_infinity("<font color=\"#200000\">ATK 2000</font>", panel, sizeof panel));
    assert(!yo3_panel_infinity("ATK 19999998/DEF 0", panel, 6));
    Yo3Gfx panel_call[11] = {text("setDuelCardText")}, panel_direct[10] = {text("text")};
    assert(yo3_panel_call("call", panel_call, 11) == 10 && yo3_panel_call("setDuelCardText", panel_direct, 10) == 9);
    assert(yo3_panel_call("call", set_lp, 4) == -1 && yo3_panel_call("call", panel_call, 10) == -1 && yo3_panel_call(NULL, panel_call, 11) == -1);
    wchar_t wpanel[32];
    assert(yo3_panel_infinity_w(L"ATK 19999998/DEF 0", wpanel, 32) && !wcscmp(wpanel, L"ATK \x221e/DEF 0"));
    assert(yo3_panel_infinity_w(L"ATK 100000/DEF 10000", wpanel, 32) && !wcscmp(wpanel, L"ATK 100k/DEF 10000"));
    /* 16 bytes each, as the game's values. */
    assert(sizeof(Yo3Gfx) == 16);
    /* The big number marker 0x5F7: a finite LP beyond five digits shows its thousands and a "k" while the counter is
     * at its 99,999; a pop-up of ±99,999 after a change marker its thousands with a "k", kept while it counts, once. */
    {
        Yo3Big big; memset(&big, 0, sizeof big); int k;
        uint32_t lp150[4] = { 1, 0, 150000, 0 }, lp_back[4] = { 1, 0, 0, 0 }, hit[4] = { 0, 1, 100000, 0 }, odd[4] = { 0, 7, 5, 0 };
        assert(yo3_big_lp(&big, 1, 99999, &k) == 99999 && !k);
        yo3_big_marker(&big, lp150);
        assert(yo3_big_lp(&big, 1, 99999, &k) == 150 && k);
        assert(yo3_big_lp(&big, 1, 52000, &k) == 52000 && !k);   /* counting below: the digits */
        assert(yo3_big_lp(&big, 0, 99999, &k) == 99999 && !k);   /* the other side's own */
        yo3_big_marker(&big, lp_back);
        assert(yo3_big_lp(&big, 1, 99999, &k) == 99999 && !k);
        yo3_big_marker(&big, odd);                                /* an unknown kind changes nothing */
        assert(big.lp[0] == 0 && big.change[0] == 0);
        yo3_big_marker(&big, hit);
        assert(yo3_big_damage(&big, 0, 1, -99999, &k) == -100 && k == -1);
        assert(yo3_big_damage(&big, 0, 2, -52000, &k) == -100 && k == -1); /* setDamage keeps it */
        assert(yo3_big_damage(&big, 0, 3, 0, &k) == 0 && k == 0);
        assert(yo3_big_damage(&big, 0, 1, -99999, &k) == -99999 && k == 0); /* used once: a real 99,999 is digits */
        yo3_big_marker(&big, hit);
        assert(yo3_big_damage(&big, 0, 1, 99999, &k) == 100 && k == 1);    /* a gain */
        assert(yo3_big_damage(&big, 0, 1, -1000, &k) == -1000 && k == 0);  /* the next pop-up is its own */
        yo3_big_marker(&big, hit);
        assert(yo3_big_damage(&big, 0, 1, 100000, &k) == 100000 && k == 0); /* an ∞ one is the ∞ picture's */
        /* Its place: after digit 0, by the anchor (NumberSprite.onFigureChanged), as high as a digit. */
        Yo3PicPlace p = yo3_k_place("center", 3, 16, 2, 20, 80);
        assert(p.x == 24 && p.y == 2 && p.scale == 25);
        p = yo3_k_place("right", 4, 30, 0, 34, 136);
        assert(p.x == 0 && p.scale == 25);
        p = yo3_k_place("left", 4, 30, 0, 34, 136);
        assert(p.x == 120);
        p = yo3_k_place("center", 3, 15, 0, 34, 136);
        assert(p.x == 22); /* int() of 22.5, as the movie's own */
    }
    puts("PASS: a field ATK or DEF beyond five digits reaches the movie as \xe2\x88\x9e or 100k, its originals as text giving its colour; setLp, the damage pop-up and the card panel are recognised; a big LP or change shows its thousands and a k");
    return 0;
}
