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
#include "deck-rows-logic.h"
#include "tag-deck-logic.h"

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

/* The tag duel the hall's Duel asked for: its leader (an NPC id) and series, picked when Kaiba Corporation opens its
 * character list. */
static unsigned tag_pending_leader, tag_pending_series, tag_pending_partner, tag_pending_yours;

/* The info window's movie (infowin: the map's left panel, notices and card text), which the team screen hides as the
 * game's own screens do: the one the game hands setCardText. */
static void *tag_info_movie;
static void *tag_chat_movie;          /* the chat window's (chatwindow_00.swf) */
/* The icons' movie (info_icon.swf: the Premium Duelist emblem and its frame over the map's top left corner, then the
 * mail and trade notices), which the game hands enableIcon at sign-in: hidden under the team screen's Select Deck,
 * whose title it would cover (the game's own Select Deck is a screen of its own, without it). Each map has its own: the
 * last one's is forgotten as the next map's loads, and that one is known once the game hands it an icon, which after a
 * duel is later than the lobby opening again (live: a crash writing to the freed one). */
static void *tag_icon_movie;
static int tag_notices_lobby;
static void tag_notices_place(int lobby);
static void (*diag_movie_loading)(const char *path); /* diagnostics.h, included later */
static void tag_icons_loading(const char *path) {
    if(strstr(path,"info_icon.swf")) tag_icon_movie=NULL;
}

/* After an invoke (duel-numbers.h's hook): the map's sisetuStart loads the hall into the map, once per map movie. */
static BYTE *tag_card_window(void);
static unsigned tag_talk_partner;

typedef void (__attribute__((thiscall)) *TagMethod)(void *, int);
static BYTE *tag_partner_cutin, *tag_partner_scene; /* each cleared as the game destroys it (kept.h) */
static BYTE *tag_npc_scene(void) {
    BYTE *app=((BYTE *(*)(void))game_address(0x40a500))();
    if(!app) return NULL;
    void *registry=app+0x60;
    return ((void *(__attribute__((thiscall)) *)(void *,unsigned))(*(DWORD **)registry)[0x30/4])(registry,0xffffd902);
}
/* Where the two stand while the leader speaks at Kaiba Corporation, in the scene's units (x right, y up, z away; the
 * leader's model stands at the origin): the leader a little to the left, the partner a step behind on the right. In the
 * duel the leader stands at the origin again and the partner's model goes: each partner has their own portrait there,
 * and the turn cut-ins show the one who speaks. */
static const float tag_talk_leader[3]={-14.0f,0.0f,0.0f}, tag_talk_partner_at[3]={16.0f,0.0f,35.0f};
static const float tag_origin[3]={0.0f,0.0f,0.0f};
/* Out of every camera's view: the duel's cut-ins draw the scene's models whatever their state, so hiding the partner's
 * (+0x60) is not enough there. */
static const float tag_far_away[3]={100000.0f,0.0f,0.0f};
static int tag_partner_shown;
/* The partner model's update (its +0xD0, called each frame through +0x48, 0x4E3CD0): the game's own (0x4E4180),
 * then its scene node (+0x90) placed beside the leader's (node vtable +0x6C getPosition, +0x70 setPosition: 0x4E78C0). */
static void tag_partner_model(unsigned partner);
/* A partner whose model was not loaded yet when it was asked for (after a duel the leader's lines come at once): set
 * once the model is ready, as a character set before that is lost (live: the default character stood there). */
static unsigned tag_partner_waiting;
static int __attribute__((thiscall,force_align_arg_pointer)) tag_partner_update(void *self) {
    int r=((int (__attribute__((thiscall)) *)(void *))game_address(0x4e4180))(self);
    if(tag_partner_waiting && ((char (__attribute__((thiscall)) *)(void *))(*(DWORD **)self)[0x6c/4])(self)) {
        unsigned partner=tag_partner_waiting;
        tag_partner_waiting=0;
        tag_partner_model(partner);
    }
    BYTE *scene=tag_npc_scene();
    BYTE *lead=scene?*(BYTE **)(scene+0x6c):NULL;
    int *mine=*(int **)((BYTE *)self+0x90), *theirs=lead?*(int **)(lead+0x90):NULL;
    typedef char (__attribute__((thiscall)) *Showing)(void *);
    typedef void (__attribute__((thiscall)) *SetPosition)(void *,const float *);
    char shows=((Showing)(*(DWORD **)self)[0x74/4])(self);
    if(!tag_partner_talking) {
        if(shows) ((void (__attribute__((thiscall)) *)(void *))(*(DWORD **)self)[0x60/4])(self);
        if(mine) ((SetPosition)(*(DWORD **)mine)[0x70/4])(mine,tag_far_away);
        return r;
    }
    /* Shown only while the leader's model is (+0x74 showing, which 0x4E4640 checks too). */
    if(lead) {
        char leads=((Showing)(*(DWORD **)lead)[0x74/4])(lead);
        if(tag_partner_shown && leads && !shows) ((TagMethod)(*(DWORD **)self)[0x5c/4])(self,1);
        if(!leads && shows) ((void (__attribute__((thiscall)) *)(void *))(*(DWORD **)self)[0x60/4])(self);
    }
    if(mine && theirs) {
        ((SetPosition)(*(DWORD **)theirs)[0x70/4])(theirs,tag_talk_leader);
        ((SetPosition)(*(DWORD **)mine)[0x70/4])(mine,tag_talk_partner_at);
    }
    return r;
}
/* A second model on Kaiba Corporation's scene, made and attached as its own (0x4BD22F, 0x4BD4DF key 1) and readied as
 * its loading does (+0x58 (0x12, 0, 0, 0), 0x4BD830). */
/* Ours while Kaiba Corporation's scene is the one we attached it to. */
static BYTE *tag_partner_alive(void) {
    BYTE *scene=tag_npc_scene();
    return scene && scene==tag_partner_scene ? tag_partner_cutin : NULL;
}
/* Kaiba Corporation's scene is being destroyed (SelectNpcScene, kept.h), for the duel or by the Back arrow: it deletes the
 * three models it made (0x4BD350), but not ours, which stayed in the 3D scene and stood in every later cut-in (live,
 * 2026-12-31: a partner left behind by the Back arrow). So ours goes here the same way: out of the scene's list
 * (vtable +0x28, which deletes it too in a scene that owns its components, +0x50), then its own destructor, which takes
 * its node out of the 3D scene. */
static void tag_partner_stage_gone(void *scene) {
    BYTE *cut=scene==tag_partner_scene ? tag_partner_cutin : NULL;
    tag_partner_waiting=0; tag_partner_talking=tag_partner_shown=0;
    if(!cut) return;
    int owned=((BYTE *)scene)[0x50];
    ((void (__attribute__((thiscall)) *)(void *,void *))(*(DWORD **)scene)[0x28/4])(scene,cut);
    if(!owned) ((void *(__attribute__((thiscall)) *)(void *,unsigned))**(DWORD **)cut)(cut,1);
    starter_log("[YO3 MOD] tag hall: the partner's model goes with Kaiba Corporation's scene\r\n");
}
static void tag_partner_cutin_make(void) {
    BYTE *app=((BYTE *(*)(void))game_address(0x40a500))();
    BYTE *scene=tag_npc_scene();
    if(!scene || tag_partner_alive()) return;
    void *mem=((void *(__attribute__((cdecl)) *)(unsigned))game_address(0x6d67c4))(0xf4);
    if(!mem) return;
    BYTE *cut=tag_cutin_new_thunk(mem,*(void **)(app+0xc8),0,1);
    ((void (__attribute__((thiscall)) *)(void *,void *,int))(*(DWORD **)scene)[0x38/4])(scene,cut,1);
    ((void (__attribute__((thiscall)) *)(void *,int,int,int,int))(*(DWORD **)cut)[0x58/4])(cut,0x12,0,0,0);
    *(void **)(cut+0xd0)=(void *)tag_partner_update;
    tag_partner_cutin=cut;
    tag_partner_scene=scene;
    starter_log("[YO3 MOD] tag hall: a partner's model made\r\n"); /* one "goes with" each: tools/client/duel-rounds.py */
}
static void tag_partner_hide(void);
/* The talk is over (the janken, or a tag duel's first 0x5F2 through tag-duel.h's hook): the partner's model goes and the
 * leader's stands where the game puts it, for the duel's cut-ins (the scene no longer runs the partner's update there). */
