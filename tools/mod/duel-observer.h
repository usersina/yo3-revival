#ifndef YO3_DUEL_OBSERVER_H
#define YO3_DUEL_OBSERVER_H
#include "duel-snapshot.h"
#include "chain-stop.h"
#include "chain-field.h"
static struct { uint32_t schema,sequence,inventory,stats,scene; DWORD started; int active; } duel_pending;
/* Issue #11: the server ends the batch of the player it waits on with engine command 0x5F1 {seq}
 * (crates/yo3-server/src/clock.rs, SETTLE). The scene pops a command only when the ones before it have played
 * (0x522A50); once cards, battles and chains have settled as well (the snapshot's own test), the client answers
 * duelRequestName 0x7A13 {seq} and the server counts the player's clocks from then. Unanswered within 30 s, the
 * server's allowance stands. */
#define YO3_SETTLE 0x5f1u
#define YO3_SETTLED 0x7a13u
static struct { uint32_t seq,scene; DWORD started; int active; } duel_settle;
/* The pause marker 0x5F3 {seq} (crates/yo3-server/src/translate/mod.rs, PAUSE): an NPC duel's server waits at the
 * player's empty chance in the NPC's turn until the client has played the batch before it, so the chain stop
 * (chain-stop.h) lands while that turn is on screen. Answered with duelRequestName 0x7A18 {seq} once settled as the
 * settle answer tests it, when the field can't be read, or after 5 s: always, so the duel never waits for nothing. */
#define YO3_PAUSE 0x5f3u
#define YO3_CAUGHT_UP 0x7a18u
static struct { uint32_t seq,scene; DWORD started; int active; } duel_pause;
#define YO3_TAG_COMMAND 0x5f2u
void tag_duel_command(const uint32_t *params, void *scene); /* tag-duel.h */
/* The tag swap's slide marker 0x5F4 and its frames (tag-slide.h): while a slide plays, the scene's command step waits. */
#define YO3_TAG_SLIDE_COMMAND 0x5f4u
void tag_slide_command(const uint32_t *params, void *scene);
int tag_slide_frame(void *scene);
static int tag_slide_holding;
/* An NPC's slow decision's marker 0x5F5 {side, on} (duel-thinking.h): "Now Thinking" and the glow on that side. */
#define YO3_THINKING_COMMAND 0x5f5u
void duel_thinking_command(const uint32_t *params);
void duel_thinking_tick(void);
void npc_chat_frame(void *scene); /* npc-chat.h: an NPC duel's Opponent tab */
/* A random pick's roulette marker 0x5F6 and its frames (hand-roulette.h): while it runs, the scene's command step waits. */
#define YO3_ROULETTE_MARKER 0x5f6u
void hand_roulette_command(const uint32_t *params, void *scene);
int hand_roulette_frame(void *scene);
void usable_lights_frame(void *scene); /* usable-lights.h: the lights of the player's own phases */
/* duel-numbers.h: the big number marker 0x5F7 (a finite LP or change beyond five digits shown "150k") and the duel's
 * start; and the pop-up's "k" following its digits each frame. */
int duel_numbers_command(unsigned id, const uint32_t *params);
void duel_numbers_frame(void);
static int hand_roulette_holding;
/* Destiny Draw's marker 0x5F8 {side, row} and its frames (destiny-draw.h): the scene's command step waits for its movie. */
#define YO3_DESTINY_COMMAND 0x5f8u
void destiny_draw_command(const uint32_t *params, void *scene);
int destiny_draw_frame(void *scene);
static int destiny_draw_holding;
static int duel_read(void *ctx,uint32_t at,void *out,size_t n) {
    (void)ctx; SIZE_T got=0;
    return ReadProcessMemory(GetCurrentProcess(),(const void *)(uintptr_t)at,out,n,&got) && got==n;
}
static void duel_observer_log(const char *status,const Yo3Snapshot *snapshot) {
    char line[14000];
    int n=snprintf(line,sizeof line,"[YO3 CHECK] {\"status\":\"%s\",\"schema\":%u,\"sequence\":%u,\"expected\":[%u,%u]",
        status,duel_pending.schema,duel_pending.sequence,duel_pending.inventory,duel_pending.stats);
    if(snapshot) {
        n+=snprintf(line+n,sizeof line-n,",\"actual\":[%u,%u],\"inventory\":[",
            yo3_snapshot_hash(snapshot->inventory,snapshot->used),yo3_snapshot_hash(snapshot->stats,snapshot->stat_used));
        for(unsigned i=0;i<snapshot->used && n<(int)sizeof line-100;++i)
            n+=snprintf(line+n,sizeof line-n,"%s%u",i?",":"",snapshot->inventory[i]);
        n+=snprintf(line+n,sizeof line-n,"],\"stats\":[");
        for(unsigned i=0;i<snapshot->stat_used && n<(int)sizeof line-100;++i)
            n+=snprintf(line+n,sizeof line-n,"%s%u",i?",":"",snapshot->stats[i]);
        n+=snprintf(line+n,sizeof line-n,"]");
    }
    n+=snprintf(line+n,sizeof line-n,"}\r\n");
    DWORD written; WriteFile(GetStdHandle(STD_ERROR_HANDLE),line,(DWORD)n,&written,NULL);
}
/* The answer, built as the client's own duel requests are (the phase button 0x521180: a YO3Request 0x200C with its
 * duelRequestName, sent through the duel connection 0x82D2C4's vtable +0x50), but not in a replay (the engine
 * 0x82D2C0's +0 is 1). Unlike the player's requests it doesn't wait for the input flag (+0x284, set when the input
 * wait 4 or a card list 0x37 pops, 0x523062): the marker comes before those. */
