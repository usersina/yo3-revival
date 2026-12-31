/* Select Deck in a tag duel whose deck is chosen already (tag-deck-logic.h). */
#include <assert.h>
#include <stdio.h>
#include "tag-deck-logic.h"
int main(void) {
    assert(yo3_deck_step(0,0,0,0)==YO3_DECK_COVER);                     /* its list isn't there yet */
    assert(yo3_deck_step(0,1,0,20)==YO3_DECK_PRESS);
    assert(yo3_deck_step(1,1,1,20)==YO3_DECK_COVER);                    /* taken: black until the janken */
    assert(yo3_deck_step(1,1,0,20)==YO3_DECK_COVER);                    /* the player's own OK came first */
    assert(yo3_deck_step(0,1,1,20)==YO3_DECK_SHOW);                     /* the game refused the deck: the player picks */
    assert(yo3_deck_step(0,0,0,YO3_DECK_WAIT_MS-1)==YO3_DECK_COVER);
    assert(yo3_deck_step(0,0,0,YO3_DECK_WAIT_MS)==YO3_DECK_SHOW);       /* never stuck on black */
    assert(yo3_deck_step(1,0,0,YO3_DECK_WAIT_MS)==YO3_DECK_COVER);
    puts("PASS: a tag duel's Select Deck stays covered, and shows when the game needs the player");
    return 0;
}
