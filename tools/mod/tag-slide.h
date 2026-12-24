#ifndef YO3_TAG_SLIDE_H
#define YO3_TAG_SLIDE_H
/* Tag duels' partner swap as Tag Force shows it (#97, phase 2): the leaving side's hand, Deck and Extra Deck slide off
 * the screen and the partner's slide in, instead of the hand flying back onto the Deck and the new one being drawn in
 * view. The phases, timing and offsets: tag-slide-logic.h. Evidence: docs/client-internals.md, "The tag swap's slide".
 *
 * The hand's cards and the piles are 3D scene nodes the game places only when a command moves them: a card is a
 * DuelCard (its node +0x20, placed through node vtable +0x70 setPosition by 0x4FB3F0 and the move's tween 0x4FC1D0),
 * every card in the card manager's map (scene+0xBC, +0x44: an MSVC tree, the card at node +0x10), its place +0x82; a pile
 * is a DuelDeckNew at the manager's slot +0x4C + (side * 17 + zone) * 4 (zones 12 the Extra Deck, 13 the Deck), its
 * DuelDeckSceneNode +0x20, placed once when the duel starts (0x4FE400). Each frame of a slide the DLL moves those nodes
 * along z, towards the side's own edge of the screen (side 0's half is at negative z, side 1's mirrored), taking the
 * game's new place as the base whenever a command moved one meanwhile. That pass runs right after the card manager's own frame (its event
 * handler, vtable 0x7B24E8 slot 6 0x4FEE70, event 1: 0x4FEEB0 runs each card's state, the moves' tweens among them), so
 * a card in motion is drawn at its offset too; run before it, a tween put the card back on the screen every frame. The
 * duel's commands wait while a slide plays: the scene's command step (0x515A30, a task that pops one command a frame
 * once the last one's animation is over) isn't called (duel-observer.h). While the cards are away the swap's own moves
 * (the hand back onto the Deck, the partner's draws) are fast-forwarded: a move's tween advances by the frame's
 * milliseconds each time the card's state runs (0x4FD990: the clock at card +0x10, +0x38), so each frame runs the
 * command step and the manager's frame up to YO3_SLIDE_FAST times, until the slide in's marker, as Tag Force swaps
 * with no pause. */
#include "tag-slide-logic.h"
static Yo3TagSlide tag_slide;
static void *tag_slide_scene;
typedef const float *(__attribute__((thiscall)) *SlideGetPosition)(void *);
typedef void (__attribute__((thiscall)) *SlideSetPosition)(void *,const float *);

static int tag_slide_local(unsigned *local) {
    BYTE *engine=*(BYTE **)game_address(0x82d2c0);
    if(!engine) return 0;
    *local=*(unsigned *)(engine+0x1b0)&1u;
    return 1;
}

