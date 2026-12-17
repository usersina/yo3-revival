#ifndef YO3_USABLE_LIGHTS_LOGIC_H
#define YO3_USABLE_LIGHTS_LOGIC_H
/* Which places light up in the player's own Main and Battle Phase (usable-lights.h), from their command bits. */
#include <stdint.h>
#define YO3_BIT_SPECIAL_SUMMON (1u<<2)
#define YO3_BIT_ACTIVATE (1u<<3)
#define YO3_ZONE_HAND 0xbu
#define YO3_ZONE_EXTRA 0xcu
#define YO3_ZONE_LAST 0xfu

/* What lights a place, as bits of its commands: on a pile (Extra Deck, Deck, Graveyard, banished) a card to Special
 * Summon and an effect to activate; in the hand a card that can be Special Summoned from there. Not the rest of the hand
 * or the field: nearly every card has some command, and everything lit says nothing. */
static uint32_t usable_light(unsigned zone, uint32_t bits) {
    if(zone>=YO3_ZONE_EXTRA && zone<=YO3_ZONE_LAST) return bits&(YO3_BIT_SPECIAL_SUMMON|YO3_BIT_ACTIVATE);
    return zone==YO3_ZONE_HAND?bits&YO3_BIT_SPECIAL_SUMMON:0;
}
#endif
