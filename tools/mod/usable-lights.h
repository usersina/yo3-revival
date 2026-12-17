#ifndef YO3_USABLE_LIGHTS_H
#define YO3_USABLE_LIGHTS_H
/* In the player's own Main and Battle Phase the piles that hold something usable, and the hand cards that can be Special
 * Summoned, light up. The game lights places only while a card is being picked: DuelFieldManager's command 4
 * (0x50A690: EAX the command, ECX its parameters, the manager on the stack, ret 4) skips its lights in input modes 1, 2
 * (Main Phase) and 3 (Battle Phase), so a Graveyard effect or a Special Summon showed only under the pointer (the owner,
 * 2026-12-17). After the game's own run in those two modes, the same lights are made here from the same command map
 * (engine+0x224, read by 0x5204E0) for the places usable_light picks: effect 0x3E with a mask of zones (bit zone +
 * 16 * side), its id kept at fm+0x204, and effect 0x3F on a hand card (0x4E5540), its id at card+0xF8. Those are where
 * the game keeps its own, so it removes them itself once the player clicks a card (the field's event 0x2002: every effect
 * of that id, 0x4E6F50, so two can share it). A phase button sends no such event (0x521180), as the game has no lights up
 * then: Chaos Sorcerer stayed gold into the Battle Phase (seen live). So they also go here, the frame after the game stops
 * waiting for the player (engine+0x284, the input flag).
 *
 * The colour says what: gold a Special Summon, blue an effect; a place with both gets both. Each light is a plain square
 * added to the picture, its colour (ARGB) at +0x24 of its entry in the game's table of effect pictures (0x809380, 0x30
 * bytes each: 0x59 a place's, 0x5A a hand card's), the game's a grey 0x999999 that washes the card out at its brightest:
 * right for a pick, too much for a whole Main Phase. The entry is changed only while ours is made. */
#include "detour.h"
#include "usable-lights-logic.h"

static void *volatile usable_lights_game __asm__("yo3_usable_lights_game") __attribute__((used));
void usable_lights_hook(void) __asm__("yo3_usable_lights_hook");
void __cdecl usable_lights_run(unsigned command, const uint32_t *params, BYTE *fm) __asm__("yo3_usable_lights_run");
__asm__(".text\n.globl yo3_usable_lights_hook\nyo3_usable_lights_hook:\n"
        "pushl %ecx\npushl %eax\n"        /* kept for ours: [esp] command, +4 params, +8 return, +12 the manager */
        "pushl 12(%esp)\n"
        "call *yo3_usable_lights_game\n"  /* pops the manager */
        "popl %eax\npopl %ecx\n"
        "pushl 4(%esp)\npushl %ecx\npushl %eax\n"
        "call yo3_usable_lights_run\n"
        "addl $12, %esp\n"
        "ret $4\n");

/* The command bits at a place (player | zone << 8 | index << 16). */
static uint32_t usable_lights_bits(BYTE *engine, uint32_t place) {
    uint32_t bits; void *lookup=(void *)game_address(0x5204e0);
    __asm__ volatile("pushl %[place]\ncall *%[lookup]\n"
                     :"=a"(bits):"a"(engine+0x224),[place]"r"(place),[lookup]"r"(lookup):"ecx","edx","memory","cc");
    return bits;
}

#define YO3_LIGHT_SUMMON 0xff8a5c00u
#define YO3_LIGHT_EFFECT 0xff0c58c0u
typedef int (__attribute__((thiscall)) *UsableSpawn)(void *,int,int,void *,int,const float *,const float *,uint32_t);
/* A light of `colour`: effect 0x3E over the zones of `flags`, or 0x3F on the hand card's `node`; its id (`id`, or a new
 * one for -1). */
static int usable_lights_spawn(void *effects, int id, void *node, uint32_t flags, uint32_t colour) {
    static const float one[3]={1.0f,1.0f,1.0f};
    uint32_t *entry=(uint32_t *)game_address(0x809380+(node?0x5au:0x59u)*0x30+0x24),game=*entry;
    *entry=colour;
    int made=((UsableSpawn)(*(DWORD **)effects)[0x68/4])(effects,id,0,node,node?0x3f:0x3e,one,one,flags);
    *entry=game;
    return made;
}

