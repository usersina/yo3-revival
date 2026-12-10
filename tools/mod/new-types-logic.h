#ifndef YO3_NEW_TYPES_LOGIC_H
#define YO3_NEW_TYPES_LOGIC_H
/* The Types no card of the game has (Illusion, Creator God, Wyrm and Yokai), as the client's numbers 25 to 28 (after its 22
 * monster Types and the Spells' 23 and Traps' 24): their names in each of the game's languages, what the card panel's
 * Flash calls carry, and the attack effect each borrows. Without the game or Windows; new-types-test.c tests it,
 * new-types.h patches the game. Evidence: docs/client-internals.md, "Types the game never had". */
#include <stddef.h>
#include <string.h>
#include "duel-numbers-logic.h"

#define YO3_NEW_TYPE_FIRST 25
#define YO3_NEW_TYPES 4

/* 0 to 3 for the client's race 25 to 28; -1 for any other. */
static int yo3_new_type(double race) {
    return race == 25 ? 0 : race == 26 ? 1 : race == 27 ? 2 : race == 28 ? 3 : -1;
}

/* Each Type's name by the game's language index (0x74E820: 0 Japanese, 1 English, 2 German, 3 French, 4 Italian,
 * 5 Spanish, 6 Korean, 7 Chinese; the game has no Chinese files and plays it in English): the printed cards' words. */
static const wchar_t *const yo3_new_type_names[8][YO3_NEW_TYPES] = {
    { L"\x5e7b\x60f3\x9b54\x65cf", L"\x5275\x9020\x795e\x65cf", L"\x5e7b\x7adc\x65cf", L"\x5996\x602a\x65cf" }, /* 幻想魔族 創造神族 幻竜族 */
    { L"Illusion", L"Creator God", L"Wyrm", L"Yokai" },
    { L"Illusion", L"Sch\x00f6pfergott", L"Wyrm", L"Yokai" },
    { L"Illusion", L"Dieu Cr\x00e9\x0061teur", L"Wyrm", L"Yokai" },
    { L"Illusione", L"Divinit\x00e0 Creatrice", L"Wyrm", L"Yokai" },
    { L"Ilusi\x00f3n", L"Dios Creador", L"Wyrm", L"Yokai" },
    { L"\xd658\xc0c1\xb9c8\xc871", L"\xcc3d\xc870\xc2e0\xc871", L"\xd658\xb8e1\xc871", L"\xc694\xad34\xc871" }, /* 환상마족 창조신족 환룡족 */
    { L"Illusion", L"Creator God", L"Wyrm", L"Yokai" },
};
static const wchar_t *yo3_new_type_name(int type, int language) {
    if (type < 0 || type >= YO3_NEW_TYPES) return NULL;
    return yo3_new_type_names[language >= 0 && language < 8 ? language : 1][type];
}

/* The attack effect (0x4F8A53: the attacker's race + 1 into the table at 0x78A608, 23 entries) each borrows: Illusion a
 * Spellcaster's (18), Creator God a Divine-Beast's (22), Wyrm a Dragon's (1) and Yokai a Fiend's (3). Any other race is its own. */
static int yo3_new_type_effect_race(int race) {
    static const int borrowed[YO3_NEW_TYPES] = { 18, 22, 1, 3 };
    int t = yo3_new_type(race);
    return t < 0 ? race : borrowed[t];
}

/* The card panel's Flash calls, FxDelegate's `call` with the method first (as the game sends them, live):
 *   setCardText(ctext, ntext, fname, lv, col, zok, rac, atk, def)                 Edit Deck, lists, the hover panel
 *   setDuelCardText(ctext, ntext, ntcol, fname, lv, olv, col, zok, rac, adtext, dtext)   in a duel
 * Its movie shows ATK/DEF only for `rac < 23` and its race picture as frame `kind<rac>` (25 to 28 are the Spells'
 * subtype pictures), so a monster of a new Type goes to it as race 0 (no picture) and the DLL draws the Type's own.
 * 1 when `args` is such a call for a monster (attribute below 8) of a new Type: its argument's place and the Type. */
