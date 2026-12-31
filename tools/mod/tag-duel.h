#ifndef YO3_TAG_DUEL_H
#define YO3_TAG_DUEL_H
/* Tag duels (#97): when a team's partner takes over, the big duel portrait and the name bar show them.
 *
 * The portrait isn't Flash: the duel loads five face pictures per side at its start (0x4F7FC0 a player's, 0x4F8080
 * an NPC's `data/face/np%03df0-4.png`) into the face object `duel+0xB8` (+0x34 + (side * 5 + face) * 4), and 0x4F81D0
 * (EAX the face, EDI the side, EBX the object) puts the side's current one (+0x5C + side * 4) on its 110x110 sprite
 * (+0x2C + side * 4). The duel is the cockpit's +0x38, the cockpit the scene's +0x8C (duel-snapshot.h).
 *
 * The server sends engine command 0x5F2 {side, face, name slot + 1, 0} at the swap, so it plays in turn with the
 * duel's other commands (the scene pops it, duel-observer.h); `face` 0 puts the side's own faces back, 0x10000 | n an
 * NPC's (np%03df%d.png, n its id). The name is a server text (dialog-text.h) shown in the name bar (`playerName<side>`
 * of the cockpit movie, which setPlayerName sets). The strip under each portrait (the owner's sketch) shows who waits:
 * their face through Flash's img:// (the names the game loaded the textures under) and their name in a text field.
 * Evidence: docs/protocol.md, "Tag duels". */
#define YO3_TAG 0x5f2u
#include "flash-movies.h"
#include "tag-names-logic.h"
/* Who plays in the tag duel being started or played, from the lobby's words as they were at its janken (tag-hall.h);
 * known 0: another duel, a replay, or one started without the lobby. */
static Yo3TagWho tag_who;
static int tag_who_known;
/* Whether Kaiba Corporation's two opponents are speaking (tag-hall.h places their models for that) rather than in the
 * duel's cut-ins: the janken (tag-hall.h), or else a tag duel's first 0x5F2, ends the talk. */
static int tag_partner_talking;
static void (*tag_partner_end_hook)(void);
#define YO3_TAG_NPC 0x10000u
/* The face slot of a partner who is a person (a tag duel among people, crates/yo3-server/src/table/mod.rs PLAYER_FACE):
 * the game renders only its own avatar and the matched opponent's: theirs we have it render, tag-faces.h; until then
 * they are our silhouette (art/tag-duel/person-*), and they have no cut-in (the side's model is the leader's, who isn't playing). */
#define YO3_TAG_PERSON 0xffeu
#define YO3_TAG_SILENT (-1)
#define YO3_TAG_PERSON_FACE(side) ((side)?"data/gfx/yo3_person-opponent.png":"data/gfx/yo3_person-yours.png")
/* {side 0}'s hand, Deck and Extra Deck are a partner's this player may not see. The game draws a hand card face up when
 * its side is open (MainGamen +0x830 + side * 0x2C, set once by the duel's setup 0x515790: 1 the player's own, 0 the
 * opponent's; read by 0x4FB220, 0x4FB7B0 and 0x4FF000), which gave a card without a row a white face. */
#define YO3_TAG_HIDDEN 0x20000u
static void tag_hand_open(unsigned side, int open) {
    BYTE *main_gamen=*(BYTE **)game_address(0x82d2bc);
    if(main_gamen) *(int *)(main_gamen+0x830+(side&1)*0x2c)=open;
}
static void *tag_own_faces[2][5];
static int tag_saved[2];
static void *tag_faces_scene;

/* A texture of the game's texture manager (FUN_0040a500()+0xBC, vtable +0x28 (path, 1)): NULL when absent. */
static void *tag_texture(const char *path) {
    void *app=((void *(*)(void))game_address(0x40a500))();
    if(!app) return NULL;
    void *manager=*(void **)((BYTE *)app+0xbc);
    if(!manager) return NULL;
    return ((void *(__attribute__((thiscall)) *)(void *,const char *,int))(*(DWORD **)manager)[0x28/4])(manager,path,1);
}

/* An NPC's five faces (0x4F8080, thiscall: the side, then the face object and the character's slot), loaded by their files and
 * renamed `data/game/face1<n>`, the name the janken's Flash and others show them by. The last duel's NPC keeps that name too,
 * and a lookup finds either: theirs get their files' names back first (which also has the next duel find them loaded).
 * The manager looks names up in a sorted list, and its rename (0x53DC10) sorts only while +0x19 says it isn't, which nothing
 * clears after a rename: a renamed texture was found by neither name. Cleared here. */
static int npc_faces_slot=-1;
static void texture_rename(void *manager, void *texture, const char *name) {
    ((BYTE *)manager)[0x19]=0;
    ((void (__attribute__((thiscall)) *)(void *,void *,const char *))(*(DWORD **)manager)[0x34/4])(manager,texture,name);
}
static void (__attribute__((thiscall)) *npc_faces_original)(int,void *,int);
static void npc_faces_retire(void) {
    void *app=((void *(*)(void))game_address(0x40a500))();
    void *manager=app?*(void **)((BYTE *)app+0xbc):NULL;
    if(!manager || npc_faces_slot<0) return;
    for(int n=0;n<5;++n) {
        char name[40], file[40];
        snprintf(name,sizeof name,"data/game/face1%d",n);
        snprintf(file,sizeof file,"data/face/np%03df%d.png",npc_faces_slot,n);
        void *texture=tag_texture(name);
        if(texture) texture_rename(manager,texture,file);
    }
}
static void __attribute__((thiscall,force_align_arg_pointer)) npc_faces_hook(int side, void *faces, int slot) {
    char file[40];
    npc_faces_retire();
    snprintf(file,sizeof file,"data/face/np%03df0.png",slot);
    npc_faces_slot=tag_texture(file)?slot:0; /* Yami Yugi's when there are none (0x4F80F4) */
    npc_faces_original(side,faces,slot);
    void *app=((void *(*)(void))game_address(0x40a500))(), *manager=app?*(void **)((BYTE *)app+0xbc):NULL;
    for(int n=0;manager && n<5;++n) {
        void *texture=((void **)((BYTE *)faces+0x34+side*0x14))[n];
        snprintf(file,sizeof file,"data/game/face1%d",n);
        if(texture) texture_rename(manager,texture,file);
    }
}
static int npc_faces_install(void) {
    static const BYTE load[6]={0x81,0xec,0x10,0x02,0x00,0x00};
    return yo3_detour(0x4f8080,load,sizeof load,(void *)npc_faces_hook,(void **)&npc_faces_original);
}

