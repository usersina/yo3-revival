#ifndef YO3_PILE_LOOK_H
#define YO3_PILE_LOOK_H
/* A pile can be looked through at any moment of a duel: both sides' Graveyards and banished cards and this side's Extra
 * Deck (a partner's too, unless hidden). The game shows its card menu over a pile, and takes clicks on it, only while it
 * waits for its own player, with the commands the server gave (docs/protocol.md, "Looking through a pile"). Here:
 *
 *   the menu   the hover function 0x50AC20 (fastcall, DuelFieldManager = scene+0x90) shows the menu for the hovered place
 *              (+0x1EC) while the field takes clicks (+0x1E3), its entries the bits 0x523E80 reads from the command map.
 *              That read is detoured: a pile with no command gets See Details (bit 1). While the duel plays, +0x1E3 is set
 *              for the length of that one call, so the menu and the pile's frame are the game's own.
 *   the click  a left release (0x50B700, chain-field.h's detour) with See Details highlighted opens the list here instead
 *              of asking the server, whose duel may be many steps ahead of the screen.
 *   the list   the game's card list (command 0x37, DuelCardListDialog) with no picks, over the cards the client's own
 *              card table holds for that pile (0x522170), so it shows what is on the screen now and nothing hidden.
 *   its end    a list's end (its vtable's 0x4C74F0) answers the server and ends the input wait (0x521A70). A look's
 *              end does neither: the question asked meanwhile, if any, is still there.
 *
 * The duel plays on around the open list, which keeps showing the pile as it was. It closes by itself when the next
 * command needs the player or the engine state's list (yo3_look_ends), so a question comes up at once. */
#include "detour.h"
#include "pile-look-logic.h"
static struct {
    void *scene;        /* the duel scene of the last update, NULL once the game took it down (pile_look_forget) */
    int hovered;        /* the pile whose menu we put up while the duel plays, or -1 */
    int pressed;        /* the pile the left button went down on, or -1 */
    int asked;          /* the pile to open at the next update, or -1 */
    BYTE *dialog;       /* the open list, or NULL */
    int field;          /* the field took clicks as the list opened */
    uint32_t kept[5];   /* the engine's words of `pile_look_kept` before it */
    unsigned coming;    /* how much is here of a batch whose rest the duel's commands wait for, or 0 */
    DWORD since;        /* when its last piece came */
    int late;           /* one closed for a question, */
    DWORD closed;       /* then */
    int place;          /* what it shows */
    unsigned count;
    uint32_t rows[YO3_LOOK_CARDS];
} pile_look={NULL,-1,-1,-1,NULL,0,{0},0,0,0,0,-1,0,{0}};
#define YO3_LOOK_WAIT 300u  /* ms */
#define YO3_LOOK_LATE 700u  /* ms */
/* The engine state's list count, picks and +0x2A0, and the message's length and first entry. */
enum { YO3_LOOK_KEPT=5 };
static const unsigned pile_look_kept[YO3_LOOK_KEPT]={0x2a8,0x9b8,0x2a0,0x288,0x28c};
/* No duel is on: nothing here outlives its scene. A press while the next duel loads comes before that one's first update,
 * and asked the freed scene for its dialog (a player's crash, 2026-12-30: 0x50D539 the nearest game call). */
static void pile_look_forget(void) {
    memset(&pile_look,0,sizeof pile_look);
    pile_look.hovered=pile_look.pressed=pile_look.asked=-1;
}
static int gfx_number(void *movie, const char *path, double *out);
static int pile_look_partner_title(void); /* below */

static BYTE *pile_look_engine(void) { return *(BYTE **)game_address(0x82d2c0); }
static BYTE *pile_look_field(void) { return pile_look.scene?*(BYTE **)((BYTE *)pile_look.scene+0x90):NULL; }

