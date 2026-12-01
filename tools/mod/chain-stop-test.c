/* The stop request's gestures (chain-stop-logic.h), without the game: a hold, a burst of clicks, ordinary clicks. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "chain-stop-logic.h"

/* Frames every 16 ms from `from` to `to` with the button `held`: how many requests went out. */
static int frames(Yo3ChainStop *s, int held, unsigned from, unsigned to) {
    int sent = 0;
    for(unsigned t = from; t < to; t += 16) sent += yo3_chain_stop_step(s, held, t);
    return sent;
}

int main(void) {
    Yo3ChainStop s; memset(&s, 0, sizeof s);
    assert(frames(&s, 0, 1000, 2000) == 0);
    /* An ordinary click (150 ms) and a drag-length press under the hold time: nothing. */
    assert(frames(&s, 1, 2000, 2150) == 0 && frames(&s, 0, 2150, 3000) == 0);
    assert(frames(&s, 1, 3000, 3400) == 0 && frames(&s, 0, 3400, 6000) == 0);
    /* A hold: one request, however long it lasts. */
    assert(frames(&s, 1, 6000, 9000) == 1 && frames(&s, 0, 9000, 10000) == 0);
    /* Three clicks within 1.5 s: one request; two are not enough, nor three spread out. */
    assert(frames(&s, 1, 20000, 20100) + frames(&s, 0, 20100, 20300) + frames(&s, 1, 20300, 20400) + frames(&s, 0, 20400, 20600) == 0);
    assert(frames(&s, 1, 20600, 20700) == 1 && frames(&s, 0, 20700, 22000) == 0);
    assert(frames(&s, 1, 30000, 30100) + frames(&s, 0, 30100, 31000) + frames(&s, 1, 31000, 31100) + frames(&s, 0, 31100, 32000) == 0);
    assert(frames(&s, 1, 32000, 32100) == 0 && frames(&s, 0, 32100, 33000) == 0);
    /* Right after a request, quiet: a burst at once doesn't send another. */
    assert(frames(&s, 1, 40000, 41000) == 1 && frames(&s, 0, 41000, 41100) == 0);
    assert(frames(&s, 1, 41100, 41200) + frames(&s, 0, 41200, 41300) == 0);
    puts("PASS: a hold or three quick clicks ask to stop once; ordinary clicks never");
    return 0;
}