#include "tag-faces.h"
/* A duel's partners as it told them (0x5FA), by side, and what is left to draw of them. */
static Yo3TagLooks tag_looks[2];
static unsigned tag_looks_face[2];
/* The picture of a side's person at `place` of tag_who, expression `n`: their rendered face, or our silhouette. */
static const char *tag_person_face(int place, unsigned side, unsigned n, char *out, size_t size) {
    const char *face=tag_who_known && place>=0 && tag_face_there(tag_who.face[place])?tag_face_name(tag_who.face[place],side,n,out,size):NULL;
    if(!face) snprintf(out,size,"%s",YO3_TAG_PERSON_FACE(side));
    return out;
}
/* The picture of a side's partner who is a person. */
static const char *tag_partner_picture(unsigned side, unsigned n, char *out, size_t size);
/* The duel's partner of a side in tag_who: yours is the other of your team, theirs their leader's partner. */
static int tag_partner_place(unsigned side) { return side?3:tag_who.you^1; }
static const char *tag_partner_picture(unsigned side, unsigned n, char *out, size_t size) {
    if(tag_face_there(tag_looks_face[side])) return tag_face_name(tag_looks_face[side],side,n,out,size);
    return tag_person_face(tag_partner_place(side),side,n,out,size);
}

/* 0x4F81D0 with its registers: EBX the face object, EDI the side, EAX the side's current face. */
void tag_redraw_thunk(void *faces, unsigned side, unsigned face);
__asm__(
    ".text\n"
    ".globl _tag_redraw_thunk\n"
    "_tag_redraw_thunk:\n"
    "    pushl %ebx\n"
    "    pushl %esi\n"
    "    pushl %edi\n"
    "    pushl %ebp\n"
    "    movl 20(%esp),%ebx\n"
    "    movl 24(%esp),%edi\n"
    "    movl 28(%esp),%eax\n"
    "    movl _yo3_game_image_base,%ecx\n"
    "    addl $0xf81d0,%ecx\n"
    "    call *%ecx\n"
    "    popl %ebp\n"
    "    popl %edi\n"
    "    popl %esi\n"
    "    popl %ebx\n"
    "    ret\n");
static void tag_redraw(void *faces, unsigned side) {
    tag_redraw_thunk(faces,side,*(unsigned *)((BYTE *)faces+0x5c+side*4));
}

static void tag_log(const char *text) { starter_log(text); }

static void *tag_partner_faces[2][5];
/* Each side's partner: its face value + 1 (the marker's: slot | level << 12), 0 none. */
static unsigned tag_partner_face[2];
#define TAG_SLOT(partner) (((partner)-1)&0xfffu)
#define TAG_LEVEL(partner) ((((partner)-1)>>12)&3u)

/* The strip under a side's portrait (#97, the owner's sketch): the waiting duelist's face and name, side 0 under the
 * left portrait (face then name), side 1 under the right one (name then face). */
/* One AS2 drawing call on `clip` (the drawing API: lineStyle, beginFill, moveTo, lineTo, endFill, clear). */
static void tag_draw(void *movie, const char *clip, const char *method, double a, double b, double c, int count) {
    char path[96]; GfxValue args[3]={gfx_num(a),gfx_num(b),gfx_num(c)};
    snprintf(path,sizeof path,"%s.%s",clip,method);
    gfx_invoke(movie,path,args,(unsigned)count);
}

/* A cut-corner plate like the cockpit's Turn box: near-black inside a beveled silver border. */
static void tag_plate(void *movie, const char *clip, double x, double y, double w, double h) {
    static const double cut=6;
    const double px[8]={x+cut,x+w-cut,x+w,x+w,x+w-cut,x+cut,x,x}, py[8]={y,y,y+cut,y+h-cut,y+h,y+h,y+h-cut,y+cut};
    tag_draw(movie,clip,"lineStyle",3,0x6f7780,100,3);
    tag_draw(movie,clip,"beginFill",0x05080c,100,0,2);
    tag_draw(movie,clip,"moveTo",px[0],py[0],0,2);
    for(int i=1;i<=8;++i) tag_draw(movie,clip,"lineTo",px[i%8],py[i%8],0,2);
    tag_draw(movie,clip,"endFill",0,0,0,0);
    /* The bevel's highlight, just inside. */
    const double in=2.5, ix[8]={x+cut+in*0.4,x+w-cut-in*0.4,x+w-in,x+w-in,x+w-cut-in*0.4,x+cut+in*0.4,x+in,x+in},
        iy[8]={y+in,y+in,y+cut+in*0.4,y+h-cut-in*0.4,y+h-in,y+h-in,y+h-cut-in*0.4,y+cut+in*0.4};
    tag_draw(movie,clip,"lineStyle",1,0xd6dce2,90,3);
    tag_draw(movie,clip,"moveTo",ix[0],iy[0],0,2);
    for(int i=1;i<=8;++i) tag_draw(movie,clip,"lineTo",ix[i%8],iy[i%8],0,2);
}