/* The rows a look at the pile lists, into `out`. */
static unsigned pile_look_rows(int place, uint32_t *out) {
    BYTE *engine=pile_look_engine();
    unsigned side=(unsigned)place&1u, zone=(unsigned)place>>8;
    /* The pile's count, as 0x5240F0 reads it. */
    unsigned n=*(unsigned *)(engine+(zone==YO3_LOOK_EXTRA?0x1cc:zone==YO3_LOOK_GRAVE?0x1d8:0x1d4)+side*0x18);
    static uint32_t rows[YO3_LOOK_CARDS];
    if(n>YO3_LOOK_CARDS) n=YO3_LOOK_CARDS;
    for(unsigned i=0;i<n;++i) {
        uint32_t card[5]={0}; /* the row at [1] */
        ((void *(__attribute__((stdcall)) *)(void *,uint32_t *,uint32_t))game_address(0x522170))(engine+0x90,card,side|zone<<8|i<<16);
        rows[i]=card[1];
    }
    return yo3_pile_rows(zone,rows,n,out);
}
static int pile_look_allowed(int place) {
    static uint32_t rows[YO3_LOOK_CARDS];
    return place>=0 && pile_look_rows(place,rows)>0;
}
/* The pile under the pointer that may be looked through, or -1. */
static int pile_look_under(void) {
    BYTE *fm=pile_look_field(),*engine=pile_look_engine();
    if(!fm || !engine) return -1;
    int place=yo3_pile_look(*(unsigned short *)(fm+0x1ec),*(unsigned *)(engine+0x1b0));
    return pile_look_allowed(place)?place:-1;
}
/* The scene is a live duel's, under way, without a dialog or a list up. */
static int pile_look_free(void) {
    BYTE *scene=(BYTE *)pile_look.scene,*engine=pile_look_engine();
    if(!scene || !engine || engine[0]==1) return 0;
    /* The end as the client plays it (+0xD8, command 2), not as it hears of it (+0xF0, 1): the last turns still play then.
     * +0xF0 2 and 3 leave the duel at once (0x515BD3). */
    int end=*(int *)(scene+0xf0);
    if(*(int *)(scene+0xd8) || end==2 || end==3) return 0;
    void *(__attribute__((thiscall)) *component)(void *,int)=(void *(__attribute__((thiscall)) *)(void *,int))(*(DWORD **)scene)[0x30/4];
    /* Nor over a cut-in, which fills the screen: DuelCutin holds its background's movie (+0x94) while one plays (0x5061C0). */
    BYTE *cutin=component(scene,15);
    if(cutin && *(void **)(cutin+0x94)) return 0;
    return !pile_look.dialog && !component(scene,7);
}

/* 0x523E80 (fastcall zone, index; the player on the stack, the caller's to pop): the menu's bits at a place. */
static void *volatile pile_look_bits_game __asm__("yo3_pile_look_bits_game") __attribute__((used));
void pile_look_bits_hook(void) __asm__("yo3_pile_look_bits_hook");
uint32_t __cdecl pile_look_bits(uint32_t bits, unsigned zone, unsigned player) __asm__("yo3_pile_look_bits");
__asm__(".text\n.globl yo3_pile_look_bits_hook\nyo3_pile_look_bits_hook:\n"
        "pushl %ecx\n"
        "pushl 8(%esp)\n"
        "call *yo3_pile_look_bits_game\n"
        "addl $4, %esp\n"
        "popl %ecx\n"
        "pushl 4(%esp)\npushl %ecx\npushl %eax\n"
        "call yo3_pile_look_bits\n"
        "addl $12, %esp\n"
        "ret\n");
uint32_t __cdecl __attribute__((force_align_arg_pointer)) pile_look_bits(uint32_t bits, unsigned zone, unsigned player) {
    if(bits || !pile_look_free()) return bits;
    int place=pile_look_under();
    return place>=0 && (unsigned)place==((player&1u)|zone<<8)?YO3_DETAILS_BIT:0;
}

