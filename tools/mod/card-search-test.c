/* The card search's matcher (card-search-logic.h), without the game: every word of the query, ignoring case and
 * punctuation, and the instruction swap. */
#include <assert.h>
#include <stdio.h>
#include "card-search-logic.h"

int main(void) {
    const wchar_t *name=L"Red-Eyes B. Dragon";
    assert(yo3_wcsistr(name,L"red")==name);
    assert(yo3_wcsistr(name,L"RED")==name);
    assert(yo3_wcsistr(name,L"dragon"));
    assert(yo3_wcsistr(name,L"Eyes B"));
    assert(yo3_wcsistr(name,L"")==name);
    assert(!yo3_wcsistr(name,L"blue"));
    assert(!yo3_wcsistr(name,L"Dragons"));
    assert(!yo3_wcsistr(NULL,L"x") && !yo3_wcsistr(name,NULL));
    /* Words in any order, each found somewhere; punctuation (hyphens, dots, quotes) ignored on both sides. */
    const wchar_t *blue=L"Blue-Eyes White Dragon";
    assert(yo3_wcsistr(blue,L"white dragon"));
    assert(yo3_wcsistr(blue,L"dragon white"));
    assert(yo3_wcsistr(blue,L"blue eyes"));
    assert(yo3_wcsistr(blue,L"blueeyes"));
    assert(yo3_wcsistr(blue,L"Blue-Eyes"));
    assert(yo3_wcsistr(blue,L"  eyes   "));
    assert(yo3_wcsistr(blue,L"   ")==blue);
    assert(!yo3_wcsistr(blue,L"dragon black"));
    assert(yo3_wcsistr(name,L"b dragon"));
    assert(yo3_wcsistr(L"Gaia The Fierce Knight's charge",L"knights"));
    assert(yo3_wcsistr(L"When this card is destroyed, draw 1 card.",L"destroyed draw"));
    assert(!yo3_wcsistr(L"When this card is destroyed, draw 1 card.",L"destroyed discard"));
    /* The game's own tests of the query (wcsstr(L"$R", query)) stay as they were. */
    assert(!yo3_wcsistr(L"$R",L"red eyes"));
    assert(yo3_wcsistr(L"$R",L"$"));
    /* Name and effect text together: the name's call notes the words it found, the text's call adds its own. */
    const wchar_t *gaia=L"Gaia the Dragon Champion", *gaia_text=L"\"Gaia The Fierce Knight\" + \"Curse of Dragon\"";
    yo3_search_forget();
    assert(!yo3_search_name(gaia,L"champion fierce"));
    assert(yo3_search_text(gaia_text,L"champion fierce")==gaia_text);
    assert(!yo3_search_name(gaia,L"champion destroy"));
    assert(!yo3_search_text(gaia_text,L"champion destroy"));
    /* A name that matches alone, or a text search without the name's, carries nothing over. */
    assert(yo3_search_name(gaia,L"dragon")==gaia);
    assert(!yo3_search_text(L"Knight",L"champion knight"));
    assert(!yo3_search_name(gaia,L"champion fierce"));
    yo3_search_forget();
    assert(!yo3_search_text(gaia_text,L"champion fierce"));
    /* The name's note is for the card's own text alone: used once. */
    assert(!yo3_search_name(gaia,L"champion fierce"));
    assert(yo3_search_text(gaia_text,L"champion fierce"));
    assert(!yo3_search_text(gaia_text,L"champion fierce"));
    /* Both name forms add to the note. */
    assert(!yo3_search_name(L"Gaia",L"gaia champion fierce"));
    assert(!yo3_search_name(gaia,L"gaia champion fierce"));
    assert(yo3_search_text(L"Fierce",L"gaia champion fierce"));
    assert(!yo3_search_name(L"Gaia",L"gaia champion fierce"));
    assert(!yo3_search_text(L"Fierce",L"gaia champion fierce"));
    /* More than 32 words: each must still be found, in one field or the other. */
    assert(yo3_wcsistr(gaia,L"a a a a a a a a a a a a a a a a a a a a a a a a a a a a a a a a a a gaia"));
    assert(!yo3_wcsistr(gaia,L"a a a a a a a a a a a a a a a a a a a a a a a a a a a a a a a a a a zzz"));
    /* mov edi, [0x758580] -> mov edi, imm32; nop */
    unsigned char code[6]={0x8b,0x3d,0x80,0x85,0x75,0x00};
    assert(yo3_card_search_load_ok(code,0x758580));
    assert(!yo3_card_search_load_ok(code,0x758584));
    yo3_card_search_load(code,0x12345678);
    const unsigned char swapped[6]={0xbf,0x78,0x56,0x34,0x12,0x90};
    assert(!memcmp(code,swapped,6));
    assert(!yo3_card_search_load_ok(code,0x758580));
    /* The duel's name search (The True Name): off, the name contains the text as typed, ignoring case. */
    const wchar_t *obelisk=L"Obelisk the Tormentor", *effect=L"Cannot be targeted by card effects. Tribute 2 monsters: destroy all monsters your opponent controls.";
    assert(yo3_name_search(obelisk,effect,L"tormentor"));
    assert(yo3_name_search(obelisk,effect,L"Obelisk the"));
    assert(yo3_name_search(obelisk,effect,L""));
    assert(!yo3_name_search(obelisk,effect,L"tormentor obelisk"));
    assert(!yo3_name_search(obelisk,effect,L"tribute"));
    /* Fuzzy: words in any order, in the name or the text; a typo in a name word, or its start while typing. */
    assert(yo3_name_search(obelisk,effect,L"\x01" L"tormentor obelisk"));
    assert(yo3_name_search(obelisk,effect,L"\x01" L"obelisk tribute"));
    assert(yo3_name_search(obelisk,effect,L"\x01" L"obleisk"));
    assert(yo3_name_search(obelisk,effect,L"\x01" L"obelsk"));
    assert(yo3_name_search(obelisk,effect,L"\x01" L"tormnetor"));
    assert(yo3_name_search(obelisk,effect,L"\x01" L"torm"));
    assert(yo3_name_search(obelisk,effect,L"\x01"));
    assert(yo3_name_search(L"Blue-Eyes White Dragon",NULL,L"\x01" L"blue eyse drgon"));
    assert(yo3_name_search(L"Blue-Eyes White Dragon",NULL,L"\x01" L"blue-eyes"));
    assert(!yo3_name_search(obelisk,effect,L"\x01" L"slifer"));
    assert(!yo3_name_search(obelisk,effect,L"\x01" L"obelisk slifer"));
    assert(!yo3_name_search(L"Mystical Elf",NULL,L"\x01" L"elf dragon"));
    assert(!yo3_name_search(L"Dark Hole",NULL,L"\x01" L"dark hold x"));
    assert(!yo3_name_search(L"Ojama Red",NULL,L"\x01" L"obelisk"));
    /* The placeholder: one per mode, English for a language the game doesn't number. */
    assert(!strcmp(yo3_name_search_hint(1,1),"Name or effect, any order"));
    assert(!strcmp(yo3_name_search_hint(1,0),"Exact card name"));
    assert(!strcmp(yo3_name_search_hint(7,0),"Exact card name") && strcmp(yo3_name_search_hint(2,1),yo3_name_search_hint(1,1)));
    /* Short words take no typo: "hole" isn't "hold", "elf" isn't "elk". */
    assert(!yo3_name_search(L"Mystical Elf",NULL,L"\x01" L"elk"));
    assert(yo3_name_search(L"Dark Hole",NULL,L"\x01" L"hold"));
    puts("PASS: the card search matches every word ignoring case and punctuation, across name and text, and only the expected loads are swapped");
    return 0;
}