static void duel_request_send(unsigned name, const char *key_name, uint32_t value) {
    BYTE *engine=*(BYTE **)game_address(0x82d2c0);
    void *sender=*(void **)game_address(0x82d2c4);
    if(!engine || !sender || engine[0]==1) return;
    __attribute__((aligned(8))) BYTE request[0x80]; /* YO3Request is 0x6C bytes (0x52FCC0 allocates that much) */
    memset(request,0,sizeof request);
    ((void *(__attribute__((stdcall)) *)(void *))game_address(0x40a190))(request);
    *(DWORD *)request=(DWORD)(uintptr_t)game_address(0x7955f4); /* YO3Request's vtable */
    request[0x34]=4;
    ((void (__attribute__((thiscall)) *)(void *,unsigned))game_address(0x41bca0))(request,0x200c);
    void *map=*(void **)(request+0x60);
    typedef void (__attribute__((thiscall)) *SetUint)(void *,GameString,unsigned);
    GameString key; game_string(&key,"duelRequestName");
    ((SetUint)(*(DWORD **)map)[0x14/4])(map,key,name);
    if(key_name) { game_string(&key,key_name); ((SetUint)(*(DWORD **)map)[0x14/4])(map,key,value); }
    ((void (__attribute__((thiscall)) *)(void *,void *))(*(DWORD **)sender)[0x50/4])(sender,request);
    *(DWORD *)request=(DWORD)(uintptr_t)game_address(0x7955f4);
    ((void (__attribute__((thiscall)) *)(void *))game_address(0x40a210))(request);
}
static void duel_settle_poll(void *scene) {
    if(!duel_settle.active) return;
    if(duel_settle.scene!=(uint32_t)(uintptr_t)scene || GetTickCount()-duel_settle.started>=30000) { duel_settle.active=0; return; }
    uint32_t data,local;
    if(!yo3_word(duel_read,NULL,(uint32_t)(uintptr_t)game_address(0x82d2c0),&data) || !yo3_word(duel_read,NULL,data+0x1b0,&local)) return;
    static Yo3Snapshot snapshot;
    int state=yo3_duel_snapshot(duel_read,NULL,duel_settle.scene,local,&snapshot);
    if(state==0) return;
    duel_settle.active=0;
    if(state==1) duel_request_send(YO3_SETTLED,"seq",duel_settle.seq);
}
static void duel_pause_poll(void *scene) {
    if(!duel_pause.active) return;
    int done = duel_pause.scene!=(uint32_t)(uintptr_t)scene || GetTickCount()-duel_pause.started>=5000;
    uint32_t data,local;
    if(!done && (!yo3_word(duel_read,NULL,(uint32_t)(uintptr_t)game_address(0x82d2c0),&data) || !yo3_word(duel_read,NULL,data+0x1b0,&local))) done=1;
    if(!done) {
        static Yo3Snapshot snapshot;
        if(yo3_duel_snapshot(duel_read,NULL,duel_pause.scene,local,&snapshot)==0) return;
    }
    duel_pause.active=0;
    duel_request_send(YO3_CAUGHT_UP,"seq",duel_pause.seq);
}
static void duel_observer_poll(void *scene) {
    if(!duel_pending.active) return;
    if(duel_pending.scene!=(uint32_t)(uintptr_t)scene) { duel_observer_log("scene-changed",NULL);duel_pending.active=0;return; }
    uint32_t data,local;
    if(!yo3_word(duel_read,NULL,(uint32_t)(uintptr_t)game_address(0x82d2c0),&data) || !yo3_word(duel_read,NULL,data+0x1b0,&local)) {
        duel_observer_log("unreadable",NULL);duel_pending.active=0;return;
    }
    Yo3Snapshot snapshot; int state=yo3_duel_snapshot(duel_read,NULL,duel_pending.scene,local,&snapshot);
    if(state==0 && GetTickCount()-duel_pending.started<15000) return;
    if(state!=1) duel_observer_log(state==0?"timeout":"unreadable",NULL);
    else duel_observer_log(yo3_snapshot_hash(snapshot.inventory,snapshot.used)==duel_pending.inventory
        && yo3_snapshot_hash(snapshot.stats,snapshot.stat_used)==duel_pending.stats?"pass":"mismatch",&snapshot);
    duel_pending.active=0;
}
static void __attribute__((fastcall,force_align_arg_pointer)) duel_observer_dispatch(unsigned id,uint32_t *params,void *scene) {
    if(id==YO3_CHECKPOINT) {
        if(duel_pending.active) duel_observer_log("superseded",NULL);
        duel_pending.schema=params[0];duel_pending.sequence=params[1];duel_pending.inventory=params[2];duel_pending.stats=params[3];
        duel_pending.scene=(uint32_t)(uintptr_t)scene;duel_pending.started=GetTickCount();duel_pending.active=1;
        if(params[0]!=YO3_SNAPSHOT_SCHEMA) { duel_observer_log("unsupported-schema",NULL);duel_pending.active=0; }
        return;
    }
    if(id==YO3_TAG_COMMAND) { tag_duel_command(params,scene); return; }
    if(id==YO3_TAG_SLIDE_COMMAND) { tag_slide_command(params,scene); tag_slide_holding=1; return; }
    if(id==YO3_THINKING_COMMAND) { duel_thinking_command(params); return; }
    if(id==YO3_ROULETTE_MARKER) { hand_roulette_command(params,scene); hand_roulette_holding=1; return; }
    if(id==YO3_DESTINY_COMMAND) { destiny_draw_command(params,scene); destiny_draw_holding=1; return; }
    if(duel_numbers_command(id,params)) return;
    if(id==YO3_PAUSE) {
        if(duel_pause.active) duel_request_send(YO3_CAUGHT_UP,"seq",duel_pause.seq);
        duel_pause.seq=params[0];duel_pause.scene=(uint32_t)(uintptr_t)scene;duel_pause.started=GetTickCount();duel_pause.active=1;
        return;
    }
    if(id==YO3_SETTLE) {
        duel_settle.seq=params[0];duel_settle.scene=(uint32_t)(uintptr_t)scene;duel_settle.started=GetTickCount();duel_settle.active=1;
        return;
    }
    if(chain_field_command(id,params)) return;
    ((void (__attribute__((fastcall)) *)(unsigned,uint32_t *,void *))game_address(0x514290))(id,params,scene);
}
static void __attribute__((fastcall,force_align_arg_pointer)) duel_observer_update(void *scene,void *unused) {
    (void)unused;
    usable_lights_frame(scene); /* before the commands: the next question's lights may come among them */
    if(!tag_slide_holding && !hand_roulette_holding && !destiny_draw_holding) ((void (__attribute__((thiscall)) *)(void *))game_address(0x515a30))(scene);
    tag_slide_holding=tag_slide_frame(scene);
    hand_roulette_holding=hand_roulette_frame(scene);
    destiny_draw_holding=destiny_draw_frame(scene);
    duel_observer_poll(scene);
    duel_settle_poll(scene);
    duel_pause_poll(scene);
    chain_stop_poll();
    duel_thinking_tick();
    duel_numbers_frame();
    npc_chat_frame(scene);
}
static int duel_observer_install(void) {
    BYTE *base=(BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt=(IMAGE_NT_HEADERS32 *)(base+((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if(nt->OptionalHeader.SizeOfImage<0x0f44c2) return 1; /* Standalone import fixtures. */
    if(nt->OptionalHeader.SizeOfImage<0x1159ef) return 0;
    BYTE *call=base+0x114212,*update=base+0x1159ea;
    if(!yo3_snapshot_call_ok(call,5) || !yo3_snapshot_update_ok(update,5,(uint32_t)(uintptr_t)game_address(0x515a30))) return 0;
    DWORD old;
    if(!VirtualProtect(call,5,PAGE_EXECUTE_READWRITE,&old)) return 0;
    LONG offset=(BYTE *)duel_observer_dispatch-(call+5);memcpy(call+1,&offset,4);
    FlushInstructionCache(GetCurrentProcess(),call,5);
    DWORD ignored;if(!VirtualProtect(call,5,old,&ignored)) return 0;
    if(!VirtualProtect(update,5,PAGE_EXECUTE_READWRITE,&old)) return 0;
    DWORD target=(DWORD)(uintptr_t)duel_observer_update;memcpy(update+1,&target,4);
    FlushInstructionCache(GetCurrentProcess(),update,5);
    return VirtualProtect(update,5,old,&ignored)!=0;
}
#endif
