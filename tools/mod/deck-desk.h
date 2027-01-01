#ifndef YO3_DECK_DESK_H
#define YO3_DECK_DESK_H
/* Import, Export and the problem list in Edit Deck (#154), and the one rule for a deck's name (deck-name.h) in the game's own Save.
 *
 * The buttons and their dialogs are Revival's movie (flash/deck-desk), loaded into the trunk's movie beside the card tags'.
 * The trunk (KabanSelect, whose FxDelegateHandler's Accept 0x4636D0 is wrapped at 0x7A60B8) takes its one callback, YO3Desk;
 * the deck is the editor's (DeckEditTest, taken by its own Accept 0x43F190 at 0x7A4F0C).
 *
 * The launcher does the work (crates/yo3-launcher/src/desk.rs): it reads and writes the `.ydk` files and asks the server. Its
 * answer can take seconds, so a thread waits for it and the movie asks for it frame by frame: the game never stands still.
 * An imported deck is opened, not kept: its file is written beside the others, the deck store reads its folder again
 * (0x52F240, as starter.h), the deck is opened as Load Deck opens it (ReadDeckTest 0x443850), and the file goes again (0x52F0C0).
 * It is then the editor's with unsaved changes, and the game's own Save keeps it. */
#include "deck-name.h"
typedef void (__attribute__((thiscall)) *DeskAccept)(void *,void *);
static DeskAccept desk_accept_original, desk_editor_accept_original;
static void (*desk_invoke_next)(void *,const char *,const void *,unsigned);
static BYTE *desk_editor;   /* the DeckEditTest while it is there (kept.h) */
static void *desk_movie;    /* the trunk's movie with our buttons in it (kept.h) */


enum { DESK_IDLE, DESK_WAITING, DESK_DONE };
enum { DESK_BODY=192*1024, DESK_ROUTE=3600, DESK_WAIT=40000 };
/* One question at a time. The thread owns `route` and `body` until it sets `state`; `of` is the editor it was asked in. */
static struct { volatile LONG state; BYTE *of; char what[16], route[DESK_ROUTE], body[DESK_BODY]; } desk;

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
/* Whether the frame is the 1024x600 one, as the game's own isH600 asks (0x468810): the application (0x40A500) +0xBC (the CD3D9Driver), its
 * method +0xD0 gives the size, the height at +4. */
static int desk_small(void) {
    BYTE *app=((BYTE *(__attribute__((cdecl)) *)(void))game_address(0x40a500))(), *driver=app?*(BYTE **)(app+0xbc):NULL;
    if(!driver) return 0;
    const int *size=((const int *(__attribute__((thiscall)) *)(void *))(*(void ***)driver)[0xd0/4])(driver);
    return size && size[1]==600;
}
/* One file to Windows. */
static int desk_same_name(const char *a, const char *b) {
    wchar_t x[YO3_DECK_NAME_BYTES+1], y[YO3_DECK_NAME_BYTES+1];
    return MultiByteToWideChar(CP_UTF8,0,a,-1,x,YO3_DECK_NAME_BYTES+1)>0 && MultiByteToWideChar(CP_UTF8,0,b,-1,y,YO3_DECK_NAME_BYTES+1)>0
        && CompareStringW(LOCALE_INVARIANT,NORM_IGNORECASE,x,-1,y,-1)==CSTR_EQUAL;
}
/* Whether the editor's list (Load Deck's and Save's) has a deck of this name. */
static int desk_listed(const char *name) {
    char held[YO3_DECK_NAME_BYTES+1];
    BYTE *entry=*(BYTE **)(desk_editor+0x5c), *end=*(BYTE **)(desk_editor+0x60);
    for(;entry && entry+0x40<=end;entry+=0x40) if(game_string_read((GameString *)entry,held,sizeof held) && desk_same_name(held,name)) return 1;
    return 0;
}
static int desk_kept(StarterJob *job, const char *name) {
    wchar_t path[MAX_PATH];
    return desk_listed(name) || !desk_path(job,name,path) || GetFileAttributesW(path)!=INVALID_FILE_ATTRIBUTES;
}
/* The deck whose file was just written, open with nothing kept of it. */
static void desk_open(StarterJob *job, const char *name) {
    *((BYTE *)job->manager+0x1000f8)=1;
    GameString player, deck; game_string(&player,job->player);
    ((void *(__attribute__((thiscall)) *)(void *,GameString))game_address(0x52f240))(job->manager,player);
    char file[YO3_DECK_NAME_BYTES+8]; snprintf(file,sizeof file,"%s.y3d",name);
    GfxValue args[5]={gfx_text(file),gfx_num(0),gfx_num(0),gfx_num(0),gfx_num(0)};
    struct { DWORD unused[4]; void *component, *movie; const GfxValue *args; unsigned count; } params={{0},desk_editor+0x2c,desk_movie,args,5};
    ((void (__attribute__((cdecl)) *)(void *))game_address(0x443850))(&params);
    game_string(&player,job->player); game_string(&deck,name);
    ((int (__attribute__((thiscall)) *)(void *,GameString,GameString))game_address(0x52f0c0))(job->manager,player,deck);
    desk_editor[0xba]=1;
}
/* A deck that isn't in the list stays unsaved: the game takes opening its Save for having saved (0x442D50), so leaving after
 * Save, Back would lose an import without a word. In Save's New (its frames from 4 on) the name box starts with its name. */
