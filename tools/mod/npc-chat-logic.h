#ifndef YO3_NPC_CHAT_LOGIC_H
#define YO3_NPC_CHAT_LOGIC_H
/* The Opponent tab's upkeep (npc-chat.h), without the game. ChatWindow keeps its tabs in byte +0xEC: tab 2's slot is the
 * 3-bit field at bits 2-4 (ChatWindow's tab switch 0x439BF0: 1 = the Opponent tab, 2 and 4 = the team's tabs, 0 = none). */
#include <stdint.h>

#define YO3_CHAT_DUEL_KIND_PLAYERS 2u
#define YO3_CHAT_RECHECK_FRAMES 20u

/* Is tab 2's slot empty? A team's tab in it is left alone. */
static int yo3_npc_chat_slot_free(uint8_t tabs) { return ((tabs >> 2) & 7u) == 0; }

/* A duel scene that has an opponent to talk to: an NPC (MainGamen +0x808) or a duel between players (+0x94 is 2). */
static int yo3_npc_chat_wanted(uint32_t npc, uint32_t kind, int replaying) {
    return !replaying && (npc != 0 || kind == YO3_CHAT_DUEL_KIND_PLAYERS);
}

/* No duel scene has updated for a while: the duel's own chat tabs are done with. */
#define YO3_CHAT_OVER_MS 3000u
static __attribute__((unused)) int yo3_npc_chat_over(uint32_t now, uint32_t seen) { return now - seen > YO3_CHAT_OVER_MS; }

/* Look at the tab on a new scene's first update, then every YO3_CHAT_RECHECK_FRAMES updates: a scene seen again at the
 * same address (back-to-back duels) is still a new duel, and the game can close the tab under us. */
static int yo3_npc_chat_check_due(int fresh, unsigned *frames) {
    if(fresh) { *frames = 0; return 1; }
    return ++*frames % YO3_CHAT_RECHECK_FRAMES == 0;
}

/* A line of chat type 4 (the opponent's) in a name colour the table left white (0): red, like an NPC's name plate. Type 5
 * (a tag partner) only for an NPC's id (120 up to the players' first id 1001), as before. Other colours stay. */
__attribute__((unused)) static int yo3_npc_chat_colour(int colour, uint32_t type, uint32_t from_id) {
    if(colour != 0) return colour;
    if(type == 4) return 11;
    if(type == 5 && from_id >= 120 && from_id <= 1000) return 11;
    return colour;
}
#endif