/* The strip under a side's portrait (#97, the owner's sketch, in the cockpit's own look): the waiting duelist's
 * framed face and their name on a Turn-box plate, side 0 under the left portrait (face then name), side 1 under the
 * right one (name then face), in the game's font ($DefaultFont, gfxfontlib.swf). */
/* The strip in `movie` at x,y: `face` the face's size, `width` the whole strip's (the janken's is larger). */
static void tag_strip_in(void *movie, unsigned side, double x, double y, double face, double width, const char *url, const char *name) {
    if(!movie) return;
    char clip[32], plate[48], path[96], line[300], html[1200]; double v; int made=0;
    snprintf(clip,sizeof clip,"_root.yo3Tag%u",side);
    if(!picture_clip(movie,"_root",clip+6,16200+side,&made)) return;
    /* No room for a plate (width == face): the face alone, framed. */
    const int named=width>face;
    const double gap=4, plate_w=width-face-gap, plate_h=face>=40?28:24, text_max=face>=40?15:13;
    const double face_x=side?width-face:0, plate_x=side?0:face+gap, plate_y=(face-plate_h)/2;
    gfx_set(movie,(snprintf(path,sizeof path,"%s._x",clip),path),gfx_num(x));
    gfx_set(movie,(snprintf(path,sizeof path,"%s._y",clip),path),gfx_num(y));
    snprintf(plate,sizeof plate,"%s.plate",clip);
    if(made) {
        GfxValue make[2]={gfx_text("plate"),gfx_num(0)};
        gfx_invoke(movie,(snprintf(path,sizeof path,"%s.createEmptyMovieClip",clip),path),make,2);
        if(named) tag_plate(movie,plate,plate_x,plate_y,plate_w,plate_h);
    }
    if(made && named) {
        GfxValue field[6]={gfx_text("label"),gfx_num(2),gfx_num(plate_x+4),gfx_num(plate_y+3+(plate_h-24)/2),gfx_num(plate_w-8),gfx_num(plate_h-4)};
        gfx_invoke(movie,(snprintf(path,sizeof path,"%s.createTextField",clip),path),field,6);
        gfx_set(movie,(snprintf(path,sizeof path,"%s.label.html",clip),path),gfx_bool(1));
        gfx_set(movie,(snprintf(path,sizeof path,"%s.label.embedFonts",clip),path),gfx_bool(1));
        gfx_set(movie,(snprintf(path,sizeof path,"%s.label.selectable",clip),path),gfx_bool(0));
    }
    /* The name is a server text, already escaped for HTML (crates/yo3-server/src/duel.rs, text_message). */
    /* The name fits the plate: the size shrinks with its length (Arial's glyphs average about 0.55 of the size),
     * from 13 down to 9. */
    if(named) {
        int size=yo3_tag_name_size(MultiByteToWideChar(CP_UTF8,0,name,-1,NULL,0)-1,plate_w-10,(int)text_max);
        snprintf(html,sizeof html,"<p align=\"center\"><font face=\"$DefaultFont\" size=\"%d\" color=\"#FFFFFF\">%.900s</font></p>",size,name);
        gfx_set(movie,(snprintf(path,sizeof path,"%s.label.htmlText",clip),path),gfx_text(html));
    }
    if(url) {
        GfxValue arg=gfx_text(url);
        gfx_invoke(movie,(snprintf(path,sizeof path,"%s.pic.loadMovie",clip),path),&arg,1);
        gfx_set(movie,(snprintf(path,sizeof path,"%s.pic._x",clip),path),gfx_num(face_x));
        gfx_set(movie,(snprintf(path,sizeof path,"%s.pic._xscale",clip),path),gfx_num(100*face/128));
        gfx_set(movie,(snprintf(path,sizeof path,"%s.pic._yscale",clip),path),gfx_num(100*face/128));
    }
    int label=gfx_number(movie,(snprintf(path,sizeof path,"%s.label._x",clip),path),&v);
    snprintf(line,sizeof line,"[YO3 MOD] tag: strip %u: %.100s, face %.60s (label %d)\r\n",side,name,url?url:"",label);
    tag_log(line);
}
/* The box around the strip's face: a copy of the side's own portrait box (the cockpit's avater0/1, sprite 118 at
 * 197,85 and 901,85: a 128 px frame, the face 110 px inside it, and on its "active" frames the glow setActivePlayer
 * plays for the side whose turn it is), scaled to the face, above it. It glows with its team's turn as the big one does
 * (tag_box_active, from setActivePlayer). */
#define TAG_STRIP_FACE 32.0
static void tag_box(void *movie, unsigned side, double x, double y) {
    char box[24], path[64]; double v;
    snprintf(box,sizeof box,"yo3TagBox%u",side);
    if(!gfx_number(movie,(snprintf(path,sizeof path,"_root.%s._x",box),path),&v)) {
        GfxValue dup[2]={gfx_text(box),gfx_num(16210+side)};
        gfx_invoke(movie,side?"_root.avater1.duplicateMovieClip":"_root.avater0.duplicateMovieClip",dup,2);
        /* The copy starts at its first frame (deactive): the side's own state, as the big box shows it now. */
        double frame=0;
        if(gfx_number(movie,side?"_root.avater1._currentframe":"_root.avater0._currentframe",&frame) && frame>=3) {
            GfxValue label=gfx_text("active");
            gfx_invoke(movie,(snprintf(path,sizeof path,"_root.%s.gotoAndPlay",box),path),&label,1);
        }
    }
    const double scale=TAG_STRIP_FACE/110;
    gfx_set(movie,(snprintf(path,sizeof path,"_root.%s._x",box),path),gfx_num(x-9*scale));
    gfx_set(movie,(snprintf(path,sizeof path,"_root.%s._y",box),path),gfx_num(y-9*scale));
    gfx_set(movie,(snprintf(path,sizeof path,"_root.%s._xscale",box),path),gfx_num(100*scale));
    gfx_set(movie,(snprintf(path,sizeof path,"_root.%s._yscale",box),path),gfx_num(100*scale));
}
/* setActivePlayer(player) on the cockpit: the strips' boxes stay unlit (the waiting partner doesn't glow with the
 * side's portrait, the owner's call 2026-12-11), whoever plays. */
