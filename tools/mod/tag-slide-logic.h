#ifndef YO3_TAG_SLIDE_LOGIC_H
#define YO3_TAG_SLIDE_LOGIC_H
/* Tag duels' partner swap as Tag Force shows it (#97, phase 2), without the game: the slide's phases and timing, which
 * cards it moves, and how each moved scene node keeps its offset while the game places it. tag-slide.h applies it.
 *
 * The server wraps a swap in the marker 0x5F4 {side, phase} (crates/yo3-server/src/translate/mod.rs, TAG_SLIDE):
 * phase 0 slides the side's hand, Deck and Extra Deck out (OUT), they stay off the screen while the swap's commands
 * play (AWAY: tag-slide.h fast-forwards them), and phase 1 slides the partner's back in (IN). Both go towards the side's
 * own edge of the screen, the way Tag Force 3 moves them (about 0.1 s each way, measured frame by frame: out speeding
 * up, in slowing down), along the field's depth: world z, negative on side 0's half (the piles' table 0x7888E8 is
 * (x, z) pairs mirrored for side 1, 0x4FE400). The duel's commands wait while OUT or IN plays. A card's place (+0x82) is its side in bit 0, its zone in bits 1-5 (11 the hand, 12 the Extra Deck, 13 the
 * Deck) and its index in bits 6-13 (DuelCardManager 0x5167F0's writes). */
#include <stdint.h>
#include <string.h>
#define YO3_TAG_SLIDE 0x5f4u
#define YO3_SLIDE_OUT_MS 110u
#define YO3_SLIDE_IN_MS 140u
/* Off the screen whatever the card's place: world units along z, away from the field's middle (the piles sit at
 * z ±592). */
#define YO3_SLIDE_DISTANCE 1600.0f
/* A swap whose phase 1 never comes (a duel ended, a lost marker) slides back by itself. */
#define YO3_SLIDE_AWAY_MAX_MS 15000u
#define YO3_SLIDE_NODES 160u
enum { YO3_SLIDE_NONE, YO3_SLIDE_OUT, YO3_SLIDE_AWAY, YO3_SLIDE_IN };
typedef struct { void *node; float base[3], written[3]; } Yo3SlideNode;
typedef struct {
    int phase;
    unsigned side;          /* the physical side (the card manager's: 0 the local player) */
    uint32_t started;       /* the phase's start (ms) */
    Yo3SlideNode nodes[YO3_SLIDE_NODES];
    unsigned used;
} Yo3TagSlide;

/* Whether a card at this place is one the slide moves on that side: its hand, Extra Deck or Deck. */
static int yo3_slide_moves(uint16_t place, unsigned side) {
    unsigned zone = (place >> 1) & 0x1fu;
    return (place & 1u) == side && zone >= 11 && zone <= 13;
}

/* The marker: phase 0 starts the slide out, 1 the slide in (from wherever the cards are: off the screen, or partway out
 * when the markers come closer together than a slide). */
static void yo3_slide_marker(Yo3TagSlide *s, unsigned side, unsigned phase, uint32_t now) {
    if(phase == 0) {
        if(s->phase != YO3_SLIDE_NONE && s->side != side) return; /* one side at a time: the swaps take turns */
        s->side = side; s->phase = YO3_SLIDE_OUT; s->started = now;
    } else if(phase == 1 && s->phase != YO3_SLIDE_NONE && s->side == side) {
        s->phase = YO3_SLIDE_IN; s->started = now;
    }
}

static float yo3_slide_ease_in(float t) { return t <= 0 ? 0 : t >= 1 ? 1 : t * t; }
static float yo3_slide_ease_out(float t) { return t <= 0 ? 0 : t >= 1 ? 1 : 1 - (1 - t) * (1 - t); }

/* How far off its place the side is now (0 on the field, YO3_SLIDE_DISTANCE off the screen, towards that side's edge),
 * moving to the next phase when one ends; *hold says whether the duel's commands wait. */
static float yo3_slide_offset(Yo3TagSlide *s, uint32_t now, int *hold) {
    uint32_t spent = now - s->started;
    *hold = 0;
    switch(s->phase) {
    case YO3_SLIDE_OUT:
        if(spent >= YO3_SLIDE_OUT_MS) { s->phase = YO3_SLIDE_AWAY; s->started = now; return YO3_SLIDE_DISTANCE; }
        *hold = 1;
        return YO3_SLIDE_DISTANCE * yo3_slide_ease_in((float)spent / YO3_SLIDE_OUT_MS);
    case YO3_SLIDE_AWAY:
        if(spent >= YO3_SLIDE_AWAY_MAX_MS) { s->phase = YO3_SLIDE_IN; s->started = now; *hold = 1; return YO3_SLIDE_DISTANCE; }
        return YO3_SLIDE_DISTANCE;
    case YO3_SLIDE_IN:
        if(spent >= YO3_SLIDE_IN_MS) { s->phase = YO3_SLIDE_NONE; return 0; }
        *hold = 1;
        /* Back from the same edge: the partner steps up where the leaving duelist stood. */
        return YO3_SLIDE_DISTANCE * (1 - yo3_slide_ease_out((float)spent / YO3_SLIDE_IN_MS));
    }
    return 0;
}

/* Where a node goes this frame for the offset `dz` (world z, already signed for the side): the game's own position
 * (`current`) plus the offset. A node the game moved since our last write (a move, a draw, the hand's renumbering) takes
 * its new position as its base; one it didn't keeps its base, so the offset never adds up. 0 when the table is full. */
static int yo3_slide_place(Yo3TagSlide *s, void *node, const float current[3], float dz, float out[3]) {
    Yo3SlideNode *n = NULL;
    for(unsigned i = 0; i < s->used; ++i) if(s->nodes[i].node == node) { n = &s->nodes[i]; break; }
    if(!n) {
        if(s->used == YO3_SLIDE_NODES) return 0;
        n = &s->nodes[s->used++]; n->node = node;
        memcpy(n->base, current, sizeof n->base);
    } else if(memcmp(current, n->written, sizeof n->written)) {
        memcpy(n->base, current, sizeof n->base);
    }
    out[0] = n->base[0]; out[1] = n->base[1]; out[2] = n->base[2] + dz;
    memcpy(n->written, out, sizeof n->written);
    return 1;
}

/* The slide is over: the caller has placed the live nodes once more with no offset (each back on its base, or where the
 * game moved it), so the table forgets them all. Never touches a node: the swap frees the leaving hand's cards. */
static void yo3_slide_clear(Yo3TagSlide *s) { s->used = 0; }
#endif