static void tag_partner_end(void) {
    tag_partner_waiting=0;
    if(!tag_partner_talking) return;
    tag_partner_talking=0;
    /* On the scene still up (back in the hall after a duel): only hidden, as it is one of the scene's components while
     * those run. The scene takes it along when it goes (tag_partner_stage_gone). */
    BYTE *cut=tag_partner_cutin;
    if(!cut) return;
    ((void (__attribute__((thiscall)) *)(void *))(*(DWORD **)cut)[0x60/4])(cut);
    /* Its node out of the 3D scene, as the game takes a model's node out when it changes character (0x4E4640: node
     * +0x40, +0x44, then the model forgets it). */
    int *mine=*(int **)(cut+0x90);
    if(mine) {
        ((void (__attribute__((thiscall)) *)(void *))(*(DWORD **)mine)[0x40/4])(mine);
        ((void (__attribute__((thiscall)) *)(void *))(*(DWORD **)mine)[0x44/4])(mine);
        *(int **)(cut+0x90)=NULL;
    }
    BYTE *scene=tag_npc_scene();
    BYTE *lead=scene?*(BYTE **)(scene+0x6c):NULL;
    int *node=lead?*(int **)(lead+0x90):NULL;
    if(node) ((void (__attribute__((thiscall)) *)(void *,const float *))(*(DWORD **)node)[0x70/4])(node,tag_origin);
}
/* A duel picked at Kaiba Corporation without the hall: the partner's model, if this scene has one, goes (0x4C0E64). */
static void tag_partner_hide(void) {
    BYTE *cut=tag_partner_alive();
    tag_partner_shown=0;
    tag_partner_waiting=0;
    if(cut) ((void (__attribute__((thiscall)) *)(void *))(*(DWORD **)cut)[0x60/4])(cut);
    int *mine=cut?*(int **)(cut+0x90):NULL;
    if(mine) ((void (__attribute__((thiscall)) *)(void *,const float *))(*(DWORD **)mine)[0x70/4])(mine,tag_far_away);
}
/* The partner's model shows as showNpcModel(true, id) shows the leader's (0x4C0E0C). */
static void tag_partner_model(unsigned partner) {
    BYTE *cut=tag_partner_alive();
    if(!cut) return;
    DWORD *vt=*(DWORD **)cut;
    char ready=((char (__attribute__((thiscall)) *)(void *))vt[0x6c/4])(cut);
    if(!ready) {
        tag_partner_waiting=partner;
        starter_log("[YO3 MOD] tag hall: the partner's model is still loading\r\n");
        return;
    }
    ((TagMethod)vt[0x90/4])(cut,(int)(partner-120)/3);
    /* Mode 1's wider view, (448, 0)-(1024, 593): mode 2's, the leader's, starts at x 649 and would cut the partner off. */
    ((TagMethod)vt[0x88/4])(cut,1);
    ((TagMethod)vt[0x64/4])(cut,0);
    /* Not shown here (+0x5C): the update below shows it with the leader's model. The talk's lines come before the
     * leader's model and the scene's picture, and the partner stood alone on black, then alone on the screen, for the
     * first seconds after a duel (live, 2026-12-18). */
    tag_partner_talking=1;
    tag_partner_shown=1;
    char line[96]; snprintf(line,sizeof line,"[YO3 MOD] tag hall: the partner's model (ready %d)\r\n",ready);
    starter_log(line);
}
/* The janken of the hall's tag duel (duel_janken.swf): each partner's strip under its leader's name, as the duel's
 * cockpit shows the waiting duelist under each portrait. The janken's portraits are 115x115, your name's plate under
 * yours at 5,492 (to 252, 30 high) and the opponent's under theirs at 775,226: the strips go just under the plates.
 * Only when the janken's opponent (playerName1, from Janken.loadPlayerInfo) is the team's leader. The faces' textures
 * are loaded first, as img:// shows only those the game has loaded (tag-duel.h's tag_texture). */
/* A side's partner at the janken, under its leader, as the leader is shown: copies of the janken's own face frame
 * (playerFlame0/1: 126 px, at 0,364 and 771,97) and name plate (playerName0/1, its `textField` inside: 250x34, at 3,491
 * and 774,224), smaller: the frame at 32 % (40 px) a little below the leader's plate, its plate at 55 % right under it. */
static void tag_janken_partner(void *movie, unsigned side, const char *url, const char *name) {
    char path[80];
    /* Yours above its leader: a 1024x600 frame ends under your leader's plate (live: the portrait was cut off).
     * A copy of the leader's frame and plate at one scale, laid out as the leader's (the plate 3 px right of the frame's
     * edge, 127 px below its top: playerFlame0 at 0,364 and playerName0 at 3,491; side 1 at 771,97 and 774,224), theirs
     * under the leader's plate. */
    const double scale=0.6, x=side?771:0, y=side?224+34+10:364-10-(127+34)*scale;
    const char *frame=side?"yo3TagFrame1":"yo3TagFrame0", *plate=side?"yo3TagPlate1":"yo3TagPlate0";
    GfxValue dup[2]={gfx_text(frame),gfx_num(900+side*2)};
    gfx_invoke(movie,side?"_root.playerFlame1.duplicateMovieClip":"_root.playerFlame0.duplicateMovieClip",dup,2);
    dup[0]=gfx_text(plate); dup[1]=gfx_num(901+side*2);
    gfx_invoke(movie,side?"_root.playerName1.duplicateMovieClip":"_root.playerName0.duplicateMovieClip",dup,2);
    #define TAG_AT(clip,field) (snprintf(path,sizeof path,"_root.%s.%s",clip,field),path)
    gfx_set(movie,TAG_AT(frame,"_x"),gfx_num(x)); gfx_set(movie,TAG_AT(frame,"_y"),gfx_num(y));
    gfx_set(movie,TAG_AT(frame,"_xscale"),gfx_num(100*scale)); gfx_set(movie,TAG_AT(frame,"_yscale"),gfx_num(100*scale));
    gfx_set(movie,TAG_AT(plate,"_x"),gfx_num(x+3*scale)); gfx_set(movie,TAG_AT(plate,"_y"),gfx_num(y+127*scale));
    gfx_set(movie,TAG_AT(plate,"_xscale"),gfx_num(100*scale)); gfx_set(movie,TAG_AT(plate,"_yscale"),gfx_num(100*scale));
    /* The plate is a Scaleform Label (gfx.controls.Label) whose copy draws no text it is given: its own field hidden,
     * the name goes in a field of ours where the Label's sits (30,9 in the plate, 16 px), drawn as the cockpit strip's. */
    gfx_set(movie,TAG_AT(plate,"textField._visible"),gfx_bool(0));
    GfxValue field[6]={gfx_text("yo3Name"),gfx_num(10),gfx_num(30),gfx_num(7),gfx_num(216),gfx_num(26)};
    gfx_invoke(movie,TAG_AT(plate,"createTextField"),field,6);
    gfx_set(movie,TAG_AT(plate,"yo3Name.html"),gfx_bool(1));
    gfx_set(movie,TAG_AT(plate,"yo3Name.embedFonts"),gfx_bool(1));
    gfx_set(movie,TAG_AT(plate,"yo3Name.selectable"),gfx_bool(0));
    char html[600], escaped[400]; size_t n=0;
    for(const char *c=name; *c && n+6<sizeof escaped; ++c) {
        const char *rep=*c=='&'?"&amp;":*c=='<'?"&lt;":*c=='>'?"&gt;":NULL;
        if(rep) { memcpy(escaped+n,rep,strlen(rep)); n+=strlen(rep); } else escaped[n++]=*c;
    }
    escaped[n]=0;
    snprintf(html,sizeof html,"<font face=\"$DefaultFont\" size=\"16\" color=\"#FFFFFF\">%s</font>",escaped);
    gfx_set(movie,TAG_AT(plate,"yo3Name.htmlText"),gfx_text(html));
    if(url) {
        /* Inside the frame's border, as the leader's face sits in its own (8 px in, 110 px of the 128 px picture). */
        GfxValue make[2]={gfx_text("pic"),gfx_num(5)};
        gfx_invoke(movie,TAG_AT(frame,"createEmptyMovieClip"),make,2);
        GfxValue arg=gfx_text(url);
        gfx_invoke(movie,TAG_AT(frame,"pic.loadMovie"),&arg,1);
        gfx_set(movie,TAG_AT(frame,"pic._x"),gfx_num(8)); gfx_set(movie,TAG_AT(frame,"pic._y"),gfx_num(8));
        gfx_set(movie,TAG_AT(frame,"pic._xscale"),gfx_num(100.0*110/128)); gfx_set(movie,TAG_AT(frame,"pic._yscale"),gfx_num(100.0*110/128));
    }
    #undef TAG_AT
    char line[300]; snprintf(line,sizeof line,"[YO3 MOD] tag: janken partner %u: %.120s, face %.60s\r\n",side,name,url?url:"");
    tag_log(line);
}
/* A tag duel's screens before and after it know one opponent (docs/protocol.md, "Tag duels"): at the janken's start the
 * lobby's last words (tag-lobby-wire.h) say who plays, kept until the next janken. Theirs is this duel when the lobby's
 * duel is on (people's), or Kaiba Corporation is on its way into one of ours (one person and three computers). */