static void tag_box_active(void *movie, unsigned player) {
    (void)player;
    if(!movie || movie!=tag_cockpit_movie) return;
    for(unsigned side=0;side<2;++side) {
        char path[48]; double v;
        snprintf(path,sizeof path,"_root.yo3TagBox%u._x",side);
        if(!gfx_number(movie,path,&v)) continue;
        GfxValue label=gfx_text("deactive");
        snprintf(path,sizeof path,"_root.yo3TagBox%u.gotoAndPlay",side);
        gfx_invoke(movie,path,&label,1);
    }
}
/* The cockpit's strip: the waiting duelist's face in a copy of the side's portrait box, under the side's 110x110 portrait
 * (at 206,94 and 910,94) at its outer edge, where the game's "Now Thinking" is (y 208 to 237): a tag duel shows a small
 * bubble beside the head instead (tag_think). No name: the one at the top of the cockpit (playerName0/1) is whoever
 * plays now. */
static void tag_strip(unsigned side, const char *url, const char *name) {
    const double x=side?987:202, y=212;
    tag_strip_in(tag_cockpit_movie,side,x,y,TAG_STRIP_FACE,TAG_STRIP_FACE,url,name);
    tag_box(tag_cockpit_movie,side,x,y);
}

/* The thinking bubble (flash/tag-think), put on the cockpit once a duel; `partner`: your side's partner plays now. */
static int card_tags_language_now(void);
static const char *card_tags_file(const char *name, const unsigned char *bytes, unsigned size, char *path, size_t cap, int *tried);
static const char *tag_think_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("tag-think", yo3_tag_think_swf, sizeof yo3_tag_think_swf, path, sizeof path, &tried);
}
static void tag_think(int side, int partner) {
    void *movie=tag_cockpit_movie; double v;
    if(!movie) return;
    if(!gfx_number(movie,"_root.yo3TagThink._x",&v)) {
        const char *file=tag_think_file();
        if(!file) return;
        GfxValue make[2]={gfx_text("yo3TagThink"),gfx_num(16220)}, load=gfx_text(file);
        gfx_invoke(movie,"_root.createEmptyMovieClip",make,2);
        gfx_invoke(movie,"_root.yo3TagThink.loadMovie",&load,1);
    }
    /* On the cockpit itself: a movie still loading would lose its own variables. */
    if(!side) gfx_set(movie,"_root.yo3PartnerPlays",gfx_bool(partner));
}

static int tag_name(unsigned slot, char *out, int size) {
    return slot && slot<=YO3_TEXT_SLOTS && WideCharToMultiByte(CP_UTF8,0,dialog_texts[slot-1],-1,out,size,NULL,NULL);
}

/* new effect::CutinForNPC(device, flag) with EDI the character's slot, as the duel (0x50F536: flag 0, the body loaded
 * now) and Kaiba Corporation (0x4BD22F: slot 0, flag 1, the character set later) make theirs: stdcall, ret 0xC. */
void *tag_cutin_new_thunk(void *mem, void *device, int slot, int flag);
__asm__(
    ".text\n"
    ".globl _tag_cutin_new_thunk\n"
    "_tag_cutin_new_thunk:\n"
    "    pushl %ebx\n"
    "    pushl %esi\n"
    "    pushl %edi\n"
    "    pushl %ebp\n"
    "    movl 28(%esp),%edi\n"
    "    pushl 32(%esp)\n"
    "    pushl 28(%esp)\n"
    "    pushl 28(%esp)\n"
    "    movl _yo3_game_image_base,%ecx\n"
    "    addl $0xe3b90,%ecx\n"
    "    call *%ecx\n"
    "    popl %ebp\n"
    "    popl %edi\n"
    "    popl %esi\n"
    "    popl %ebx\n"
    "    ret\n");

/* The duel's turn cut-ins (docs/client-internals.md, "The duel's cut-ins"). DuelManager (component 0xFFFFD8FD, vtable
 * 0x7B317C) makes a model a side in its setup task 0x50F450 from the duel's player blocks (0x408 bytes a side: +0x400 the
 * NPC id, 0 for you; +0x3C4 the name; +0x44 thirty speech strings 0x1C apart), an effect::CutinForAvatar for you and an
 * effect::CutinForNPC for an NPC, adds each as its child (vtable +0x38, key = side) and keeps them at +0x7C/+0x80; the duel
 * scene copies those two pointers into DuelCutin's +0x7C/+0x80 once (0x51382B). A cut-in is set up by 0x505EA0 (stdcall,
 * DuelCutin; +0x34 the side, +0x38 the situation), which reads everything of the speaker then and there: the line
 * block+0x44+0x1C*situation, the NPC id for the background (cutin_bg_npc%02d) and the model [+0x7C+4*side] it hands
 * to the queued task (+0x84). So a tag partner speaks by being, during that one call, the side's speaker: their model,
 * id, name and line in place, everything put back right after (the queued task keeps what the call took). */

/* The game's std::wstring (MSVC: +4 the text, inline while the capacity at +0x18 is under 8; +0x14 the length) and its
 * assignment from a C string (the msvcp import at 0x758354, as 0x50600B uses it). */
static const wchar_t *tag_wstr(BYTE *s) { return *(unsigned *)(s+0x18)>=8 ? *(const wchar_t **)(s+4) : (const wchar_t *)(s+4); }
static void tag_wstr_set(BYTE *s, const wchar_t *text) {
    ((void (__attribute__((thiscall)) *)(void *,const wchar_t *))*(void **)game_address(0x758354))(s,text);
}
/* A UI text as the block loader takes an NPC's (0x51C4F0: 0x51E6C0, stdcall (table, id), the text object's +0xC table,
 * else its +0x10 when empty), or an empty string. */
