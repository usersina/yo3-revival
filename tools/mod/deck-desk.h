#ifndef YO3_DECK_DESK_H
#define YO3_DECK_DESK_H
/* Import, Export and Rename in Edit Deck (#154), and the one rule for a deck's name (deck-name.h) in the game's own Save.
 *
 * The buttons and their dialogs are Revival's movie (flash/deck-desk), loaded into the trunk's movie beside the card tags'.
 * The trunk (KabanSelect, whose FxDelegateHandler's Accept 0x4636D0 is wrapped at 0x7A60B8) takes its one callback, YO3Desk;
 * the deck is the editor's (DeckEditTest, taken by its own Accept 0x43F190 at 0x7A4F0C).
 *
 * The launcher does the work (crates/yo3-launcher/src/desk.rs): it reads and writes the `.ydk` files and asks the server. Its
 * answer can take seconds, so a thread waits for it and the movie asks for it frame by frame: the game never stands still.
 * What the game keeps is changed on its own thread, through its own functions: the deck's file is written beside the others,
 * the deck store reads its folder again (0x52F240, as starter.h), the editor's list gets the name (0x43DAB0) and the deck is
 * opened as Load Deck opens it (ReadDeckTest 0x443850). */
#include "deck-name.h"
typedef void (__attribute__((thiscall)) *DeskAccept)(void *,void *);
static DeskAccept desk_accept_original, desk_editor_accept_original;
static void (*desk_invoke_next)(void *,const char *,const void *,unsigned);
static BYTE *desk_editor;   /* the DeckEditTest while it is there (kept.h) */
static void *desk_movie;    /* the trunk's movie with our buttons in it (kept.h) */
static char desk_link[4096]; /* the last exported deck's ydke:// link, for Copy link */

enum { DESK_IDLE, DESK_WAITING, DESK_DONE };
enum { DESK_BODY=192*1024, DESK_ROUTE=3600, DESK_WAIT=40000 };
/* One question at a time. The thread owns `route` and `body` until it sets `state`; `of` is the editor it was asked in. */
static struct { volatile LONG state; BYTE *of; char what[16], deck[256], route[DESK_ROUTE], body[DESK_BODY]; } desk;

static const char *desk_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("deck-desk",yo3_deck_desk_swf,sizeof yo3_deck_desk_swf,path,sizeof path,&tried);
}
static DWORD WINAPI desk_thread(void *unused) {
    (void)unused;
    if(helper_fetch(desk.route,desk.body,sizeof desk.body,DESK_WAIT)<0)
        strcpy(desk.body,"no\n\nThe launcher didn't answer. Close the game and press PLAY again.");
    InterlockedExchange(&desk.state,DESK_DONE);
    return 0;
}

/* The open deck's name (the deck model's, +0x158 +0x1C), empty for a new one. */
static void desk_open_name(char *out, size_t size) {
    BYTE *model=desk_editor?*(BYTE **)(desk_editor+0x158):NULL;
    if(!model || !game_string_read((GameString *)(model+0x1c),out,size)) out[0]=0;
}
static int desk_player(char *out, size_t size) { return game_text(game_address(0x82eca4),"pname",out,size) && yo3_starter_safe_name(out); }

/* Windows' clipboard as UTF-8; 0 when it holds no text or too much for a deck. */
static int desk_pasted(char *out, int size) {
    int ok=0;
    if(!OpenClipboard(NULL)) return 0;
    HANDLE held=GetClipboardData(CF_UNICODETEXT);
    const wchar_t *text=held?GlobalLock(held):NULL;
    if(text) {
        size_t most=GlobalSize(held)/sizeof *text, n=wcsnlen(text,most);
        while(n && (*text==L' ' || *text==L'\r' || *text==L'\n' || *text==L'\t')) { ++text; --n; }
        int got=n && n<(size_t)size?WideCharToMultiByte(CP_UTF8,0,text,(int)n,out,size-1,NULL,NULL):0;
        if(got>0) { out[got]=0; ok=1; }
        GlobalUnlock(held);
    }
    CloseClipboard();
    return ok;
}
static int desk_copy(const char *text) {
    int n=MultiByteToWideChar(CP_UTF8,0,text,-1,NULL,0), ok=0;
    HGLOBAL held=n>1?GlobalAlloc(GMEM_MOVEABLE,(SIZE_T)n*sizeof(wchar_t)):NULL;
    wchar_t *to=held?GlobalLock(held):NULL;
    if(to) { MultiByteToWideChar(CP_UTF8,0,text,-1,to,n); GlobalUnlock(held); }
    if(to && OpenClipboard(NULL)) { EmptyClipboard(); ok=SetClipboardData(CF_UNICODETEXT,held)!=NULL; CloseClipboard(); }
    if(held && !ok) GlobalFree(held);
    return ok;
}

