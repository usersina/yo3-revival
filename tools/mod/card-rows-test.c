/* card-rows.h: the stubs run on rows past 0x1FFF, each patch encoded, and (given yo3.exe) each site's bytes in the game. */
#undef NDEBUG
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include "card-rows.h"

static uint32_t deck_count(uint32_t row) {
    uint32_t count;
    __asm__ volatile("call _card_rows_deck_count" : "=a"(count) : "D"(row) : "cc", "memory");
    return count;
}
static void game_sites(const char *path) {
    FILE *f = fopen(path, "rb"); assert(f);
    size_t room = 0x1000000, n; BYTE *exe = malloc(room); assert(exe); n = fread(exe, 1, room, f); fclose(f);
    IMAGE_NT_HEADERS32 *nt = (IMAGE_NT_HEADERS32 *)(exe + ((IMAGE_DOS_HEADER *)exe)->e_lfanew);
    IMAGE_SECTION_HEADER *s = IMAGE_FIRST_SECTION(nt);
    for (size_t i = 0; i < YO3_ROWS_SITES; ++i) {
        uint32_t rva = yo3_rows_sites[i].address - 0x400000u; int found = 0;
        for (int k = 0; k < nt->FileHeader.NumberOfSections; ++k)
            if (rva >= s[k].VirtualAddress && rva < s[k].VirtualAddress + s[k].SizeOfRawData) {
                size_t at = rva - s[k].VirtualAddress + s[k].PointerToRawData; assert(at + 11 <= n);
                found = !memcmp(exe + at, yo3_rows_sites[i].was, yo3_rows_sites[i].n);
            }
        if (!found) { printf("FAIL: site 0x%x is not the game's code\n", (unsigned)yo3_rows_sites[i].address); exit(1); }
    }
    puts("PASS: every card table site is the game's code");
}
int main(int argc, char **argv) {
    /* Deck counts: a fresh table each deck, every 16-bit row its own, ebx/esi/edx/edi as they were. */
    card_rows_deck[8892] = 7; card_rows_deck[0] = 7; card_rows_deck[0xffff] = 7;
    uint32_t a = 1, c = 1, d = 5, di = 1;
    __asm__ volatile("call _card_rows_deck_zero" : "+a"(a), "+c"(c), "+D"(di), "+d"(d) :: "cc", "memory");
    assert(!a && d == 5 && !card_rows_deck[0] && !card_rows_deck[8892] && !card_rows_deck[0xffff]);
    assert(deck_count(8892) == 1 && deck_count(8892) == 2 && deck_count(8291) == 1 && deck_count(0xffff) == 1);

    /* The trunk: its bytes from +0x657E to +0x857D zeroed and nothing past them; edi at the count of row 1. */
    static BYTE trunk[0x9000]; memset(trunk, 0xee, sizeof trunk); memset(card_rows_new, 1, sizeof card_rows_new);
    a = 0; c = 9; d = 5; di = (uint32_t)(uintptr_t)trunk;
    __asm__ volatile("call _card_rows_trunk_start" : "+a"(a), "+c"(c), "+D"(di), "+d"(d) :: "cc", "memory");
    assert(a == 0 && c == 9 && d == 5 && di == (uint32_t)(uintptr_t)(card_rows_trunk + 1));
    assert(trunk[0x657d] == 0xee && !trunk[0x657e] && !trunk[0x857d] && trunk[0x857e] == 0xee);
    assert(!card_rows_new[0] && !card_rows_new[YO3_ROWS - 1]);
    assert(di + YO3_ROWS * 2 <= (uint32_t)(uintptr_t)(card_rows_trunk + YO3_ROWS + 1)); /* the game's fill from there */

    assert(YO3_ROWS_COUNTS == 0x18 + 2 * YO3_ROWS && 0x16 + 2 * 0xffff + 2 <= YO3_ROWS_COUNTS);
    for (size_t i = 0; i < YO3_ROWS_SITES; ++i) {
        const Yo3RowsSite *s = &yo3_rows_sites[i];
        uint8_t out[11]; uint32_t v;
        assert(s->n <= 11 && s->at + 4 <= s->n && (!i || s->address >= s[-1].address + s[-1].n || s->address < s[-1].address));
        yo3_rows_bytes(s, 0x500000, 0x10002000, out); memcpy(&v, out + s->at, 4);
        if (out[0] == 0xe8) assert(s->at == 1 && 0x500000 + 5 + v == 0x10002000);
        else if (s->what == YO3_ROWS_VALUE) assert(v == s->value);
        else assert(v == 0x10002000 + s->value);
    }
    assert(card_rows_install()); /* not the game: nothing to patch, no reason to refuse */
    puts("PASS: cards counted by row past 0x1FFF");
    if (argc > 1) game_sites(argv[1]);
    return 0;
}