static void pile_look_hover(BYTE *fm, int on) {
    BYTE takes=fm[0x1e3];
    fm[0x1e3]=(BYTE)on;
    ((void (__attribute__((fastcall)) *)(void *))game_address(0x50ac20))(fm);
    fm[0x1e3]=takes;
}
/* 0x50ABA0 (AL whether, ESI the manager): the field takes clicks or not, its hover drawn anew. */
static void pile_look_clicks(BYTE *fm, int on) {
    void *set=(void *)game_address(0x50aba0); int al=on;
    __asm__ volatile("call *%[set]\n":"+a"(al):"S"(fm),[set]"D"(set):"ecx","edx","memory","cc");
}

/* The menu is up over a pile with See Details highlighted. */
static int pile_look_details(void) {
    BYTE *scene=(BYTE *)pile_look.scene,*menu=scene?*(BYTE **)(scene+0x98):NULL,*part=menu?*(BYTE **)(menu+0x50):NULL;
    double cursor;
    if(!part || !part[0x41]) return 0;
    void *movie=*(void **)(*(BYTE **)(part+0x48)+4);
    int count=*(int *)(menu+0x58),*items=*(int **)(menu+0x54);
    if(!movie || !items || !gfx_number(movie,"cardCmd.cursor",&cursor) || cursor<0 || cursor>=count) return 0;
    return items[(int)cursor]==1;
}

/* The field's mouse events, before the game's own handling: whether this one was a click on See Details. */
static int pile_look_mouse(const int *event) {
    if(!event || event[1]!=0 || (event[0]!=1 && event[0]!=2)) return 0;
    int place=pile_look_free()?pile_look_under():-1;
    if(event[0]==1) { pile_look.pressed=place; return 0; }
    int click=place>=0 && place==pile_look.pressed && pile_look_details();
    pile_look.pressed=-1;
    if(click) pile_look.asked=place;
    return click;
}

static int pile_look_just_closed(void) { return pile_look.late && GetTickCount()-pile_look.closed<YO3_LOOK_LATE; }

/* A press while the duel plays: whether it is a look's, not one of the stop request's clicks (chain-stop.h). */
static int pile_look_press(void) { return pile_look.dialog || pile_look.hovered>=0; }

/* The engine state's list and message as the look's. */
static void pile_look_fill(void) {
    BYTE *engine=pile_look_engine(); unsigned n=pile_look.count; int place=pile_look.place;
    /* The list as commands 0x3EF, 0x3F2 and 0x3F3 leave it: the count, no picks, the rows and the marks. */
    *(uint32_t *)(engine+0x2a8)=n; *(uint32_t *)(engine+0x9b8)=0; *(uint32_t *)(engine+0x2a0)=0;
    for(unsigned i=0;i<n;++i) {
        ((uint32_t *)(engine+0x9bc))[i]=pile_look.rows[i];
        ((uint32_t *)(engine+0xe6c))[i]=place&1?YO3_LOOK_THEIRS:0;
    }
    /* And its title as commands 0x3EC and 0x3ED do: one entry, a prompt text (0x519870: kind 1), for message 1. */
    int partner=place==(int)(YO3_LOOK_EXTRA<<8)?pile_look_partner_title():0;
    *(uint32_t *)(engine+0x288)=1; *(uint32_t *)(engine+0x28c)=1u<<28|(partner?(unsigned)partner:yo3_pile_title(place));
}

static void pile_look_open(int place) {
    static uint32_t rows[YO3_LOOK_CARDS];
    BYTE *engine=pile_look_engine(),*fm=pile_look_field(),*scene=(BYTE *)pile_look.scene;
    unsigned n=pile_look_rows(place,rows);
    if(!n || !fm) return;
    pile_look.field=fm[0x1e3]!=0;
    if(pile_look.field) pile_look_clicks(fm,0); else pile_look_hover(fm,0);
    pile_look.hovered=-1;
    for(unsigned i=0;i<YO3_LOOK_KEPT;++i) pile_look.kept[i]=*(uint32_t *)(engine+pile_look_kept[i]);
    memcpy(pile_look.rows,rows,n*sizeof *rows); pile_look.count=n; pile_look.place=place;
    pile_look_fill();
    uint32_t params[4]={*(uint32_t *)(engine+0x1b0),1,1,0};
    ((void (__attribute__((fastcall)) *)(unsigned,uint32_t *,void *))game_address(0x514290))(0x37,params,scene);
    pile_look.dialog=((BYTE *(__attribute__((thiscall)) *)(void *,int))(*(DWORD **)scene)[0x30/4])(scene,7);
    if(!pile_look.dialog && pile_look.field && engine[0x284]) pile_look_clicks(fm,1);
    char line[96]; snprintf(line,sizeof line,"[YO3 MOD] pile look: %u cards of place 0x%x\r\n",n,(unsigned)place); starter_log(line);
}