static int tag_room_duel(void) {
    char phase[16];
    return yo3_tag_field(tag_news[TAG_NEWS_ROOM].text,2,phase,sizeof phase) && (!strcmp(phase,"duel") || !strcmp(phase,"starting"));
}
static int tag_faces_new=1;           /* faces came since the lobby was told (tag-lobby.h) */
static int tag_janken_drawn;
static void *tag_janken_movie;        /* the janken that is on: compared with, never called through */
static void *tag_janken_waiting;      /* the janken whose waiting line is up */
static void tag_who_take(void) {
    int people=tag_room_duel(), alone=!people && (tag_hall_partner_id[0] || tag_hall_partner_id[1]);
    /* The Hall's last team is not this duel's: their models would perform for its characters. */
    if(people) tag_hall_partner_id[0]=tag_hall_partner_id[1]=0;
    tag_janken_drawn=0; tag_janken_waiting=NULL; tag_janken_movie=NULL;
    tag_who_known=!tag_replaying() && (people || alone) && yo3_tag_who(tag_news[TAG_NEWS_ROOM].text,alone,&tag_who);
}
/* The janken's names are up a moment after its start (its labels say something of their own before): each side's other
 * duelist then, once. */
static void tag_janken_strips(void *movie) {
    if(!tag_who_known || tag_janken_drawn) return;
    int at[2];
    for(int side=0;side<2;++side) {
        GfxValue value; char path[40];
        snprintf(path,sizeof path,"_root.playerName%d.text",side);
        const char *shown=gfx_get(movie,path,&value)?yo3_gfx_string((const Yo3Gfx *)&value):NULL;
        at[side]=yo3_tag_place(&tag_who,side,shown);
        gfx_release(&value);
        if(at[side]<0) return;
    }
    tag_janken_drawn=1;
    for(int side=0;side<2;++side) {
        int other=at[side]^1;
        if(!tag_who.name[other][0]) continue;
        char path[64], url[80];
        unsigned id=tag_who.npc[other], slot=id>=120?(id-120)/3:0;
        /* Your partner on the left looks right, at the opponents (the launcher's mirrored `r` copy), as in the cockpit. */
        tag_person_face(other,(unsigned)side,0,path,sizeof path);
        if(id>=120) snprintf(path,sizeof path,side?"data/face/np%03uf0.png":"data/face/np%03uf0r.png",slot);
        if(id>=120 && !tag_texture(path) && !side) snprintf(path,sizeof path,"data/face/np%03uf0.png",slot);
        int loaded=tag_texture(path)!=NULL;
        snprintf(url,sizeof url,"img://%s",path);
        tag_janken_partner(movie,(unsigned)side,loaded?url:NULL,tag_who.name[other]);
    }
}
/* The team's leader plays the janken for both, and a partner's screen shows it as it happens: 1500's first parameter,
 * which the game doesn't read, is 1 there (crates/yo3-server/src/table/janken.rs). The line over the cards says whose move
 * it is, and our movie (flash/janken-watch) makes the three hands something to look at. A server before that sent a
 * partner the whole janken once it was over: a choice at 0 seconds with its result right after, so the countdown shows only
 * for a choice still open after a moment. */
static DWORD tag_janken_choosing;     /* when a choice opened on a waiting partner's screen, 0 none */
static int tag_janken_watching;       /* this screen is such a partner's */
static int tag_janken_live;           /* and it sees the janken as it happens (1500 said so) */
static int tag_janken_draws, tag_janken_won;
typedef void *(__attribute__((thiscall)) *TagJankenPop)(void *out,void *engine);
/* JankenScene's pop of its next command (0x518517 -> 0x522A50): {id, _, param1..4}, id 0 when there is none. */
static void *__attribute__((thiscall,force_align_arg_pointer)) tag_janken_pop(void *out,void *engine) {
    void *got=((TagJankenPop)(uintptr_t)game_address(0x522a50))(out,engine);
    const int *command=out;
    if(command[0]==1500) { tag_janken_live=command[2]==1; tag_janken_draws=0; tag_janken_won=0; }
    return got;
}
static int card_patch_call(uintptr_t preferred,uintptr_t target,void *replacement); /* card-profile.h */
static void tag_janken_clock(void *movie, int on) { gfx_set(movie,"_root.timeCounter._visible",gfx_bool(on)); }
/* The line over the cards: `words` may hold HTML; NULL takes it away. */
static void tag_janken_say(void *movie, const char *words) {
    if(!words) {
        if(tag_janken_waiting==movie) gfx_set(movie,"_root.yo3Wait._visible",gfx_bool(0));
        tag_janken_waiting=NULL;
        return;
    }
    if(tag_janken_waiting!=movie) {
        GfxValue field[6]={gfx_text("yo3Wait"),gfx_num(950),gfx_num(262),gfx_num(300),gfx_num(500),gfx_num(64)};
        gfx_invoke(movie,"_root.createTextField",field,6);
        gfx_set(movie,"_root.yo3Wait.html",gfx_bool(1));
        gfx_set(movie,"_root.yo3Wait.multiline",gfx_bool(1));
        gfx_set(movie,"_root.yo3Wait.wordWrap",gfx_bool(1));
        gfx_set(movie,"_root.yo3Wait.embedFonts",gfx_bool(1));
        gfx_set(movie,"_root.yo3Wait.selectable",gfx_bool(0));
        tag_janken_waiting=movie;
    }
    char html[700];
    snprintf(html,sizeof html,"<p align=\"center\"><font face=\"$DefaultFont\" size=\"18\" color=\"#FFFFFF\">%s</font></p>",words);
    gfx_set(movie,"_root.yo3Wait.htmlText",gfx_text(html));
    gfx_set(movie,"_root.yo3Wait._visible",gfx_bool(1));
}
/* The name of team `side`'s leader (0 yours) for the line, its markup characters escaped. */
static const char *tag_janken_leader(int side) {
    static char out[400]; size_t n=0;
    for(const char *c=tag_who.name[side*2]; *c && n+6<sizeof out; ++c) {
        const char *rep=*c=='&'?"&amp;":*c=='<'?"&lt;":*c=='>'?"&gt;":NULL;
        if(rep) { memcpy(out+n,rep,strlen(rep)); n+=strlen(rep); } else out[n++]=*c;
    }
    out[n]=0;
    return n?out:side?yo3_tr("Their leader"):yo3_tr("Your partner");
}
static void tag_janken_movie_load(void *movie) {
    static char path[MAX_PATH*2+64]; static int tried;
    const char *file=card_tags_file("janken-watch",yo3_janken_watch_swf,sizeof yo3_janken_watch_swf,path,sizeof path,&tried);
    if(!file) return;
    GfxValue make[2]={gfx_text("yo3JankenWatch"),gfx_num(951)},load[1]={gfx_text(file)};
    gfx_invoke(movie,"_root.createEmptyMovieClip",make,2);
    gfx_invoke(movie,"_root.yo3JankenWatch.loadMovie",load,1);
}
/* The game called the janken's Flash `method` on a partner's screen. */
static void tag_janken_watch(void *movie, const char *method, const void *args, unsigned count) {
    char words[520];
    int select=!strcmp(method,"Janken.selectJanken"), first=!strcmp(method,"Janken.beginFirst");
    if(!tag_janken_live) {
        tag_janken_say(movie,NULL);
        tag_janken_choosing=select || !strcmp(method,"Janken.selectFirst")?GetTickCount()|1:0;
        tag_janken_clock(movie,0);
        return;
    }
    if(!strcmp(method,"Janken.beginJanken")) {
        gfx_set(movie,"_root.yo3Watching",gfx_num(1));
        tag_log("[YO3 MOD] tag: watching the leaders' janken\r\n");
    } else if(select) {
        yo3_fill(words,sizeof words,tag_janken_draws?yo3_tr("A draw! {0} picks again for your team..."):yo3_tr("{0} picks a hand for your team..."),tag_janken_leader(0),NULL);
        tag_janken_say(movie,words);
    } else if(!strcmp(method,"Janken.resolveJanken")) {
        const char *result=count>=4?yo3_gfx_string((const Yo3Gfx *)((const GfxValue *)args+3)):NULL;
        tag_janken_won=result && !strcmp(result,"win");
        gfx_set(movie,"_root.yo3Ours",gfx_num(tag_janken_won));
        ++tag_janken_draws;
        tag_janken_say(movie,NULL);
    } else if(first) {
        yo3_fill(words,sizeof words,yo3_tr("{0} chooses who goes first..."),tag_janken_leader(!tag_janken_won),NULL);
        tag_janken_say(movie,words);
        gfx_set(movie,"_root.yo3Wait._y",gfx_num(425)); /* under FIRST TO GO and SECOND TO GO, which stand where the line was */
    } else tag_janken_say(movie,NULL);
    tag_janken_clock(movie,select || first);
}
/* The duel's intro (duel_versus.swf, its data the answer to its requestData) and its result (duel_result.swf) name both
 * of a team, where the one they name is of it. */
