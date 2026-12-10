/* The new Types' rules (new-types-logic.h), without the game: their names, the effect each borrows, and which Flash
 * calls are a new Type's card panel or field label. */
#include <assert.h>
#include <stdio.h>
#include <wchar.h>
/* duel-numbers-logic.h (Yo3Gfx) comes with it, its other rules unused here. */
#pragma GCC diagnostic ignored "-Wunused-function"
#include "new-types-logic.h"

static Yo3Gfx text(const char *s) { Yo3Gfx v = {0}; v.type = 4; v.v.text = s; return v; }
static Yo3Gfx num(double n) { Yo3Gfx v = {0}; v.type = 3; v.v.number = n; return v; }

int main(void) {
    /* 25 to 28 and nothing else. */
    assert(yo3_new_type(25) == 0 && yo3_new_type(26) == 1 && yo3_new_type(27) == 2 && yo3_new_type(28) == 3);
    assert(yo3_new_type(24) == -1 && yo3_new_type(29) == -1 && yo3_new_type(0) == -1 && yo3_new_type(25.5) == -1);
    /* Names by language: English, and a language out of range plays in English. */
    assert(!wcscmp(yo3_new_type_name(0, 1), L"Illusion") && !wcscmp(yo3_new_type_name(1, 1), L"Creator God"));
    assert(!wcscmp(yo3_new_type_name(2, 1), L"Wyrm") && !wcscmp(yo3_new_type_name(1, 9), L"Creator God"));
    assert(!wcscmp(yo3_new_type_name(1, 2), L"Sch\x00f6pfergott") && !wcscmp(yo3_new_type_name(1, 3), L"Dieu Cr\x00e9" L"ateur"));
    assert(!wcscmp(yo3_new_type_name(2, 0), L"\x5e7b\x7adc\x65cf") && !wcscmp(yo3_new_type_name(0, 4), L"Illusione"));
    assert(!wcscmp(yo3_new_type_name(3, 1), L"Yokai"));
    assert(!yo3_new_type_name(4, 1) && !yo3_new_type_name(-1, 1));
    for (int l = 0; l < 8; ++l) for (int t = 0; t < 4; ++t) assert(yo3_new_type_name(t, l) && wcslen(yo3_new_type_name(t, l)) < 24);
    /* The attack effect: Spellcaster's, Divine-Beast's, Dragon's; any other race its own, all inside the table of 23. */
    assert(yo3_new_type_effect_race(25) == 18 && yo3_new_type_effect_race(26) == 22 && yo3_new_type_effect_race(27) == 1
           && yo3_new_type_effect_race(28) == 3);
    assert(yo3_new_type_effect_race(5) == 5 && yo3_new_type_effect_race(0) == 0);
    for (int r = 0; r < 29; ++r) if (r != 23 && r != 24) assert(yo3_new_type_effect_race(r) + 1 <= 23);

    /* The card panel: setCardText(ctext, ntext, fname, lv, col, zok, rac, atk, def), the method first. */
    Yo3TypePanel p = { 0, -1 };
    Yo3Gfx card[] = { text("setCardText"), text("c"), text("n"), text("f"), num(4), num(1), num(3), num(27), num(1800), num(1200) };
    assert(yo3_type_panel("call", card, 10, &p) && p.race_at == 7 && p.type == 2);
    assert(yo3_type_panel_any("call", card, 10));
    card[7] = num(28);
    assert(yo3_type_panel("call", card, 10, &p) && p.race_at == 7 && p.type == 3);
    Yo3Gfx old[] = { text("setCardText"), text("c"), text("n"), text("f"), num(4), num(1), num(3), num(18), num(1800), num(1200) };
    assert(!yo3_type_panel("call", old, 10, &p) && yo3_type_panel_any("call", old, 10));
    /* A Spell with subtype 5 (23 + 5) is no Yokai: its attribute is a Spell's (8 and above). */
    Yo3Gfx spell[] = { text("setCardText"), text("c"), text("n"), text("f"), num(0), num(5), num(8), num(28), num(65535), num(65535) };
    assert(!yo3_type_panel("call", spell, 10, &p));
    /* setDuelCardText(ctext, ntext, ntcol, fname, lv, olv, col, zok, rac, adtext, dtext). */
    Yo3Gfx duel[] = { text("setDuelCardText"), text("c"), text("n"), num(0), text("f"), num(4), num(4), num(1), num(5), num(25), text("ATK"), text("") };
    assert(yo3_type_panel("call", duel, 12, &p) && p.race_at == 9 && p.type == 0);
    Yo3Gfx duel_trap[] = { text("setDuelCardText"), text("c"), text("n"), num(0), text("f"), num(0), num(0), num(3), num(9), num(26), text(""), text("") };
    assert(!yo3_type_panel("call", duel_trap, 12, &p));
    /* Other calls, too short, a direct invoke, a race as text. */
    assert(!yo3_type_panel("call", card, 7, &p) && !yo3_type_panel("setCardText", card + 1, 9, &p));
    assert(!yo3_type_panel_any("respond", card, 10) && !yo3_type_panel(NULL, card, 10, &p));
    Yo3Gfx textual[] = { text("setCardText"), text("c"), text("n"), text("f"), num(4), num(1), num(3), text("27") };
    assert(!yo3_type_panel("call", textual, 8, &p));
    const char *method = "setCardText"; Yo3Gfx ref = {0}; ref.type = 0x44; ref.v.ref = &method;
    Yo3Gfx by_ref[] = { ref, text("c"), text("n"), text("f"), num(4), num(1), num(3), num(26) };
    assert(yo3_type_panel("call", by_ref, 8, &p) && p.type == 1);

    /* The field label: setCurrent(side, slot), then setProp(2, race). */
    int c = -1; double r = -1;
    Yo3Gfx current[] = { text("setCurrent"), num(1), num(3) };
    assert(yo3_field_type_call("call", current, 3, &c, &r) == 1 && c == 14);
    Yo3Gfx bad_slot[] = { text("setCurrent"), num(2), num(3) };
    assert(!yo3_field_type_call("call", bad_slot, 3, &c, &r));
    Yo3Gfx prop[] = { text("setProp"), num(2), num(26) };
    assert(yo3_field_type_call("call", prop, 3, &c, &r) == 2 && r == 26);
    Yo3Gfx atk[] = { text("setProp"), num(6), num(26) };
    assert(!yo3_field_type_call("call", atk, 3, &c, &r) && !yo3_field_type_call("respond", prop, 3, &c, &r));
    /* The Trunk's rows: respond(uid, pos, id, num, fname, nam, atk, def, lv, attr, race, cnt, mrk, col, kin, use, rent, newc). */
    int pos = -1, type = -2;
    Yo3Gfx row[18] = { num(16), num(3), num(0), num(7783), text("11212_1"), text("Metaphys Armed Dragon"), num(2800), num(1000),
                       num(7), num(1), num(27), num(1), num(0), num(0), num(3), num(0), num(0), num(0) };
    assert(yo3_type_trunk("respond", row, 18, &pos, &type) && pos == 3 && type == 2);
    row[10] = num(18);
    assert(yo3_type_trunk("respond", row, 18, &pos, &type) && type == -1);
    row[10] = num(25); row[9] = num(8);               /* a Continuous Spell's 23 + 2 */
    assert(yo3_type_trunk("respond", row, 18, &pos, &type) && type == -1);
    row[9] = num(1); row[4].type = 1;                 /* an empty row: fname null */
    assert(yo3_type_trunk("respond", row, 18, &pos, &type) && type == -1);
    row[4] = text("11212_1");
    assert(!yo3_type_trunk("respond", row, 17, &pos, &type) && !yo3_type_trunk("call", row, 18, &pos, &type));
    row[1] = num(2.5);
    assert(!yo3_type_trunk("respond", row, 18, &pos, &type));
    /* Filter by Type: 26 characters carry 25 to 28. An old 25-character selection keeps its original meanings. */
    int f[4] = { 9, 9, 9, 9 };
    yo3_type_filter_flags("0000000000000000000001" "101", f);
    assert(f[0] == 1 && f[1] == 0 && f[2] == 1 && f[3] == 0);
    yo3_type_filter_flags("0000000000000000000000" "0001", f);
    assert(!f[0] && !f[1] && !f[2] && f[3]);
    yo3_type_filter_flags("1111111111111111111111", f);
    assert(!f[0] && !f[1] && !f[2] && !f[3]);
    yo3_type_filter_flags(NULL, f);
    assert(!f[0] && !f[1] && !f[2] && !f[3]);
    puts("new types: ok");
    return 0;
}
