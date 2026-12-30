#ifndef YO3_DECK_ROWS_LOGIC_H
#define YO3_DECK_ROWS_LOGIC_H
#include <stdint.h>
#include <stdio.h>
#include <string.h>

/* The cards of all your decks, each asked of the server once (/web/tag/cards), as many requests as it takes: the server
 * answers at most 400 rows, and a request line has its own room. One request for all of them left the decks past the 400th
 * different card short (a player's 18 decks held 399: Wicked Gods showed 29 of its 40 cards, 2026-12-29). */
#define YO3_DECK_CARD_ROWS 0x4000
#define YO3_DECK_BATCH 400
typedef struct { uint8_t wanted[YO3_DECK_CARD_ROWS/8]; unsigned next, count; } Yo3DeckRows;

static void yo3_deck_rows_reset(Yo3DeckRows *r) { memset(r,0,sizeof *r); }
static void yo3_deck_rows_add(Yo3DeckRows *r, unsigned row) {
    if(row>=YO3_DECK_CARD_ROWS || r->wanted[row/8]>>(row%8)&1) return;
    r->wanted[row/8]|=(uint8_t)(1u<<(row%8)); r->count++;
}
/* The next request's route in `out` ("cards?r=ROW,ROW,...&b=BANLIST"), whole numbers only; 0 when every row was asked. */
static unsigned yo3_deck_rows_route(Yo3DeckRows *r, unsigned banlist, char *out, size_t size) {
    unsigned n=0;
    int len=snprintf(out,size,"cards?r=");
    for(; r->next<YO3_DECK_CARD_ROWS && n<YO3_DECK_BATCH && (size_t)len+24<size; ++r->next)
        if(r->wanted[r->next/8]>>(r->next%8)&1) len+=snprintf(out+len,size-len,"%s%u",n++?",":"",r->next);
    if(n && banlist) snprintf(out+len,size-len,"&b=%u",banlist);
    return n;
}
#endif