/* `body` is "ok" or "no", key=value lines, an empty line and the text for the player: the value of `key` (NUL-ended in
 * place), or NULL. */
static char *desk_field(char *body, const char *key) {
    size_t n=strlen(key);
    for(char *line=strchr(body,'\n');line && line[1] && line[1]!='\n';line=strchr(line+1,'\n'))
        if(!strncmp(line+1,key,n) && line[1+n]=='=') return line+2+n;
    return NULL;
}
static int desk_value(char *body, const char *key, char *out, size_t size) {
    const char *at=desk_field(body,key);
    size_t n=at?strcspn(at,"\n"):0;
    if(!at || n>=size) { out[0]=0; return 0; }
    memcpy(out,at,n); out[n]=0; return 1;
}
static int desk_digit(char c) { return c>='0' && c<='9'?c-'0':c>='a' && c<='f'?c-'a'+10:-1; }

/* `players\<player>\decks\<name>.y3d` as the game's deck store names it. */
static int desk_path(StarterJob *job, const char *name, wchar_t *path) {
    char suffix[YO3_DECK_NAME_BYTES+16];
    snprintf(suffix,sizeof suffix,"decks\\%s.y3d",name);
    return starter_local_path(job,suffix,path);
}
/* The deck file the answer brings, in hex, written beside the player's others: a temporary one first, then moved into place. */
static int desk_write(StarterJob *job, const char *name, const char *hex) {
    wchar_t path[MAX_PATH], folder[MAX_PATH], stage[MAX_PATH];
    size_t n=hex?strcspn(hex,"\n")/2:0; DWORD written=0; int ok=0;
    if(n<16 || n>8192 || !desk_path(job,name,path) || !starter_local_path(job,"decks",folder)) return 0;
    BYTE *bytes=HeapAlloc(GetProcessHeap(),0,n);
    if(!bytes) return 0;
    for(size_t i=0;i<n;++i) {
        int high=desk_digit(hex[2*i]), low=desk_digit(hex[2*i+1]);
        if(high<0 || low<0) { HeapFree(GetProcessHeap(),0,bytes); return 0; }
        bytes[i]=(BYTE)(high<<4 | low);
    }
    CreateDirectoryW(folder,NULL);
    if(GetTempFileNameW(folder,L"rev",0,stage)) {
        HANDLE file=CreateFileW(stage,GENERIC_WRITE,0,NULL,CREATE_ALWAYS,FILE_ATTRIBUTE_NORMAL,NULL);
        if(file!=INVALID_HANDLE_VALUE) { ok=WriteFile(file,bytes,(DWORD)n,&written,NULL) && written==n; CloseHandle(file); }
        ok=ok && MoveFileExW(stage,path,MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH);
        if(!ok) DeleteFileW(stage);
    }
    HeapFree(GetProcessHeap(),0,bytes);
    return ok;
}
/* A deck out of the store and its file (0x52F0C0) and out of the editor's list (0x43DCD0), as Delete does; no request. */
static void desk_forget(StarterJob *job, const char *name) {
    GameString player, deck; game_string(&player,job->player); game_string(&deck,name);
    ((int (__attribute__((thiscall)) *)(void *,GameString,GameString))game_address(0x52f0c0))(job->manager,player,deck);
    game_string(&deck,name);
    const GameString *from=&deck; DWORD words=sizeof deck/4; void *editor=desk_editor, *remove=game_address(0x43dcd0);
    /* EBX the editor, the name by value: the callee frees it (ret 0x1C). */
    __asm__ volatile("pushl %%ebx; subl $28,%%esp; movl %%esp,%%edi; cld; rep movsl; movl %%eax,%%ebx; call *%%edx; popl %%ebx"
        : "+S"(from),"+c"(words),"+a"(editor),"+d"(remove) : : "edi","memory","cc");
}
/* Whether the frame is the 1024x600 one, as the game's own isH600 asks (0x468810): the application (0x40A500) +0xBC (the CD3D9Driver), its
 * method +0xD0 gives the size, the height at +4. */
