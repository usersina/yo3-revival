/* Select Player's guard (player-select-logic.h), without the game: a model load after a click is dropped, the close
 * waits for a load in progress (whichever player's), a new hover makes the list live again, a stuck screen is said once. */
#include <assert.h>
#include <stdio.h>
#include "player-select-logic.h"

int main(void) {
    Yo3PlayerSelect s = {0};
    const uintptr_t w = 0x1000;

    /* Hover, wait for the model, click: the usual way, nothing held. */
    yo3_select_hover(&s, w);
    assert(yo3_select_model(&s, w));
    yo3_select_pick(&s, w, YO3_PICK_SELECT, 100);
    assert(yo3_select_close(&s, w, 0, 900) == YO3_CLOSE_NOW);
    assert(!yo3_select_stuck(&s, w, 100 + YO3_SELECT_STUCK_MS));          /* closed: nothing to say */

    /* A new window starts over. Click within 30 frames: the late goROver is dropped, for any slot. */
    yo3_select_hover(&s, 0x2000);
    assert(s.window == 0x2000 && s.pick == YO3_PICK_NONE && !s.closed);
    yo3_select_pick(&s, 0x2000, YO3_PICK_SELECT, 50);
    assert(!yo3_select_model(&s, 0x2000) && !yo3_select_model(&s, 0x2000) && s.dropped == 2);

    /* Hover player 1 (its model loading), move to player 2 (another load into the same viewer), click: the close
     * waits while the viewer loads, whichever player's model it is, and goes once it is done. */
    yo3_select_hover(&s, w);
    assert(yo3_select_model(&s, w));
    yo3_select_hover(&s, w);
    assert(yo3_select_model(&s, w));
    yo3_select_pick(&s, w, YO3_PICK_SELECT, 1000);
    assert(yo3_select_close(&s, w, 1, 1200) == YO3_CLOSE_WAIT);
    assert(yo3_select_close(&s, w, 1, 1500) == YO3_CLOSE_WAIT);
    assert(yo3_select_close(&s, w, 0, 1600) == YO3_CLOSE_NOW);

    /* A load that never finishes doesn't keep the screen forever. */
    yo3_select_hover(&s, 0x3000);
    yo3_select_pick(&s, 0x3000, YO3_PICK_SELECT, 10);
    assert(yo3_select_close(&s, 0x3000, 1, 20) == YO3_CLOSE_WAIT);
    assert(yo3_select_close(&s, 0x3000, 1, 20 + YO3_SELECT_HOLD_MS - 1) == YO3_CLOSE_WAIT);
    assert(yo3_select_close(&s, 0x3000, 1, 20 + YO3_SELECT_HOLD_MS) == YO3_CLOSE_GIVE_UP);

    /* An empty slot (player creation) or Delete stays on the screen; a hover after it makes the list live again. */
    yo3_select_hover(&s, 0x4000);
    yo3_select_pick(&s, 0x4000, YO3_PICK_EMPTY, 10);
    assert(!yo3_select_model(&s, 0x4000));
    assert(!yo3_select_stuck(&s, 0x4000, 10 + 10 * YO3_SELECT_STUCK_MS));
    yo3_select_hover(&s, 0x4000);
    assert(yo3_select_model(&s, 0x4000));

    /* A pick whose screen never closes is said once, after YO3_SELECT_STUCK_MS. */
    yo3_select_pick(&s, 0x4000, YO3_PICK_SELECT, 500);
    assert(!yo3_select_stuck(&s, 0x4000, 500 + YO3_SELECT_STUCK_MS - 1));
    assert(!yo3_select_stuck(&s, 0x5000, 500 + YO3_SELECT_STUCK_MS));     /* another window's frame */
    assert(yo3_select_stuck(&s, 0x4000, 500 + YO3_SELECT_STUCK_MS));
    assert(!yo3_select_stuck(&s, 0x4000, 500 + 2 * YO3_SELECT_STUCK_MS));
    assert(yo3_pick_name(YO3_PICK_CANCEL)[0] == 'C');

    puts("PASS: Select Player drops a model load after a click and holds the close while one loads");
    return 0;
}
