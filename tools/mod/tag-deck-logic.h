#ifndef YO3_TAG_DECK_LOGIC_H
#define YO3_TAG_DECK_LOGIC_H
/* What to do with the game's Select Deck in a tag duel whose deck is chosen already (tag-hall.h), each frame once its list is
 * asked for, without the game: tag-deck-test.c. It stays under its own black cover and OK is pressed as soon as it can be.
 * It is shown after all when the game takes no deck or its movie never gets there: never a black screen to be stuck on. */
enum { YO3_DECK_COVER, YO3_DECK_PRESS, YO3_DECK_SHOW };
#define YO3_DECK_WAIT_MS 5000
static int yo3_deck_step(int chosen, int ready, int pressed, unsigned waited) {
    if(chosen) return YO3_DECK_COVER;
    if(pressed) return YO3_DECK_SHOW;
    if(ready) return YO3_DECK_PRESS;
    return waited>=YO3_DECK_WAIT_MS ? YO3_DECK_SHOW : YO3_DECK_COVER;
}
#endif
