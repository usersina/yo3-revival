/* Which places light up in the player's own phases (usable-lights-logic.h), without the game. */
#include <assert.h>
#include <stdio.h>
#include "usable-lights-logic.h"

int main(void) {
    const uint32_t attack=1u<<0, details=1u<<1, summon=1u<<4, set=1u<<6, surrender=1u<<10, view=1u<<11;
    for(unsigned pile=YO3_ZONE_EXTRA; pile<=YO3_ZONE_LAST; ++pile) {
        assert(usable_light(pile,view|YO3_BIT_ACTIVATE)==YO3_BIT_ACTIVATE);
        assert(usable_light(pile,view|YO3_BIT_SPECIAL_SUMMON)==YO3_BIT_SPECIAL_SUMMON);
        /* Only to look through, or the Deck's Surrender: nothing to use. */
        assert(!usable_light(pile,view) && !usable_light(pile,details) && !usable_light(pile,surrender) && !usable_light(pile,0));
    }
    /* The hand: a Special Summon from it, not every Summon, Set and Spell. */
    assert(usable_light(YO3_ZONE_HAND,summon|set|YO3_BIT_SPECIAL_SUMMON));
    assert(!usable_light(YO3_ZONE_HAND,summon|set) && !usable_light(YO3_ZONE_HAND,YO3_BIT_ACTIVATE));
    for(unsigned zone=0; zone<YO3_ZONE_HAND; ++zone) assert(!usable_light(zone,attack|YO3_BIT_ACTIVATE));
    assert(!usable_light(16,YO3_BIT_ACTIVATE));
    puts("PASS: in the player's phases only piles with something usable and hand cards to Special Summon light up");
    return 0;
}