static int desk_small(void) {
    BYTE *app=((BYTE *(__attribute__((cdecl)) *)(void))game_address(0x40a500))(), *driver=app?*(BYTE **)(app+0xbc):NULL;
    if(!driver) return 0;
    const int *size=((const int *(__attribute__((thiscall)) *)(void *))(*(void ***)driver)[0xd0/4])(driver);
    return size && size[1]==600;
}
/* The new deck in the store and the editor's list, and open. */
static void desk_open(StarterJob *job, const char *name) {
    *((BYTE *)job->manager+0x1000f8)=1;
    GameString player, deck; game_string(&player,job->player);
    ((void *(__attribute__((thiscall)) *)(void *,GameString))game_address(0x52f240))(job->manager,player);
    game_string(&deck,name);
    ((int (__attribute__((thiscall)) *)(void *,GameString,DWORD))game_address(0x43dab0))(desk_editor,deck,0);
    char file[YO3_DECK_NAME_BYTES+8]; snprintf(file,sizeof file,"%s.y3d",name);
    GfxValue args[5]={gfx_text(file),gfx_num(0),gfx_num(0),gfx_num(0),gfx_num(0)};
    struct { DWORD unused[4]; void *component, *movie; const GfxValue *args; unsigned count; } params={{0},desk_editor+0x2c,desk_movie,args,5};
    ((void (__attribute__((cdecl)) *)(void *))game_address(0x443850))(&params);
}

static void desk_tell(const char *what, const char *kind, const char *extra, const char *text) {
    GfxValue args[4]={gfx_text(what),gfx_text(kind),gfx_text(extra),gfx_text(text)};
    gfx_invoke(desk_movie,"_root.yo3Desk.answer",args,4);
}
/* The answer has come: on the game's thread, as the movie asks for it. */
static void desk_arrived(void) {
    char name[YO3_DECK_NAME_BYTES+1], tidy[YO3_DECK_NAME_BYTES+1], extra[1024];
    const char *text=strstr(desk.body,"\n\n"); text=text?text+2:"";
    int ok=!strncmp(desk.body,"ok\n",3);
    if(!strcmp(desk.what,"export")) {
        if(!desk_value(desk.body,"link",desk_link,sizeof desk_link)) desk_link[0]=0;
        if(ok && desk_value(desk.body,"exists",extra,sizeof extra)) { desk_tell("export","exists",extra,text); return; }
        desk_tell("export",ok?"ok":"no",desk_link[0]?"link":"",text);
    } else if(!strcmp(desk.what,"files")) {
        desk_value(desk.body,"folder",extra,sizeof extra);
        desk_tell("files",ok?"ok":"no",extra,text);
    } else {
        StarterJob job={0}; job.manager=*(void **)game_address(0x82d2c8);
        static const char later[]="The deck is saved on the server, but this PC couldn't keep it now. It is in Load Deck the next time you start the game.";
        if(ok) {
            if(!desk_value(desk.body,"name",name,sizeof name) || yo3_deck_name_tidy(name,tidy) || !job.manager || !desk_player(job.player,sizeof job.player)) ok=0;
            else {
                /* A name with other capitals is the same file: the old one goes first. */
                if(!strcmp(desk.what,"rename") && strcmp(desk.deck,name)) desk_forget(&job,desk.deck);
                ok=desk_write(&job,name,desk_field(desk.body,"file"));
            }
            if(!ok) { tag_log("deck desk: the deck's file could not be written\r\n"); desk_tell(desk.what,"no","",later); return; }
            desk_open(&job,name);
            starter_log(!strcmp(desk.what,"rename")?"[YO3 MOD] deck desk: a deck was renamed\r\n":"[YO3 MOD] deck desk: a deck was imported\r\n");
        }
        desk_tell(desk.what,ok?"ok":"no",ok?name:"",text);
    }
}

