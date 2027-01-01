#ifndef YO3_NPC_CHAT_H
#define YO3_NPC_CHAT_H
#include "npc-chat-logic.h"
/* An NPC duel's chat gets the Opponent tab, as a duel between players has. The duel scene's first step (0x50FC00)
 * opens it, ChatWindow's tab switch (vtable +0x50, 0x439BF0, thiscall (window, tab, on): tab 2 is the partner slot's
 * Opponent, beside the room's tab and its TRADE), only when MainGamen +0x808 is 0 and the duel's kind (+0x94) is 2: never
 * in an NPC duel, where +0x808 holds the NPC. So the first update of an NPC duel's scene opens it the same way, and the
 * map's chat reset (chat-lobby.h, slot 14) closes it again. The server sends the NPC's lines with chat type 4, which the
 * window shows in that tab (0x435FD0), and hears the player's Opponent-tab lines (chat type 4, to_id 0) as words to the
 * NPC (crates/yo3-server/src/front.rs, chat). Not in a replay or a duel being watched. The chat window is the scene registry's 0xFFFFD8FC, as
 * the game looks it up (0x40A500's +0x60, lookup vtable +0x30).
 *
 * A tag duel (#97) also gets the partners' tab: the window's fifth slot (tab switch 6, bit 6 of +0xEC; chat type 5, which
 * the window shows there, 0x435FD0), the official events' "Event" tab otherwise (chatwindow_00.swf tabNameArray[6]).
 * The Team slot (5) can't serve: the game keeps it for the player's real team and clears it again. It opens at the
 * duel's first tag marker (tag-duel.h) and is named "Partner": the movie names its tabs from tabNameArray at each redraw
 * ("init"), so each duel scene update names the last tab (bit 6 is the highest, so the partners' tab is always last)
 * again. The server sends the partner's lines with chat type 5 and hears that tab's lines as the player's words to the
 * partner (crates/yo3-server/src/front.rs, chat).
 *
 * Sending: the window sends a line from the partner slot's tab only to the id at its +0x10C (0x439D20, its cases 2-4: none
 * below 0). A duel between players sets it from the match's player_1/player_2 (the window's reply handler, after 0x435AB1); an NPC duel
 * leaves it -1, so Enter did nothing in the Opponent tab (live 2026-12-11). The tab's opening sets 0 (the server routes
 * the line by the player, not by to_id), and the reset puts -1 back, as the game's own 0x2BCD/0x2C37 do.
 *
 * The name's colour: 0x2455's handler picks it at 0x435DAF from 0x7F67C0's table: chat type 0 red (11), the player's own
 * line cyan (10), a friend green (12), a team member orange (13), anyone else near-white (0). So in a duel between players
 * the opponent's name is white; the NPC's lines were chat type 0 before, red like its name plate. An NPC's chat type 4
 * or 5 line (its from_id an NPC's id, 120 up to the players' first id 1001: crates/yo3-server/src/front.rs NPC_ID_BASE,
 * accounts.rs next_player) left at the default colour is red again: a `call` over 0x435DFD's `sub esp,0x1C; mov ecx,esp`,
 * where ebx holds the colour, [esp+0x3C] the line's from_id (0x435DD2 compares it with the player's own) and [esp+0x48]
 * its chat type (eax is free there: the next read of it is a call's result). The sender, not a flag of the duel: the
 * NPC's greeting arrives before the duel scene's first update. Installed at the map chat's first reset, before any duel. */
#define YO3_CHAT_WINDOW_ID 0xffffd8fcu
#define YO3_CHAT_TAB_OPPONENT 2u
#define YO3_CHAT_TAB_PARTNERS 6u
/* Nobody here to talk with: a replay, or a duel being watched (MainGamen +0x8B8 is 5 from Watch Duel on, 0x4A35F0: the
 * duel's setup hides both hands by it, 0x515790). The server hears no duel tab from a watcher. */
static int npc_chat_onlooker(void) {
    BYTE *main=*(BYTE **)game_address(0x82d2bc);
    return tag_replaying() || (main && *(DWORD *)(main+0x8b8)==5);
}
static int npc_chat_partners;   /* the partners' tab is ours this duel */
static void *npc_chat_window;   /* the window whose Opponent tab we opened, until the map's chat resets */
static void *npc_chat_scene;    /* the duel scene it was opened for */
static DWORD npc_chat_seen;     /* when a duel scene last updated */
#define YO3_CHAT_PARTNER_ID 0x10c
/* The fifth slot's lines go only to an id of 0 or more here (0x439F0D). Auto Duel's join sets it (0x435B27: 0x1785's
 * event_id); a tag duel started from the lobby has no such join, so Enter did nothing in the Partner tab (live 2026-12-24). */