static const wchar_t *tag_ui_text(unsigned id) {
    BYTE *texts=(BYTE *)game_address(0x82eba0);
    typedef const wchar_t *(__attribute__((stdcall)) *Lookup)(void *,unsigned);
    const wchar_t *t=((Lookup)game_address(0x51e6c0))(*(void **)(texts+0xc),id);
    if(!t || !t[0]) t=((Lookup)game_address(0x51e6c0))(*(void **)(texts+0x10),id);
    return t?t:L"";
}

/* Who speaks for each side now (the tag marker's swaps): the partner's NPC id while they play, else 0 (the side's own). */
static int tag_speaker_id[2];
/* Each side's partner's model (0 yours, 1 the computer's): made in DuelManager's setup with the side models, the same way (the
 * ctor 0x4E3B90 with EDI the slot; any slot, as the DLL lifts the constructor's limit of 25 for custom NPCs, card-profile.h),
 * added as its child under keys of ours (0x5F2 + side; a key in use would add nothing and the model would never tick) and
 * started once hidden (+0x58 (0x12, 0, 0, 0), as Kaiba Corporation's scene starts its own) so its body loads before its
 * first cut-in. The partners are the Tag Duel Hall's team (tag-hall.h). */
static unsigned tag_hall_partner_id[2];
/* A replay's partners by side, from its NPC block (npc-duel-log.h, npc_block_load), used once by the next setup. */
static unsigned tag_replay_partner[2];
static BYTE *tag_duel_partner[2];
/* The model whose cut-in started last (the models' +0x58, tag_cutin_note): the one performing. */
static BYTE *tag_performing;
static void (__attribute__((thiscall)) *tag_setup_original)(void *);
/* Where an idle partner waits: out of every cut-in's view. The duel's cut-ins draw every model of DuelManager's scene
 * whatever its state (tag-hall.h learnt the same of the Kaiba Corporation model), so a partner made in the setup stood
 * in its first posture behind each leader's cut-in, stiff beside the leader's moving model (live, 2026-12-18: Joey
 * behind Kaiba's every cut-in); the stock models hide themselves between cut-ins, ours has to be put away. */
static const float tag_duel_far[3]={100000.0f,0.0f,0.0f}, tag_duel_home[3]={0.0f,0.0f,0.0f};
static void tag_partner_put(BYTE *model, const float *at) {
    int *node=model?*(int **)(model+0x90):NULL;
    if(node) ((void (__attribute__((thiscall)) *)(void *,const float *))(*(DWORD **)node)[0x70/4])(node,at);
}
/* A partner model's update (+0xD0, the game's own 0x4E4180 first): while it is not performing it is put away. */
static int __attribute__((thiscall,force_align_arg_pointer)) tag_duel_partner_update(void *self) {
    int r=((int (__attribute__((thiscall)) *)(void *))game_address(0x4e4180))(self);
    if((BYTE *)self!=tag_performing) tag_partner_put(self,tag_duel_far);
    return r;
}
/* A replay: the duel engine (0x82D2C0) +0 is 1 (duel-observer.h). */
static int tag_replaying(void) {
    BYTE *engine=*(BYTE **)game_address(0x82d2c0);
    return engine && engine[0]==1;
}
/* Side `side`'s partner's cut-in model, NPC `id`, made and added to DuelManager `manager` as its setup makes the sides'. */
static void tag_partner_make(BYTE *manager, int side, unsigned id) {
    BYTE *app=((BYTE *(*)(void))game_address(0x40a500))();
    void *mem=app && id>=120 ? ((void *(__attribute__((cdecl)) *)(unsigned))game_address(0x6d67c4))(0xf4) : NULL;
    if(!mem) return;
    BYTE *model=tag_cutin_new_thunk(mem,*(void **)(app+0xc8),(int)(id-120)/3,0);
    ((void (__attribute__((thiscall)) *)(void *,void *,int))(*(DWORD **)manager)[0x38/4])(manager,model,0x5f2+side);
    ((unsigned (__attribute__((thiscall)) *)(void *,int,int,int,int))(*(DWORD **)model)[0x58/4])(model,0x12,0,0,0);
    *(void **)(model+0xd0)=(void *)tag_duel_partner_update;
    tag_duel_partner[side]=model;
    char line[120];
    snprintf(line,sizeof line,"[YO3 MOD] tag: side %d's partner's cut-in model (npc %u) made\r\n",side,id);
    tag_log(line);
}
static void __attribute__((thiscall,force_align_arg_pointer)) tag_setup_hook(BYTE *manager) {
    int state=*(int *)(manager+0xbc);
    tag_setup_original(manager);
    if(state!=0 || *(int *)(manager+0xbc)!=1) return;
    tag_speaker_id[0]=tag_speaker_id[1]=0;
    tag_duel_partner[0]=tag_duel_partner[1]=NULL;
    tag_performing=NULL;
    /* A replay's partners are its own (its NPC block's), never the Hall's team. */
    int replay=tag_replaying();
    for(int side=0;side<2;++side) tag_partner_make(manager,side,replay?tag_replay_partner[side]:tag_hall_partner_id[side]);
    tag_replay_partner[0]=tag_replay_partner[1]=0;
}

/* 0x505EA0 wrapped: while a side's partner plays, the partner is that side's speaker for the call. On your side the block
 * is your own player block, read elsewhere too (+0x400 at 0x501F63 and 0x4F818D; its name as "@@s" in the opponent's
 * lines): set only during the call, like everything else here. */
