#ifndef YO3_TAG_HALL_H
#define YO3_TAG_HALL_H
/* The Tag Duel Hall (#97): a ninth tile on the map, Revival's own Flash movie (tools/mod/flash/tag-hall, made by
 * make-flash.py and carried here as flash-movies.h).
 *
 *  - The movie: when the client starts the map's tiles (FxDelegate's `call` "sisetuStart" on main.swf's movie, 0x46E772,
 *    seen by the Flash invoke hook of duel-numbers.h), the DLL writes the movie to the temporary folder once and loads it
 *    into a clip over the map, `_root.yo3Hall`; its script draws the tile beside the others and wires its hover and
 *    click as sisetuStart wires theirs.
 *  - The click: the movie calls the FxDelegate callback `YO3TagHall`. MainGamen's Accept (its FxDelegateHandler vtable
 *    0x7A7064 slot 1, 0x7A7068 -> 0x46F320, which registers GoShop, GoCpuDuel...) is wrapped to register it too, as
 *    rental-return.h registers BorrowReturan.
 * Evidence: docs/client-internals.md, "The map". */
#include "flash-movies.h"

static char tag_hall_path[MAX_PATH * 2 + 64];
static int tag_hall_written;
typedef void (__attribute__((thiscall)) *TagHallAccept)(void *,void *);
static TagHallAccept tag_hall_accept_original;

/* The movie's file in the temporary folder, written once (NULL when it can't be). */
static const char *tag_hall_file(void) {
    if(tag_hall_written) return tag_hall_path[0] ? tag_hall_path : NULL;
    tag_hall_written=1;
    char folder[MAX_PATH * 2]; DWORD n=GetTempPathA(sizeof folder,folder);
    if(!n || n>=sizeof folder) return NULL;
    snprintf(tag_hall_path,sizeof tag_hall_path,"%syo3-revival-tag-hall-%u.swf",folder,(unsigned)sizeof yo3_tag_hall_swf);
    HANDLE f=CreateFileA(tag_hall_path,GENERIC_WRITE,0,NULL,CREATE_ALWAYS,FILE_ATTRIBUTE_NORMAL,NULL);
    DWORD written=0;
    BOOL ok=f!=INVALID_HANDLE_VALUE && WriteFile(f,yo3_tag_hall_swf,sizeof yo3_tag_hall_swf,&written,NULL) && written==sizeof yo3_tag_hall_swf;
    if(f!=INVALID_HANDLE_VALUE) CloseHandle(f);
    if(!ok) { starter_log("[YO3 MOD] tag hall: could not write its movie\r\n"); tag_hall_path[0]=0; return NULL; }
    for(char *c=tag_hall_path;*c;++c) if(*c=='\\') *c='/';
    return tag_hall_path;
}

/* After an invoke (duel-numbers.h's hook): the map's sisetuStart loads the hall into the map, once per map movie. */
static void tag_hall_after_invoke(void *movie,const char *name,const void *args,unsigned count) {
    if(!name || strcmp(name,"call") || count<1) return;
    const char *method=yo3_gfx_string((const Yo3Gfx *)args);
    if(!method || strcmp(method,"sisetuStart")) return;
    double v;
    if(gfx_number(movie,"_root.yo3Hall._x",&v) || !gfx_number(movie,"_root.bg_menu.btn4._x",&v)) return;
    const char *file=tag_hall_file();
    if(!file) return;
    GfxValue make[2]={gfx_text("yo3Hall"),gfx_num(500)};
    gfx_invoke(movie,"_root.createEmptyMovieClip",make,2);
    GfxValue load=gfx_text(file);
    gfx_invoke(movie,"_root.yo3Hall.loadMovie",&load,1);
    starter_log("[YO3 MOD] tag hall: on the map\r\n");
}

/* YO3TagHall(): FxDelegateArgs +0x14 the movie. The screen comes next; for now the hall says so. */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_pressed(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    if(!movie) return;
    GfxValue text=gfx_text("Tag Duel Hall: the team screen comes next.");
    gfx_invoke(movie,"_root.yo3Hall.yo3Opened",&text,1);
    starter_log("[YO3 MOD] tag hall: pressed\r\n");
}

static void __attribute__((thiscall,force_align_arg_pointer)) tag_hall_accept(void *handler,void *processor) {
    tag_hall_accept_original(handler,processor);
    if(!processor) return;
    void *name=NULL; /* a GString, released as rental-return.h does */
    ((void (__attribute__((thiscall)) *)(void **,const char *))game_address(0x5c8c90))(&name,"YO3TagHall");
    ((void (__attribute__((thiscall)) *)(void *,void **,void *))(*(DWORD **)processor)[1])(processor,&name,(void *)tag_hall_pressed);
    BYTE *node=(BYTE *)((uintptr_t)name & ~(uintptr_t)3);
    if(node && InterlockedExchangeAdd((LONG *)(node+4),-1)==1) ((void (__attribute__((stdcall)) *)(void *))game_address(0x5bbc90))(node);
}

static int tag_hall_install(void) {
    BYTE *base=(BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt=(IMAGE_NT_HEADERS32 *)(base+((IMAGE_DOS_HEADER *)base)->e_lfanew);
    /* As rental-return.h: the contract fixtures are small executables. */
    if(nt->OptionalHeader.SizeOfImage<0x42e000) return 1;
    DWORD *slot=(DWORD *)game_address(0x7a7068);
    if(*slot!=(DWORD)(uintptr_t)game_address(0x46f320)) return 0;
    tag_hall_accept_original=(TagHallAccept)(uintptr_t)*slot;
    DWORD previous;
    if(!VirtualProtect(slot,sizeof *slot,PAGE_READWRITE,&previous)) return 0;
    *slot=(DWORD)(uintptr_t)tag_hall_accept;
    VirtualProtect(slot,sizeof *slot,previous,&previous);
    yo3_invoke_after=tag_hall_after_invoke;
    return 1;
}
#endif
