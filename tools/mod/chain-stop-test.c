/* The stop request's gesture (chain-stop-logic.h), without the game: three quick clicks, never fewer, slower or a hold. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "chain-stop-logic.h"

/* Presses at the given times: how many requests went out. */
static int presses(Yo3ChainStop *s, const unsigned *at, unsigned n) {
    int sent = 0;
    for(unsigned i = 0; i < n; ++i) sent += yo3_chain_stop_press(s, at[i]);
    return sent;
}

int main(void) {
    Yo3ChainStop s; memset(&s, 0, sizeof s);
    /* One click, two clicks, a hold (one press however long): nothing. */
    assert(presses(&s, (unsigned[]){1000}, 1) == 0);
    yo3_chain_stop_reset(&s);
    assert(presses(&s, (unsigned[]){5000, 5200}, 2) == 0);
    yo3_chain_stop_reset(&s);
    /* Three within 1.5 s: one request; three spread out: none. */
    assert(presses(&s, (unsigned[]){10000, 10200, 10400}, 3) == 1);
    assert(presses(&s, (unsigned[]){20000, 21000, 22000}, 3) == 0);
    /* Clicks that answered the game (a reset between) don't add up. */
    yo3_chain_stop_reset(&s);
    assert(presses(&s, (unsigned[]){30000, 30200}, 2) == 0);
    yo3_chain_stop_reset(&s);
    assert(presses(&s, (unsigned[]){30400}, 1) == 0);
    /* Six quick clicks: one request (a burst, then quiet). */
    yo3_chain_stop_reset(&s);
    assert(presses(&s, (unsigned[]){40000, 40150, 40300, 40450, 40600, 40750}, 6) == 1);
    /* A later burst asks again. */
    assert(presses(&s, (unsigned[]){50000, 50200, 50400}, 3) == 1);
    /* Only clicks on the field count: the chat window, the card text panel, the cockpit and the menu bar are elsewhere. */
    assert(yo3_chain_stop_on_field(600, 300, 768) && yo3_chain_stop_on_field(870, 540, 768));  /* the field, the hand */
    assert(!yo3_chain_stop_on_field(600, 660, 768));                                          /* the chat window */
    assert(!yo3_chain_stop_on_field(100, 400, 768));                                          /* the card text */
    assert(!yo3_chain_stop_on_field(600, 40, 768) && !yo3_chain_stop_on_field(600, 750, 768)); /* cockpit, menu bar */
    assert(yo3_chain_stop_on_field(600, 400, 600) && !yo3_chain_stop_on_field(600, 450, 600)); /* the 1024x600 frame */
    puts("PASS: three quick clicks on the field ask to stop once; fewer, slower, a hold, clicks that answered the game "
         "or clicks off the field never");
    return 0;
}
