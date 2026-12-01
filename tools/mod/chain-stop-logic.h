#ifndef YO3_CHAIN_STOP_LOGIC_H
#define YO3_CHAIN_STOP_LOGIC_H
/* The player asking to stop at the next chain chance (EDOPro's "always chain", on request; chain-stop.h): the left
 * mouse button held for YO3_STOP_HOLD_MS, or YO3_STOP_CLICKS presses within YO3_STOP_CLICKS_MS, while the duel plays.
 * One request per hold or burst, then quiet for YO3_STOP_QUIET_MS. No Windows calls: chain-stop-test.c runs it. */
#define YO3_STOP_HOLD_MS 500u
#define YO3_STOP_CLICKS 3u
#define YO3_STOP_CLICKS_MS 1500u
#define YO3_STOP_QUIET_MS 1000u

typedef struct {
    int held, fired_this_hold, sent_ever;
    unsigned since, last_sent;
    unsigned presses[YO3_STOP_CLICKS];
    unsigned count;
} Yo3ChainStop;

/* One frame: whether the left button is held now (the game's own reading, 1 when held), at `now` milliseconds. Returns
 * 1 when the request goes out on this frame. */
static int yo3_chain_stop_step(Yo3ChainStop *s, int held, unsigned now) {
    int fire = 0;
    if(held && !s->held) {
        s->since = now;
        s->fired_this_hold = 0;
        for(unsigned i = YO3_STOP_CLICKS - 1; i > 0; --i) s->presses[i] = s->presses[i - 1];
        s->presses[0] = now;
        if(s->count < YO3_STOP_CLICKS) s->count++;
        if(s->count == YO3_STOP_CLICKS && now - s->presses[YO3_STOP_CLICKS - 1] <= YO3_STOP_CLICKS_MS) fire = 1;
    }
    s->held = held;
    if(held && !s->fired_this_hold && now - s->since >= YO3_STOP_HOLD_MS) fire = 1;
    if(!fire || (s->sent_ever && now - s->last_sent < YO3_STOP_QUIET_MS)) return 0;
    s->fired_this_hold = held;
    s->sent_ever = 1;
    s->last_sent = now;
    s->count = 0;
    return 1;
}
#endif