typedef struct { unsigned race_at; int type; } Yo3TypePanel;
static int yo3_type_panel(const char *name, const Yo3Gfx *args, unsigned count, Yo3TypePanel *out) {
    if (!name || strcmp(name, "call") || count < 1) return 0;
    const char *method = yo3_gfx_string(&args[0]);
    unsigned zok, rac;
    if (method && !strcmp(method, "setCardText")) zok = 6, rac = 7;
    else if (method && !strcmp(method, "setDuelCardText")) zok = 8, rac = 9;
    else return 0;
    if (count <= rac || (args[zok].type & 0x8f) != 3 || (args[rac].type & 0x8f) != 3) return 0;
    if (args[zok].v.number >= 8) return 0;
    int type = yo3_new_type(args[rac].v.number);
    if (type < 0) return 0;
    out->race_at = rac;
    out->type = type;
    return 1;
}
/* 1 when `args` is a card panel call at all (a new Type's or not: the DLL's picture hides for the others). */
static int yo3_type_panel_any(const char *name, const Yo3Gfx *args, unsigned count) {
    if (!name || strcmp(name, "call") || count < 1) return 0;
    const char *method = yo3_gfx_string(&args[0]);
    return method && (!strcmp(method, "setCardText") || !strcmp(method, "setDuelCardText"));
}

/* Edit Deck's Filter by Type sends its buttons as '1' or '0' (RaceSearchExecute, 0x467BA0, and its twin 0x495460):
 * the game reads the first 22 (races 1 to 22); with the DLL's buttons (flags/type-filter) it is 26 long and the last
 * four are 25 to 28. A 25-character selection still carries the original three extension flags. */
static void yo3_type_filter_flags(const char *flags, int out[YO3_NEW_TYPES]) {
    size_t n = flags ? strlen(flags) : 0;
    for (int i = 0; i < YO3_NEW_TYPES; ++i) out[i] = n >= 25 && n > (size_t)(22 + i) && flags[22 + i] == '1';
}

/* The Trunk's list (kaban.swf): the game answers each row's KabanGet with `respond(uid, pos, id, num, fname, nam, atk,
 * def, lv, attr, race, cnt, mrk, col, kin, use, rent, newc)`; the row (`_root.kaban.kbpnl.l0<pos>`) shows ATK/DEF only
 * for `race < 23` and its race picture as frame `kind<race>`. 1 for such an answer: its row, and the new Type of a
 * monster in it (-1 for any other card, or an empty row: fname null), whose race goes as 0. */
#define YO3_TRUNK_ARGS 18
#define YO3_TRUNK_RACE 10
static int yo3_type_trunk(const char *name, const Yo3Gfx *args, unsigned count, int *pos, int *type) {
    if (!name || strcmp(name, "respond") || count != YO3_TRUNK_ARGS) return 0;
    for (unsigned i = 1; i <= 3; ++i) if ((args[i].type & 0x8f) != 3) return 0;
    if ((args[9].type & 0x8f) != 3 || (args[YO3_TRUNK_RACE].type & 0x8f) != 3) return 0;
    double row = args[1].v.number;
    if (row < 0 || row > 15 || row != (int)row) return 0;
    *pos = (int)row;
    *type = yo3_gfx_string(&args[4]) && args[9].v.number < 8 ? yo3_new_type(args[YO3_TRUNK_RACE].v.number) : -1;
    return 1;
}

/* The duel field's Type label (duel_fieldinfo.swf): `call("setCurrent", side, slot)` picks a card's info (clip
 * `mcCard<side*11+slot>`), then `call("setProp", 2, race)` shows its Type as frame 2 + race of `mcMonstType` (24 frames:
 * 25 to 28 would stay on Divine-Beast's). 1 for setCurrent (its card), 2 for setProp 2 (its race), else 0. */
static int yo3_field_type_call(const char *name, const Yo3Gfx *args, unsigned count, int *card, double *race) {
    if (!name || strcmp(name, "call") || count < 3) return 0;
    const char *method = yo3_gfx_string(&args[0]);
    if (!method || (args[1].type & 0x8f) != 3 || (args[2].type & 0x8f) != 3) return 0;
    if (!strcmp(method, "setCurrent")) {
        double side = args[1].v.number, slot = args[2].v.number;
        if (side < 0 || side > 1 || slot < 0 || slot > 10) return 0;
        *card = (int)(side * 11 + slot);
        return 1;
    }
    if (!strcmp(method, "setProp") && args[1].v.number == 2) { *race = args[2].v.number; return 2; }
    return 0;
}
#endif