static int (__attribute__((stdcall)) *tag_cutin_original)(void *);
static int __attribute__((stdcall,force_align_arg_pointer)) tag_cutin_hook(BYTE *cutin) {
    int side=*(int *)(cutin+0x34)&1, situation=*(int *)(cutin+0x38);
    int id=tag_speaker_id[side];
    BYTE *blocks=*(BYTE **)(cutin+0x70), *partner=tag_duel_partner[side];
    /* A partner without a model (a person, or a computer's seat in a tag duel among people): no cut-in, as when the
     * frequency option skips one (0x505EA0 returns 0 at 0x50612D), rather than the leader speaking for them. */
    if(id==YO3_TAG_SILENT || (id>=120 && !partner)) return 0;
    if(id<120 || !partner || !blocks || situation<0 || situation>=30) return tag_cutin_original(cutin);
    BYTE *block=blocks+side*0x408, *line=block+0x44+situation*0x1c, *name=block+0x3c4;
    BYTE **model=(BYTE **)(cutin+0x7c+side*4);
    static wchar_t saved_line[512], saved_name[64];
    wcsncpy(saved_line,tag_wstr(line),511); saved_line[511]=0;
    wcsncpy(saved_name,tag_wstr(name),63); saved_name[63]=0;
    int saved_id=*(int *)(block+0x400);
    BYTE *saved_model=*model;
    /* The partner's own: the NPC loader's rule (0x51C4F0): lines (id + 500) * 100 + n, name 21000 + 2 * slot. */
    *(int *)(block+0x400)=id;
    tag_wstr_set(line,tag_ui_text((unsigned)(id+500)*100+(unsigned)situation));
    tag_wstr_set(name,tag_ui_text(21000+2*(unsigned)((id-120)/3)));
    *model=partner;
    int r=tag_cutin_original(cutin);
    *model=saved_model;
    *(int *)(block+0x400)=saved_id;
    tag_wstr_set(line,saved_line);
    tag_wstr_set(name,saved_name);
    char log[200];
    snprintf(log,sizeof log,"[YO3 MOD] tag: cut-in side %d situation %d by the partner (npc %d, model state %d, played %d)\r\n",
        side,situation,id,*(int *)(partner+0x74),r);
    tag_log(log);
    return r;
}

/* Each cut-in as it starts (the models' +0x58, shared by both classes: 0x4E2B90 the avatar's, 0x4E3D00 an NPC's; the
 * motion's index, its variant, a card, a flag), logged during a tag duel with whose model it is: which character and motion
 * a turn's cut-in plays, without watching (tools/client/cutins.py). */
typedef unsigned (__attribute__((thiscall)) *TagCutinStart)(void *,int,int,int,int);
static TagCutinStart tag_start_avatar, tag_start_npc;
static void tag_cutin_note(BYTE *model, int motion) {
    if(!tag_duel_partner[0] && !tag_duel_partner[1]) return;
    int npc=*(void **)model==game_address(0x7af694);
    const char *whose=model==tag_duel_partner[1]?"the computer partner's":model==tag_duel_partner[0]?"your partner's":npc?"an NPC's":"your avatar's";
    char line[200];
    snprintf(line,sizeof line,"[YO3 MOD] tag: cut-in %s model (character %d) motion %d\r\n",whose,npc?*(int *)(model+0xe4):-1,motion);
    tag_log(line);
    /* Whoever performs is in view, the partners that do not are put away (tag_duel_partner_update keeps them there). */
    tag_performing=model;
    for(int side=0;side<2;++side) if(model==tag_duel_partner[side]) tag_partner_put(model,tag_duel_home);
}
static unsigned __attribute__((thiscall)) tag_start_avatar_hook(void *self,int a,int b,int c,int d) {
    tag_cutin_note(self,a);
    return tag_start_avatar(self,a,b,c,d);
}
static unsigned __attribute__((thiscall)) tag_start_npc_hook(void *self,int a,int b,int c,int d) {
    tag_cutin_note(self,a);
    return tag_start_npc(self,a,b,c,d);
}
static void tag_cutin_install(void) {
    /* 0x50F450 starts push -1, push 0x74A6F1 (its exception handler: an absolute address, relocated with the image). */
    BYTE setup[7]={0x6a,0xff,0x68};
    DWORD handler=(DWORD)(uintptr_t)game_address(0x74a6f1);
    memcpy(setup+3,&handler,4);
    static const BYTE cutin[]={0x55,0x8b,0xec,0x83,0xe4,0xf8};
    int a=yo3_detour(0x50f450,setup,sizeof setup,(void *)tag_setup_hook,(void **)&tag_setup_original);
    int b=yo3_detour(0x505ea0,cutin,sizeof cutin,(void *)tag_cutin_hook,(void **)&tag_cutin_original);
    char line[96]; snprintf(line,sizeof line,"[YO3 MOD] tag: cut-in hooks %s, %s\r\n",a?"setup":"no setup",b?"cut-in":"no cut-in");
    tag_log(line);
    if(!npc_faces_install()) tag_log("[YO3 MOD] tag: unknown face loader; the last duel's NPC may show in the janken\r\n");
    static const DWORD tables[2]={0x7af394,0x7af694}, wanted[2]={0x4e2b90,0x4e3d00};
    TagCutinStart *saved[2]={&tag_start_avatar,&tag_start_npc};
    void *hooks[2]={(void *)tag_start_avatar_hook,(void *)tag_start_npc_hook};
    for(int i=0;i<2;++i) {
        DWORD *slot=(DWORD *)game_address(tables[i]+0x58), old;
        if(*slot!=(DWORD)(uintptr_t)game_address(wanted[i])) continue;
        *saved[i]=(TagCutinStart)(uintptr_t)*slot;
        if(VirtualProtect(slot,4,PAGE_READWRITE,&old)) { *slot=(DWORD)(uintptr_t)hooks[i]; VirtualProtect(slot,4,old,&old); }
    }
}