static const char *tag_movie_text(void *movie, const char *path, GfxValue *value) {
    return gfx_get(movie,path,value)?yo3_gfx_string((const Yo3Gfx *)value):NULL;
}
static void tag_name_both(void *movie, int side, const char *path, double width, int size) {
    GfxValue value; char pair[2*YO3_TAG_NAME+8], where[64];
    const char *shown=tag_movie_text(movie,path,&value);
    int both=yo3_tag_pair(&tag_who,side,shown,pair,sizeof pair);
    gfx_release(&value);
    if(!both) return;
    int fits=yo3_tag_name_size(MultiByteToWideChar(CP_UTF8,0,pair,-1,NULL,0)-1,width,size);
    if(!size || fits==size) { gfx_set(movie,path,gfx_text(pair)); return; }
    /* The field's own look, smaller: its text stays plain. */
    char html[6*sizeof pair+80], escaped[6*sizeof pair]; size_t n=0;
    for(const char *c=pair; *c; ++c) {
        const char *rep=*c=='&'?"&amp;":*c=='<'?"&lt;":*c=='>'?"&gt;":NULL;
        if(rep) { memcpy(escaped+n,rep,strlen(rep)); n+=strlen(rep); } else escaped[n++]=*c;
    }
    escaped[n]=0;
    snprintf(html,sizeof html,"<font size=\"%d\">%s</font>",fits,escaped);
    snprintf(where,sizeof where,"%.*s.html",(int)(strlen(path)-5),path);
    gfx_set(movie,where,gfx_bool(1));
    strcat(where,"Text");
    gfx_set(movie,where,gfx_text(html));
}
static void tag_versus_names(void *movie) {
    double v;
    if(!gfx_number(movie,"_root.speechBox._x",&v) || !gfx_number(movie,"_root._currentframe",&v)) return;
    for(int side=0;side<2;++side) tag_name_both(movie,side,side?"_root.playerName1":"_root.playerName0",0,0);
}
static void tag_result_names(void *movie) {
    double v;
    if(!gfx_number(movie,"_root.mcResult0.mcBody._x",&v)) return;
    for(int side=0;side<2;++side) tag_name_both(movie,side,side?"_root.mcResult1.mcBody.tfName.text":"_root.mcResult0.mcBody.tfName.text",262,20);
}

/* An invitation while the map isn't up (a shop, Edit Deck): its dialog waits for the map, so the chat, where the server
 * said it too with how to answer, opens if it is folded. Not over a duel. The map's movie asks for news all the time
 * (tag-lobby.h) but under a duel or another screen. */
static DWORD tag_map_asked;
static int tag_invite_seen;
static void tag_invite_elsewhere(void) {
    if(!tag_news[TAG_NEWS_INVITE].fresh) { tag_invite_seen=0; return; }
    DWORD now=GetTickCount();
    if(tag_invite_seen || !tag_chat_movie || !tag_map_asked || now-tag_map_asked<1500 || !yo3_npc_chat_over(now,npc_chat_seen)
        || strncmp(tag_news[TAG_NEWS_INVITE].text,"invite",6)) return;
    tag_invite_seen=1;
    double mode=0;
    if(gfx_number(tag_chat_movie,"_root.win_mode",&mode) && mode==0) {
        GfxValue open=gfx_num(1);
        gfx_invoke(tag_chat_movie,"_root.ChatWindowMove",&open,1);
        starter_log("[YO3 MOD] tag lobby: an invitation, away from the map: the chat opens\r\n");
    }
}

/* A hall's tag duel just ended (its showAfterDuel came), and the map should open the hall again. */
static int tag_after_duel, tag_reopen_hall;
/* The deck chosen on the team screen: the game's Select Deck still opens (its OK is what sends the deck), but under its own
 * cover, with OK pressed for the player as soon as its list is there, so that none of it shows. HolderSelect (0x44ABC0):
 * +0x34 the frames until it asks for its list, +0x44 its ScreenEffect, whose +0x40 is {+0 what it does: 0 all black, 1
 * fading in, 2 fading out, 3 nothing; +8 its frames, +0xC those left} (0x4F0B80), +0x68 a deck was taken (HolderOk,
 * 0x44BDE0), +0x78 its movie's holder. Its update (0x44B540) closes it once a deck is taken and the cover is black. */
static int tag_deck_wanted;           /* 1 through Kaiba Corporation, 2 from the lobby (tag-lobby.h), started at: */
static DWORD tag_deck_since;
static BYTE *tag_deck_scene;          /* the Select Deck kept covered */
static DWORD tag_deck_at;
static int tag_deck_pressed;
typedef void (__attribute__((thiscall)) *TagDeckUpdate)(void *,void *);
static TagDeckUpdate tag_deck_update_original;
static void __attribute__((thiscall,force_align_arg_pointer)) tag_deck_update(BYTE *scene, void *event) {
    tag_deck_update_original(scene,event);
    if(*(int *)(scene+0x34)>0) return;
    if(tag_deck_wanted) {
        int ours=tag_deck_wanted==1 ? tag_hall_partner_id[0]!=0 : GetTickCount()-tag_deck_since<60000;
        tag_deck_wanted=0;
        if(ours) { tag_deck_scene=scene; tag_deck_at=GetTickCount(); tag_deck_pressed=0; }
    }
    if(scene!=tag_deck_scene) return;
    BYTE *cover=*(BYTE **)(*(BYTE **)(scene+0x44)+0x40);
    BYTE *view=*(BYTE **)(scene+0x78), *holder=view?*(BYTE **)(view+0x48):NULL;
    void *movie=holder?*(void **)(holder+4):NULL;
    /* The movie's outproc comes with its frame 4, which has asked for the deck by then. */
    GfxValue out;
    int ready=gfx_get(movie,"_root.outproc",&out) && (out.type & 0x8f)!=0;
    gfx_release(&out);
    int step=yo3_deck_step(scene[0x68],ready,tag_deck_pressed,GetTickCount()-tag_deck_at);
    if(step==YO3_DECK_PRESS) {
        GfxValue no=gfx_bool(0);
        tag_deck_pressed=1;
        gfx_invoke(movie,"_root.outproc",&no,1);
        step=yo3_deck_step(scene[0x68],1,1,0);
        if(step==YO3_DECK_COVER) starter_log("[YO3 MOD] tag hall: your deck confirmed\r\n");
    }
    if(step==YO3_DECK_SHOW) {
        tag_deck_scene=NULL;
        *(float *)(cover+8)=*(float *)(cover+0xc)=15.0f; cover[0]=1; /* as the game shows it (0x44BAE4) */
        starter_log("[YO3 MOD] tag hall: Select Deck shown, the deck was not taken\r\n");
        return;
    }
    cover[0]=0;
}
static void tag_deck_install(void) {
    DWORD *slot=(DWORD *)game_address(0x7a50f4), previous;
    if(*slot!=(DWORD)(uintptr_t)game_address(0x44b540)) { starter_log("[YO3 MOD] tag hall: unknown Select Deck; it shows\r\n"); return; }
    tag_deck_update_original=(TagDeckUpdate)(uintptr_t)*slot;
    if(!VirtualProtect(slot,sizeof *slot,PAGE_READWRITE,&previous)) return;
    *slot=(DWORD)(uintptr_t)tag_deck_update;
    VirtualProtect(slot,sizeof *slot,previous,&previous);
}
static int tag_fold_info, tag_fold_chat;
static int tag_frame_600;
enum { TAG_LEFT_LOBBY, TAG_LEFT_FOR_DUEL, TAG_LEFT_FOR_SCREEN };
static void tag_unfold(int left);
static int tag_card_saved_mode;
/* The game's 25 characters in its language, for the movies' npcName (flash/shared/npc-names.as): `_root.yo3NpcNames`, a
 * line each, by slot (text 0x5208 + 2 a slot, as Kaiba Corporation's list: 0x4BFE34). The server's lines keep the English
 * names, which the duel's own screens are matched by (tag-names-logic.h). */
static void tag_hall_names_to(void *movie) {
    static char names[25*64];
    size_t at=0;
    for(unsigned i=0;i<25;++i) {
        char name[64];
        if(!WideCharToMultiByte(CP_UTF8,0,tag_ui_text(0x5208+2*i),-1,name,sizeof name,NULL,NULL)) name[0]=0;
        size_t n=strlen(name);
        while(n && name[n-1]==' ') --n;
        memcpy(names+at,name,n); at+=n;
        names[at++]='\n';
    }
    names[at-1]=0;
    gfx_set(movie,"_root.yo3NpcNames",gfx_text(names));
}