static void desk_unsaved(const char *name) {
    static int filled;
    BYTE *dialog=*(BYTE **)(desk_editor+0xf0);
    if(!*name || desk_listed(name)) return;
    if(!dialog) { desk_editor[0xba]=1; filled=0; return; }
    BYTE *view=*(BYTE **)(dialog+0x48); void *movie=view?*(void **)(view+4):NULL; double frame, length;
    if(!movie || !gfx_number(movie,"_root._currentframe",&frame)) return;
    if(frame<4) { filled=0; return; }
    if(filled || !gfx_number(movie,"_root.deck_name_s.length",&length)) return;
    filled=1;
    if(length==0) gfx_set(movie,"_root.deck_name_s",gfx_text(name));
}

/* The open deck's cards, as they are now, saved or not: the editor's deck (+0x158) has its Main Deck at +4, Side Deck at +8 and
 * Extra Deck at +0xC, each a vector (+0x38, +0x3C) of 0x30 bytes a card, its CARD_Prop row the first word (0x418530).
 * KabanDrop numbers them from 0, 60 and 80 (0x441B80). */
static const struct { char letter; BYTE at; BYTE first; const char *name; } desk_lists[3]={{'m',4,0,"main"},{'e',12,80,"extra"},{'s',8,60,"side"}};
static int desk_cards(int list, const BYTE **from) {
    BYTE *deck=*(BYTE **)(desk_editor+0x158), *cards=deck?*(BYTE **)(deck+desk_lists[list].at):NULL;
    const BYTE *begin=cards?*(BYTE **)(cards+0x38):NULL, *end=cards?*(BYTE **)(cards+0x3c):NULL;
    *from=begin;
    return begin && end>begin?(int)((end-begin)/0x30):0;
}
static unsigned desk_row(const BYTE *cards, int i) { return *(const WORD *)(cards+0x30*i); }
/* Another number for other cards: the movie asks what is wrong with the deck when it changes. */
static unsigned desk_sum(void) {
    unsigned sum=2166136261u;
    for(int l=0;l<3;++l) {
        const BYTE *cards; int n=desk_cards(l,&cards);
        for(int i=0;i<n;++i) sum=(sum^desk_row(cards,i))*16777619u;
        sum=(sum^0xffffu)*16777619u;
    }
    return sum;
}
static void desk_rows(int list, char *out, size_t size) {
    const BYTE *cards; int n=desk_cards(list,&cards); size_t at=0;
    out[0]=0;
    for(int i=0;i<n && at+8<size;++i) at+=(size_t)snprintf(out+at,size-at,i?",%u":"%u",desk_row(cards,i));
}
/* A callback of the editor's, as its movie calls it. */
static void desk_callback(DWORD code, GfxValue *args, unsigned count) {
    BYTE *side=*(BYTE **)(desk_editor+0xe8), *view=side?*(BYTE **)(side+0x48):NULL;
    struct { DWORD unused[4]; void *component, *movie; const GfxValue *args; unsigned count; } params={{0},desk_editor+0x2c,view?*(void **)(view+4):NULL,args,count};
    if(params.movie) ((void (__attribute__((cdecl)) *)(void *))game_address(code))(&params);
}
/* `s12,m345`: one copy of each out of the named list, as a double click on it does (KabanDrop, 0x441A60). The game sorts the
 * list anew after each, so each is looked up then. */