/* A replay's partners by name (0x5F9): the server's texts aren't kept in its log. */
static char tag_replay_names[2][YO3_TAG_NAME];
/* Each side's last 0x5F2, shown again once its partner's face is there. */
static uint32_t tag_told[2][4];
static int tag_told_silhouette[2];
/* What the last duel's commands left is not this one's. */
static void tag_scene(void *scene) {
    if(tag_faces_scene==scene) return;
    memset(tag_saved,0,sizeof tag_saved); memset(tag_partner_face,0,sizeof tag_partner_face); memset(tag_replay_names,0,sizeof tag_replay_names);
    memset(tag_looks,0,sizeof tag_looks); memset(tag_looks_face,0,sizeof tag_looks_face); memset(tag_told,0,sizeof tag_told);
    tag_faces_scene=scene;
}
/* The duel's scene goes (duel-end.h): the next one's may lie at the same address, and would keep this one's faces. */
static void tag_scene_forget(void) {
    tag_faces_scene=NULL;
    memset(tag_told_silhouette,0,sizeof tag_told_silhouette);
    tag_speaker_id[0]=tag_speaker_id[1]=0;
}
void tag_name_command(const uint32_t *params, void *scene) {
    tag_scene(scene);
    unsigned words[3]={params[1],params[2],params[3]};
    yo3_tag_name_part(tag_replay_names[params[0]&1],params[0]>>8,words);
}

void npc_chat_partner_tab(void *scene); /* npc-chat.h: the partners' chat tab */
void npc_chat_opponents(void *scene);   /* npc-chat.h: the Opponent tab for two */
void tag_duel_command(const uint32_t *params, void *scene) {
    char line[400], name[YO3_TEXT_UNITS*3];
    if(tag_partner_end_hook) tag_partner_end_hook();
    unsigned side=params[0]&1, face=params[1], slot=params[2], wait_slot=params[3]&0xffff, partner=params[3]>>16;
    tag_scene(scene);
    memcpy(tag_told[side],params,sizeof tag_told[side]);
    if(face&YO3_TAG_HIDDEN) tag_hand_open(side,0);
    BYTE *cockpit=*(BYTE **)((BYTE *)scene+0x8c);
    BYTE *duel=cockpit?*(BYTE **)(cockpit+0x38):NULL;
    BYTE *faces=duel?*(BYTE **)(duel+0xb8):NULL;
    if(!faces) { tag_log("[YO3 MOD] tag: no face object\r\n"); return; }
    void **set=(void **)(faces+0x34+side*5*4);
    if(!tag_saved[side]) { memcpy(tag_own_faces[side],set,sizeof tag_own_faces[side]); tag_saved[side]=1; }
    if(partner && tag_partner_face[side]!=partner) {
        tag_partner_face[side]=partner;
        for(int i=0;i<5;++i) {
            /* On the player's side the mirrored face (the launcher's `r` copy), looking right at the opponents. */
            char path[64]; snprintf(path,sizeof path,side?"data/face/np%03uf%d.png":"data/face/np%03uf%dr.png",TAG_SLOT(partner),i);
            if(TAG_SLOT(partner)==YO3_TAG_PERSON) tag_partner_picture(side,(unsigned)i,path,sizeof path);
            void *t=tag_texture(path);
            if(!t && !side) { snprintf(path,sizeof path,"data/face/np%03uf%d.png",TAG_SLOT(partner),i); t=tag_texture(path); }
            tag_partner_faces[side][i]=t?t:tag_own_faces[side][i];
        }
    }
    if(tag_partner_face[0]) npc_chat_partner_tab(scene); /* none for a lone duelist against two */
    if(tag_partner_face[1]) npc_chat_opponents(scene);
    /* A replay has no names (the server's texts aren't kept in its log) and no partner models from the setup: the names
     * are the game's own (the side's player block: +0x3C4 the name, +0x400 the NPC id or 0; a partner's comes before (0x5F9), or in
     * a log from before that from its UI text, 21000 + 2 * slot, as the NPC loader 0x51C4F0 takes it). Its partners' models come from its NPC block, made with the
     * duel's (tag_setup_hook): one made later, at a 0x5F2, started its first motion and never finished it (live). */
    int replay=tag_replaying();
    /* The duel's player blocks (0x46D820: the singleton *0x82D2BC, 0x408 bytes a side, as the faces' loader 0x4F8180 reads them). */
    BYTE *blocks=replay?*(BYTE **)game_address(0x82d2bc):NULL;
    BYTE *block=blocks?blocks+side*0x408:NULL;
    /* Live, the other side's NPC id is the same block's (MainGamen +0x808): none against a person. */
    BYTE *main_gamen=*(BYTE **)game_address(0x82d2bc);
    int leader_npc=yo3_tag_npc_slot(block?*(int *)(block+0x400):side==1 && main_gamen?*(int *)(main_gamen+0x808):0);
    char leader[YO3_TEXT_UNITS*3]="", partner_name[YO3_TEXT_UNITS*3]="";
    if(block) WideCharToMultiByte(CP_UTF8,0,tag_wstr(block+0x3c4),-1,leader,sizeof leader,NULL,NULL);
    if(replay && tag_replay_names[side][0]) snprintf(partner_name,sizeof partner_name,"%s",tag_replay_names[side]);
    else if(replay && tag_partner_face[side])
        WideCharToMultiByte(CP_UTF8,0,tag_ui_text(21000+2*TAG_SLOT(tag_partner_face[side])),-1,partner_name,sizeof partner_name,NULL,NULL);
    int partner_plays=(face&YO3_TAG_NPC)!=0 && tag_partner_face[side];
    if(tag_partner_face[side]) {
        tag_speaker_id[side]=!partner_plays ? 0 : TAG_SLOT(tag_partner_face[side])==YO3_TAG_PERSON ? YO3_TAG_SILENT : (int)(120+3*TAG_SLOT(tag_partner_face[side])+TAG_LEVEL(tag_partner_face[side]));
        snprintf(line,sizeof line,"[YO3 MOD] tag: side %u cut-in the %s's (npc %d)\r\n",side,partner_plays?"partner":"leader",tag_speaker_id[side]);
        tag_log(line);
    }
    void **wanted=partner_plays?tag_partner_faces[side]:tag_own_faces[side];
    /* The portrait's sprite (+0x2C + side * 4) may not be made yet at the duel's opening: 0x4F81D0 reads it unchecked. */
    if(memcmp(set,wanted,sizeof tag_own_faces[side])) {
        memcpy(set,wanted,sizeof tag_own_faces[side]);
        /* At the opening the sprite draws from the set when it is made; after that it is redrawn here. */
        if(*(void **)(faces+0x2c+side*4)) tag_redraw(faces,side);
    }
    if(replay) snprintf(name,sizeof name,"%s",partner_plays?partner_name:leader);
    if((replay ? name[0]!=0 : tag_name(slot,name,sizeof name)) && tag_cockpit_movie) {
        char path[32]; snprintf(path,sizeof path,"_root.playerName%u",side);
        gfx_set(tag_cockpit_movie,path,gfx_text(name));
        /* The flag beside it is whoever plays' too: the game's setPlayerInfo gave it once, for the side's block (0x501F40). */
        yo3_tag_plain(name);
        int at=tag_who_known && !replay ? yo3_tag_place(&tag_who,(int)side,name) : -1;
        if(at>=0 && tag_who.flag[at]) {
            GfxValue flag=gfx_num(tag_who.flag[at]);
            gfx_invoke(tag_cockpit_movie,side?"_root.cockpit1.countryFlag.setImage":"_root.cockpit0.countryFlag.setImage",&flag,1);
        }
    }
    if(replay) snprintf(name,sizeof name,"%s",partner_plays?leader:partner_name);
    if(replay ? name[0]!=0 : tag_name(wait_slot,name,sizeof name)) {
        /* Flash's img:// finds the game's textures by the names it loaded or registered them under: the partner's file,
         * the player's own `game/face0<n>` (0x4F7FC0), an NPC leader's file, loaded here: the game renames the ones it loads to
         * `data/game/face1<n>` (0x4F8080), a name the last duel's NPC still has too (Dartz shown as Yami Yugi, 2026-12-28). */
        char url[80], person[64];
        if(!partner_plays && TAG_SLOT(tag_partner_face[side])==YO3_TAG_PERSON)
            snprintf(url,sizeof url,"img://%s",tag_partner_picture(side,0,person,sizeof person));
        else if(!partner_plays) snprintf(url,sizeof url,side?"img://data/face/np%03uf0.png":"img://data/face/np%03uf0r.png",TAG_SLOT(tag_partner_face[side]));
        else if(leader_npc>=0) {
            snprintf(url,sizeof url,"img://data/face/np%03df0.png",leader_npc);
            if(!tag_texture(url+6)) snprintf(url,sizeof url,"img://data/game/face10");
        }
        else snprintf(url,sizeof url,"img://game/face%u0",side);
        tag_strip(side,tag_partner_face[side]||partner_plays?url:NULL,name);
    }
    tag_told_silhouette[side]=tag_looks_face[side] && !tag_face_there(tag_looks_face[side]);
    tag_think((int)side,partner_plays);
    snprintf(line,sizeof line,"[YO3 MOD] tag: side %u %s plays\r\n",side,partner_plays?"the partner":"the leader");
    tag_log(line);
}
/* pile-look.h: a title for this side's Extra Deck while it is the partner's, as a duel prompt id, or 0 for the game's own.
 * It takes the server's last text slot: the list reads its title as it opens. */
