#ifndef YO3_TAG_FACES_H
#define YO3_TAG_FACES_H
/* The faces of a tag duel's people (#97), rendered by the game from their avatars as a duel does its two duelists'.
 *
 * AvatarViewer (0x6F8 bytes, constructor 0x4DC320, vtable 0x7AF0AC) in mode 3 renders two looks' five faces each into the
 * textures `game/face<side><n>`, 128 square, on the side's blue or red background. DuelManager's 0x50F030 makes one for
 * the duelists, gives it both `avatar1`s (vtable +0x64), adds it to the scene (registry vtable +0x38, 0xC9) and waits for
 * its state (+0x130) to say 2, done, or -1, failed; +0x28 = 1 has the scene remove it.
 *
 * The lobby tells each person's `avatar1` (tag-lobby-wire.h). While the map is up one viewer of ours at a time renders one
 * person as both sides, under names of ours: `game/tag<avatar>f<side><n>` (tag_face_name). The lobby, the janken and the
 * duel show those; until they are there, and in a replay, our silhouettes. */
static BYTE *tag_face_viewer;         /* ours, while it renders */
static char tag_face_prefix[32]="game/face";
static unsigned tag_face_rendering, tag_face_failed[8], tag_face_failures;
static DWORD tag_face_since;
static void *tag_face_vtable[1+80];   /* AvatarViewer's, with its RTTI, whose destructor tells us it is gone */
static void *(__attribute__((thiscall)) *tag_face_destroy)(void *,unsigned);

/* The viewer builds its textures' names from "game/face", pushed at 0x4DE86D with the viewer in EDI (EAX, ECX and EDX
 * are free there): ours gets its own. */
void tag_face_name_thunk(void);
__asm__(".text\n.globl _tag_face_name_thunk\n_tag_face_name_thunk:\n"
        " popl %ecx\n movl _yo3_game_image_base,%edx\n addl $0x3945b8,%edx\n cmpl _tag_face_viewer,%edi\n jne 1f\n"
        " movl $_tag_face_prefix,%edx\n1: pushl %edx\n jmp *%ecx\n");
static int tag_faces_ready;
static void tag_faces_install(void) {
    BYTE *site=(BYTE *)game_address(0x4de86d);
    DWORD previous, name=(DWORD)(uintptr_t)game_address(0x7945b8);
    if(site[0]!=0x68 || memcmp(site+1,&name,4)) { starter_log("[YO3 MOD] tag faces: unknown viewer; silhouettes\r\n"); return; }
    if(!VirtualProtect(site,5,PAGE_EXECUTE_READWRITE,&previous)) return;
    LONG to=(LONG)((BYTE *)tag_face_name_thunk-(site+5));
    site[0]=0xe8; memcpy(site+1,&to,4);
    VirtualProtect(site,5,previous,&previous);
    FlushInstructionCache(GetCurrentProcess(),site,5);
    tag_faces_ready=1;
}

/* The texture of person `face` (yo3_tag_avatar's name) on a side, expression `n`: its name when it is there, or NULL. */
static const char *tag_face_name(unsigned face, unsigned side, unsigned n, char *out, size_t size) {
    if(!face) return NULL;
    snprintf(out,size,"game/tag%08xf%u%u",face,side&1,n);
    return tag_texture(out)?out:NULL;
}
/* Whether both sides' faces of someone are there, whole. The viewer renders side 1 first, and a movie's img:// of a texture
 * that isn't there crashes the game (0x4EFB56), so nobody counts while they are being rendered. */
static int tag_face_there(unsigned face) {
    char name[40];
    if(!face || face==tag_face_rendering) return 0;
    for(unsigned side=0;side<2;++side) for(unsigned n=0;n<5;++n) if(!tag_face_name(face,side,n,name,sizeof name)) return 0;
    return 1;
}
static void *__attribute__((thiscall,force_align_arg_pointer)) tag_face_destroyed(void *viewer, unsigned flags) {
    if(viewer==tag_face_viewer) tag_face_viewer=NULL;
    return tag_face_destroy(viewer,flags);
}
static int tag_face_start(unsigned face, unsigned short *looks, unsigned count) {
    BYTE *app=((BYTE *(*)(void))game_address(0x40a500))();
    BYTE *viewer=app?((BYTE *(__attribute__((cdecl)) *)(size_t))game_address(0x6d67c4))(0x6f8):NULL;
    if(!viewer) return 0;
    viewer=((BYTE *(__attribute__((stdcall)) *)(void *,int))game_address(0x4dc320))(viewer,3);
    if(!viewer) return 0;
    void **table=*(void ***)viewer;
    memcpy(tag_face_vtable,table-1,sizeof tag_face_vtable);
    *(void **)&tag_face_destroy=table[0];
    tag_face_vtable[1]=(void *)tag_face_destroyed;
    *(void ***)viewer=tag_face_vtable+1;
    snprintf(tag_face_prefix,sizeof tag_face_prefix,"game/tag%08xf",face);
    tag_face_viewer=viewer; tag_face_rendering=face; tag_face_since=GetTickCount();
    /* The avatar as a player block holds it: a vector of u16s at +0xC (0x4DBDE0 reads nothing else of it). */
    void *avatar[8]={0};
    avatar[3]=looks; avatar[4]=avatar[5]=looks+count;
    char taken=((char (__attribute__((thiscall)) *)(void *,void *,void *))table[0x64/4])(viewer,avatar,avatar);
    void *registry=app+0x60;
    ((void (__attribute__((thiscall)) *)(void *,void *,unsigned))(*(DWORD **)registry)[0x38/4])(registry,viewer,0xc9);
    if(!taken) *(int *)(viewer+0x130)=-1;
    return 1;
}
/* On the game's thread, after any call into a movie: ours is done or failed, or hangs. 1 when faces just came. */
static int tag_faces_poll(void) {
    if(!tag_face_rendering) return 0;
    int state=tag_face_viewer?*(int *)(tag_face_viewer+0x130):-1;
    if(state!=2 && state!=-1 && GetTickCount()-tag_face_since<20000) return 0;
    char line[120];
    unsigned face=tag_face_rendering;
    if(tag_face_viewer) tag_face_viewer[0x28]=1;
    tag_face_viewer=NULL; tag_face_rendering=0;
    int there=tag_face_there(face);
    snprintf(line,sizeof line,"[YO3 MOD] tag faces: %08x %s in %lu ms\r\n",face,there&&state==2?"rendered":"failed",(unsigned long)(GetTickCount()-tag_face_since));
    starter_log(line);
    if(state!=2 || !there) tag_face_failed[tag_face_failures++%8]=face;
    return state==2 && there;
}
/* The next person of `room` without faces: their rendering starts. Only on the map. */
static void tag_faces_next(const char *room) {
    if(!tag_faces_ready || tag_face_rendering || strncmp(room,"room|",5)) return;
    for(const char *line=strchr(room,'\n'); line; line=strchr(line,'\n')) {
        ++line;
        char hex[YO3_TAG_AVATAR*4+2], name[40]; unsigned short looks[YO3_TAG_AVATAR]; unsigned count, face, failed=0;
        if(strncmp(line,"seat|",5) || !yo3_tag_field(line,3,name,sizeof name) || strcmp(name,"person")
            || !yo3_tag_field(line,10,hex,sizeof hex) || !(face=yo3_tag_avatar(hex,looks,&count))) continue;
        for(unsigned i=0;i<8;++i) failed|=tag_face_failed[i]==face;
        if(failed || tag_face_there(face)) continue;
        tag_face_start(face,looks,count);
        return;
    }
}
#endif
