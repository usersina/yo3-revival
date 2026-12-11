#ifndef YO3_CHAIN_STOP_H
#define YO3_CHAIN_STOP_H
/* EDOPro's "always chain", on request (docs/protocol.md, "Activation Message"): three quick clicks of the left mouse
 * button while the duel plays ask the server to stop at the next chain chance, even one where nothing can be activated
 * ("No card or effect can be activated right now. Check the field?"). The clicks are counted from the game thread's
 * messages (a WH_GETMESSAGE hook on that thread alone, installed from the duel scene's update), so none is missed
 * whatever the frame rate; sampling the button each frame missed quick clicks under software rendering. A click counts
 * only while the duel scene updates and plays: not while it waits on the player (the input flag, engine [0x82D2C0]
 * +0x284, docs/client-internals.md: clicks there are answers) and not in a replay. The request is duelRequestName
 * 0x7A17, bare, sent from the next scene update as the settle answer is (duel-observer.h, duel_request_send). Holding
 * the button stays the game's own gesture (it shows a question below the player's Activation Message level). Only
 * clicks on the duel field count (yo3_chain_stop_on_field): the chat window's, the card text panel's and the cockpit's
 * are the player using them. The
 * server's half: crates/yo3-server/src/translate/prompts.rs. */
#include "chain-stop-logic.h"
#define YO3_REVIVAL_STOP 0x7a17u
static Yo3ChainStop chain_stop;
static HHOOK chain_stop_hook;
static DWORD chain_stop_live_until;
static int chain_stop_pending;
static void duel_request_send(unsigned name, const char *key_name, uint32_t value);
static int res_game_point(HWND window, int *x, int *y, int *frame_h); /* resolution.h: a client point in the game's frame */

/* The duel scene updated in the last half second and plays: no input wait, no replay. */
static int chain_stop_playing(void) {
    if((int)(chain_stop_live_until - GetTickCount()) <= 0) return 0;
    BYTE *engine=*(BYTE **)game_address(0x82d2c0);
    return engine && engine[0]!=1 && !engine[0x284];
}

static LRESULT CALLBACK chain_stop_messages(int code, WPARAM removed, LPARAM l) {
    const MSG *m = (const MSG *)l;
    if(code==HC_ACTION && removed==PM_REMOVE && m && (m->message==WM_LBUTTONDOWN || m->message==WM_LBUTTONDBLCLK)) {
        int x=(short)LOWORD(m->lParam), y=(short)HIWORD(m->lParam), frame_h=768;
        res_game_point(m->hwnd,&x,&y,&frame_h);
        if(!chain_stop_playing()) yo3_chain_stop_reset(&chain_stop);
        else if(!yo3_chain_stop_on_field(x,y,frame_h)) {} /* the chat window, the card text, the cockpit: not the gesture */
        else if(yo3_chain_stop_press(&chain_stop, GetTickCount())) chain_stop_pending = 1;
    }
    return CallNextHookEx(chain_stop_hook, code, removed, l);
}

/* Each duel scene update, on the game thread. */
static void chain_stop_poll(void) {
    if(!chain_stop_hook) {
        chain_stop_hook = SetWindowsHookExA(WH_GETMESSAGE, chain_stop_messages, NULL, GetCurrentThreadId());
        if(!chain_stop_hook) { static int told; if(!told++) starter_log("[YO3 MOD] chain stop: no message hook\r\n"); return; }
    }
    chain_stop_live_until = GetTickCount() + 500;
    BYTE *engine=*(BYTE **)game_address(0x82d2c0);
    if(engine && engine[0x284]) yo3_chain_stop_reset(&chain_stop);
    if(!chain_stop_pending) return;
    chain_stop_pending = 0;
    duel_request_send(YO3_REVIVAL_STOP, NULL, 0);
    starter_log("[YO3 MOD] chain stop: asked\r\n");
}
#endif