static void tag_hall_after_invoke(void *movie,const char *name,const void *args,unsigned count) {
    tag_invite_elsewhere();
    if(tag_faces_poll()) tag_faces_new=1;
    if(name && !strcmp(name,"respond") && tag_who_known) { tag_versus_names(movie); tag_result_names(movie); }
    if(movie && movie==tag_janken_movie) {
        tag_janken_strips(movie);
        if(tag_janken_choosing && GetTickCount()-tag_janken_choosing>1200) { tag_janken_choosing=0; tag_janken_clock(movie,1); }
    }
    if(!name || strcmp(name,"call") || count<1) return;
    const char *method=yo3_gfx_string((const Yo3Gfx *)args);
    /* The janken, before the duel's intro cut-ins: the talk is over. */
    if(method && !strcmp(method,"Janken.beginScene")) tag_partner_end();
    /* A replay's janken comes first in its log, before the duel says who the partners are: no strips there. */
    if(method && !strcmp(method,"Janken.beginScene")) { tag_who_take(); npc_chat_two=NULL; tag_janken_watching=0; tag_janken_live=0; tag_janken_choosing=0; if(tag_who_known) tag_janken_movie=movie; }
    if(method && !strcmp(method,"Janken.endScene")) tag_janken_movie=NULL;
    if(method && !strncmp(method,"Janken.",7) && tag_who_known) {
        if(!strcmp(method,"Janken.beginScene") && tag_who.you==1 && !tag_who.npc[0]) {
            tag_janken_say(movie,yo3_tr("Your team's leader plays rock-paper-scissors<br>for both of you..."));
            tag_janken_clock(movie,0);
            tag_janken_watching=1;
            tag_janken_movie_load(movie);
        } else if(tag_janken_watching && strcmp(method,"Janken.showOpponent")) tag_janken_watch(movie,method,args,count);
    }
    if(method && !strcmp(method,"setResult") && tag_who_known) tag_result_names(movie);
    if(method && (!strcmp(method,"setCardText") || !strcmp(method,"mode_set"))) tag_info_movie=movie;
    /* Another screen with cards opens from the lobby (Edit Deck, Card Album: 0x452610 with 2 or 3): the map goes without
     * the lobby closing, and the card's text shows in the info window. */
    if(method && !strcmp(method,"mode_set") && count>=2 && (((const GfxValue *)args)[1].type & 0x8f)==3 && tag_card_saved_mode<0 && (tag_fold_info || tag_fold_chat)) {
        int layout=(int)((const GfxValue *)args)[1].v.number;
        if(layout==2 || layout==3) { tag_unfold(TAG_LEFT_FOR_SCREEN); starter_log("[YO3 MOD] tag lobby: another screen opens: the info window and chat as before\r\n"); }
    }
    if(method && (!strcmp(method,"cppbak") || !strcmp(method,"SetTabList"))) tag_chat_movie=movie;
    /* The bubble from the first one who thinks: the partners' own marker comes later, and the game's "Now Thinking" flashed. */
    if(method && !strcmp(method,"setThinkingPlayer") && tag_who_known) {
        tag_cockpit_movie=movie;
        gfx_set(movie,"_root.thinking0._visible",gfx_bool(0));
        gfx_set(movie,"_root.thinking1._visible",gfx_bool(0));
        tag_think(1,0);
    }
    if(method && !strcmp(method,"setActivePlayer") && count>=2 && (((const GfxValue *)args)[1].type & 0x8f)==3) {
        tag_box_active(movie,(unsigned)((const GfxValue *)args)[1].v.number);
        if(movie==tag_cockpit_movie && (tag_fold_info || (tag_fold_chat && !tag_frame_600))) { tag_unfold(TAG_LEFT_FOR_DUEL); starter_log("[YO3 MOD] tag lobby: the duel is on: the info window and chat as before\r\n"); }
        if(movie==tag_cockpit_movie) duel_thinking_glow((unsigned)((const GfxValue *)args)[1].v.number);
    }
    if(method && (!strcmp(method,"enableIcon") || !strcmp(method,"disableIcon")) && tag_icon_movie!=movie) {
        tag_icon_movie=movie;
        if(tag_notices_lobby) tag_notices_place(1);
    }
    if(method && !strcmp(method,"setSpeech") && tag_talk_partner) { tag_partner_model(tag_talk_partner); tag_talk_partner=0; }
    /* Kaiba Corporation's host greets: a pending tag duel skips him (kaiba-tag's yo3TagSkipHost). */
    if(method && !strcmp(method,"showAkutsu") && tag_pending_leader) gfx_invoke(movie,"_root.yo3TagSkipHost",NULL,0);
    /* Back from a tag duel of the hall's (the game's showAfterDuel, then the leader's lines): the partner's model stands
     * beside the leader again for them, as before the duel (made here, shown at setSpeech below). */
    if(method && !strcmp(method,"showAfterDuel") && tag_hall_partner_id[1]) {
        tag_after_duel=1;
        tag_partner_cutin_make();
        tag_talk_partner=tag_hall_partner_id[1];
        starter_log("[YO3 MOD] tag hall: back from the tag duel\r\n");
    }
    /* The lines are over and the game opens the character list for a rematch: a tag duel goes back to the hall instead
     * (Kaiba Corporation's own exit, kaiba-tag's yo3TagLeave; the map then reopens the hall, see sisetuStart below). */
    if(method && !strcmp(method,"showNpcSelect") && !tag_pending_leader && tag_after_duel) {
        tag_after_duel=0;
        tag_partner_end();
        tag_reopen_hall=1;
        gfx_invoke(movie,"_root.yo3TagLeave",NULL,0);
        starter_log("[YO3 MOD] tag hall: back to the hall\r\n");
    }
    if(method && !strcmp(method,"showNpcSelect") && !tag_pending_leader) { tag_talk_partner=0; tag_hall_partner_id[0]=tag_hall_partner_id[1]=0; tag_partner_hide(); }
    /* Kaiba Corporation opened its character list: a pending tag duel picks its leader there (kaiba-tag's yo3TagPick). */
    if(method && !strcmp(method,"showNpcSelect") && tag_pending_leader) {
        GfxValue pick[3]={gfx_num(tag_pending_leader),gfx_num(tag_pending_series),gfx_num(tag_pending_partner)};
        gfx_invoke(movie,"_root.yo3TagPick",pick,3);
        starter_log("[YO3 MOD] tag hall: Kaiba Corporation picks the leader\r\n");
        tag_talk_partner=tag_pending_partner;
        tag_hall_partner_id[1]=tag_pending_partner;
        tag_hall_partner_id[0]=tag_pending_yours;
        tag_partner_cutin_make();
        tag_pending_leader=0;
    }
    if(!method || strcmp(method,"sisetuStart")) return;
    /* After a tag duel the hall opens again by itself (its movie reads this flag once the map is usable). */
    if(tag_reopen_hall) { tag_reopen_hall=0; gfx_set(movie,"_root.yo3HallReopen",gfx_bool(1)); }
    double v;
    if(gfx_number(movie,"_root.yo3Hall._x",&v) || !gfx_number(movie,"_root.bg_menu.btn4._x",&v)) return;
    const char *file=tag_hall_file();
    if(!file) return;
    GfxValue make[2]={gfx_text("yo3Hall"),gfx_num(500)};
    gfx_invoke(movie,"_root.createEmptyMovieClip",make,2);
    GfxValue load=gfx_text(file);
    yo3_say_in(movie);
    tag_hall_names_to(movie);
    gfx_invoke(movie,"_root.yo3Hall.loadMovie",&load,1);
    starter_log("[YO3 MOD] tag hall: on the map\r\n");
}

/* YO3TagHall(): FxDelegateArgs +0x14 the movie: the hall opens its team screen (its movie's yo3Opened). */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_pressed(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    if(!movie) return;
    GfxValue text=gfx_text("");
    gfx_invoke(movie,"_root.yo3Hall.yo3Opened",&text,1);
    starter_log("[YO3 MOD] tag hall: pressed\r\n");
}

/* YO3Donate(): the "coming soon" note's Donate button (the map's Arcade and Team Meeting Place) opens the project's
 * donation page in the player's browser: always this address, never one from the movie. The same page as Desktop's
 * Support us (crates/yo3-desktop/src/app.rs DONATE) and .github/FUNDING.yml. */
