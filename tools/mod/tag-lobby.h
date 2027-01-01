#ifndef YO3_TAG_LOBBY_H
#define YO3_TAG_LOBBY_H
/* The tag duel lobby (#97) on the client: what its movies (flash/tag-hall on the map, flash/tag-team the lobby itself,
 * flash/duel-menu the Duel Menu's button) call, and the duel's start. Included by tag-hall.h, whose map callbacks it
 * joins. The words themselves are the server's (tag-lobby-wire.h).
 *
 *  - YO3TagAsk(words) sends the server a line; YO3TagNews() hands the map's movie (`_root.yo3Hall.yo3News`) what came
 *    since: only a movie that is up asks, so nothing is ever invoked on one the game has destroyed.
 *  - The start needs no Auto Duel window. DuelMatchingAgent (0xFFFFD8F7) is begun in mode 2 as decideAuto begins it
 *    (0x49DF50: +0x60 = 1, 0x4A0B50 with EBX 2) and put at once on its last wait, 0x4A2D30, which takes the match push
 *    (0x1978) in whatever frame it comes: the deck check, 0x1784 and 0x1798 before it are the server's, done in the lobby.
 *    Then the server is told (`arrived`): it pushes the match once every game said so. */
typedef void *(__attribute__((thiscall)) *TagRegistryGet)(void *,unsigned);
static BYTE *tag_registered(unsigned id) {
    BYTE *app=((BYTE *(*)(void))game_address(0x40a500))();
    if(!app) return NULL;
    void *registry=app+0x60;
    return ((TagRegistryGet)(*(DWORD **)registry)[0x30/4])(registry,id);
}
static BYTE *tag_agent(void) { return tag_registered(0xffffd8f7); }
/* 0x4A0B50 (ESI the agent, EBX the mode, one argument, its own ret 4): begins the agent; and 0x4A0DB0 (EAX the agent,
 * one argument): the menu bar's Duel button lit (0) or not (1). */
void tag_agent_begin_thunk(void *agent, unsigned mode);
void tag_agent_bar_thunk(void *agent, unsigned off);
__asm__(".text\n.globl _tag_agent_begin_thunk\n_tag_agent_begin_thunk:\n"
        " pushl %ebx\n pushl %esi\n pushl %edi\n pushl %ebp\n movl 20(%esp),%esi\n movl 24(%esp),%ebx\n pushl $0\n"
        " movl _yo3_game_image_base,%ecx\n addl $0xa0b50,%ecx\n call *%ecx\n popl %ebp\n popl %edi\n popl %esi\n popl %ebx\n ret\n"
        ".globl _tag_agent_bar_thunk\n_tag_agent_bar_thunk:\n"
        " pushl %ebx\n pushl %esi\n pushl %edi\n pushl %ebp\n movl 20(%esp),%eax\n pushl 24(%esp)\n"
        " movl _yo3_game_image_base,%ecx\n addl $0xa0db0,%ecx\n call *%ecx\n popl %ebp\n popl %edi\n popl %esi\n popl %ebx\n ret\n");

static int tag_lobby_browse;          /* the Duel Menu's Tag Duel was pressed: the map shows the open tag duels */
static int tag_menu_up;               /* the Duel Menu's dialog is up: the map's list of open tag duels closes */
static DWORD tag_menu_left;           /* when Tag Duel was pressed there: the menu still asks while it closes */

static const char *tag_arg_text(BYTE *params, unsigned i) {
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    if(!args || *(unsigned *)(params+0x1c)<=i) return NULL;
    unsigned type=args[i].type & 0x8f;
    return type==4 || type==5 ? yo3_gfx_string((const Yo3Gfx *)&args[i]) : NULL;
}

static void __attribute__((cdecl,force_align_arg_pointer)) tag_lobby_ask_call(BYTE *params) {
    const char *words=tag_arg_text(params,0);
    if(words && strlen(words)<400) tag_lobby_ask(words);
}
/* Where the pointer is, in the game's frame, for the lobby's hover (a movie under another gets no mouse moves while the
 * pointer is on that one): -1 on the info window when it is open and on the chat, which lie over the lobby. */
static int tag_info_open(void);
static void tag_lobby_pointer(void *movie) {
    POINT p, origin={0,0}; HWND window=GetActiveWindow(); double top; int x, y, h=768;
    if(!window || !GetCursorPos(&p) || !ClientToScreen(window,&origin)) return;
    x=p.x-origin.x; y=p.y-origin.y;
    res_game_point(window,&x,&y,&h);
    if(tag_info_open() && x<250 && gfx_number(tag_info_movie,"_root.infwin._y",&top) && y>=top) x=-1;
    if(tag_chat_movie && x>=250 && gfx_number(tag_chat_movie,"_root.win_mode",&top) && y>=(top>=2 ? 0 : top>=1 ? h-168 : h-56)) x=-1;
    gfx_set(movie,"_root.yo3PointerX",gfx_num(x));
    gfx_set(movie,"_root.yo3PointerY",gfx_num(y));
}
/* The agent's last step (0x4A2FB0, +0x3C its state) puts up the match's box, dialog 0xFFFFD912, with the one opponent it
 * knows and "Single Mode" (0x4A0C80; its text is dlg_message.swf's `dialog.message`, 0x4C32B0). A tag duel's names both
 * teams instead, right after it opened: the map's movie, still there under it, asks for news all the time. */
