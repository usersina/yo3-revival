/* Every card of every deck is asked for, in requests the server and the request line take (deck-rows-logic.h). */
#include <assert.h>
#include <stdlib.h>
#include "deck-rows-logic.h"

static unsigned asked[YO3_DECK_CARD_ROWS];
static unsigned ask_all(Yo3DeckRows *r, unsigned banlist, size_t room) {
    static char route[3000];
    unsigned requests=0, n;
    memset(asked,0,sizeof asked);
    while((n=yo3_deck_rows_route(r,banlist,route,room))) {
        assert(n<=YO3_DECK_BATCH && strlen(route)<room && !strncmp(route,"cards?r=",8));
        char *p=route+8; unsigned got=0;
        do { unsigned long row=strtoul(p,&p,10); assert(row<YO3_DECK_CARD_ROWS); asked[row]++; got++; } while(*p++==',');
        assert(got==n);
        char tail[24]; snprintf(tail,sizeof tail,"&b=%u",banlist);
        assert(banlist ? !strcmp(p-1,tail) : !p[-1]);
        ++requests;
    }
    return requests;
}

int main(void) {
    static Yo3DeckRows rows;
    yo3_deck_rows_reset(&rows);
    assert(ask_all(&rows,0,3000)==0);                        /* no decks, no request */
    yo3_deck_rows_reset(&rows);
    /* The report's: 437 different cards, copies aside. */
    for(unsigned copy=0;copy<3;++copy) for(unsigned i=0;i<437;++i) yo3_deck_rows_add(&rows,9000+i);
    yo3_deck_rows_add(&rows,0x4000); yo3_deck_rows_add(&rows,0xffff);
    assert(rows.count==437 && ask_all(&rows,28,3000)==2);
    for(unsigned i=0;i<YO3_DECK_CARD_ROWS;++i) assert(asked[i]==(i>=9000 && i<9437));
    /* Every row there can be, also with little room: the numbers stay whole. */
    for(size_t room=64;room<=3000;room+=2936) {
        yo3_deck_rows_reset(&rows);
        for(unsigned i=0;i<YO3_DECK_CARD_ROWS;++i) yo3_deck_rows_add(&rows,i);
        assert(ask_all(&rows,4000000000u,room)>=YO3_DECK_CARD_ROWS/YO3_DECK_BATCH);
        for(unsigned i=0;i<YO3_DECK_CARD_ROWS;++i) assert(asked[i]==1);
    }
    puts("deck rows: ok");
    return 0;
}
