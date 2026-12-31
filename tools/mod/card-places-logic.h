#ifndef YO3_CARD_PLACES_LOGIC_H
#define YO3_CARD_PLACES_LOGIC_H
/* The card list's place names (card-places.h), without the game. A card's place as the server sends it in command 0x3F1
 * (crates/yo3-server/src/wire.rs, `list`): its client zone as Konami's logs give it (0 the field, 0xB the hand, 0xC the
 * Extra Deck, 0xD the Deck, 0xE the Graveyard, 0xF banished), 0x80 for the opponent's, and our 0x40 on every card to
 * label: a server that sends none leaves zeroes, which name nothing. The name is the place alone: its colour
 * says whose the card is, from the list's own mark. Languages as the game numbers them (language.h): J E G F I S K C; Chinese shows English, as the new
 * Types do. UTF-8, as the game's Flash texts. */
#include <stdint.h>
#include <string.h>

#define YO3_PLACE_LABELLED 0x40u
#define YO3_PLACE_ORDER 0x20u
#define YO3_LIST_CARDS 300u /* the engine's room for a list (0x521CC0) */

static const char *yo3_place_name(unsigned place, int language) {
    static const char *const names[7][6] = {
        /* フィールド 手札 エクストラデッキ デッキ 墓地 除外 */
        { "\xe3\x83\x95\xe3\x82\xa3\xe3\x83\xbc\xe3\x83\xab\xe3\x83\x89", "\xe6\x89\x8b\xe6\x9c\xad",
          "\xe3\x82\xa8\xe3\x82\xaf\xe3\x82\xb9\xe3\x83\x88\xe3\x83\xa9\xe3\x83\x87\xe3\x83\x83\xe3\x82\xad",
          "\xe3\x83\x87\xe3\x83\x83\xe3\x82\xad", "\xe5\xa2\x93\xe5\x9c\xb0", "\xe9\x99\xa4\xe5\xa4\x96" },
        { "Field", "Hand", "Extra Deck", "Deck", "Graveyard", "Banished" },
        { "Spielfeld", "Hand", "Extra Deck", "Deck", "Friedhof", "Verbannt" },
        { "Terrain", "Main", "Extra Deck", "Deck", "Cimeti\xc3\xa8re", "Banni" },
        { "Terreno", "Mano", "Extra Deck", "Deck", "Cimitero", "Bandito" },
        { "Campo", "Mano", "Extra Deck", "Deck", "Cementerio", "Desterrado" },
        /* 필드 패 엑스트라 덱 덱 묘지 제외 */
        { "\xed\x95\x84\xeb\x93\x9c", "\xed\x8c\xa8", "\xec\x97\x91\xec\x8a\xa4\xed\x8a\xb8\xeb\x9d\xbc \xeb\x8d\xb1",
          "\xeb\x8d\xb1", "\xeb\xac\x98\xec\xa7\x80", "\xec\xa0\x9c\xec\x99\xb8" },
    };
    if (!(place & YO3_PLACE_LABELLED)) return "";
    unsigned zone = place & 0xf;
    int at = zone == 0 ? 0 : zone >= 0xb ? (int)zone - 0xa : -1;
    return at < 0 ? "" : names[language >= 0 && language < 7 ? language : 1][at];
}

/* Whether the list is an order of all its cards, by the server's mark on each (`list::ORDER`). Never told by the picks
 * alone: a choice that can take every card (Ra's Disciple, Pot of Avarice) needs as many. */
static int yo3_places_order(const uint16_t *places, unsigned n) {
    if (!n || n > YO3_LIST_CARDS) return 0;
    for (unsigned i = 0; i < n; ++i) if (!(places[i] & YO3_PLACE_ORDER)) return 0;
    return 1;
}

/* The names of a list's `n` cards, "|" between them. 0, and an empty text, when no card has one or they don't fit. */
static int yo3_place_names(char *out, size_t cap, const uint16_t *places, unsigned n, int language) {
    size_t at = 0; int any = 0;
    if (!cap) return 0;
    out[0] = 0;
    for (unsigned i = 0; i < n && i < YO3_LIST_CARDS; ++i) {
        const char *name = yo3_place_name(places[i], language);
        size_t size = strlen(name);
        if (at + size + 2 > cap) { out[0] = 0; return 0; }
        if (i) out[at++] = '|';
        memcpy(out + at, name, size); at += size; out[at] = 0;
        any |= size != 0;
    }
    if (!any) out[0] = 0;
    return any;
}
#endif