static void pile_look_over(void);
/* DuelCardListDialog's end (0x4C74F0, thiscall (_, the picks)): a look's only closes it. */
static void (__attribute__((thiscall)) *pile_look_end_game)(BYTE *,void *);
static void __attribute__((thiscall,force_align_arg_pointer)) pile_look_end(BYTE *dialog, void *picks) {
    if(!*(BYTE **)(dialog+0x44)) return; /* one the game already took down: its fading picture was clicked */
    if(dialog!=pile_look.dialog) { pile_look_end_game(dialog,picks); return; }
    (*(BYTE **)(dialog+0x44))[0x41]=0; dialog[0x40]=0; /* as the game's own first lines */
    pile_look_over();
}
/* The look is over: the engine's words and the field's clicks as they were. */
static void pile_look_over(void) {
    pile_look.dialog=NULL;
    BYTE *engine=pile_look_engine(),*fm=pile_look_field();
    for(unsigned i=0;i<YO3_LOOK_KEPT;++i) *(uint32_t *)(engine+pile_look_kept[i])=pile_look.kept[i];
    if(pile_look.field && fm && engine[0x284]) pile_look_clicks(fm,1);
}

/* The duel's next commands: its queue (engine +0x54, or +0x1344 as the pop 0x522A50 picks) is a list whose head is at
 * +0x14 and count at +0x18; a node holds the next one and, at +8, the command {id, _, four parameters}. */
static unsigned pile_look_next(Yo3Command *next, unsigned room) {
    BYTE *engine=pile_look_engine(),*queue=engine+(engine[0]?0x1344:0x54);
    unsigned n=*(unsigned *)(queue+0x18),i=0;
    if(!n) return 0;
    for(void **node=*(void ***)*(void ***)(queue+0x14); i<n && i<room; node=(void **)*node,++i) {
        next[i].id=*(uint32_t *)(node+2); memcpy(next[i].p,node+4,sizeof next[i].p);
    }
    return i;
}
/* 0x515300 (EAX the command, ECX the scene): the last command still plays, so the next one waits. */
static int pile_look_busy(BYTE *scene) {
    int last=*(int *)(scene+0xd0); void *busy=(void *)game_address(0x515300);
    BYTE *at=scene;
    if(last==-1) return 0;
    __asm__ volatile("call *%[busy]\n":"+a"(last),"+c"(at):[busy]"r"(busy):"edx","memory","cc");
    return (last&0xff)!=0;
}
/* Each duel scene update, on the game thread, before its commands: an open look makes way for a question. Whether the
 * commands wait, for the rest of a batch that may hold one. */