#define YO3_CHAT_EVENT_ID 0x110
static int npc_chat_event_ours; /* that id was unset and is ours while the partners' tab is open */
#define YO3_CHAT_COLOUR_AT 0x435dfdu

/* The colour patch's stub: called with the colour in ebx, it keeps the replaced two instructions. */
__asm__(".text\n\t.globl _npc_chat_colour\n_npc_chat_colour:\n\t"
        "popl %eax\n\t"
        "testl %ebx,%ebx\n\tjnz 1f\n\t"
        "cmpl $4,0x48(%esp)\n\tje 2f\n\t"
        "cmpl $5,0x48(%esp)\n\tjne 1f\n\t"
        "cmpl $120,0x3c(%esp)\n\tjb 1f\n\t"
        "cmpl $1000,0x3c(%esp)\n\tja 1f\n"
        "2:\n\tmovl $11,%ebx\n"
        "1:\n\tsubl $0x1c,%esp\n\tmovl %esp,%ecx\n\tjmp *%eax");
void npc_chat_colour(void);
static void npc_chat_colour_install(void) {
    static int tried;
    if(tried++) return;
    static const unsigned char was[5]={0x83,0xec,0x1c,0x8b,0xcc};
    unsigned char *at=(unsigned char *)game_address(YO3_CHAT_COLOUR_AT);
    DWORD previous, ignored;
    if(memcmp(at,was,5) || !VirtualProtect(at,5,PAGE_EXECUTE_READWRITE,&previous)) {
        starter_log("[YO3 MOD] npc chat: the name colour's code is not the expected one, names stay white\r\n"); return;
    }
    int32_t rel=(int32_t)((uintptr_t)npc_chat_colour-((uintptr_t)at+5));
    at[0]=0xe8; memcpy(at+1,&rel,4);
    FlushInstructionCache(GetCurrentProcess(),at,5); VirtualProtect(at,5,previous,&ignored);
}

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
static void npc_chat_partners_close(void *window) {
    npc_chat_partners=0;
    npc_chat_tab(window,YO3_CHAT_TAB_PARTNERS,0);
    if(npc_chat_event_ours) *(int *)((BYTE *)window+YO3_CHAT_EVENT_ID)=-1;
    npc_chat_event_ours=0;
}
static void npc_chat_name_partners(void) {
    void *movie=npc_chat_movie(npc_chat_window);
    double tabs;
    if(!movie || !gfx_number(movie,"_root.tabLength",&tabs) || tabs<1) return;
    char path[64]; snprintf(path,sizeof path,"_root.win.tab.tab_0%d.tabName.text",(int)tabs-1);
    gfx_set(movie,path,gfx_text(yo3_tr("Partner")));
    /* Its rollover help (tabHelpArray[6], the status bar's "Event Tab..."), set again as the names are. */
    gfx_set(movie,"_root.win.tab.tabHelpArray.6",gfx_text(yo3_tr("Partner Tab. Talk with your tag duel partner.")));
}

/* Against two duelists the Opponent tab is "Opponents". The movie's tabParamArray says which tab is which, by the mask's bit. */
static void *npc_chat_two;      /* the duel scene with two opponents */
static void npc_chat_name_opponents(void) {
    void *window=npc_chat_window?npc_chat_window:npc_chat_find(), *movie=window?npc_chat_movie(window):NULL;
    double tabs, kind;
    if(!movie || !gfx_number(movie,"_root.tabLength",&tabs)) return;
    for(int i=0;i<(int)tabs && i<7;++i) {
        char path[64]; snprintf(path,sizeof path,"_root.tabParamArray.%d",i);
        if(!gfx_number(movie,path,&kind) || (unsigned)kind!=YO3_CHAT_TAB_OPPONENT) continue;
        snprintf(path,sizeof path,"_root.win.tab.tab_0%d.tabName.text",i);
        gfx_set(movie,path,gfx_text(yo3_tr("Opponents")));
        gfx_set(movie,"_root.win.tab.tabHelpArray.2",gfx_text(yo3_tr("Opponents Tab. Talk with both of your opponents.")));
        return;
    }
}
void npc_chat_opponents(void *scene) {
    if(npc_chat_two==scene || npc_chat_onlooker()) return;
    npc_chat_two=scene;
    starter_log("[YO3 MOD] npc chat: two opponents\r\n");
}

