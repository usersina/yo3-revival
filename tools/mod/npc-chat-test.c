/* The Opponent tab's upkeep and its name colour (npc-chat-logic.h), without the game. */
#include <assert.h>
#include <stdio.h>
#include "npc-chat-logic.h"

int main(void) {
    assert(yo3_npc_chat_slot_free(0x00) && yo3_npc_chat_slot_free(0xe3));   /* bits 2-4 empty, others ignored */
    assert(!yo3_npc_chat_slot_free(0x04));                                  /* the Opponent tab is on */
    assert(!yo3_npc_chat_slot_free(0x08) && !yo3_npc_chat_slot_free(0x10)); /* a team's tab: left alone */

    assert(yo3_npc_chat_wanted(120, 0, 0));      /* an NPC duel */
    assert(yo3_npc_chat_wanted(0, 2, 0));        /* a duel between players */
    assert(!yo3_npc_chat_wanted(0, 0, 0));       /* neither */
    assert(!yo3_npc_chat_wanted(120, 2, 1));     /* a replay */

    unsigned frames = 7;
    assert(yo3_npc_chat_check_due(1, &frames) && frames == 0);   /* a new scene: at once */
    int due = 0;
    for(unsigned i = 0; i < 2 * YO3_CHAT_RECHECK_FRAMES; i++) due += yo3_npc_chat_check_due(0, &frames);
    assert(due == 2);                                            /* then every 20th update */

    assert(yo3_npc_chat_colour(0, 4, 1002) == 11);   /* the opponent in a duel between players */
    assert(yo3_npc_chat_colour(0, 4, 130) == 11);    /* an NPC */
    assert(yo3_npc_chat_colour(10, 4, 1001) == 10);  /* your own line stays cyan */
    assert(yo3_npc_chat_colour(12, 4, 1002) == 12);  /* a friend stays green */
    assert(yo3_npc_chat_colour(0, 5, 130) == 11);    /* an NPC partner */
    assert(yo3_npc_chat_colour(0, 5, 1002) == 0);    /* a player partner is not the opponent */
    assert(yo3_npc_chat_colour(0, 2, 1002) == 0);    /* a whisper */
    assert(!yo3_npc_chat_over(5000, 4000) && yo3_npc_chat_over(8000, 4000));
    assert(!yo3_npc_chat_over(100, 0xffffffffu));     /* the tick count wrapped */
    puts("npc chat logic ok");
    return 0;
}
