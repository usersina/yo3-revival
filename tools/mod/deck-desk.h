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


enum { DESK_WAITING, DESK_DONE, DESK_LEFT };
enum { DESK_BODY=192*1024, DESK_ROUTE=3600, DESK_WAIT=40000 };
/* One question at a time. Its thread owns it until the state is DONE. One nobody waits for any more (Edit Deck was left, which
 * ends the movie that asks for the answer) is LEFT: then whoever is last, the thread or the game, frees it. */
typedef struct { volatile LONG state; char what[16], route[DESK_ROUTE], body[DESK_BODY]; } DeskQuestion;
static struct { DeskQuestion *asked; BYTE *of; } desk; /* `of`: the editor it was asked in (kept.h) */
static void desk_leave(void) {
    DeskQuestion *q=desk.asked; desk.asked=NULL;
    if(q && InterlockedCompareExchange(&q->state,DESK_LEFT,DESK_WAITING)==DESK_DONE) HeapFree(GetProcessHeap(),0,q);
}

static char desk_saves[2]; /* "1", "0", or empty: not said since the game started */
static const char *desk_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("deck-desk",yo3_deck_desk_swf,sizeof yo3_deck_desk_swf,path,sizeof path,&tried);
}
static DWORD WINAPI desk_thread(void *asked) {
    DeskQuestion *q=asked;
    if(helper_fetch(q->route,q->body,sizeof q->body,DESK_WAIT)<0)
        snprintf(q->body,sizeof q->body,"no\n\n%s",yo3_tr("The launcher didn't answer. Close the game and press PLAY again."));
    if(InterlockedCompareExchange(&q->state,DESK_DONE,DESK_WAITING)==DESK_LEFT) HeapFree(GetProcessHeap(),0,q);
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
/* The one rule (deck-name.h), with accents in their letters first, as deck_name.rs has them: a Mac's files have them apart. */
static int desk_tidy(const char *given, char *out) {
    wchar_t wide[1024], one[1024]; char text[3072];
    if(MultiByteToWideChar(CP_UTF8,0,given,-1,wide,1024)>0 && FoldStringW(MAP_PRECOMPOSED,wide,-1,one,1024)>0
        && WideCharToMultiByte(CP_UTF8,0,one,-1,text,sizeof text,NULL,NULL)>0) { yo3_deck_name_tidy(text,out); return strcmp(given,out)!=0; }
    return yo3_deck_name_tidy(given,out);
}
/* `given` as a deck's name no deck here has: then " (2)", " (3)"..., the words cut to make room for it. */
static void desk_free(StarterJob *job, const char *given, char *out) {
    char base[YO3_DECK_NAME_BYTES+1], tried[YO3_DECK_NAME_BYTES+16];
    desk_tidy(given,base); strcpy(out,base);
    for(int n=2;n<1000 && desk_kept(job,out);++n) for(;;) {
        snprintf(tried,sizeof tried,"%s (%d)",base,n);
        if(!yo3_deck_name_tidy(tried,out)) break;
        size_t at=strlen(base); /* too long: a letter less, and no space before the number */
        do --at; while(at && ((base[at]&0xc0)==0x80 || base[at-1]==' '));
        if(!at) break;
        base[at]=0;
    }
}
/* The name of the file at `path`, without its ending. A Linux path to a helper outside Wine may have \ in a name. */
static void desk_stem(const char *path, char *out, size_t size) {
    const char *from=strrchr(path,'/'), *back=*path=='/'?NULL:strrchr(path,'\\');
    if(back && (!from || back>from)) from=back;
    from=from?from+1:path;
    snprintf(out,size,"%s",from);
    size_t n=strlen(out); if(n>4 && out[n-4]=='.') out[n-4]=0;
}
/* The store reads the player's folder again, with the file just written. */
static void desk_reread(StarterJob *job) {
    *((BYTE *)job->manager+0x1000f8)=1;
    GameString player; game_string(&player,job->player);
    ((void *(__attribute__((thiscall)) *)(void *,GameString))game_address(0x52f240))(job->manager,player);
}
/* A deck of the store, open as Load Deck opens it. */
static void desk_open(const char *name) {
    char file[YO3_DECK_NAME_BYTES+8]; snprintf(file,sizeof file,"%s.y3d",name);
    GfxValue args[5]={gfx_text(file),gfx_num(0),gfx_num(0),gfx_num(0),gfx_num(0)};
    struct { DWORD unused[4]; void *component, *movie; const GfxValue *args; unsigned count; } params={{0},desk_editor+0x2c,desk_movie,args,5};
    ((void (__attribute__((cdecl)) *)(void *))game_address(0x443850))(&params);
}
/* Nothing kept of an open deck: its file and the store's copy go, and it has unsaved changes. */
static void desk_loose(StarterJob *job, const char *name) {
    GameString player, deck; game_string(&player,job->player); game_string(&deck,name);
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
/* The game's own name for the card at `row`, in the language it is in; 0 when it has none. */
static int desk_card(const char *row, char *name, int size) {
    int cid=*row>='0' && *row<='9'?card_tags_cid((unsigned)strtoul(row,NULL,10)):-1;
    name[0]=0;
    if(cid>0) card_tags_card_name((unsigned)cid,name,size);
    return name[0]!=0;
}
typedef struct { char *out; size_t at, size; } DeskText;
static void desk_add(DeskText *t, const char *from, size_t n) {
    if(n>t->size-1-t->at) n=t->size-1-t->at;
    memcpy(t->out+t->at,from,n); t->at+=n; t->out[t->at]=0;
}
/* Problems' lines (desk.rs: "c", the name, the copies, the card's row...), each card by the game's own name for it, in its
 * sentence too: a newer card's the server has in English only. A line without a row stays as it is. */
static void desk_names(const char *text, char *out, size_t size) {
    DeskText to={out,0,size}; out[0]=0;
    for(;*text;) {
        const char *end=text+strcspn(text,"\n"), *tab[3]; char name[256]; int n=0;
        for(const char *at=text;n<3 && (at=memchr(at,'\t',(size_t)(end-at)));++at) tab[n++]=at;
        if(n==3 && desk_card(tab[2]+1,name,sizeof name)) {
            size_t was=(size_t)(tab[1]-tab[0]-1);
            desk_add(&to,text,(size_t)(tab[0]+1-text));
            desk_add(&to,name,strlen(name));
            const char *from=tab[1], *at=from;
            while(was && at+was<=end && memcmp(at,tab[0]+1,was)) ++at;
            if(was && at+was<=end) { desk_add(&to,from,(size_t)(at-from)); desk_add(&to,name,strlen(name)); from=at+was; }
            desk_add(&to,from,(size_t)(end-from));
        } else desk_add(&to,text,(size_t)(end-text));
        text=end;
        if(*text) { desk_add(&to,"\n",1); ++text; }
    }
}
/* A preview's second line, the first cards' names, likewise: `cards` is their rows with the copies, "12x3,15x1". 0: as it is. */
static int desk_previewed(const char *text, const char *cards, char *out, size_t size) {
    DeskText to={out,0,size}; const char *first=strchr(text,'\n'), *second=first?strchr(first+1,'\n'):NULL;
    if(!second || !*cards) return 0;
    out[0]=0; desk_add(&to,text,(size_t)(first+1-text));
    for(const char *at=cards;at;) {
        char name[256], copies[16]; const char *x=strchr(at,'x'); int n=x?atoi(x+1):1;
        if(!desk_card(at,name,sizeof name)) return 0;
        if(at!=cards) desk_add(&to,", ",2);
        desk_add(&to,name,strlen(name));
        if(n>1) { snprintf(copies,sizeof copies," \xc3\x97%d",n); desk_add(&to,copies,strlen(copies)); }
        at=strchr(at,','); if(at) ++at;
    }
    desk_add(&to,second,strlen(second));
    return 1;
}
/* The answer has come: on the game's thread, as the movie asks for it. */
static void desk_arrived(DeskQuestion *q) {
    char name[YO3_DECK_NAME_BYTES+1], tidy[YO3_DECK_NAME_BYTES+1], extra[1024];
    const char *text=strstr(q->body,"\n\n"); text=text?text+2:"";
    int ok=!strncmp(q->body,"ok\n",3);
    if(!strcmp(q->what,"export")) {
        if(ok && desk_value(q->body,"exists",extra,sizeof extra)) { desk_tell("export","exists",extra,text); return; }
        desk_tell("export",ok?"ok":"no","",text);
    } else if(!strcmp(q->what,"check")) {
        desk_value(q->body,"banlist",extra,sizeof extra);
        static char named[DESK_BODY+4096];
        if(ok) { desk_names(text,named,sizeof named); text=named; }
        desk_tell("check",ok?"ok":"no",extra,text);
    } else if(!strcmp(q->what,"preview")) {
        static char shown[16*1024];
        if(ok && desk_value(q->body,"cards",extra,sizeof extra) && desk_previewed(text,extra,shown,sizeof shown)) text=shown;
        desk_tell("preview",ok?"ok":"no","",text);
    } else if(!strcmp(q->what,"files")) {
        desk_tell("files",ok?"ok":"no","",text);
    } else {
        StarterJob job={0}; job.manager=*(void **)game_address(0x82d2c8);
        if(ok) {
            if(!desk_value(q->body,"name",name,sizeof name) || yo3_deck_name_tidy(name,tidy) || !job.manager || !desk_player(job.player,sizeof job.player)) ok=0;
            else if(!strcmp(q->what,"keep")) {
                /* The server's name for it. A file of this PC only that has it is put aside, not lost. */
                wchar_t path[MAX_PATH], aside[MAX_PATH+8];
                if(desk_path(&job,name,path) && GetFileAttributesW(path)!=INVALID_FILE_ATTRIBUTES) {
                    _snwprintf(aside,MAX_PATH+8,L"%ls.before",path); aside[MAX_PATH+7]=0;
                    MoveFileExW(path,aside,MOVEFILE_REPLACE_EXISTING);
                }
                ok=desk_write(&job,name,desk_field(q->body,"file"));
            } else {
                /* A name this PC has a deck of, unknown to the server: that one's file is not touched. */
                strcpy(tidy,name); desk_free(&job,tidy,name);
                ok=!desk_kept(&job,name) && desk_write(&job,name,desk_field(q->body,"file"));
            }
            if(!ok && !strcmp(q->what,"keep")) { desk_tell("keep","no","later",yo3_tr("The deck is saved on the server, but this PC couldn't keep it now. It is in Load Deck the next time you start the game.")); return; }
            if(!ok) { tag_log("deck desk: the deck's file could not be written\r\n"); desk_tell(q->what,"no","",yo3_tr("This PC couldn't open the deck. Check that the disk isn't full and try again.")); return; }
            desk_reread(&job);
            if(!strcmp(q->what,"keep")) {
                GameString deck; game_string(&deck,name);
                if(!desk_listed(name)) ((int (__attribute__((thiscall)) *)(void *,GameString,DWORD))game_address(0x43dab0))(desk_editor,deck,0);
                else game_string_free(&deck);
            } else { desk_open(name); desk_loose(&job,name); }
            starter_log("[YO3 MOD] deck desk: a deck was imported\r\n");
        }
        static char told[DESK_BODY];
        char verdict[512];
        if(!ok) { desk_tell(q->what,"no",desk_value(q->body,"stop",extra,sizeof extra)?"stop":desk_value(q->body,"later",extra,sizeof extra)?"later":"",text); return; }
        desk_value(q->body,"verdict",verdict,sizeof verdict);
        snprintf(told,sizeof told,"%s\n%s",verdict,text);
        desk_tell(q->what,"ok",name,told);
    }
}

/* Starts a question for the launcher: `decks/<what>?lang=N&player=...` and the fields given (name, value pairs, NULL-ended). */
static int desk_ask(const char *what, ...) {
    char player[65];
    if(!desk_editor || !desk_player(player,sizeof player)) return 0;
    /* The movie asks once the last answer is in: one still out is from before Edit Deck was left. */
    desk_leave();
    DeskQuestion *q=HeapAlloc(GetProcessHeap(),HEAP_ZERO_MEMORY,sizeof *q);
    if(!q) return 0;
    size_t n=(size_t)snprintf(q->route,sizeof q->route,"decks/%s?lang=%d&player=",what,card_tags_language_now());
    int ok=present_encode(player,q->route+n,sizeof q->route-n);
    va_list fields; va_start(fields,what);
    for(const char *name;ok && (name=va_arg(fields,const char *));) {
        const char *value=va_arg(fields,const char *);
        n=strlen(q->route);
        ok=n+strlen(name)+3<sizeof q->route;
        if(ok) { n+=(size_t)sprintf(q->route+n,"&%s=",name); ok=present_encode(value,q->route+n,sizeof q->route-n); }
    }
    va_end(fields);
    if(!ok) { HeapFree(GetProcessHeap(),0,q); return -1; }
    strcpy(q->what,what);
    HANDLE thread=CreateThread(NULL,0,desk_thread,q,0,NULL);
    if(!thread) { HeapFree(GetProcessHeap(),0,q); return 0; }
    desk.asked=q; desk.of=desk_editor;
    CloseHandle(thread);
    return 1;
}
/* YO3Desk(what, value), from our movie:
 *   poll        -> the answer, once it is there
 *   state       -> yo3Desk.state(open deck's name, it has unsaved changes, a dialog of the game's is open, the 1024x600 frame)
 *   lock 1|0    the deck's side of the screen takes no clicks while a dialog of ours is open, as under the game's own
 *   files PATH   a folder of this PC, "" where the last deck came from
 *   preview FILE what a deck holds, before import FILE; either takes a ydke:// link too
 *   keep FILE    the same, but saved at once and not opened; open NAME a saved deck
 *   saves 1|0    whether the player wants imports saved at once, told to the launcher with the next one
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
        DeskQuestion *q=desk.asked;
        if(!q || InterlockedCompareExchange(&q->state,DESK_DONE,DESK_DONE)!=DESK_DONE) return;
        desk.asked=NULL;
        if(desk.of==desk_editor) desk_arrived(q);
        HeapFree(GetProcessHeap(),0,q);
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
    if(!strcmp(what,"open")) { if(desk_listed(value)) desk_open(value); return; }
    if(!strcmp(what,"saves")) { desk_saves[0]=*value=='1'?'1':'0'; return; }
    int started=0;
    static char rows[3][768];
    if(!strcmp(what,"check") || !strcmp(what,"export")) for(int l=0;l<3;++l) desk_rows(l,rows[l],sizeof rows[l]);
    if(!strcmp(what,"files")) started=desk_ask("files","dir",value,NULL);
    else if(!strcmp(what,"clip")) {
        static char copied[8192];
        if(*value) desk_copy(value);
        else if(desk_pasted(copied,sizeof copied)) desk_tell("clip","ok","",copied);
        return;
    } else if(!strcmp(what,"preview") || !strcmp(what,"import") || !strcmp(what,"keep")) {
        int link=!strncmp(value,"ydke://",7), keep=!strcmp(what,"keep");
        /* Decks past the server's fifty are on this PC only: their names are taken too. */
        char stem[1024]="", as[YO3_DECK_NAME_BYTES+1]="";
        StarterJob job={0}; job.manager=*(void **)game_address(0x82d2c8);
        if(!link) desk_stem(value,stem,sizeof stem);
        if(job.manager && strcmp(what,"preview") && desk_player(job.player,sizeof job.player)) desk_free(&job,stem,as);
        started=desk_ask(keep?"import":what,link?"text":"file",value,"keep",keep?"1":"0","saves",desk_saves,"as",as,NULL);
        if(started>0 && keep) strcpy(desk.asked->what,"keep"); /* the thread reads the route only */
        if(started<0) { desk_tell(what,"no","",link?yo3_tr("That link is too long to be a deck's."):yo3_tr("That path is too long.")); return; }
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
    if(started<=0) desk_tell(what,"no","",yo3_tr("That didn't work. Try again in a moment."));
}

/* Save's own check of the typed name (0x43D730: ECX the std::string, AL 1 when it changed, and the game shows the new one):
 * the one rule instead. A deck that differs in capitals only is the same file, so its own spelling is taken, and the game
 * asks before it overwrites it. */
static DWORD desk_name_original;
static int __attribute__((fastcall,force_align_arg_pointer)) desk_name(GameString *name) {
    char given[1024], kept[YO3_DECK_NAME_BYTES+1], held[YO3_DECK_NAME_BYTES+1];
    if(!game_string_read(name,given,sizeof given)) strcpy(given,YO3_DECK_NAME_DEFAULT "?"); /* too long to be typed */
    desk_tidy(given,kept);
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
    yo3_say_in(movie);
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
