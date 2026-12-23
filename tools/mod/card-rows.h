#ifndef YO3_CARD_ROWS_H
#define YO3_CARD_ROWS_H
/* Cards past row 0x1FFF. The game counts cards by CARD_Prop row in tables of 0x2000 entries and never checks the row; it had
 * 4,834. The added cards passed 0x2000 in v0.1.64, and a deck with one of those broke the game as Edit Deck, Load Deck or
 * Select Deck read it (#151, #152): 0x415310 counts its copies on its own stack, so the row added 1 to whatever its callers
 * kept there (a movie's address, a return address), another crash for each card. Every such table gets a word or byte for
 * every 16-bit row: that one and the trunk's in the DLL, the previews' object made larger. docs/client-internals.md,
 * "Tables by card row". All sites or none; without them the added cards aren't safe, so the game isn't started. */
#include <windows.h>
#include "card-rows-logic.h"
#include "game-image.h"

uint16_t card_rows_deck[YO3_ROWS], card_rows_trunk[YO3_ROWS + 1]; /* the trunk is filled from row 1 */
BYTE card_rows_new[YO3_ROWS + 1];

/* 0x41536F: eax is 0 there and set again before use, as ecx and edi; edx is kept. */
void card_rows_deck_zero(void);
/* 0x4153C2: the row in edi, its count now to eax; the rest kept. */
void card_rows_deck_count(void);
/* 0x4632E4: edi, the trunk being made, becomes its first counted word (row 1), and its "new" and later tag bytes start at 0;
 * the rest kept (eax is the 0 the game then fills the table with). */
void card_rows_trunk_start(void);
__asm__(".text\n"
    ".globl _card_rows_deck_zero\n_card_rows_deck_zero:\n"
    " mov $_card_rows_deck, %edi\n mov $0x8000, %ecx\n xor %eax, %eax\n rep stosl\n ret\n"
    ".globl _card_rows_deck_count\n_card_rows_deck_count:\n"
    " incw _card_rows_deck(,%edi,2)\n movzwl _card_rows_deck(,%edi,2), %eax\n ret\n"
    ".globl _card_rows_trunk_start\n_card_rows_trunk_start:\n"
    " push %eax\n push %ecx\n xor %eax, %eax\n lea 0x657e(%edi), %edi\n mov $0x800, %ecx\n rep stosl\n"
    " mov $_card_rows_new, %edi\n mov $0x4000, %ecx\n rep stosl\n"
    " mov $_card_rows_trunk+2, %edi\n pop %ecx\n pop %eax\n ret\n");

static uint32_t card_rows_target(int what) {
    switch (what) {
    case YO3_ROWS_DECK_ZERO: return (uint32_t)(uintptr_t)card_rows_deck_zero;
    case YO3_ROWS_DECK_COUNT: return (uint32_t)(uintptr_t)card_rows_deck_count;
    case YO3_ROWS_TRUNK_START: return (uint32_t)(uintptr_t)card_rows_trunk_start;
    case YO3_ROWS_TRUNK_COUNTS: return (uint32_t)(uintptr_t)card_rows_trunk;
    case YO3_ROWS_TRUNK_NEW: return (uint32_t)(uintptr_t)card_rows_new;
    }
    return 0;
}
static int card_rows_install(void) {
    BYTE *base = (BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt = (IMAGE_NT_HEADERS32 *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if (nt->OptionalHeader.SizeOfImage < 0x42e000) return 1; /* contract fixtures: no game to look at */
    for (size_t i = 0; i < YO3_ROWS_SITES; ++i)
        if (memcmp(game_address(yo3_rows_sites[i].address), yo3_rows_sites[i].was, yo3_rows_sites[i].n)) return 0;
    for (size_t i = 0; i < YO3_ROWS_SITES; ++i) {
        const Yo3RowsSite *s = &yo3_rows_sites[i];
        BYTE *site = (BYTE *)game_address(s->address), bytes[11]; DWORD previous, ignored;
        yo3_rows_bytes(s, (uint32_t)(uintptr_t)site, card_rows_target(s->what), bytes);
        if (!VirtualProtect(site, s->n, PAGE_EXECUTE_READWRITE, &previous)) return 0;
        memcpy(site, bytes, s->n);
        FlushInstructionCache(GetCurrentProcess(), site, s->n); VirtualProtect(site, s->n, previous, &ignored);
    }
    return 1;
}
#endif