/* Starts a question for the launcher: `decks/<what>?player=...` and the fields given (name, value pairs, NULL-ended). */
static int desk_ask(const char *what, ...) {
    char player[65];
    if(desk.state!=DESK_IDLE || !desk_editor || !desk_player(player,sizeof player)) return 0;
    size_t n=(size_t)snprintf(desk.route,sizeof desk.route,"decks/%s?player=",what);
    int ok=present_encode(player,desk.route+n,sizeof desk.route-n);
    va_list fields; va_start(fields,what);
    for(const char *name;ok && (name=va_arg(fields,const char *));) {
        const char *value=va_arg(fields,const char *);
        n=strlen(desk.route);
        ok=n+strlen(name)+3<sizeof desk.route;
        if(ok) { n+=(size_t)sprintf(desk.route+n,"&%s=",name); ok=present_encode(value,desk.route+n,sizeof desk.route-n); }
    }
    va_end(fields);
    if(!ok) return -1;
    strcpy(desk.what,what); desk.of=desk_editor; desk.state=DESK_WAITING;
    HANDLE thread=CreateThread(NULL,0,desk_thread,NULL,0,NULL);
    if(!thread) { desk.state=DESK_IDLE; return 0; }
    CloseHandle(thread);
    return 1;
}
/* YO3Desk(what, value), from our movie:
 *   poll        -> the answer, once it is there
 *   state       -> yo3Desk.state(open deck's name, it has unsaved changes, a dialog of the game's is open, the 1024x600 frame)
 *   lock 1|0    the deck's side of the screen takes no clicks while a dialog of ours is open, as under the game's own
 *   files; import FILE; paste; export ask|yes|new; rename NAME; copy (the exported deck's link) */
static void __attribute__((cdecl,force_align_arg_pointer)) desk_call(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    if(!movie || !args || *(unsigned *)(params+0x1c)<2 || !desk_editor) return;
    char what[16], deck[256]; const char *value=present_text(&args[1]);
    snprintf(what,sizeof what,"%s",present_text(&args[0]));
    desk_movie=movie;
    if(!strcmp(what,"poll")) {
        if(desk.state!=DESK_DONE) return;
        /* An editor closed since: the deck is the server's and in Load Deck at the next start. */
        if(desk.of==desk_editor) desk_arrived();
        desk.state=DESK_IDLE;
        return;
    }
    desk_open_name(deck,sizeof deck);
    if(!strcmp(what,"state")) {
        GfxValue state[4]={gfx_text(deck),gfx_bool(desk_editor[0xba]),gfx_bool(*(void **)(desk_editor+0xf0)!=NULL),gfx_bool(desk_small())};
        gfx_invoke(movie,"_root.yo3Desk.state",state,4);
        return;
    }
    if(!strcmp(what,"lock")) { BYTE *side=*(BYTE **)(desk_editor+0xe8); if(side) side[0x41]=*value!='1'; return; }
    if(!strcmp(what,"copy")) { desk_tell("copy",desk_link[0] && desk_copy(desk_link)?"ok":"no","",""); return; }
    int started=0;
    if(!strcmp(what,"files")) started=desk_ask("files",NULL);
    else if(!strcmp(what,"import")) started=desk_ask("import","file",value,NULL);
    else if(!strcmp(what,"paste")) {
        static char pasted[2048];
        if(!desk_pasted(pasted,sizeof pasted)) { desk_tell("import","no","","There is no deck link to paste. Copy a link that starts with ydke:// and try again."); return; }
        started=desk_ask("import","text",pasted,NULL);
        if(started<0) { desk_tell("import","no","","What you copied isn't a deck link. Copy a link that starts with ydke:// and try again."); return; }
    } else if(!strcmp(what,"export")) started=desk_ask("export","deck",deck,"over",value,NULL);
    else if(!strcmp(what,"rename")) {
        char name[YO3_DECK_NAME_BYTES+1]; yo3_deck_name_tidy(value,name);
        started=desk_ask("rename","deck",deck,"name",name,NULL);
        if(started>0) snprintf(desk.deck,sizeof desk.deck,"%s",deck);
    } else return;
    if(started<=0) desk_tell(what,"no","","That didn't work. Try again in a moment.");
}

/* Save's own check of the typed name (0x43D730: ECX the std::string, AL 1 when it changed, and the game shows the new one):
 * the one rule instead. A deck that differs in capitals only is the same file, so its own spelling is taken, and the game
 * asks before it overwrites it. */
