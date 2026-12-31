/* The card list's place names (card-places-logic.h), without the game. */
#include <assert.h>
#include <stdio.h>
#include "card-places-logic.h"

int main(void) {
    char out[256];
    /* The hand's cards, then the Deck's; the opponent's place is named the same (the list marks whose a card is). */
    const uint16_t mixed[] = { 0x4b, 0x4b, 0x40, 0xce, 0x4f, 0x4d, 0x4c };
    assert(yo3_place_names(out, sizeof out, mixed, 7, 1) && !strcmp(out, "Hand|Hand|Field|Graveyard|Banished|Deck|Extra Deck"));
    /* A server that sends no places, and a pile's view: nothing to draw. */
    const uint16_t none[] = { 0, 0, 0 };
    assert(!yo3_place_names(out, sizeof out, none, 3, 1) && !out[0]);
    /* A card without one among others keeps its turn. */
    const uint16_t gap[] = { 0x4b, 0, 0x4d };
    assert(yo3_place_names(out, sizeof out, gap, 3, 1) && !strcmp(out, "Hand||Deck"));
    /* An order is one by the server's mark, on every card; it changes no name. A choice of all its cards is none. */
    const uint16_t order[] = { 0x6d, 0x6d }, field[] = { 0x60, 0xe0 }, choice[] = { 0x4d, 0x4d }, half[] = { 0x6d, 0x4d };
    assert(yo3_places_order(order, 2) && yo3_places_order(field, 2));
    assert(!yo3_places_order(choice, 2) && !yo3_places_order(half, 2) && !yo3_places_order(none, 3) && !yo3_places_order(order, 0));
    assert(yo3_place_names(out, sizeof out, order, 2, 1) && !strcmp(out, "Deck|Deck"));
    /* Too long for the room: none rather than names on the wrong cards. */
    char small[10];
    assert(!yo3_place_names(small, sizeof small, mixed, 7, 1) && !small[0]);
    /* Every language names every place; Chinese and an unknown one show English. */
    for (int lang = 0; lang < 7; ++lang)
        for (unsigned zone = 0; zone < 16; ++zone)
            assert((*yo3_place_name(0x40u | zone, lang) != 0) == (zone == 0 || zone >= 0xb));
    assert(!strcmp(yo3_place_name(0x4e, 7), "Graveyard") && !strcmp(yo3_place_name(0x4e, -1), "Graveyard"));
    assert(!strcmp(yo3_place_name(0x4e, 2), "Friedhof"));
    puts("PASS: the card list's cards are named by where they are, in the game's language");
    return 0;
}