static const char tag_donate_url[]="https://donatr.ee/usersina/";
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_donate(BYTE *params) {
    (void)params;
    HMODULE shell=LoadLibraryA("shell32.dll");
    typedef HINSTANCE (WINAPI *Open)(HWND,LPCSTR,LPCSTR,LPCSTR,LPCSTR,INT);
    Open open=shell ? (Open)(void *)GetProcAddress(shell,"ShellExecuteA") : NULL;
    INT_PTR r=open ? (INT_PTR)open(NULL,"open",tag_donate_url,NULL,NULL,SW_SHOWNORMAL) : 0;
    starter_log(r>32 ? "[YO3 MOD] coming soon: opened the donation page\r\n" : "[YO3 MOD] coming soon: could not open the donation page\r\n");
}

/* A GET on the server's Tag Duel Hall routes: the reply's body in `body`, its length, or -1. */
static int tag_hall_get(const char *route, char *body, int size) {
    static char path[4096];
    int n=snprintf(path,sizeof path,"tag/%s",route);
    return n<(int)sizeof path ? helper_get(path,body,size,5000) : -1;
}

/* YO3TagRoster(): the team screen asks for the roster (crates/yo3-server/src/tag.rs) and gets it as yo3Roster(text). */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_roster(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    static char body[60000];
    if(!movie || tag_hall_get("roster",body,sizeof body)<0) { starter_log("[YO3 MOD] tag hall: no roster\r\n"); return; }
    /* The deck the game's Select Deck starts on (deckInfo's cursor_deck_name): yours on the team screen until you choose. */
    void *deck_info=game_deck_info(); char current[65];
    if(deck_info && game_text(game_get(deck_info,0x68),"cursor_deck_name",current,sizeof current) && *current && !strchr(current,'\n')) {
        size_t at=strlen(body);
        snprintf(body+at,sizeof body-at,"%smydeck|%s\n",at && body[at-1]!='\n'?"\n":"",current);
    }
    GfxValue text=gfx_text(body);
    gfx_invoke(movie,"_root.yo3Team.yo3Roster",&text,1);
}

/* YO3TagDecks(slot): a character's three decks for the team screen's Select Deck (tag.rs `decks`), as yo3Decks(text). */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_decks(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    unsigned count=*(unsigned *)(params+0x1c);
    if(!movie || !args || count<1 || (args[0].type & 0x8f)!=3) return;
    static char body[60000];
    char route[48];
    snprintf(route,sizeof route,"decks?c=%u",(unsigned)args[0].v.number);
    if(tag_hall_get(route,body,sizeof body)<0) { starter_log("[YO3 MOD] tag hall: no decks\r\n"); body[0]=0; }
    GfxValue text=gfx_text(body);
    gfx_invoke(movie,"_root.yo3Team.yo3Decks",&text,1);
}

/* YO3TagBanlistCards(banlist): that banlist's cards for the team screen's Change Regulations (tag.rs `banlist`), as
 * yo3BanlistCards(text), empty when the server doesn't have it. */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_banlist_cards(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    unsigned count=*(unsigned *)(params+0x1c);
    if(!movie || !args || count<1 || (args[0].type & 0x8f)!=3) return;
    static char body[0x40000];
    char route[48];
    snprintf(route,sizeof route,"banlist?b=%u",(unsigned)args[0].v.number);
    if(tag_hall_get(route,body,sizeof body)<0) { starter_log("[YO3 MOD] tag hall: no banlist cards\r\n"); body[0]=0; }
    GfxValue text=gfx_text(body);
    gfx_invoke(movie,"_root.yo3Team.yo3BanlistCards",&text,1);
}

/* The game's deck store (FileManager *0x82D2C8, filled at player selection by 0x52F240 from players/<pname>/decks): a
 * std::map<std::string, YO3Deck *> whose head is at +0x1000f0 (nodes: left +0, parent +4, right +8, value +0x28, isnil
 * +0x2D; the walk is the game's own increment 0x533730). Each deck's rows: main +0x6c, side +0x84, extra +0x9c, each a
 * std::vector<ushort> at +0xC/+0x10. Read on the game thread, never kept: the store is rebuilt when decks change. */
#define TAG_MY_DECKS 128 /* the server keeps 50; the game reads every file */
#define TAG_DECK_ROWS 90 /* more than any deck holds: past it the store isn't what we take it for */
typedef struct { char name[65]; const unsigned short *rows[3]; unsigned count[3]; } TagMyDeck;
static unsigned tag_my_decks(TagMyDeck *out) {
    BYTE *manager=*(BYTE **)game_address(0x82d2c8);
    if(!manager) return 0;
    BYTE *head=*(BYTE **)(manager+0x1000f0);
    unsigned size=*(unsigned *)(manager+0x1000f4), n=0;
    if(!head || size>1000) return 0;
    BYTE *node=*(BYTE **)head;
    for(unsigned steps=0; node && node!=head && steps<=size && n<TAG_MY_DECKS; ++steps) {
        BYTE *deck=*(BYTE **)(node+0x28);
        TagMyDeck *d=&out[n];
        int ok=deck && game_text(game_get(deck,0x68),"deck_name",d->name,sizeof d->name) && d->name[0];
        static const unsigned at[3]={0x6c,0x9c,0x84}; /* main, extra, side: the holder's m, e, s */
        for(unsigned k=0;ok && k<3;++k) {
            DWORD begin=*(DWORD *)(deck+at[k]+0xc), end=*(DWORD *)(deck+at[k]+0x10);
            if(end<begin || (end-begin)%2 || (end-begin)/2>TAG_DECK_ROWS) { ok=0; break; }
            d->rows[k]=(const unsigned short *)begin; d->count[k]=(end-begin)/2;
        }
        if(ok) ++n;
        if(!*(BYTE *)(*(BYTE **)(node+8)+0x2d)) {
            node=*(BYTE **)(node+8);
            while(!*(BYTE *)(*(BYTE **)node+0x2d)) node=*(BYTE **)node;
        } else {
            BYTE *up=*(BYTE **)(node+4);
            while(!*(BYTE *)(up+0x2d) && node==*(BYTE **)(up+8)) { node=up; up=*(BYTE **)(up+4); }
            node=up;
        }
    }
    return n;
}

/* Why no duel takes a deck of these sizes (the game's own check, 0x51AC50: its Select Deck leaves the deck out without a
 * word), in the server's words (deckcheck.rs `explain`), or NULL. */
static const char *tag_deck_sizes(const unsigned count[3], char *out, size_t size) {
    char number[16];
    unsigned k=count[0]<40 || count[0]>60?0:count[1]>15?1:2;
    if(k==2 && count[2]<=15) return NULL;
    snprintf(number,sizeof number,"%u",count[k]);
    yo3_fill(out,size,k?yo3_tr("The {0} has {1} cards: at most 15."):count[0]==1?yo3_tr("The {0} has 1 card: it needs 40 to 60."):yo3_tr("The {0} has {1} cards: it needs 40 to 60."),
        k==2?yo3_tr("Side Deck"):k?yo3_tr("Extra Deck"):yo3_tr("Main Deck"),number);
    return out;
}

