#ifndef YO3_CHAIN_STOP_H
#define YO3_CHAIN_STOP_H
/* EDOPro's "always chain", on request (docs/protocol.md, "Activation Message"): while the duel plays, the left mouse
 * button held or clicked three times quickly asks the server to stop at the next chain chance, even one where nothing
 * can be activated ("No card or effect can be activated right now. Check the field?"). The button is read each frame of
 * the duel scene as the game's own Activation Message check reads it (0x4C5560: the game object 0x40A500's input at
 * +0x770, vtable +4 with 0 the left button, 1 held), and the request is duelRequestName 0x7A17, bare, sent as the
 * settle answer is (duel-observer.h, duel_request_send); not in a replay. Only while the duel plays: while it waits on
 * the player (the input flag, engine [0x82D2C0] +0x284, docs/client-internals.md) clicks are the player's answers, and
 * the gesture starts over. The server's half: translate/prompts.rs. */
#include "chain-stop-logic.h"
#define YO3_REVIVAL_STOP 0x7a17u
static Yo3ChainStop chain_stop;
static void duel_request_send(unsigned name, const char *key_name, uint32_t value);
static void chain_stop_poll(void) {
    BYTE *engine=*(BYTE **)game_address(0x82d2c0);
    if(!engine || engine[0]==1) return;
    if(engine[0x284]) { memset(&chain_stop,0,sizeof chain_stop); return; }
    void *game = ((void *(*)(void))game_address(0x40a500))();
    if(!game) return;
    void *input = (BYTE *)game + 0x770;
    if(!*(void **)input) return;
    int (__attribute__((thiscall)) *button)(void *, int) = (*(int (__attribute__((thiscall)) ***)(void *, int))input)[1];
    if(!yo3_chain_stop_step(&chain_stop, button(input, 0) == 1, GetTickCount())) return;
    duel_request_send(YO3_REVIVAL_STOP, NULL, 0);
    starter_log("[YO3 MOD] chain stop: asked\r\n");
}
#endif