/* A tag duel's first tag marker (tag-duel.h): the partners' tab opens beside the Opponent tab. */
void npc_chat_frame(void *scene);
void npc_chat_partner_tab(void *scene) {
    npc_chat_frame(scene); /* the marker may come in the scene's first update, before its frame hook */
    /* A tag duel among people: the game opened the Opponent tab itself, so the window isn't known yet. */
    if(!npc_chat_window && !npc_chat_onlooker() && (npc_chat_window=npc_chat_find())!=NULL) npc_chat_scene=scene;
    if(npc_chat_partners || !npc_chat_window || scene!=npc_chat_scene || npc_chat_onlooker()) return;
    npc_chat_tab(npc_chat_window,YO3_CHAT_TAB_PARTNERS,1);
    npc_chat_partners=1;
    int *event=(int *)((BYTE *)npc_chat_window+YO3_CHAT_EVENT_ID);
    if(*event<0) { *event=0; npc_chat_event_ours=1; }
    starter_log("[YO3 MOD] npc chat: the partners' tab\r\n");
}

/* Each duel scene update (duel-observer.h). */
void npc_chat_frame(void *scene) {
    static unsigned frames;
    npc_chat_seen=GetTickCount();
    if(npc_chat_partners && npc_chat_window) npc_chat_name_partners();
    if(npc_chat_two==scene) npc_chat_name_opponents();
    int fresh=scene!=npc_chat_scene;
    npc_chat_scene=scene;
    if(!yo3_npc_chat_check_due(fresh,&frames)) return;
    BYTE *main=*(BYTE **)game_address(0x82d2bc);
    if(!main) return;
    DWORD npc=*(DWORD *)(main+0x808);
    if(!yo3_npc_chat_wanted(npc,*(DWORD *)(main+0x94),npc_chat_onlooker())) return;
    void *window=npc_chat_find();
    if(!window) return;
    /* Not just on a new scene: two duels in a row can reuse the scene's address, and the game closes the tab with its
     * own resets. The slot is looked at again every few updates, and a tab someone else holds is left alone. */
    if(!yo3_npc_chat_slot_free(*((BYTE *)window+0xec))) return;
    npc_chat_tab(window,YO3_CHAT_TAB_OPPONENT,1);
    if(npc && *(int *)((BYTE *)window+YO3_CHAT_PARTNER_ID)<0) *(int *)((BYTE *)window+YO3_CHAT_PARTNER_ID)=0;
    npc_chat_window=window;
    char line[96]; snprintf(line,sizeof line,"[YO3 MOD] chat: the Opponent tab (%s %lu)\r\n",npc?"NPC":"players",(unsigned long)npc);
    starter_log(line);
}

/* Each event of the chat window (chat-lobby.h). After a duel among people the game keeps the chat's room and closes its
 * own Opponent tab without the reset below, so the partners' tab stayed on the map as "Event" (live 2026-12-24): it goes
 * once no duel scene has updated for a while. A scene that only stalled opens it again at its next tag marker. */
void npc_chat_event(void *window) {
    if(!npc_chat_partners || window!=npc_chat_window || !yo3_npc_chat_over(GetTickCount(),npc_chat_seen)) return;
    npc_chat_partners_close(window);
    starter_log("[YO3 MOD] npc chat: the partners' tab closed\r\n");
}

/* The map's chat appears (ChatWindow's reset): the duel is over, its tab goes. */
void npc_chat_reset(void *window) {
    npc_chat_colour_install();
    npc_chat_two=NULL;
    if(!npc_chat_window || window!=npc_chat_window) return;
    npc_chat_window=NULL;
    npc_chat_scene=NULL;
    *(int *)((BYTE *)window+YO3_CHAT_PARTNER_ID)=-1;
    npc_chat_tab(window,YO3_CHAT_TAB_OPPONENT,0);
    if(npc_chat_partners) npc_chat_partners_close(window);
}
#endif
