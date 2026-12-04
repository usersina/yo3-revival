#ifndef YO3_NPC_DUEL_LOG_H
#define YO3_NPC_DUEL_LOG_H
/* NPC duels leave a duel log too. After a duel DuelResult's tick (0x512070) reads the `dlogURL` of the 0x2009 result and
 * starts its download (0x498700) only when MainGamen +0x804 is 0: 0x5122DF `cmp dword [eax+0x804],0` then `jne
 * 0x5123BD` (the step's end), and the flag is set for NPC duels. The server now keeps a log of NPC duels and sends its
 * URL (crates/yo3-server/src/front.rs, finish_duel); this removes that jump, so the step runs for both kinds of duel.
 * With no dlogURL the step does nothing, as before (0x512364: an empty text). Byte-guarded: the compare and the jump.
 * Evidence: docs/protocol.md, "Duel log files". */
#define YO3_NPC_LOG_SITE 0x1122df
static int yo3_npc_log_ok(const unsigned char *bytes, size_t length) {
    static const unsigned char expected[]={0x83,0xb8,0x04,0x08,0,0,0, 0x0f,0x85,0xd1,0,0,0};
    return length==sizeof expected && !memcmp(bytes,expected,sizeof expected);
}
/* A replay's NPC (#97). The replay builder (0x524330) makes each player block's data from the file and never sets its
 * `npc_id`, so the block loader (0x51BF90, DuelManager's player block vtable slot 0x7B3864: `npc_id` to +0x400, then the
 * player loader 0x51C260 when 0, else the NPC loader 0x51C4F0) loads both sides as players: the NPC's portrait was the
 * player's avatar, its cut-ins an avatar's (DuelManager's setup 0x50F450 picks CutinForNPC by +0x400; the faces, 0x4F8180,
 * pick np%03df%d.png by it too). The server marks an NPC's block with a country no country has (duellog.rs NPC_MARK,
 * "\1N"): its `npc_id` becomes its `player_id`, the NPC's id, through the data's own setter (vtable +0x10, as 0x524330
 * sets `player_id`), before the game's loader reads it. Live duels' blocks never carry the mark. */
#define NPC_LOG_BLOCK_SLOT 0x7b3864
static unsigned (__attribute__((thiscall)) *npc_block_original)(void *, void *);
static unsigned __attribute__((thiscall,force_align_arg_pointer)) npc_block_load(void *self, void *data) {
    char country[8];
    if(data && game_text(data,"country",country,sizeof country) && !strcmp(country,"\001N")) {
        unsigned id=game_uint(game_field(data,"player_id"));
        if(id>=120 && !game_uint(game_field(data,"npc_id"))) {
            GameString key; game_string(&key,"npc_id");
            ((void (__attribute__((thiscall)) *)(void *,GameString,unsigned))(*(DWORD **)data)[0x10/4])(data,key,id);
            /* A tag duel's partners (duel.rs, Duel::replay): the player's in its wins, the NPC's in its losses. */
            BYTE *blocks=*(BYTE **)game_address(0x82d2bc);
            unsigned side=blocks && (BYTE *)self==blocks+0x408 ? 1 : 0;
            unsigned mine=game_uint(game_field(data,"n_win")), theirs=game_uint(game_field(data,"n_lose"));
            tag_replay_partner[side]=theirs>=120?theirs:0;
            tag_replay_partner[side^1]=mine>=120?mine:0;
            char line[128]; snprintf(line,sizeof line,"[YO3 MOD] replay: side %u is NPC %u (partners %u, %u)\r\n",side,id,mine,theirs);
            starter_log(line);
        }
    }
    return npc_block_original(self,data);
}
static int npc_duel_log_install(void) {
    BYTE *base=(BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt=(IMAGE_NT_HEADERS32 *)(base+((IMAGE_DOS_HEADER *)base)->e_lfanew);
    /* As deck-upload.h: the contract fixtures are small executables; the other guards have identified v1.153. */
    if(nt->OptionalHeader.SizeOfImage<0x42e000) return 1;
    BYTE *site=base+YO3_NPC_LOG_SITE;
    if(!yo3_npc_log_ok(site,13)) return 0;
    BYTE *jump=site+7; DWORD previous;
    if(!VirtualProtect(jump,6,PAGE_EXECUTE_READWRITE,&previous)) return 0;
    memset(jump,0x90,6);
    FlushInstructionCache(GetCurrentProcess(),jump,6);
    DWORD ignored; if(!VirtualProtect(jump,6,previous,&ignored)) return 0;
    DWORD *slot=(DWORD *)(base+(NPC_LOG_BLOCK_SLOT-0x400000));
    if(*slot!=(DWORD)(uintptr_t)(base+(0x51bf90-0x400000))) return 0;
    npc_block_original=(void *)(uintptr_t)*slot;
    if(!VirtualProtect(slot,4,PAGE_READWRITE,&previous)) return 0;
    *slot=(DWORD)(uintptr_t)npc_block_load;
    return VirtualProtect(slot,4,previous,&ignored)!=0;
}
#endif