/* YO3TagMyDecks(banlist): your own decks for the team screen's Select Deck, in the format of YO3TagDecks (tag.rs `decks`),
 * as yo3Decks(text): the rows from the game's deck store, each row's picture, kind and the copies that banlist allows
 * from the server (/web/tag/cards), the last as a fourth field: the holder's forbidden/limited marks. A deck no duel takes
 * is listed too, with a `bad|WHY` line: left out, a deck one card short had simply gone (a player's report, 2026-12-27). */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_my_decks(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    unsigned argc=*(unsigned *)(params+0x1c);
    if(!movie) return;
    unsigned banlist=args && argc>=1 && (args[0].type & 0x8f)==3 ? (unsigned)args[0].v.number : 0;
    static TagMyDeck decks[TAG_MY_DECKS];
    static Yo3DeckRows rows;
    static char route[3000], known[40000], out[0x80000]; /* a deck is at most about 4 KB */
    static struct { char art[24]; int kind, limit; } info[YO3_DECK_CARD_ROWS];
    unsigned n=tag_my_decks(decks), unknown=0;
    int len=0;
    yo3_deck_rows_reset(&rows);
    for(unsigned i=0;i<n;++i) for(unsigned k=0;k<3;++k) for(unsigned j=0;j<decks[i].count[k];++j) yo3_deck_rows_add(&rows,decks[i].rows[k][j]);
    for(unsigned row=0;row<YO3_DECK_CARD_ROWS;++row) info[row].art[0]=0;
    while(yo3_deck_rows_route(&rows,banlist,route,sizeof route)) {
        if(tag_hall_get(route,known,sizeof known)<0) break;
        for(char *line=known; line && *line; ) {
            char *next=strchr(line,'\n'); if(next) *next++=0;
            unsigned row; char art[24]; int kind, limit=3;
            if(sscanf(line,"%u|%23[^|]|%d|%d",&row,art,&kind,&limit)>=3 && row<YO3_DECK_CARD_ROWS) {
                snprintf(info[row].art,sizeof info[row].art,"%s",art); info[row].kind=kind; info[row].limit=limit;
            }
            line=next;
        }
    }
    out[0]=0;
    static const char tags[3]={'m','e','s'};
    for(unsigned i=0;i<n && len<(int)sizeof out-200;++i) {
        for(char *c=decks[i].name;*c;++c) if(*c=='|') *c=' ';
        len+=snprintf(out+len,sizeof out-len,"deck|%u|%s\n",i,decks[i].name);
        char why[96];
        if(tag_deck_sizes(decks[i].count,why,sizeof why)) len+=snprintf(out+len,sizeof out-len,"bad|%s\n",why);
        unsigned counts[10]={0};
        for(unsigned k=0;k<3;++k) for(unsigned j=0;j<decks[i].count[k] && len<(int)sizeof out-200;++j) {
            unsigned row=decks[i].rows[k][j];
            if(row>=YO3_DECK_CARD_ROWS || !info[row].art[0]) { ++unknown; continue; }
            len+=snprintf(out+len,sizeof out-len,"%c|%u|%s|%d\n",tags[k],row,info[row].art,info[row].limit);
            int kind=info[row].kind;
            if(k==0) { counts[0]++; counts[kind==0?1:kind==4||kind==5?3:kind==13?4:kind==14?5:2]++; }
            else if(k==1) { counts[6]++; counts[kind>=17&&kind<=19?8:7]++; }
            else counts[9]++;
        }
        len+=snprintf(out+len,sizeof out-len,"count|%u|%u|%u|%u|%u|%u|%u|%u|%u|%u\n",counts[0],counts[1],counts[2],counts[3],
            counts[4],counts[5],counts[6],counts[7],counts[8],counts[9]);
    }
    BYTE *manager=*(BYTE **)game_address(0x82d2c8);
    char note[128]; snprintf(note,sizeof note,"[YO3 MOD] tag hall: %u own decks of %u, %u cards, %u not shown\r\n",n,manager?*(unsigned *)(manager+0x1000f4):0,rows.count,unknown);
    starter_log(note);
    GfxValue text=gfx_text(out);
    gfx_invoke(movie,"_root.yo3Team.yo3Decks",&text,1);
}

/* The game's card window (InfoWindow, scene 0xFFFFD8FB in the game's registry, whose lookup returns it uncast: checked
 * by its vtable 0x7A5B98), or NULL. */
static BYTE *tag_card_window(void) {
    BYTE *app=((BYTE *(*)(void))game_address(0x40a500))();
    if(!app) return NULL;
    void *registry=app+0x60;
    BYTE *info=((void *(__attribute__((thiscall)) *)(void *,unsigned))(*(DWORD **)registry)[0x30/4])(registry,0xffffd8fb);
    if(!info || *(void **)info!=game_address(0x7a5b98)) return NULL;
    return info;
}

/* 0x452610 (stdcall, the window in EBX): the card window's layout, as the game's Select Deck sets 2 when it opens
 * (0x448EA0, the card on top) and 1 when it closes (0x4496C0). */
void tag_card_mode_thunk(void *info, unsigned mode);
__asm__(
    ".text\n"
    ".globl _tag_card_mode_thunk\n"
    "_tag_card_mode_thunk:\n"
    "    pushl %ebx\n"
    "    pushl %esi\n"
    "    pushl %edi\n"
    "    pushl %ebp\n"
    "    movl 20(%esp),%ebx\n"
    "    pushl 24(%esp)\n"
    "    movl _yo3_game_image_base,%ecx\n"
    "    addl $0x52610,%ecx\n"
    "    call *%ecx\n"
    "    popl %ebp\n"
    "    popl %edi\n"
    "    popl %esi\n"
    "    popl %ebx\n"
    "    ret\n");
static int tag_card_saved_mode=-1, tag_card_saved_88;
static BYTE tag_card_saved_5c;
/* The card window movie's layout numbers, which its mode_set leaves as the previous mode set them for the map's mode 5
 * (infowin's frame 1): put back as they were, with the card hidden again. */
static const char *const tag_card_layout[]={"_root.open_ypos","_root.close_ypos","_root.card_text_height","_root.card._x",
    "_root.card._y","_root.infwin._y"};
static double tag_card_saved_layout[6];
static int tag_card_saved_visible;

/* The info window folded to its tabs or open, at once, by its own functions (its movie's WinClose2 and WinOpen2). */
static int tag_info_open(void) {
    GfxValue v;
    int open=tag_info_movie && gfx_get(tag_info_movie,"_root.winopen",&v) && (v.type & 0x8f)==2 ? v.v.flag : 0;
    if(tag_info_movie) gfx_release(&v);
    return open;
}
static void tag_info_fold(int fold) {
    if(tag_info_movie && tag_info_open()==fold) gfx_invoke(tag_info_movie,fold ? "_root.infwin.oc_btn.WinClose2" : "_root.infwin.oc_btn.WinOpen2",NULL,0);
}
/* YO3TagShown(shown): the lobby takes the whole screen: the info window and the chat fold to their own tabs as it opens
 * (the player may open them over it) and come back as they were when it closes. */
static int tag_fold_info, tag_fold_chat;
/* Back from a duel the map's own start opens the info window (its mode_set), before or after the lobby came up: folded again
 * from the lobby's polls (tag-lobby.h) during the lobby's first moments, and once more a little later if it never was. */
#define TAG_FOLD_KEEP_MS 3000
#define TAG_FOLD_LATE_MS 6000
static DWORD tag_shown_at;
static int tag_shown, tag_fold_done;
/* The waiting notices (mail, trade, events) stand in slots after the Premium Duelist emblem, the first five in its row
 * (info_icon.swf's posx/posy, read each frame): the lobby's title plate and Back are there, so while it is up they
 * stand in one row right of Back, up to the clock. Slot 0, the emblem's, stays. */
static void tag_notices_place(int lobby) {
    static const short x[]={65,114,163,212,16,65,114,163,212,261};
    tag_notices_lobby=lobby;
    if(!tag_icon_movie) return;
    for(int i=0;i<10;++i) {
        char path[24];
        wsprintfA(path,"_root.posx.%d",i+1);
        gfx_set(tag_icon_movie,path,gfx_num(lobby ? 380+49*i : x[i]));
        wsprintfA(path,"_root.posy.%d",i+1);
        gfx_set(tag_icon_movie,path,gfx_num(lobby || i<4 ? 20 : 67));
    }
}
static void tag_fold_late(void) {
    if(!tag_shown) return;
    DWORD since=GetTickCount()-tag_shown_at;
    if(since>TAG_FOLD_LATE_MS || (since>TAG_FOLD_KEEP_MS && tag_fold_done)) { tag_shown=0; return; }
    if(tag_info_open()) { tag_fold_done=tag_fold_info=1; tag_info_fold(1); }
}
/* Both windows as they were before the lobby. At its close, or at the start of a duel or another screen
 * (tag_hall_after_invoke): the map goes for those without the lobby closing. In a 1024x600 frame the open chat covers the hand: it stays folded for the duel,
 * and opens when the lobby closes after it. */
static void tag_unfold(int left) {
    int duel=left==TAG_LEFT_FOR_DUEL;
    int info=tag_fold_info, chat=duel && tag_frame_600 ? 0 : tag_fold_chat;
    double mode=0;
    tag_shown=0; tag_fold_info=0;
    /* The map and its icons are gone when a duel or another screen starts. */
    if(left!=TAG_LEFT_LOBBY) { tag_icon_movie=NULL; tag_notices_lobby=0; } else tag_notices_place(0);
    if(!duel || !tag_frame_600) tag_fold_chat=0;
    if(info) tag_info_fold(0);
    if(chat && tag_chat_movie && gfx_number(tag_chat_movie,"_root.win_mode",&mode) && mode==0) {
        GfxValue to=gfx_num(chat); gfx_invoke(tag_chat_movie,"_root.ChatWindowMove",&to,1);
    }
}
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_shown(BYTE *params) {
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    if(!args || *(unsigned *)(params+0x1c)<1) return;
    int shown=(args[0].type & 0x8f)==2 ? args[0].v.flag : 0;
    double mode=0, menu=0;
    if(tag_chat_movie) gfx_number(tag_chat_movie,"_root.win_mode",&mode);
    if(shown) {
        /* The map moves its menu to y 38 in a 1024x600 frame (main.swf's setH600). */
        tag_frame_600=gfx_number(*(void **)(params+0x14),"_root.bg_menu._y",&menu) && menu==38;
        tag_shown=1; tag_fold_done=0; tag_shown_at=GetTickCount();
        tag_fold_late();
        tag_notices_place(1);
        if(mode>0) { tag_fold_chat=(int)mode; GfxValue to=gfx_num(0); gfx_invoke(tag_chat_movie,"_root.ChatWindowMove",&to,1); }
        return;
    }
    tag_unfold(TAG_LEFT_LOBBY);
}

