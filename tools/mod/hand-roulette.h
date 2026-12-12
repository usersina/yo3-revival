#ifndef YO3_HAND_ROULETTE_H
#define YO3_HAND_ROULETTE_H
/* A card picked at random from a hand (Delinquent Duo's discard, MSG_RANDOM_SELECTED) is shown being picked, the owner's
 * call (2026-12-12): the hand's hover frame, the outline the game draws round the card under the mouse, runs along the
 * hand a card every YO3_ROULETTE_STEP_MS, `rounds` times, and stops on the picked card; the card's lock-on (the server's
 * next command) then flashes it. The server's marker 0x5F6 {player, index, rounds} (crates/yo3-server/src/translate/
 * mod.rs, ROULETTE) starts it; the duel's commands wait meanwhile, as for the tag swap's slide (duel-observer.h). Lock-ons
 * alone were too slow: the client plays each to its end, about half a second, before the next command.
 *
 * The hover frame (DuelFieldManager 0x50AC20, the manager at scene+0x90): one scene node per side for the hand,
 * fm+0x84 + side*4, made a child of the hovered card's node (card+0x14, node vtable +0x38), shown (+0x2C), lifted just
 * above the card (+0xFC with the card node's +0x100 less 0.1), and kept at fm+0x80, which the game hides when the mouse
 * moves to another place (0x50B700). Each frame of the roulette sets it again, so a mouse move shows for a frame at
 * most. Hand cards: the card manager (scene+0xBC) +0xE0 + side*0x18 .. +0xE4, a card's place word +0x82 (bit 0 the side,
 * bits 6-13 the index). The side is the duel's (0 this client's), as the cockpit's (engine +0x1B0). */
#define YO3_ROULETTE_COMMAND 0x5f6u
#define YO3_ROULETTE_STEP_MS 70u
#define YO3_ROULETTE_LAND_MS 450u  /* the frame stays on the picked card this long before the duel goes on */
#define YO3_ROULETTE_MOST_MS 6000u /* never longer, whatever goes wrong */
static struct { void *scene; unsigned side,index,steps; DWORD started; int active; } hand_roulette;
typedef void (__attribute__((thiscall)) *RouletteBool)(void *,unsigned char);
typedef void (__attribute__((thiscall)) *RouletteChild)(void *,void *);
typedef float (__attribute__((thiscall)) *RouletteGetZ)(void *);
typedef void (__attribute__((thiscall)) *RouletteSetZ)(void *,float);

/* Whether `object` looks like one of the game's C++ objects: its vtable inside the game's image. */
static int hand_roulette_object(const void *object) {
    if(!object) return 0;
    BYTE *base=(BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt=(IMAGE_NT_HEADERS32 *)(base+((IMAGE_DOS_HEADER *)base)->e_lfanew);
    BYTE *vt=*(BYTE *const *)object;
    return vt>=base && vt<base+nt->OptionalHeader.SizeOfImage;
}

/* The side's hand card at `index`: by its place word, else by its position in the hand's list. */
static BYTE *hand_roulette_card(BYTE *manager, unsigned side, unsigned index, unsigned *count) {
    BYTE **begin=*(BYTE ***)(manager+0xe0+side*0x18),**end=*(BYTE ***)(manager+0xe4+side*0x18);
    *count=0;
    if(!begin || end<begin || end-begin>200) return NULL;
    *count=(unsigned)(end-begin);
    for(BYTE **at=begin; at<end; ++at)
        if(*at && ((*(uint16_t *)(*at+0x82)>>6)&0xffu)==index) return *at;
    return index<*count?begin[index]:NULL;
}

/* The side's hand frame round the card at `index` (or hidden, `index` -1). */
static void hand_roulette_light(void *scene, unsigned side, int index) {
    BYTE *fm=*(BYTE **)((BYTE *)scene+0x90),*manager=*(BYTE **)((BYTE *)scene+0xbc);
    if(!hand_roulette_object(fm) || !hand_roulette_object(manager)) return;
    void *frame=*(void **)(fm+0x84+side*4),*shown=*(void **)(fm+0x80);
    if(!hand_roulette_object(frame)) return;
    if(hand_roulette_object(shown) && shown!=frame) ((RouletteBool)(*(DWORD **)shown)[0x2c/4])(shown,0);
    if(index<0) { ((RouletteBool)(*(DWORD **)frame)[0x2c/4])(frame,0); return; }
    unsigned count;
    BYTE *card=hand_roulette_card(manager,side,(unsigned)index,&count);
    void *node=card?*(void **)(card+0x14):NULL;
    if(!hand_roulette_object(node)) return;
    ((RouletteChild)(*(DWORD **)node)[0x38/4])(node,frame);
    ((RouletteBool)(*(DWORD **)frame)[0x2c/4])(frame,1);
    float z=((RouletteGetZ)(*(DWORD **)node)[0x100/4])(node)-0.1f;
    ((RouletteSetZ)(*(DWORD **)frame)[0xfc/4])(frame,z);
    *(void **)(fm+0x80)=frame;
}

/* The marker {player (0 this client's), index, rounds}. */
void hand_roulette_command(const uint32_t *params, void *scene) {
    BYTE *engine=*(BYTE **)game_address(0x82d2c0);
    BYTE *manager=scene?*(BYTE **)((BYTE *)scene+0xbc):NULL;
    if(!engine || !hand_roulette_object(manager)) return;
    unsigned local=*(unsigned *)(engine+0x1b0)&1u, side=(params[0]&1u)^local, count;
    hand_roulette_card(manager,side,params[1],&count);
    if(!count || params[1]>=count) return;
    unsigned rounds=params[2]>4?4:params[2];
    hand_roulette.scene=scene; hand_roulette.side=side; hand_roulette.index=params[1];
    hand_roulette.steps=rounds*count+params[1]+1; hand_roulette.started=GetTickCount(); hand_roulette.active=1;
    char line[96]; snprintf(line,sizeof line,"hand roulette: side %u, card %u of %u, %u rounds\r\n",side,params[1],count,rounds);
    tag_log(line);
}

/* Each frame of the duel scene: the frame's card now. Returns whether the duel's commands wait. */
int hand_roulette_frame(void *scene) {
    if(!hand_roulette.active) return 0;
    DWORD gone=GetTickCount()-hand_roulette.started;
    if(scene!=hand_roulette.scene || gone>=YO3_ROULETTE_MOST_MS) { hand_roulette.active=0; return 0; }
    unsigned step=gone/YO3_ROULETTE_STEP_MS;
    BYTE *manager=*(BYTE **)((BYTE *)scene+0xbc);
    unsigned count=0;
    if(hand_roulette_object(manager)) hand_roulette_card(manager,hand_roulette.side,0,&count);
    if(!count) { hand_roulette.active=0; return 0; }
    if(step>=hand_roulette.steps) {
        if(gone<hand_roulette.steps*YO3_ROULETTE_STEP_MS+YO3_ROULETTE_LAND_MS) {
            hand_roulette_light(scene,hand_roulette.side,(int)hand_roulette.index);
            return 1;
        }
        hand_roulette_light(scene,hand_roulette.side,-1);
        hand_roulette.active=0;
        tag_log("hand roulette: done\r\n");
        return 0;
    }
    hand_roulette_light(scene,hand_roulette.side,(int)(step%count));
    return 1;
}
#endif
