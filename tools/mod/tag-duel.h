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
/* Whether Kaiba Corporation's two opponents are speaking (tag-hall.h places their models for that) rather than in the
 * duel's cut-ins: the janken (tag-hall.h), or else a tag duel's first 0x5F2, ends the talk. */
static int tag_partner_talking;
static void (*tag_partner_end_hook)(void);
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

/* A frame like the big portrait's: the side's colour (light cyan for the player's side, pink for the opponent's) with
 * a paler line inside. */
static void tag_frame(void *movie, const char *clip, double x, double y, double size, unsigned side) {
    const double outer=side?0xe8707e:0x7fd0f4, inner=side?0xffc4cb:0xd2f1ff;
    for(int k=0;k<2;++k) {
        double d=k?0.5:-1.5, c=k?inner:outer;
        tag_draw(movie,clip,"lineStyle",k?1:3,c,100,3);
        tag_draw(movie,clip,"moveTo",x+d,y+d,0,2);
        tag_draw(movie,clip,"lineTo",x+size-d,y+d,0,2);
        tag_draw(movie,clip,"lineTo",x+size-d,y+size-d,0,2);
        tag_draw(movie,clip,"lineTo",x+d,y+size-d,0,2);
        tag_draw(movie,clip,"lineTo",x+d,y+d,0,2);
    }
}

/* The strip under a side's portrait (#97, the owner's sketch, in the cockpit's own look): the waiting duelist's
 * framed face and their name on a Turn-box plate, side 0 under the left portrait (face then name), side 1 under the
 * right one (name then face), in the game's font ($DefaultFont, gfxfontlib.swf). */