static BYTE *tag_box_named;
static void tag_match_box(void) {
    BYTE *agent=tag_agent();
    if(!agent || *(DWORD *)(agent+0x2c)!=(DWORD)(uintptr_t)game_address(0x4a2fb0) || !*(DWORD *)(agent+0x3c)) { tag_box_named=NULL; return; }
    if(tag_box_named==agent) return;
    BYTE *box=tag_registered(0xffffd912), *view=box?*(BYTE **)(box+0x44):NULL, *holder=view?*(BYTE **)(view+0x48):NULL;
    void *movie=holder?*(void **)(holder+4):NULL;
    if(!movie) return;
    tag_box_named=agent;
    Yo3TagWho who;
    if(!tag_room_duel() || !yo3_tag_who(tag_news[TAG_NEWS_ROOM].text,0,&who)) return;
    char text[4*YO3_TAG_NAME+200], team[2][2*YO3_TAG_NAME+8];
    for(int side=0;side<2;++side)
        if(!yo3_tag_pair(&who,side,who.name[side*2],team[side],sizeof team[side])) snprintf(team[side],sizeof team[side],"%s",who.name[side*2]);
    yo3_fill(text,sizeof text,yo3_tr("{0}\nagainst\n{1}\nThe tag duel is starting..."),team[0],team[1]);
    gfx_set(movie,"dialog.message",gfx_text(text));
    starter_log("[YO3 MOD] tag lobby: the match's box names both teams\r\n");
}
/* The lobby's movie hears which of its people have faces: `_root.yo3Hall.yo3Faces(avatars)`, each avatar's hex and its
 * textures' name but for side and expression, "HEX|game/tag...f" a line. */
static void tag_lobby_faces(void *movie, int all) {
    const char *room=tag_news[TAG_NEWS_ROOM].text;
    tag_faces_next(room);
    if(!all && !tag_faces_new) return;
    tag_faces_new=0;
    char text[4*(YO3_TAG_AVATAR*4+40)]=""; size_t n=0;
    for(const char *line=strncmp(room,"room|",5)?NULL:strchr(room,'\n'); line; line=strchr(line,'\n')) {
        ++line;
        char hex[YO3_TAG_AVATAR*4+2], name[40]; unsigned short looks[YO3_TAG_AVATAR]; unsigned count, face;
        if(strncmp(line,"seat|",5) || !yo3_tag_field(line,3,name,sizeof name) || strcmp(name,"person")
            || !yo3_tag_field(line,10,hex,sizeof hex) || !(face=yo3_tag_avatar(hex,looks,&count))
            || !tag_face_there(face)) continue;
        n+=(size_t)snprintf(text+n,sizeof text-n,"%s|game/tag%08xf\n",hex,face);
    }
    GfxValue faces=gfx_text(text);
    gfx_invoke(movie,"_root.yo3Hall.yo3Faces",&faces,1);
}
static void __attribute__((cdecl,force_align_arg_pointer)) tag_lobby_news_call(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    if(!movie) return;
    tag_map_asked=GetTickCount();
    tag_match_box();
    tag_fold_late();
    tag_lobby_pointer(movie);
    if(tag_menu_up) { tag_menu_up=0; if(!tag_lobby_browse) gfx_invoke(movie,"_root.yo3Hall.yo3MenuUp",NULL,0); }
    if(tag_lobby_browse) { tag_lobby_browse=0; gfx_invoke(movie,"_root.yo3Hall.yo3Browse",NULL,0); }
    /* Before the lobby itself, which is drawn as it comes. */
    tag_lobby_faces(movie,tag_news[TAG_NEWS_ROOM].fresh);
    for(unsigned k=0;k<TAG_NEWS_KINDS;++k) {
        if(!tag_news[k].fresh) continue;
        tag_news[k].fresh=0;
        GfxValue text=gfx_text(tag_news[k].text);
        gfx_invoke(movie,"_root.yo3Hall.yo3News",&text,1);
    }
}