static int pile_look_yield(BYTE *scene) {
    if(scene!=pile_look.scene) pile_look_forget();
    static Yo3Command next[600];
    if(!pile_look.dialog) return 0;
    if(((BYTE *(__attribute__((thiscall)) *)(void *,int))(*(DWORD **)scene)[0x30/4])(scene,7)!=pile_look.dialog) {
        pile_look_over(); starter_log("[YO3 MOD] pile look: taken down by the game\r\n");
        return 0;
    }
    unsigned n=pile_look_next(next,600);
    int ends=yo3_look_ends(next,n,chain_field_asks);
    if(ends>=0) pile_look.coming=0;
    if(!ends || pile_look_busy(scene)) return 0;
    if(ends<0) {
        if(n!=pile_look.coming) { pile_look.coming=n; pile_look.since=GetTickCount(); } /* another piece came */
        if(GetTickCount()-pile_look.since<YO3_LOOK_WAIT) return 1;
    }
    pile_look_end(pile_look.dialog,NULL);
    pile_look.coming=0; pile_look.late=1; pile_look.closed=GetTickCount();
    ((void (__attribute__((thiscall)) *)(void *,int))(*(DWORD **)scene)[0x3c/4])(scene,7); /* as a notice (0x36) does */
    starter_log("[YO3 MOD] pile look: closed for the duel\r\n");
    return 0;
}
/* A chain question the player's option leaves unasked, over an open look: No, as DuelEffectDialog answers it unseen, which
 * would take the list's place to do so. 1 when it was answered. Its message is overwritten by the look's again. */
static int pile_look_unasked(unsigned id, const uint32_t *params) {
    if(!pile_look.dialog || id!=YO3_DIALOG_COMMAND || params[0]!=YO3_DIALOG_EFFECT || chain_field_asks(params[2])) return 0;
    ((int (__cdecl *)(uint32_t,uint32_t))game_address(0x521a70))(0,0);
    pile_look_fill();
    return 1;
}
/* DuelCutin's commands (0x505A70: EAX the id, ECX the parameters, EDI itself), sent to it before the scene runs them. */
static void *volatile pile_look_speech_game __asm__("yo3_pile_look_speech_game") __attribute__((used));
void pile_look_speech_hook(void) __asm__("yo3_pile_look_speech_hook");
int __cdecl pile_look_silent(uint32_t id) __asm__("yo3_pile_look_silent");
__asm__(".text\n.globl yo3_pile_look_speech_hook\nyo3_pile_look_speech_hook:\n"
        "pushl %eax\npushl %ecx\npushl %edx\n"
        "pushl %eax\ncall yo3_pile_look_silent\naddl $4, %esp\n"
        "testl %eax, %eax\n"
        "popl %edx\npopl %ecx\npopl %eax\n"
        "jne 1f\njmp *yo3_pile_look_speech_game\n1: ret\n");
int __cdecl __attribute__((force_align_arg_pointer)) pile_look_silent(uint32_t id) { return pile_look.dialog && yo3_look_silences(id); }
/* And after them: the menu over the pile under the pointer, and a list asked for. */
static void pile_look_poll(void *scene) {
    pile_look.scene=scene;
    BYTE *fm=pile_look_field();
    if(!fm || !pile_look_bits_game || !pile_look_end_game || !chain_field_mouse) return;
    if(pile_look.asked>=0) {
        int place=pile_look.asked;
        pile_look.asked=-1;
        if(pile_look_free()) pile_look_open(place);
    }
    if(fm[0x1e3]) { pile_look.hovered=-1; return; } /* the game's own hover */
    int place=pile_look_free()?pile_look_under():-1;
    BYTE *menu=*(BYTE **)((BYTE *)scene+0x98),*part=menu?*(BYTE **)(menu+0x50):NULL;
    /* A move within the pile hides the menu again (its top card's index is part of the hovered place). */
    if(place==pile_look.hovered && (place<0 || !part || part[0x41])) return;
    pile_look.hovered=place;
    pile_look_hover(fm,place>=0);
}

static int pile_look_install(void) {
    static const BYTE bits[5]={0x8b,0xc1,0x83,0xe8,0x0c}, end[6]={0x8b,0x41,0x44,0x53,0x33,0xdb},
        speech[6]={0x55,0x8b,0xec,0x83,0xe4,0xf8};
    return yo3_detour(0x523e80,bits,sizeof bits,(void *)pile_look_bits_hook,(void **)&pile_look_bits_game)
        && yo3_detour(0x505a70,speech,sizeof speech,(void *)pile_look_speech_hook,(void **)&pile_look_speech_game)
        && yo3_detour(0x4c74f0,end,sizeof end,(void *)pile_look_end,(void **)&pile_look_end_game);
}
#endif
