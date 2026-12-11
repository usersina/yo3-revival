/* The tag duels' slide (tag-slide-logic.h), without the game: the phases and their timing, which cards move, and the
 * offset that holds while the game places a node, without adding up. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "tag-slide-logic.h"

static uint16_t place(unsigned side, unsigned zone, unsigned index) { return (uint16_t)(side | zone << 1 | index << 6); }

int main(void) {
    static Yo3TagSlide s;
    int hold;
    /* The hand, the Extra Deck and the Deck of that side move; its field, Graveyard and the other side don't. */
    assert(yo3_slide_moves(place(0, 11, 3), 0) && yo3_slide_moves(place(0, 12, 0), 0) && yo3_slide_moves(place(0, 13, 39), 0));
    assert(yo3_slide_moves((uint16_t)(place(1, 11, 0) | 0x4000), 1));
    assert(!yo3_slide_moves(place(0, 2, 0), 0) && !yo3_slide_moves(place(0, 14, 0), 0) && !yo3_slide_moves(place(1, 11, 0), 0));

    /* Nothing before a marker; a slide in without a slide out is nothing either. */
    assert(yo3_slide_offset(&s, 100, &hold) == 0 && !hold);
    yo3_slide_marker(&s, 0, 1, 100);
    assert(s.phase == YO3_SLIDE_NONE);

    /* Out: the commands wait while the cards leave, then they stay away and the commands play. */
    yo3_slide_marker(&s, 0, 0, 1000);
    float a = yo3_slide_offset(&s, 1000, &hold); assert(a == 0 && hold);
    float b = yo3_slide_offset(&s, 1000 + YO3_SLIDE_OUT_MS / 2, &hold); assert(b > 0 && b < YO3_SLIDE_DISTANCE && hold);
    assert(yo3_slide_offset(&s, 1000 + YO3_SLIDE_OUT_MS, &hold) == YO3_SLIDE_DISTANCE && !hold && s.phase == YO3_SLIDE_AWAY);
    assert(yo3_slide_offset(&s, 3000, &hold) == YO3_SLIDE_DISTANCE && !hold);
    /* The other side's marker waits its turn. */
    yo3_slide_marker(&s, 1, 0, 3000);
    assert(s.side == 0 && s.phase == YO3_SLIDE_AWAY);

    /* In: back from the same edge to the cards' own places, the commands waiting again, then over. Out speeds up (less
     * than half the way at half the time), in slows down (more than half). */
    assert(b < YO3_SLIDE_DISTANCE / 2);
    yo3_slide_marker(&s, 0, 1, 4000);
    assert(yo3_slide_offset(&s, 4000, &hold) == YO3_SLIDE_DISTANCE && hold);
    float c = yo3_slide_offset(&s, 4000 + YO3_SLIDE_IN_MS / 2, &hold); assert(c > 0 && c < YO3_SLIDE_DISTANCE / 2 && hold);
    assert(yo3_slide_offset(&s, 4000 + YO3_SLIDE_IN_MS, &hold) == 0 && !hold && s.phase == YO3_SLIDE_NONE);

    /* A swap whose slide in never comes slides back by itself. */
    yo3_slide_marker(&s, 1, 0, 10000);
    yo3_slide_offset(&s, 10000 + YO3_SLIDE_OUT_MS, &hold);
    assert(yo3_slide_offset(&s, 10000 + YO3_SLIDE_OUT_MS + YO3_SLIDE_AWAY_MAX_MS, &hold) == YO3_SLIDE_DISTANCE && hold);
    assert(s.phase == YO3_SLIDE_IN);
    yo3_slide_offset(&s, 10000 + YO3_SLIDE_OUT_MS + YO3_SLIDE_AWAY_MAX_MS + YO3_SLIDE_IN_MS, &hold);
    assert(s.phase == YO3_SLIDE_NONE);

    /* A node keeps its offset without it adding up, and takes the game's new place when the game moves it. */
    memset(&s, 0, sizeof s);
    int node;
    float at[3] = {900, 10, -592}, out[3];
    assert(yo3_slide_place(&s, &node, at, -100, out) && out[0] == 900 && out[1] == 10 && out[2] == -692);
    assert(yo3_slide_place(&s, &node, out, -200, out) && out[2] == -792);  /* our own write: the base stays -592 */
    float moved[3] = {-900, 10, -270};                                       /* the game placed it elsewhere */
    assert(yo3_slide_place(&s, &node, moved, -200, out) && out[0] == -900 && out[2] == -470 && s.used == 1);
    /* Over: a last pass with no offset puts it back on its base, or keeps the game's place if it moved it since. */
    assert(yo3_slide_place(&s, &node, out, 0, out) && out[2] == -270);
    yo3_slide_place(&s, &node, at, 50, out);
    float elsewhere[3] = {1, 2, 3};
    assert(yo3_slide_place(&s, &node, elsewhere, 0, out) && out[0] == 1 && out[2] == 3);
    yo3_slide_clear(&s);
    assert(s.used == 0);
    /* A full table refuses rather than overwrites. */
    static int many[YO3_SLIDE_NODES + 1];
    for(unsigned i = 0; i < YO3_SLIDE_NODES; ++i) assert(yo3_slide_place(&s, &many[i], at, 1, out));
    assert(!yo3_slide_place(&s, &many[YO3_SLIDE_NODES], at, 1, out));
    puts("PASS: the tag swap slides its side's hand and piles out and the partner's in, holding the duel meanwhile");
    return 0;
}