/* Your deck, by its name in the game's own list, for the game's Select Deck to start on. 0 when it can't be told. */
static int tag_choose_deck(const char *deck) {
    void *deck_info=deck && *deck && strlen(deck)<65 ? game_deck_info() : NULL;
    if(!deck_info) return 0;
    void *map=game_get(deck_info,0x68);
    GameString key,value; game_string(&key,"cursor_deck_name"); game_string(&value,deck);
    ((void (__attribute__((thiscall)) *)(void *,GameString,GameString))(*(DWORD **)map)[0xc/4])(map,key,value);
    void *config=*(void **)game_address(0x82ec10), *manager=*(void **)game_address(0x82d2c8);
    if(config && manager) ((int (__attribute__((thiscall)) *)(void *,void *))game_address(0x52e200))(config,manager);
    return 1;
}

/* YO3TagGo(deck): the host started the duel: this game takes the match, then tells the server. */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_lobby_go(BYTE *params) {
    BYTE *agent=tag_agent();
    DWORD wait=(DWORD)(uintptr_t)game_address(0x4a2d30);
    if(!agent || (*(DWORD *)(agent+0x2c) && *(DWORD *)(agent+0x2c)!=wait)) { starter_log("[YO3 MOD] tag lobby: the game is busy with another duel\r\n"); return; }
    if(!*(DWORD *)(agent+0x2c)) {
        *(DWORD *)(agent+0x60)=1;
        tag_agent_begin_thunk(agent,2);
        *(DWORD *)(agent+0x2c)=wait;
        *(DWORD *)(agent+0x3c)=0;
    }
    tag_deck_wanted=tag_choose_deck(tag_arg_text(params,0)) ? 2 : 0;
    tag_deck_since=GetTickCount();
    tag_lobby_ask("arrived");
    starter_log("[YO3 MOD] tag lobby: this game takes the match\r\n");
}
/* YO3TagStop(): the start is off: the agent stops as its own failures end (0x4A35F0), without their message. */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_lobby_stop(BYTE *params) {
    (void)params;
    BYTE *agent=tag_agent();
    if(tag_deck_wanted==2) tag_deck_wanted=0;
    if(!agent || *(DWORD *)(agent+0x2c)!=(DWORD)(uintptr_t)game_address(0x4a2d30)) return;
    *(DWORD *)(agent+0x64)=2;
    *(DWORD *)(agent+0x2c)=0; *(DWORD *)(agent+0x3c)=0;
    *(DWORD *)(agent+0x44)=0; *(DWORD *)(agent+0x48)=0; *(DWORD *)(agent+0x54)=0; *(DWORD *)(agent+0x58)=0;
    *(int *)(agent+0x4c)=-1;
    tag_agent_bar_thunk(agent,1);
    starter_log("[YO3 MOD] tag lobby: the start is off\r\n");
}

/* The Duel Menu's Tag Duel button (flash/duel-menu, added to a copy of duel_kind_menu.swf by yo3_data::added): DuelMenu's
 * Accept (its FxDelegateHandler vtable 0x7A88CC slot 1 -> 0x49D8F0, which registers decideAuto...) is wrapped for its
 * two calls: YO3TagOpen() asks how many tag duels one could join (`_root.yo3TagOpen(n)`), YO3TagMenu() is the press. */
static TagHallAccept tag_menu_accept_original;
static void tag_hall_register(void *processor,const char *name,void *callback);
static void __attribute__((cdecl,force_align_arg_pointer)) tag_menu_pressed(BYTE *params) {
    (void)params;
    tag_lobby_browse=1;
    tag_menu_up=0; tag_menu_left=GetTickCount();
    starter_log("[YO3 MOD] tag lobby: chosen in the Duel Menu\r\n");
}
static void __attribute__((cdecl,force_align_arg_pointer)) tag_menu_open(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    if(!tag_menu_left || GetTickCount()-tag_menu_left>2000) { tag_menu_left=0; tag_menu_up=1; }
    GfxValue n=gfx_num(tag_open_tables);
    if(movie) yo3_say_in(movie);
    if(movie) gfx_invoke(movie,"_root.yo3TagOpen",&n,1);
}
static void __attribute__((thiscall,force_align_arg_pointer)) tag_menu_accept(void *handler,void *processor) {
    tag_menu_accept_original(handler,processor);
    if(!processor) return;
    tag_hall_register(processor,"YO3TagMenu",(void *)tag_menu_pressed);
    tag_hall_register(processor,"YO3TagOpen",(void *)tag_menu_open);
}
static void tag_menu_install(void) {
    tag_faces_install();
    DWORD *slot=(DWORD *)game_address(0x7a88d0), previous;
    if(*slot!=(DWORD)(uintptr_t)game_address(0x49d8f0)) { starter_log("[YO3 MOD] tag lobby: unknown Duel Menu; no button\r\n"); return; }
    tag_menu_accept_original=(TagHallAccept)(uintptr_t)*slot;
    if(!VirtualProtect(slot,sizeof *slot,PAGE_READWRITE,&previous)) return;
    *slot=(DWORD)(uintptr_t)tag_menu_accept;
    VirtualProtect(slot,sizeof *slot,previous,&previous);
}
#endif
