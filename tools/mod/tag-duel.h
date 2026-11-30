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
#define YO3_TAG_NPC 0x10000u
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
static unsigned tag_partner_face[2];

/* The strip under a side's portrait (#97, the owner's sketch): the waiting duelist's face and name, side 0 under the
 * left portrait (face then name), side 1 under the right one (name then face). */
static void tag_strip(unsigned side, const char *url, const char *name) {
    void *movie=tag_cockpit_movie;
    if(!movie) return;
    char clip[32], path[96], line[300]; double v; int made=0;
    snprintf(clip,sizeof clip,"_root.yo3Tag%u",side);
    if(!picture_clip(movie,"_root",clip+6,16200+side,&made)) return;
    double x=side?905:200, y=210, face=40, width=116;
    gfx_set(movie,(snprintf(path,sizeof path,"%s._x",clip),path),gfx_num(x));
    gfx_set(movie,(snprintf(path,sizeof path,"%s._y",clip),path),gfx_num(y));
    if(made) {
        GfxValue field[6]={gfx_text("label"),gfx_num(2),gfx_num(side?0:face+2),gfx_num(8),gfx_num(width-face-2),gfx_num(24)};
        gfx_invoke(movie,(snprintf(path,sizeof path,"%s.createTextField",clip),path),field,6);
        gfx_set(movie,(snprintf(path,sizeof path,"%s.label.background",clip),path),gfx_bool(1));
        gfx_set(movie,(snprintf(path,sizeof path,"%s.label.backgroundColor",clip),path),gfx_num(0));
        gfx_set(movie,(snprintf(path,sizeof path,"%s.label.textColor",clip),path),gfx_num(0xffffff));
        gfx_set(movie,(snprintf(path,sizeof path,"%s.label.selectable",clip),path),gfx_bool(0));
    }
    gfx_set(movie,(snprintf(path,sizeof path,"%s.label.text",clip),path),gfx_text(name));
    if(url) {
        GfxValue arg=gfx_text(url);
        gfx_invoke(movie,(snprintf(path,sizeof path,"%s.pic.loadMovie",clip),path),&arg,1);
        gfx_set(movie,(snprintf(path,sizeof path,"%s.pic._x",clip),path),gfx_num(side?width-face:0));
        gfx_set(movie,(snprintf(path,sizeof path,"%s.pic._xscale",clip),path),gfx_num(100*face/128));
        gfx_set(movie,(snprintf(path,sizeof path,"%s.pic._yscale",clip),path),gfx_num(100*face/128));
    }
    int label=gfx_number(movie,(snprintf(path,sizeof path,"%s.label._x",clip),path),&v);
    snprintf(line,sizeof line,"[YO3 MOD] tag: strip %u: %.100s, face %.60s (label %d)\r\n",side,name,url?url:"",label);
    tag_log(line);
}

static int tag_name(unsigned slot, char *out, int size) {
    return slot && slot<=YO3_TEXT_SLOTS && WideCharToMultiByte(CP_UTF8,0,dialog_texts[slot-1],-1,out,size,NULL,NULL);
}

void tag_duel_command(const uint32_t *params, void *scene) {
    char line[400], name[YO3_TEXT_UNITS*3];
    unsigned side=params[0]&1, face=params[1], slot=params[2], wait_slot=params[3]&0xffff, partner=params[3]>>16;
    if(tag_faces_scene!=scene) { memset(tag_saved,0,sizeof tag_saved); memset(tag_partner_face,0,sizeof tag_partner_face); tag_faces_scene=scene; }
    BYTE *cockpit=*(BYTE **)((BYTE *)scene+0x8c);
    BYTE *duel=cockpit?*(BYTE **)(cockpit+0x38):NULL;
    BYTE *faces=duel?*(BYTE **)(duel+0xb8):NULL;
    if(!faces) { tag_log("[YO3 MOD] tag: no face object\r\n"); return; }
    void **set=(void **)(faces+0x34+side*5*4);
    if(!tag_saved[side]) { memcpy(tag_own_faces[side],set,sizeof tag_own_faces[side]); tag_saved[side]=1; }
    if(partner && tag_partner_face[side]!=partner) {
        tag_partner_face[side]=partner;
        for(int i=0;i<5;++i) {
            char path[64]; snprintf(path,sizeof path,"data/face/np%03uf%d.png",partner-1,i);
            void *t=tag_texture(path);
            tag_partner_faces[side][i]=t?t:tag_own_faces[side][i];
        }
    }
    int partner_plays=(face&YO3_TAG_NPC)!=0 && tag_partner_face[side];
    void **wanted=partner_plays?tag_partner_faces[side]:tag_own_faces[side];
    /* The portrait's sprite (+0x2C + side * 4) may not be made yet at the duel's opening: 0x4F81D0 reads it unchecked. */
    if(memcmp(set,wanted,sizeof tag_own_faces[side]) && *(void **)(faces+0x2c+side*4)) {
        memcpy(set,wanted,sizeof tag_own_faces[side]);
        tag_redraw(faces,side);
    }
    if(tag_name(slot,name,sizeof name) && tag_cockpit_movie) {
        char path[32]; snprintf(path,sizeof path,"_root.playerName%u",side);
        gfx_set(tag_cockpit_movie,path,gfx_text(name));
    }
    if(tag_name(wait_slot,name,sizeof name)) {
        /* Flash's img:// finds the game's textures by the names it loaded or registered them under: the partner's file,
         * an NPC leader's `data/game/face1<n>` (0x4F8080), the player's own `game/face0<n>` (0x4F7FC0). */
        char url[64];
        if(!partner_plays) snprintf(url,sizeof url,"img://data/face/np%03uf0.png",tag_partner_face[side]-1);
        else if(side) snprintf(url,sizeof url,"img://data/game/face10");
        else snprintf(url,sizeof url,"img://game/face00");
        tag_strip(side,tag_partner_face[side]||partner_plays?url:NULL,name);
    }
    snprintf(line,sizeof line,"[YO3 MOD] tag: side %u %s plays\r\n",side,partner_plays?"the partner":"the leader");
    tag_log(line);
}
#endif
