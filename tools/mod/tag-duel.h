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
 * of the cockpit movie, which setPlayerName sets). Evidence: docs/protocol.md, "Tag duels". */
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

void tag_duel_command(const uint32_t *params, void *scene) {
    char line[400];
    unsigned side=params[0]&1, face=params[1], slot=params[2];
    if(tag_faces_scene!=scene) { tag_saved[0]=tag_saved[1]=0; tag_faces_scene=scene; }
    BYTE *cockpit=*(BYTE **)((BYTE *)scene+0x8c);
    BYTE *duel=cockpit?*(BYTE **)(cockpit+0x38):NULL;
    BYTE *faces=duel?*(BYTE **)(duel+0xb8):NULL;
    snprintf(line,sizeof line,"[YO3 MOD] tag: side %u face 0x%x slot %u: cockpit %p duel %p faces %p\r\n",side,face,slot,
        (void *)cockpit,(void *)duel,(void *)faces);
    tag_log(line);
    if(faces) {
        void **set=(void **)(faces+0x34+side*5*4);
        if(!tag_saved[side]) { memcpy(tag_own_faces[side],set,sizeof tag_own_faces[side]); tag_saved[side]=1; }
        void *next[5]; int loaded=0;
        for(int i=0;i<5;++i) {
            next[i]=tag_own_faces[side][i];
            if(face&YO3_TAG_NPC) {
                char path[64]; snprintf(path,sizeof path,"data/face/np%03uf%d.png",face&0xffff,i);
                void *t=tag_texture(path);
                if(t) { next[i]=t; ++loaded; }
            }
        }
        snprintf(line,sizeof line,"[YO3 MOD] tag: faces %p %p -> %p (%d loaded), current %u\r\n",set[0],set[1],next[0],loaded,
            *(unsigned *)(faces+0x5c+side*4));
        tag_log(line);
        memcpy(set,next,sizeof next);
        tag_redraw(faces,side);
    }
    if(slot && slot<=YO3_TEXT_SLOTS && tag_cockpit_movie) {
        char name[YO3_TEXT_UNITS*3], path[32];
        if(WideCharToMultiByte(CP_UTF8,0,dialog_texts[slot-1],-1,name,sizeof name,NULL,NULL)) {
            snprintf(path,sizeof path,"_root.playerName%u",side);
            int ok=gfx_set(tag_cockpit_movie,path,gfx_text(name));
            snprintf(line,sizeof line,"[YO3 MOD] tag: name bar %u = %.200s (%d)\r\n",side,name,ok);
            tag_log(line);
        }
    }
}
#endif