/* The lights of the id kept at `at` removed (0x4E6F50: EBX the id, the effects on the stack, ret 4), as the game does. */
static void usable_lights_remove(void *effects, int *at) {
    void *remove=(void *)game_address(0x4e6f50); int id=*at;
    if(id==-1) return;
    __asm__ volatile("pushl %[effects]\ncall *%[remove]\n"::"b"(id),[effects]"D"(effects),[remove]"S"(remove):"eax","ecx","edx","memory","cc");
    *at=-1;
}

/* The field whose lights are ours, and whether the game has waited for the player since. */
static struct { BYTE *fm; int waited; } usable_lights;

void __cdecl usable_lights_run(unsigned command, const uint32_t *params, BYTE *fm) {
    if(command!=4) return;
    usable_lights.fm=NULL; /* the game took the last ones away; a pick's are its own */
    if(params[0]!=2 && params[0]!=3) return;
    BYTE *engine=*(BYTE **)game_address(0x82d2c0),*scene=*(BYTE **)(fm+0x38);
    if(!engine || !scene || *(int *)(fm+0x204)!=-1) return;
    void *effects=*(void **)(scene+0xc4); BYTE *manager=*(BYTE **)(scene+0xbc);
    if(!effects || !manager) return;
    unsigned local=*(unsigned *)(engine+0x1b0); uint32_t summon=0,effect=0;
    for(unsigned side=0; side<2; ++side) {
        uint32_t player=side!=local;
        for(unsigned zone=YO3_ZONE_EXTRA; zone<=YO3_ZONE_LAST; ++zone) {
            uint32_t why=usable_light(zone,usable_lights_bits(engine,player|zone<<8)),place=1u<<(zone+16*side);
            if(why&YO3_BIT_SPECIAL_SUMMON) summon|=place;
            if(why&YO3_BIT_ACTIVATE) effect|=place;
        }
        BYTE **begin=*(BYTE ***)(manager+0xe0+side*0x18),**end=*(BYTE ***)(manager+0xe4+side*0x18);
        for(uint32_t i=0; begin && begin+i<end; ++i) {
            BYTE *card=begin[i];
            if(!card || *(int *)(card+0xf8)!=-1 || !*(void **)(card+0x14)) continue;
            if(usable_light(YO3_ZONE_HAND,usable_lights_bits(engine,player|YO3_ZONE_HAND<<8|i<<16)))
                *(int *)(card+0xf8)=usable_lights_spawn(effects,-1,*(void **)(card+0x14),0x20,YO3_LIGHT_SUMMON);
        }
    }
    int id=-1;
    if(summon) id=usable_lights_spawn(effects,-1,NULL,summon,YO3_LIGHT_SUMMON);
    if(effect) { int made=usable_lights_spawn(effects,id,NULL,effect,YO3_LIGHT_EFFECT); if(id==-1) id=made; }
    *(int *)(fm+0x204)=id;
    usable_lights.fm=fm; usable_lights.waited=0;
}

/* Each frame of the duel's scene: ours gone once the player's input has ended, however it did. */
void usable_lights_frame(void *scene) {
    BYTE *fm=usable_lights.fm,*engine=*(BYTE **)game_address(0x82d2c0);
    if(!fm || !engine) return;
    if(!scene || *(BYTE **)((BYTE *)scene+0x90)!=fm) { usable_lights.fm=NULL; return; } /* another duel's field */
    if(engine[0x284]) { usable_lights.waited=1; return; }
    if(!usable_lights.waited) return;
    usable_lights.fm=NULL;
    void *effects=*(void **)((BYTE *)scene+0xc4); BYTE *manager=*(BYTE **)((BYTE *)scene+0xbc);
    if(!effects || !manager) return;
    usable_lights_remove(effects,(int *)(fm+0x204));
    for(unsigned side=0; side<2; ++side) {
        BYTE **begin=*(BYTE ***)(manager+0xe0+side*0x18),**end=*(BYTE ***)(manager+0xe4+side*0x18);
        for(BYTE **at=begin; at && at<end; ++at) if(*at) usable_lights_remove(effects,(int *)(*at+0xf8));
    }
}

static int usable_lights_install(void) {
    static const BYTE entry[6]={0x55,0x8b,0xec,0x83,0xe4,0xf8};
    return yo3_detour(0x50a690,entry,sizeof entry,(void *)usable_lights_hook,(void **)&usable_lights_game);
}
#endif
