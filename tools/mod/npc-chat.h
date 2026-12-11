#ifndef YO3_NPC_CHAT_H
#define YO3_NPC_CHAT_H
/* An NPC duel's chat gets the Opponent tab, as a duel between players has. The duel scene's first step (0x50FC00)
 * opens it, ChatWindow's tab switch (vtable +0x50, 0x439BF0, thiscall (window, tab, on): tab 2 is the partner slot's
 * Opponent, beside the room's tab and its TRADE), only when MainGamen +0x808 is 0 and the duel's kind (+0x94) is 2: never
 * in an NPC duel, where +0x808 holds the NPC. So the first update of an NPC duel's scene opens it the same way, and the
 * map's chat reset (chat-lobby.h, slot 14) closes it again. The server sends the NPC's lines with chat type 4, which the
 * window shows in that tab (0x435FD0), and hears the player's Opponent-tab lines (chat type 4, to_id 0) as words to the
 * NPC (crates/yo3-server/src/front.rs, chat). Not in a replay. The chat window is the scene registry's 0xFFFFD8FC, as
 * the game looks it up (0x40A500's +0x60, lookup vtable +0x30).
 *
 * A tag duel (#97) also gets the partners' tab: the window's fifth slot (tab switch 6, bit 6 of +0xEC; chat type 5, which
 * the window shows there, 0x435FD0), the official events' "Event" tab otherwise (chatwindow_00.swf tabNameArray[6]).
 * The Team slot (5) can't serve: the game keeps it for the player's real team and clears it again. It opens at the
 * duel's first tag marker (tag-duel.h) and is named "Partner": the movie names its tabs from tabNameArray at each redraw
 * ("init"), so each duel scene update names the last tab (bit 6 is the highest, so the partners' tab is always last)
 * again. The server sends the partner's lines with chat type 5 and hears that tab's lines as the player's words to the
 * partner (crates/yo3-server/src/front.rs, chat). */
#define YO3_CHAT_WINDOW_ID 0xffffd8fcu
#define YO3_CHAT_TAB_OPPONENT 2u
#define YO3_CHAT_TAB_PARTNERS 6u
static int npc_chat_partners;   /* the partners' tab is ours this duel */
static void *npc_chat_window;   /* the window whose Opponent tab we opened, until the map's chat resets */
static void *npc_chat_scene;    /* the duel scene it was opened for */

static void *npc_chat_find(void) {
    BYTE *app=((BYTE *(*)(void))game_address(0x40a500))();
    if(!app) return NULL;
    void *registry=app+0x60;
    return ((void *(__attribute__((thiscall)) *)(void *,unsigned))(*(DWORD **)registry)[0x30/4])(registry,YO3_CHAT_WINDOW_ID);
}
static void npc_chat_tab(void *window, unsigned tab, int on) {
    ((void (__attribute__((thiscall)) *)(void *,unsigned,char))(*(DWORD **)window)[0x50/4])(window,tab,(char)(on!=0));
}

/* The chat window's movie, as ChatWindow's own SetTabList call finds it (0x4398F0). */
static void *npc_chat_movie(void *window) {
    BYTE *holder=*(BYTE **)((BYTE *)window+0x120);
    BYTE *view=holder?*(BYTE **)(holder+0x48):NULL;
    return view?*(void **)(view+4):NULL;
}
static void npc_chat_name_partners(void) {
    void *movie=npc_chat_movie(npc_chat_window);
    double tabs;
    if(!movie || !gfx_number(movie,"_root.tabLength",&tabs) || tabs<1) return;
    char path[64]; snprintf(path,sizeof path,"_root.win.tab.tab_0%d.tabName.text",(int)tabs-1);
    gfx_set(movie,path,gfx_text("Partner"));
    /* Its rollover help (tabHelpArray[6], the status bar's "Event Tab..."), set again as the names are. */
    gfx_set(movie,"_root.win.tab.tabHelpArray.6",gfx_text("Partner Tab. Talk with your tag duel partner."));
}

/* A tag duel's first tag marker (tag-duel.h): the partners' tab opens beside the Opponent tab. */
void npc_chat_frame(void *scene);
void npc_chat_partner_tab(void *scene) {
    npc_chat_frame(scene); /* the marker may come in the scene's first update, before its frame hook */
    if(npc_chat_partners || !npc_chat_window || scene!=npc_chat_scene || tag_replaying()) return;
    npc_chat_tab(npc_chat_window,YO3_CHAT_TAB_PARTNERS,1);
    npc_chat_partners=1;
    starter_log("[YO3 MOD] npc chat: the partners' tab\r\n");
}

/* Each duel scene update (duel-observer.h). */
void npc_chat_frame(void *scene) {
    if(npc_chat_partners && npc_chat_window) npc_chat_name_partners();
    if(scene==npc_chat_scene) return;
    npc_chat_scene=scene;
    BYTE *main=*(BYTE **)game_address(0x82d2bc);
    if(!main || !*(DWORD *)(main+0x808) || tag_replaying()) return;
    void *window=npc_chat_find();
    if(!window) return;
    npc_chat_tab(window,YO3_CHAT_TAB_OPPONENT,1);
    npc_chat_window=window;
    char line[80]; snprintf(line,sizeof line,"[YO3 MOD] npc chat: the Opponent tab (NPC %lu)\r\n",(unsigned long)*(DWORD *)(main+0x808));
    starter_log(line);
}

/* The map's chat appears (ChatWindow's reset): the duel is over, its tab goes. */
void npc_chat_reset(void *window) {
    if(!npc_chat_window || window!=npc_chat_window) return;
    npc_chat_window=NULL;
    npc_chat_scene=NULL;
    npc_chat_tab(window,YO3_CHAT_TAB_OPPONENT,0);
    if(npc_chat_partners) npc_chat_tab(window,YO3_CHAT_TAB_PARTNERS,0);
    npc_chat_partners=0;
}
#endif
