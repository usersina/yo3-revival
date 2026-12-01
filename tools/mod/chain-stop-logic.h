#ifndef YO3_CHAIN_STOP_LOGIC_H
#define YO3_CHAIN_STOP_LOGIC_H
/* The player asking to stop at the next chain chance (EDOPro's "always chain", on request; chain-stop.h): three presses
 * of the left mouse button within YO3_STOP_CLICKS_MS while the duel plays. One request per burst, then quiet for
 * YO3_STOP_QUIET_MS. Holding the button is the game's own gesture (Activation Message: "hold the Left Mouse button" to
 * see the questions), so it counts as one press here. No Windows calls: chain-stop-test.c runs it. */
#define YO3_STOP_CLICKS 3u
#define YO3_STOP_CLICKS_MS 1500u
#define YO3_STOP_QUIET_MS 1000u

typedef struct {
    unsigned presses[YO3_STOP_CLICKS];
    unsigned count, last_sent;
    int sent_ever;
} Yo3ChainStop;

/* A press of the left button at `now` milliseconds: 1 when it completes a burst and the request goes out. */
static int yo3_chain_stop_press(Yo3ChainStop *s, unsigned now) {
    for(unsigned i = YO3_STOP_CLICKS - 1; i > 0; --i) s->presses[i] = s->presses[i - 1];
    s->presses[0] = now;
    if(s->count < YO3_STOP_CLICKS) s->count++;
    if(s->count < YO3_STOP_CLICKS || now - s->presses[YO3_STOP_CLICKS - 1] > YO3_STOP_CLICKS_MS) return 0;
    s->count = 0;
    if(s->sent_ever && now - s->last_sent < YO3_STOP_QUIET_MS) return 0;
    s->sent_ever = 1;
    s->last_sent = now;
    return 1;
}

/* The game waits on the player: clicks there are answers, and a burst starts over. */
static void yo3_chain_stop_reset(Yo3ChainStop *s) { s->count = 0; }
#endif