static void tag_strip(unsigned side, const char *url, const char *name) {
    void *movie=tag_cockpit_movie;
    if(!movie) return;
    char clip[32], plate[48], path[96], line[300], html[1200]; double v; int made=0;
    snprintf(clip,sizeof clip,"_root.yo3Tag%u",side);
    if(!picture_clip(movie,"_root",clip+6,16200+side,&made)) return;
    const double x=side?903:202, y=212, face=32, gap=4, width=116, plate_w=width-face-gap, plate_h=24;
    const double face_x=side?width-face:0, plate_x=side?0:face+gap, plate_y=(face-plate_h)/2;
    gfx_set(movie,(snprintf(path,sizeof path,"%s._x",clip),path),gfx_num(x));
    gfx_set(movie,(snprintf(path,sizeof path,"%s._y",clip),path),gfx_num(y));
    snprintf(plate,sizeof plate,"%s.plate",clip);
    if(made) {
        GfxValue make[2]={gfx_text("plate"),gfx_num(0)};
        gfx_invoke(movie,(snprintf(path,sizeof path,"%s.createEmptyMovieClip",clip),path),make,2);
        tag_plate(movie,plate,plate_x,plate_y,plate_w,plate_h);
        tag_frame(movie,plate,face_x,0,face,side);
        GfxValue field[6]={gfx_text("label"),gfx_num(2),gfx_num(plate_x+4),gfx_num(plate_y+3),gfx_num(plate_w-8),gfx_num(plate_h-4)};
        gfx_invoke(movie,(snprintf(path,sizeof path,"%s.createTextField",clip),path),field,6);
        gfx_set(movie,(snprintf(path,sizeof path,"%s.label.html",clip),path),gfx_bool(1));
        gfx_set(movie,(snprintf(path,sizeof path,"%s.label.embedFonts",clip),path),gfx_bool(1));
        gfx_set(movie,(snprintf(path,sizeof path,"%s.label.selectable",clip),path),gfx_bool(0));
    }
    /* The name is a server text, already escaped for HTML (crates/yo3-server/src/duel.rs, text_message). */
    /* The name fits the plate: the size shrinks with its length (Arial's glyphs average about 0.55 of the size),
     * from 13 down to 9. */
    int units=MultiByteToWideChar(CP_UTF8,0,name,-1,NULL,0)-1, size=13;
    while(size>9 && units*size*0.55>plate_w-10) --size;
    snprintf(html,sizeof html,"<p align=\"center\"><font face=\"$DefaultFont\" size=\"%d\" color=\"#FFFFFF\">%.900s</font></p>",size,name);
    gfx_set(movie,(snprintf(path,sizeof path,"%s.label.htmlText",clip),path),gfx_text(html));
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

static int tag_name(unsigned slot, char *out, int size) {
    return slot && slot<=YO3_TEXT_SLOTS && WideCharToMultiByte(CP_UTF8,0,dialog_texts[slot-1],-1,out,size,NULL,NULL);
}

/* The duel's turn cut-ins (DuelCutin, the duel scene's component key 15: +0x7C your avatar's model, +0x80 the NPC's, an
 * effect::CutinForNPC, vtable 0x7AF694): on the computer side the one whose turn it is speaks, its character set as
 * Kaiba Corporation sets one (+0x90 the NPC's slot, 0x4C0E0C). Found through the component tree (ui-state.h). */
static int tag_cutin_leader_slot=-1;
static void *tag_cutin_scene;
static void tag_cutin_speaker(void *scene, int partner_slot, int partner_plays) {
    static Yo3UiComponent all[400];
    int n=ui_components(ui_read,NULL,(uint32_t)(uintptr_t)game_address(0x82f7c0),(uint32_t)(uintptr_t)game_address(0x403c00),all,400);
    for(int k=0;k<n;++k) {
        if(strcmp(all[k].name,"DuelCutin")) continue;
        BYTE *cutin=(BYTE *)(uintptr_t)all[k].object;
        BYTE *npc=cutin?*(BYTE **)(cutin+0x80):NULL;
        if(!npc || *(void **)npc!=game_address(0x7af694)) return;
        if(tag_cutin_scene!=scene) { tag_cutin_scene=scene; tag_cutin_leader_slot=*(int *)(npc+0xe4); }
        int slot=partner_plays?partner_slot:tag_cutin_leader_slot;
        if(slot>=0 && *(int *)(npc+0xe4)!=slot)
            ((void (__attribute__((thiscall)) *)(void *,int))(*(DWORD **)npc)[0x90/4])(npc,slot);
        return;
    }
}

void tag_duel_command(const uint32_t *params, void *scene) {
    char line[400], name[YO3_TEXT_UNITS*3];
    if(tag_partner_end_hook) tag_partner_end_hook();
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
            /* On the player's side the mirrored face (the launcher's `r` copy), looking right at the opponents. */
            char path[64]; snprintf(path,sizeof path,side?"data/face/np%03uf%d.png":"data/face/np%03uf%dr.png",partner-1,i);
            void *t=tag_texture(path);
            if(!t && !side) { snprintf(path,sizeof path,"data/face/np%03uf%d.png",partner-1,i); t=tag_texture(path); }
            tag_partner_faces[side][i]=t?t:tag_own_faces[side][i];
        }
    }
    int partner_plays=(face&YO3_TAG_NPC)!=0 && tag_partner_face[side];
    if(side==1 && tag_partner_face[side]) tag_cutin_speaker(scene,(int)tag_partner_face[side]-1,partner_plays);
    void **wanted=partner_plays?tag_partner_faces[side]:tag_own_faces[side];
    /* The portrait's sprite (+0x2C + side * 4) may not be made yet at the duel's opening: 0x4F81D0 reads it unchecked. */
    if(memcmp(set,wanted,sizeof tag_own_faces[side])) {
        memcpy(set,wanted,sizeof tag_own_faces[side]);
        /* At the opening the sprite draws from the set when it is made; after that it is redrawn here. */
        if(*(void **)(faces+0x2c+side*4)) tag_redraw(faces,side);
    }
    if(tag_name(slot,name,sizeof name) && tag_cockpit_movie) {
        char path[32]; snprintf(path,sizeof path,"_root.playerName%u",side);
        gfx_set(tag_cockpit_movie,path,gfx_text(name));
    }
    if(tag_name(wait_slot,name,sizeof name)) {
        /* Flash's img:// finds the game's textures by the names it loaded or registered them under: the partner's file,
         * an NPC leader's `data/game/face1<n>` (0x4F8080), the player's own `game/face0<n>` (0x4F7FC0). */
        char url[64];
        if(!partner_plays) snprintf(url,sizeof url,side?"img://data/face/np%03uf0.png":"img://data/face/np%03uf0r.png",tag_partner_face[side]-1);
        else if(side) snprintf(url,sizeof url,"img://data/game/face10");
        else snprintf(url,sizeof url,"img://game/face00");
        tag_strip(side,tag_partner_face[side]||partner_plays?url:NULL,name);
    }
    snprintf(line,sizeof line,"[YO3 MOD] tag: side %u %s plays\r\n",side,partner_plays?"the partner":"the leader");
    tag_log(line);
}
#endif
