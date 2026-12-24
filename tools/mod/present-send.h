#ifndef YO3_PRESENT_SEND_H
#define YO3_PRESENT_SEND_H
/* Send a Present in the Player Information window (#136). The game only receives presents (PresentWindow), so the button
 * and its screen are Revival's own movie (flash/present-send), loaded into the window's movie (main_playerinfo.swf) when
 * the game shows it (FxDelegate's `call` "showWindow"). PlayerInfoWindow's Accept (its FxDelegateHandler vtable slot
 * 0x7A96A0 -> 0x4B6FB0, which registers requestButtonList, decide...) is wrapped to register the screen's two callbacks,
 * as tag-hall.h does for the map; both ask the server through the launcher's relay (/web/present/...). */
typedef void (__attribute__((thiscall)) *PresentAccept)(void *,void *);
static PresentAccept present_accept_original;
static void (*present_invoke_next)(void *,const char *,const void *,unsigned);

static const char *present_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("present-send",yo3_present_send_swf,sizeof yo3_present_send_swf,path,sizeof path,&tried);
}

/* `text` percent-encoded onto `out` (at most `cap` with its NUL). 0 when it doesn't fit. */
static int present_encode(const char *text, char *out, size_t cap) {
    static const char hex[]="0123456789ABCDEF";
    size_t n=0;
    for(const unsigned char *c=(const unsigned char *)text;*c;++c) {
        int plain=(*c>='a'&&*c<='z')||(*c>='A'&&*c<='Z')||(*c>='0'&&*c<='9')||*c=='-'||*c=='_'||*c=='.'||*c=='~';
        if(n+(plain?2:4)>cap) return 0;
        if(plain) out[n++]=(char)*c;
        else { out[n++]='%'; out[n++]=hex[*c>>4]; out[n++]=hex[*c&15]; }
    }
    out[n]=0;
    return 1;
}
/* A GET on the server's present routes: the body in `body`, or an empty one when there is no answer. */
static void present_get(const char *route, char *body, int size) {
    static char reply[65536], request[4096];
    body[0]=0;
    int n=snprintf(request,sizeof request,"GET /session/%s/web/present/%s HTTP/1.0\r\nConnection: close\r\n\r\n",cookie_hex,route);
    int got=cookie_hex[0] && n>0 && n<(int)sizeof request ? helper_request(request,n,reply,sizeof reply,10000) : 0;
    const char *at=got>=12 && !memcmp(reply+9,"200",3) ? strstr(reply,"\r\n\r\n") : NULL;
    if(!at) { tag_log("present: no answer\r\n"); return; }
    at+=4;
    int len=(int)(got-(at-reply));
    if(len>=size) len=size-1;
    memcpy(body,at,len); body[len]=0;
}
static const char *present_text(const GfxValue *v) { const char *t=(v->type & 0x8f)==4 || (v->type & 0x8f)==5 ? yo3_gfx_string((const Yo3Gfx *)v) : NULL; return t?t:""; }
static unsigned present_number(const GfxValue *v) { return (v->type & 0x8f)==3 && v->v.number>0 ? (unsigned)v->v.number : 0; }

/* YO3PresentCards(search, page) -> yo3Present.cards(text). */
static void __attribute__((cdecl,force_align_arg_pointer)) present_cards(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    if(!movie || !args || *(unsigned *)(params+0x1c)<2) return;
    static char body[32768]; char query[512], route[640];
    if(!present_encode(present_text(&args[0]),query,sizeof query)) query[0]=0;
    snprintf(route,sizeof route,"cards?p=%u&q=%s",present_number(&args[1]),query);
    present_get(route,body,sizeof body);
    GfxValue text=gfx_text(body);
    gfx_invoke(movie,"_root.yo3Present.cards",&text,1);
}
/* YO3PresentSend(check, request, player, "row:copies,...", BP, message) -> yo3Present.answer(text). */
static void __attribute__((cdecl,force_align_arg_pointer)) present_send(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    if(!movie || !args || *(unsigned *)(params+0x1c)<6) return;
    static char body[4096]; char to[256], cards[1024], message[1600], route[3200];
    body[0]=0;
    if(present_encode(present_text(&args[2]),to,sizeof to) && present_encode(present_text(&args[3]),cards,sizeof cards)
        && present_encode(present_text(&args[5]),message,sizeof message)) {
        snprintf(route,sizeof route,"send?check=%u&id=%u&to=%s&c=%s&bp=%u&m=%s",present_number(&args[0]),present_number(&args[1]),to,cards,present_number(&args[4]),message);
        present_get(route,body,sizeof body);
    } else snprintf(body,sizeof body,"!The message is too long.");
    GfxValue text=gfx_text(body);
    gfx_invoke(movie,"_root.yo3Present.answer",&text,1);
}
static void __attribute__((thiscall,force_align_arg_pointer)) present_accept(void *handler,void *processor) {
    present_accept_original(handler,processor);
    if(!processor) return;
    tag_hall_register(processor,"YO3PresentCards",(void *)present_cards);
    tag_hall_register(processor,"YO3PresentSend",(void *)present_send);
    /* Invite to Tag Duel, the window's other button of ours: the lobby's words (tag-lobby.h). */
    tag_hall_register(processor,"YO3TagAsk",(void *)tag_lobby_ask_call);
}
static void present_after_invoke(void *movie,const char *name,const void *args,unsigned count) {
    if(present_invoke_next) present_invoke_next(movie,name,args,count);
    if(!name || strcmp(name,"call") || count<1) return;
    const char *method=yo3_gfx_string((const Yo3Gfx *)args);
    double v;
    if(!method || strcmp(method,"showWindow") || gfx_number(movie,"_root.yo3Present._x",&v)) return;
    const char *file=present_file();
    if(!file) return;
    GfxValue make[2]={gfx_text("yo3Present"),gfx_num(16100)},load[1]={gfx_text(file)};
    gfx_invoke(movie,"_root.createEmptyMovieClip",make,2);
    gfx_invoke(movie,"_root.yo3Present.loadMovie",load,1);
}
/* After tag_hall_install (the invoke chain). Without the game's window code as known, the chat's gift command remains. */
static void present_install(void) {
    BYTE *base=(BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt=(IMAGE_NT_HEADERS32 *)(base+((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if(nt->OptionalHeader.SizeOfImage<0x42e000) return;
    DWORD *slot=(DWORD *)game_address(0x7a96a0);
    if(*slot!=(DWORD)(uintptr_t)game_address(0x4b6fb0)) { starter_log("[YO3 MOD] present: unknown Player Information window; no button\r\n"); return; }
    present_accept_original=(PresentAccept)(uintptr_t)*slot;
    DWORD previous;
    if(!VirtualProtect(slot,sizeof *slot,PAGE_READWRITE,&previous)) return;
    *slot=(DWORD)(uintptr_t)present_accept;
    VirtualProtect(slot,sizeof *slot,previous,&previous);
    present_invoke_next=yo3_invoke_after;
    yo3_invoke_after=present_after_invoke;
}
#endif