static void desk_take(const char *cards_out) {
    while(*cards_out) {
        char letter=*cards_out; unsigned row=(unsigned)strtoul(cards_out+1,NULL,10);
        for(int l=0;l<3;++l) if(desk_lists[l].letter==letter) {
            const BYTE *cards; int n=desk_cards(l,&cards);
            while(n-- && desk_row(cards,n)!=row) {}
            if(n>=0) {
                GfxValue args[1]={gfx_num(desk_lists[l].first+n)};
                desk_callback(0x441a60,args,1);
                desk_editor[0xba]=1; /* unsaved: a dragged card sets it, a double click doesn't */
            }
        }
        cards_out=strchr(cards_out,',');
        if(!cards_out) return;
        ++cards_out;
    }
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
        if(ok && desk_value(desk.body,"exists",extra,sizeof extra)) { desk_tell("export","exists",extra,text); return; }
        desk_tell("export",ok?"ok":"no","",text);
    } else if(!strcmp(desk.what,"check")) {
        desk_value(desk.body,"banlist",extra,sizeof extra);
        desk_tell("check",ok?"ok":"no",extra,text);
    } else if(!strcmp(desk.what,"files") || !strcmp(desk.what,"preview")) {
        desk_tell(desk.what,ok?"ok":"no","",text);
    } else {
        StarterJob job={0}; job.manager=*(void **)game_address(0x82d2c8);
        if(ok) {
            if(!desk_value(desk.body,"name",name,sizeof name) || yo3_deck_name_tidy(name,tidy) || !job.manager || !desk_player(job.player,sizeof job.player)) ok=0;
            else {
                /* A name this PC has a deck of, unknown to the server: that one's file is not touched. */
                for(int n=1;n<100 && desk_kept(&job,name);++n) snprintf(name,sizeof name,"Imported deck (%d)",n);
                ok=!desk_kept(&job,name) && desk_write(&job,name,desk_field(desk.body,"file"));
            }
            if(!ok) { tag_log("deck desk: the deck's file could not be written\r\n"); desk_tell(desk.what,"no","","This PC couldn't open the deck. Check that the disk isn't full and try again."); return; }
            desk_open(&job,name);
            starter_log("[YO3 MOD] deck desk: a deck was imported\r\n");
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
 *   files PATH   a folder of this PC, "" where the last deck came from
 *   preview FILE what a deck holds, before import FILE; either takes a ydke:// link too
 *   clip [TEXT]  Windows' clipboard, which the game's text boxes don't know: TEXT into it, or what it holds
 *   export FOLDER<tab>NAME<tab>ask|yes|new
 *   check        what is wrong with the open deck, as it is now
 *   take s12,m3  cards out of it; show ROW a card in the information panel */
static void __attribute__((cdecl,force_align_arg_pointer)) desk_call(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    if(!movie || !args || *(unsigned *)(params+0x1c)<2 || !desk_editor) return;
    char what[16], deck[256]; const char *value=present_text(&args[1]);
    snprintf(what,sizeof what,"%s",present_text(&args[0]));
    desk_movie=movie;
    if(!strcmp(what,"poll")) {
        if(desk.state!=DESK_DONE) return;
        if(desk.of==desk_editor) desk_arrived();
        desk.state=DESK_IDLE;
        return;
    }
    desk_open_name(deck,sizeof deck);
    if(!strcmp(what,"state")) {
        desk_unsaved(deck);
        GfxValue state[5]={gfx_text(deck),gfx_bool(desk_editor[0xba]),gfx_bool(*(void **)(desk_editor+0xf0)!=NULL),gfx_bool(desk_small()),gfx_num(desk_sum())};
        gfx_invoke(movie,"_root.yo3Desk.state",state,5);
        return;
    }
    if(!strcmp(what,"lock")) { BYTE *side=*(BYTE **)(desk_editor+0xe8); if(side) side[0x41]=*value!='1'; return; }
    if(!strcmp(what,"take")) { desk_take(value); return; }
    if(!strcmp(what,"show")) { GfxValue card[2]={gfx_num(atoi(value)),gfx_num(0)}; desk_callback(0x4414c0,card,2); return; }
    int started=0;
    static char rows[3][768];
    if(!strcmp(what,"check") || !strcmp(what,"export")) for(int l=0;l<3;++l) desk_rows(l,rows[l],sizeof rows[l]);
    if(!strcmp(what,"files")) started=desk_ask("files","dir",value,NULL);
    else if(!strcmp(what,"clip")) {
        static char copied[8192];
        if(*value) desk_copy(value);
        else if(desk_pasted(copied,sizeof copied)) desk_tell("clip","ok","",copied);
        return;
    } else if(!strcmp(what,"preview") || !strcmp(what,"import")) {
        int link=!strncmp(value,"ydke://",7);
        started=desk_ask(what,link?"text":"file",value,NULL);
        if(started<0) { desk_tell(what,"no","",link?"That link is too long to be a deck's.":"That path is too long."); return; }
    } else if(!strcmp(what,"check")) {
        started=desk_ask("check",desk_lists[0].name,rows[0],desk_lists[1].name,rows[1],desk_lists[2].name,rows[2],NULL);
    }
    else if(!strcmp(what,"export")) {
        static char folder[4096];
        snprintf(folder,sizeof folder,"%s",value);
        char *name=strchr(folder,'\t'), *over=name?strchr(name+1,'\t'):NULL;
        if(!over) return;
        *name++=0; *over++=0;
        started=desk_ask("export","deck",deck,"dir",folder,"name",name,"over",over,
            desk_lists[0].name,rows[0],desk_lists[1].name,rows[1],desk_lists[2].name,rows[2],NULL);
    } else return;
    if(started<=0) desk_tell(what,"no","","That didn't work. Try again in a moment.");
}

/* Save's own check of the typed name (0x43D730: ECX the std::string, AL 1 when it changed, and the game shows the new one):
 * the one rule instead. A deck that differs in capitals only is the same file, so its own spelling is taken, and the game
 * asks before it overwrites it. */
static DWORD desk_name_original;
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