/* YO3TagCardWindow(open): the team screen's Select Deck opened (true: the card window shows, in the game's Select Deck
 * layout) or closed (false: its layout as before, hidden again under the team screen). */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_card_window(BYTE *params) {
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    unsigned count=*(unsigned *)(params+0x1c);
    if(!args || count<1 || (args[0].type & 0x8f)!=2) return;
    int open=args[0].v.flag;
    BYTE *info=tag_card_window();
    if(info) {
        if(open) {
            tag_card_saved_mode=*(int *)(info+0x38);
            tag_card_saved_5c=info[0x5c];
            tag_card_saved_88=*(int *)(info+0x88);
            if(tag_info_movie) {
                for(unsigned i=0;i<6;++i) if(!gfx_number(tag_info_movie,tag_card_layout[i],&tag_card_saved_layout[i])) tag_card_saved_layout[i]=-1e9;
                GfxValue v;
                tag_card_saved_visible=gfx_get(tag_info_movie,"_root.card._visible",&v) && (v.type & 0x8f)==2 ? v.v.flag : 0;
                gfx_release(&v);
            }
            info[0x5c]=0;
            *(int *)(info+0x88)=-1;
            tag_card_mode_thunk(info,2);
        } else if(tag_card_saved_mode>=0) {
            info[0x5c]=tag_card_saved_5c;
            *(int *)(info+0x88)=tag_card_saved_88;
            tag_card_mode_thunk(info,(unsigned)tag_card_saved_mode);
            if(tag_info_movie) {
                for(unsigned i=0;i<6;++i) if(tag_card_saved_layout[i]>-1e8) gfx_set(tag_info_movie,tag_card_layout[i],gfx_num(tag_card_saved_layout[i]));
                gfx_set(tag_info_movie,"_root.card._visible",gfx_bool(tag_card_saved_visible));
            }
            tag_card_saved_mode=-1;
        }
    } else starter_log("[YO3 MOD] tag hall: no card window\r\n");
    if(tag_icon_movie) gfx_set(tag_icon_movie,"_root._visible",gfx_bool(!open));
    /* Folded while the lobby is up (YO3TagShown): the card window needs it open. */
    tag_shown=0;
    if(tag_fold_info) tag_info_fold(!open);
}

/* YO3TagCard(row): the game's card window (InfoWindow, scene 0xFFFFD8FB in the game's registry) shows that CARD_Prop row, as
 * a screen sets it (0x4fd270 writes +0x44; its update 0x4573B0 redraws when +0x44 changes). */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_card(BYTE *params) {
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    unsigned count=*(unsigned *)(params+0x1c);
    if(!args || count<1 || (args[0].type & 0x8f)!=3) return;
    BYTE *info=tag_card_window();
    unsigned row=(unsigned)args[0].v.number;
    if(info && row>0 && row<0x4000) *(DWORD *)(info+0x44)=row;
}

#include "tag-lobby.h"

/* YO3TagDuel(leader, its partner, your partner, series, your deck): the seats saved on the server
 * (/web/tag/choose), which makes the next NPC duel against that leader a tag duel. */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_duel(BYTE *params) {
    void *movie=*(void **)(params+0x14);
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    unsigned count=*(unsigned *)(params+0x1c);
    if(!movie || !args || count<3) return;
    for(unsigned i=0;i<3;++i) if((args[i].type & 0x8f)!=3) return;
    char route[96], body[64];
    snprintf(route,sizeof route,"choose?l=%u&o=%u&p=%u",(unsigned)args[0].v.number,(unsigned)args[1].v.number,(unsigned)args[2].v.number);
    int ok=tag_hall_get(route,body,sizeof body)>=0;
    GfxValue text=gfx_text(ok?"":yo3_tr("Your team could not be saved."));
    gfx_invoke(movie,"_root.yo3Team.yo3Saved",&text,1);
    starter_log(ok?"[YO3 MOD] tag hall: team saved\r\n":"[YO3 MOD] tag hall: team not saved\r\n");
    if(!ok) return;
    /* To Kaiba Corporation, as its tile does (main.swf's goCpuDuel), where the leader is picked when its list opens. */
    tag_pending_leader=(unsigned)args[0].v.number;
    tag_pending_partner=(unsigned)args[1].v.number;
    tag_pending_yours=(unsigned)args[2].v.number;
    tag_pending_series=count>=4 && (args[3].type & 0x8f)==3 ? (unsigned)args[3].v.number : 0;
    /* Your deck (a name from YO3TagMyDecks): the game's Select Deck starts on it and is confirmed for you. */
    const char *deck=count>=5?yo3_gfx_string((const Yo3Gfx *)&args[4]):NULL;
    tag_deck_wanted=0;
    if(tag_choose_deck(deck)) tag_deck_wanted=1;
    gfx_invoke(movie,"_root.goCpuDuel",NULL,0);
}

/* YO3TagBanlist(id): the banlist picked on your seat's Select Deck, your own for duels against the computer from now, as
 * Edit Deck's Change Regulations makes it (banlist.h): kept for the NPC duel's start and sent to the server, which saves
 * it and checks your deck against it. The characters' decks are never checked. */
static void __attribute__((cdecl,force_align_arg_pointer)) tag_hall_banlist(BYTE *params) {
    const GfxValue *args=*(const GfxValue **)(params+0x18);
    unsigned count=*(unsigned *)(params+0x1c);
    if(!args || count<1 || (args[0].type & 0x8f)!=3) return;
    unsigned id=(unsigned)args[0].v.number;
    if(id==yo3_personal_regulation) return;
    banlist_chosen(id);
    starter_log("[YO3 MOD] tag hall: banlist chosen\r\n");
}

/* Registers `callback` under `name` on FxDelegate's processor (a GString, released as rental-return.h does). */
static void tag_hall_register(void *processor,const char *name,void *callback) {
    void *gname=NULL;
    ((void (__attribute__((thiscall)) *)(void **,const char *))game_address(0x5c8c90))(&gname,name);
    ((void (__attribute__((thiscall)) *)(void *,void **,void *))(*(DWORD **)processor)[1])(processor,&gname,callback);
    BYTE *node=(BYTE *)((uintptr_t)gname & ~(uintptr_t)3);
    if(node && InterlockedExchangeAdd((LONG *)(node+4),-1)==1) ((void (__attribute__((stdcall)) *)(void *))game_address(0x5bbc90))(node);
}

static void __attribute__((thiscall,force_align_arg_pointer)) tag_hall_accept(void *handler,void *processor) {
    tag_hall_accept_original(handler,processor);
    if(!processor) return;
    tag_hall_register(processor,"YO3TagHall",(void *)tag_hall_pressed);
    tag_hall_register(processor,"YO3Donate",(void *)tag_hall_donate);
    tag_hall_register(processor,"YO3TagRoster",(void *)tag_hall_roster);
    tag_hall_register(processor,"YO3TagDuel",(void *)tag_hall_duel);
    tag_hall_register(processor,"YO3TagDecks",(void *)tag_hall_decks);
    tag_hall_register(processor,"YO3TagMyDecks",(void *)tag_hall_my_decks);
    tag_hall_register(processor,"YO3TagBanlistCards",(void *)tag_hall_banlist_cards);
    tag_hall_register(processor,"YO3TagCard",(void *)tag_hall_card);
    tag_hall_register(processor,"YO3TagCardWindow",(void *)tag_hall_card_window);
    tag_hall_register(processor,"YO3TagShown",(void *)tag_hall_shown);
    tag_hall_register(processor,"YO3TagBanlist",(void *)tag_hall_banlist);
    tag_hall_register(processor,"YO3TagAsk",(void *)tag_lobby_ask_call);
    tag_hall_register(processor,"YO3TagNews",(void *)tag_lobby_news_call);
    tag_hall_register(processor,"YO3TagGo",(void *)tag_lobby_go);
    tag_hall_register(processor,"YO3TagStop",(void *)tag_lobby_stop);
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
    diag_movie_loading=tag_icons_loading;
    yo3_invoke_after=tag_hall_after_invoke;
    tag_partner_end_hook=tag_partner_end;
    tag_cutin_install();
    tag_menu_install();
    tag_deck_install();
    if(!card_patch_call(0x518517,0x522a50,(void *)tag_janken_pop)) tag_log("[YO3 MOD] tag: unknown janken; a partner's screen can't tell it only watches\r\n");
    return 1;
}
#endif