static DWORD desk_name_original;
static int desk_same_name(const char *a, const char *b) {
    wchar_t x[YO3_DECK_NAME_BYTES+1], y[YO3_DECK_NAME_BYTES+1];
    return MultiByteToWideChar(CP_UTF8,0,a,-1,x,YO3_DECK_NAME_BYTES+1)>0 && MultiByteToWideChar(CP_UTF8,0,b,-1,y,YO3_DECK_NAME_BYTES+1)>0
        && CompareStringW(LOCALE_INVARIANT,NORM_IGNORECASE,x,-1,y,-1)==CSTR_EQUAL;
}
static int __attribute__((fastcall,force_align_arg_pointer)) desk_name(GameString *name) {
    char given[1024], kept[YO3_DECK_NAME_BYTES+1], held[YO3_DECK_NAME_BYTES+1];
    if(!game_string_read(name,given,sizeof given)) strcpy(given,YO3_DECK_NAME_DEFAULT "?"); /* too long to be typed */
    yo3_deck_name_tidy(given,kept);
    BYTE *entry=desk_editor?*(BYTE **)(desk_editor+0x5c):NULL, *end=desk_editor?*(BYTE **)(desk_editor+0x60):NULL;
    for(;entry && entry+0x40<=end;entry+=0x40)
        if(game_string_read((GameString *)entry,held,sizeof held) && desk_same_name(held,kept)) { strcpy(kept,held); break; }
    if(!strcmp(given,kept)) return 0;
    game_string_free(name); game_string(name,kept);
    return 1;
}

static void __attribute__((thiscall,force_align_arg_pointer)) desk_editor_accept(void *handler,void *processor) {
    desk_editor_accept_original(handler,processor);
    desk_editor=(BYTE *)handler-0x2c;
}
static void __attribute__((thiscall,force_align_arg_pointer)) desk_accept(void *handler,void *processor) {
    desk_accept_original(handler,processor);
    if(processor) tag_hall_register(processor,"YO3Desk",(void *)desk_call);
}
/* The trunk's first row, in Edit Deck only (Card Swap and the shop have the same trunk): our movie, once. */
static void desk_after_invoke(void *movie,const char *name,const void *args,unsigned count) {
    int pos, type; double v;
    if(desk_invoke_next) desk_invoke_next(movie,name,args,count);
    if(!desk_editor || !yo3_type_trunk(name,(const Yo3Gfx *)args,count,&pos,&type) || !gfx_number(movie,"_root.kaban._x",&v)
        || gfx_number(movie,"_root.yo3Desk._x",&v)) return;
    const char *file=desk_file();
    if(!file) return;
    GfxValue make[2]={gfx_text("yo3Desk"),gfx_num(16140)},load[1]={gfx_text(file)};
    gfx_invoke(movie,"_root.createEmptyMovieClip",make,2);
    gfx_invoke(movie,"_root.yo3Desk.loadMovie",load,1);
}
static int desk_slot(DWORD at, DWORD was, void *hook, DeskAccept *original) {
    DWORD *slot=(DWORD *)game_address(at), previous;
    if(*slot!=(DWORD)(uintptr_t)game_address(was) || !VirtualProtect(slot,sizeof *slot,PAGE_READWRITE,&previous)) return 0;
    *original=(DeskAccept)(uintptr_t)*slot;
    *slot=(DWORD)(uintptr_t)hook;
    VirtualProtect(slot,sizeof *slot,previous,&previous);
    return 1;
}
/* After card_tags_install (the invoke chain). Never a reason to refuse the game: without these Edit Deck is as it was. */
static void desk_install(void) {
    BYTE *base=(BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt=(IMAGE_NT_HEADERS32 *)(base+((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if(nt->OptionalHeader.SizeOfImage<0x42e000) return;
    if(!desk_slot(0x7a4f0c,0x43f190,(void *)desk_editor_accept,&desk_editor_accept_original)
        || !desk_slot(0x7a60b8,0x4636d0,(void *)desk_accept,&desk_accept_original)) {
        starter_log("[YO3 MOD] deck desk: Edit Deck is not the expected code; no Import and Export\r\n");
        return;
    }
    desk_invoke_next=yo3_invoke_after;
    yo3_invoke_after=desk_after_invoke;
    /* push -1; push its exception handler, an address Windows moves with the game. */
    BYTE start[7]={0x6a,0xff,0x68}; DWORD handler=(DWORD)(uintptr_t)game_address(0x7321d2); memcpy(start+3,&handler,4);
    if(!yo3_detour(0x43d730,start,sizeof start,(void *)desk_name,(void **)&desk_name_original))
        starter_log("[YO3 MOD] deck desk: Save's name check is not the expected code; names stay the game's\r\n");
}
#endif