static int pile_look_partner_title(void) {
    if(tag_faces_scene!=pile_look.scene || !tag_partner_face[0] || !(tag_told[0][1]&YO3_TAG_NPC) || !tag_who_known) return 0;
    char title[600], name[YO3_TAG_NAME];
    snprintf(name,sizeof name,"%s",tag_who.name[tag_partner_place(0)]);
    yo3_tag_plain(name);
    if(!name[0]) return 0;
    yo3_partner_extra_title(card_tags_language_now(),name,title,sizeof title);
    return MultiByteToWideChar(CP_UTF8,0,title,-1,dialog_texts[YO3_TEXT_SLOTS-1],YO3_TEXT_UNITS)?(int)(YO3_TEXT_IDS+YO3_TEXT_SLOTS-1):0;
}
void tag_avatar_command(const uint32_t *params, void *scene) {
    tag_scene(scene);
    unsigned side=params[0]&1, words[3]={params[1],params[2],params[3]}, count; unsigned short looks[YO3_TAG_AVATAR];
    if(yo3_tag_avatar_part(&tag_looks[side],params[0],words)) tag_looks_face[side]=yo3_tag_avatar(tag_looks[side].hex,looks,&count);
}
/* Each duel scene update (duel-observer.h): the partners' faces, one at a time, each shown as soon as it is there. */
void tag_faces_frame(void *scene) {
    if(tag_faces_scene!=scene || !(tag_looks_face[0]|tag_looks_face[1])) return;
    tag_faces_poll();
    for(unsigned side=0;side<2;++side) {
        if(tag_told_silhouette[side] && tag_face_there(tag_looks_face[side])) {
            uint32_t again[4]; memcpy(again,tag_told[side],sizeof again);
            tag_partner_face[side]=0; /* its pictures are taken again */
            tag_duel_command(again,scene);
        }
        unsigned short looks[YO3_TAG_AVATAR]; unsigned count;
        if(tag_faces_ready && !tag_face_rendering && tag_face_due(tag_looks_face[side]) && yo3_tag_avatar(tag_looks[side].hex,looks,&count))
            tag_face_start(tag_looks_face[side],looks,count);
    }
}
#endif