/* Whether `object` looks like one of the game's C++ objects: its vtable inside the game's image. */
static int tag_slide_object(void *object) {
    if(!object) return 0;
    BYTE *base=(BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt=(IMAGE_NT_HEADERS32 *)(base+((IMAGE_DOS_HEADER *)base)->e_lfanew);
    BYTE *vt=*(BYTE **)object;
    return vt>=base && vt<base+nt->OptionalHeader.SizeOfImage;
}

/* One node: where the game has it, plus the offset. */
static void tag_slide_node(void *node, float dx) {
    if(!tag_slide_object(node)) return;
    DWORD *vt=*(DWORD **)node;
    const float *at=((SlideGetPosition)vt[0x6c/4])(node);
    if(!at) return;
    float current[3]={at[0],at[1],at[2]},out[3];
    if(yo3_slide_place(&tag_slide,node,current,dx,out)) ((SlideSetPosition)vt[0x70/4])(node,out);
}

static unsigned tag_slide_seen[3]; /* this pass: the map's cards, the hand's, the piles (for the log) */
static unsigned tag_slide_fast_steps; /* the steps fast-forwarded while away (for the log) */

/* Every node of the sliding side: its hand's, Deck's and Extra Deck's cards (all in the manager's map, travelling ones
 * included, and the hand's list +0xE0 + side * 24), and the two piles. */
static void tag_slide_nodes(BYTE *manager, float dx) {
    memset(tag_slide_seen,0,sizeof tag_slide_seen);
    if(!manager) return;
    BYTE *head=*(BYTE **)(manager+0x44);
    if(head) {
        BYTE *stack[64]; unsigned top=0,visited=0;
        BYTE *root=*(BYTE **)(head+4);
        if(root && root!=head) stack[top++]=root;
        while(top && ++visited<=512) {
            BYTE *node=stack[--top],*left=*(BYTE **)node,*right=*(BYTE **)(node+8),*card=*(BYTE **)(node+0x10);
            if(card && yo3_slide_moves(*(uint16_t *)(card+0x82),tag_slide.side)) { tag_slide_node(*(void **)(card+0x20),dx); ++tag_slide_seen[0]; }
            if(left && left!=head && top<64) stack[top++]=left;
            if(right && right!=head && top<64) stack[top++]=right;
        }
    }
    BYTE **begin=*(BYTE ***)(manager+0xe0+tag_slide.side*24),**end=*(BYTE ***)(manager+0xe4+tag_slide.side*24);
    for(BYTE **at=begin; begin && end>=begin && end-begin<=200 && at<end; ++at)
        if(*at) { tag_slide_node(*(void **)(*at+0x20),dx); ++tag_slide_seen[1]; }
    for(unsigned zone=12; zone<=13; ++zone) {
        BYTE *pile=*(BYTE **)(manager+0x4c+(tag_slide.side*17+zone)*4);
        if(pile) { tag_slide_node(*(void **)(pile+0x20),dx); ++tag_slide_seen[2]; }
    }
}


/* The marker 0x5F4 {side (the duel's: 0 this client's), phase, 1 the cards coming in are this player's to see | 2 they
 * are not | 0 as the side is}. */
void tag_slide_command(const uint32_t *params, void *scene) {
    unsigned local;
    if(params[2]) tag_hand_open(params[0],params[2]==1);
    if(!tag_slide_local(&local)) return;
    if(scene!=tag_slide_scene) { tag_slide.used=0; tag_slide.phase=YO3_SLIDE_NONE; tag_slide_scene=scene; }
    yo3_slide_marker(&tag_slide,(params[0]&1u)^local,params[1],GetTickCount());
    char line[96]; snprintf(line,sizeof line,"tag slide: side %u %s\r\n",params[0],params[1]?"in":"out"); tag_log(line);
}

/* The piles' counts are text fields of the field's movie (duel_fieldinfo.swf `tfDeck<side * 4 + pile>`, pile 0 the
 * Extra Deck, 1 the Deck; its `setDeckCount` sets them and their `_visible` but never `_alpha`), fixed on the screen:
 * they fade out as the piles leave and in as they come back, rather than counting the swap on an empty spot. */
static double tag_slide_alpha=-1;
static void tag_slide_counts(unsigned side, double alpha) {
    if(alpha==tag_slide_alpha) return;
    tag_slide_alpha=alpha;
    char path[48]; int set=0;
    for(unsigned pile=0; pile<2 && tag_fieldinfo_movie; ++pile) {
        snprintf(path,sizeof path,"_root.tfDeck%u._alpha",side*4+pile);
        set+=gfx_set(tag_fieldinfo_movie,path,gfx_num(alpha))!=0;
    }
    if(alpha==0 || alpha==100) {
        char line[128]; snprintf(line,sizeof line,"tag slide: counts at %.0f (movie %p, %d set)\r\n",alpha,tag_fieldinfo_movie,set);
        tag_log(line);
    }
}

/* What the card manager's next frame applies: 0 nothing, 1 the offset, 2 the last pass (no offset, then forget). */
static int tag_slide_apply;
static float tag_slide_dz;
static void *tag_slide_manager;
typedef void (__attribute__((thiscall)) *SlideManagerEvent)(void *,void *);
static SlideManagerEvent tag_slide_manager_event_original;
#define YO3_SLIDE_FAST 64

/* While away: the swap's commands and their animations, many steps a frame, until the slide in's marker. */
static void tag_slide_fast_forward(void *scene, BYTE *manager) {
    if(!tag_slide_manager_event_original || !tag_slide_object(manager)) return;
    struct { BYTE head[8]; int kind; void *data; } frame={{0},1,NULL}; /* the manager's event 1, its frame */
    unsigned steps=0;
    while(tag_slide.phase==YO3_SLIDE_AWAY && steps<YO3_SLIDE_FAST) {
        ((void (__attribute__((thiscall)) *)(void *))game_address(0x515a30))(scene);
        tag_slide_manager_event_original(manager,&frame);
        ++steps;
    }
    tag_slide_fast_steps+=steps;
}

/* Each frame, from the scene's task: the slide's phase and offset, applied after the card manager's own frame. Returns
 * whether the duel's commands wait (the next frame's step is skipped). */
int tag_slide_frame(void *scene) {
    if(tag_slide.phase==YO3_SLIDE_NONE) return 0;
    if(scene!=tag_slide_scene) { tag_slide.used=0; tag_slide.phase=YO3_SLIDE_NONE; tag_slide_apply=0; return 0; }
    int hold;
    tag_slide_manager=*(void **)((BYTE *)scene+0xbc);
    if(tag_slide.phase==YO3_SLIDE_AWAY) tag_slide_fast_forward(scene,tag_slide_manager);
    float off=yo3_slide_offset(&tag_slide,GetTickCount(),&hold);
    tag_slide_dz=tag_slide.side?off:-off;
    /* What the fast-forward just placed stays off the screen even if the manager's frame already ran this frame. */
    if(tag_slide.phase!=YO3_SLIDE_NONE) tag_slide_nodes((BYTE *)tag_slide_manager,tag_slide_dz);
    tag_slide_apply=tag_slide.phase==YO3_SLIDE_NONE?2:1;
    return hold;
}

/* The card manager's event handler (thiscall: the manager, the event; event +8 its kind, 1 the frame). */
static void __attribute__((thiscall)) tag_slide_manager_event(void *manager, void *event) {
    tag_slide_manager_event_original(manager,event);
    if(!tag_slide_apply || manager!=tag_slide_manager || !event || *(int *)((BYTE *)event+8)!=1) return;
    int last=tag_slide_apply==2;
    tag_slide_nodes((BYTE *)manager,last?0:tag_slide_dz);
    double gone=(tag_slide_dz<0?-tag_slide_dz:tag_slide_dz)/YO3_SLIDE_DISTANCE*4; /* gone by a quarter of the way */
    tag_slide_counts(tag_slide.side,last?100:gone>=1?0:100*(1-gone));
    if(last) tag_slide_alpha=-1;
    static int logged=-1;
    if(last || tag_slide.phase!=logged) {
        logged=last?-1:tag_slide.phase;
        char line[192]; snprintf(line,sizeof line,"tag slide: %s%d, %u cards of the map, %u of the hand, %u piles, %u nodes, %u fast steps\r\n",
            last?"done, phase ":"phase ",tag_slide.phase,tag_slide_seen[0],tag_slide_seen[1],tag_slide_seen[2],tag_slide.used,tag_slide_fast_steps);
        if(last) tag_slide_fast_steps=0;
        tag_log(line);
    }
    if(last) yo3_slide_clear(&tag_slide);
    tag_slide_apply=0;
}

/* The card manager's handler wrapped (DuelCardManager's vtable 0x7B24E8, slot 6 = 0x4FEE70), once. Never a reason to
 * refuse: another build simply swaps partners without the slide. */
static int tag_slide_install(void) {
    BYTE *base=(BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt=(IMAGE_NT_HEADERS32 *)(base+((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if(nt->OptionalHeader.SizeOfImage<0x3b2500) return 0;
    DWORD *slot=(DWORD *)game_address(0x7b24e8)+6;
    if(*slot!=(DWORD)(uintptr_t)game_address(0x4fee70)) { tag_log("tag slide: the card manager isn't the expected one; no slide\r\n"); return 0; }
    DWORD old,ignored;
    if(!VirtualProtect(slot,4,PAGE_READWRITE,&old)) return 0;
    tag_slide_manager_event_original=(SlideManagerEvent)(uintptr_t)*slot;
    *slot=(DWORD)(uintptr_t)tag_slide_manager_event;
    VirtualProtect(slot,4,old,&ignored);
    return 1;
}
#endif
