#ifndef YO3_DUEL_THINKING_H
#define YO3_DUEL_THINKING_H
/* An NPC deciding slowly (the language model's mind, #122) shows it as a player deciding does: the server ends the
 * piece sent before the decision with our marker 0x5F5 {side, 1} and follows it with {side, 0}
 * (crates/yo3-server/src/translate/mod.rs, THINKING). On, the cockpit's "Now Thinking" fades in on that side
 * (setThinkingPlayer, which the game calls from 0x503300 only for its own clocks and a CPU duel's phase command) and
 * the portrait's glow moves there (setActivePlayer, 0x503220: the game plays it for the phase's player, so the NPC's
 * decision in the player's turn, a chain, left the glow on the player). Off, the fade goes and the glow goes back to
 * the side the game last gave it. Both are duel_cockpit.swf's GameDelegate callbacks, on the cockpit movie the LP calls
 * go to (duel-numbers.h). The side is the duel's: 0 the client's engine player, as the cockpit's (engine +0x1B0). */
static unsigned duel_glow_game;     /* the side the game's own setActivePlayer last lit */
static int duel_glow_shown=-1;      /* the side lit now, ours or the game's */
static int duel_thinking_side=-1;   /* the side thinking now, or -1 */
static DWORD duel_thinking_since;   /* when it began */
static int duel_thinking_off_due;   /* an off waits for the least time shown */
/* The client plays a piece's commands after its animations, so the on can land just before the off: it stays at least
 * this long, never a flicker. */
#define YO3_THINKING_LEAST_MS 700u

/* The game's setActivePlayer(player) (seen in tag-hall.h's call hook). */
static void duel_thinking_glow(unsigned player) {
    duel_glow_game=player&1u;
    duel_glow_shown=(int)duel_glow_game;
}

static void duel_thinking_light(void *movie, unsigned side) {
    if(duel_glow_shown==(int)side) return;
    GfxValue player=gfx_num(side);
    gfx_invoke(movie,"_root.setActivePlayer",&player,1);
    duel_glow_shown=(int)side;
}

static void duel_thinking_show(void *movie, unsigned side, int on) {
    GfxValue args[2]={gfx_num(side),gfx_bool(on)};
    gfx_invoke(movie,"_root.setThinkingPlayer",args,2);
    duel_thinking_side=on?(int)side:-1;
    duel_thinking_off_due=0;
    if(on) duel_thinking_since=GetTickCount();
    duel_thinking_light(movie,on?side:duel_glow_game);
    char line[64]; snprintf(line,sizeof line,"duel thinking: side %u %s\r\n",side,on?"on":"off");
    tag_log(line);
}

void duel_thinking_command(const uint32_t *params) {
    BYTE *engine=*(BYTE **)game_address(0x82d2c0);
    void *movie=tag_cockpit_movie;
    if(!engine || !movie) return;
    unsigned local=*(unsigned *)(engine+0x1b0)&1u, side=(params[0]&1u)^local;
    if(params[1]) {
        /* Another side still shown (its off held for the least time): it goes first. */
        if(duel_thinking_side>=0 && duel_thinking_side!=(int)side) duel_thinking_show(movie,(unsigned)duel_thinking_side,0);
        duel_thinking_show(movie,side,1);
        return;
    }
    if(duel_thinking_side<0) return;
    if(GetTickCount()-duel_thinking_since<YO3_THINKING_LEAST_MS) { duel_thinking_off_due=1; return; }
    duel_thinking_show(movie,(unsigned)duel_thinking_side,0);
}

/* Each duel scene update: an off that waited goes once the least time is up. */
static void duel_thinking_poll(void) {
    if(!duel_thinking_off_due || duel_thinking_side<0 || !tag_cockpit_movie) return;
    if(GetTickCount()-duel_thinking_since<YO3_THINKING_LEAST_MS) return;
    duel_thinking_show(tag_cockpit_movie,(unsigned)duel_thinking_side,0);
}
void duel_thinking_tick(void) { duel_thinking_poll(); }
#endif
