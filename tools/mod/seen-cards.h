#ifndef YO3_SEEN_CARDS_H
#define YO3_SEEN_CARDS_H
/* The other side's Set cards an effect lets the player look at (Mind Scan, #150). The card panel previews the field card
 * under the pointer (0x50B9C0) only when 0x4FB7B0 (ESI the card, the answer in AL) says it is seen: face up, or on the
 * player's own side. The server gives a hidden card's table entry no row, so a face-down card with one (0x523D40: ECX the
 * uid, the row in EAX) is one the player may look at: it is previewed too. Only that call changes; the hover frame, the
 * labels and the drawing keep the game's own test, so the card stays a card back on the field. Another build keeps the
 * game's: nothing is patched. */
#include <windows.h>
#include <string.h>
#include "game-image.h"
#define YO3_SEEN_CALL 0x50baf8u

void *seen_cards_game __asm__("_seen_cards_game"), *seen_cards_row __asm__("_seen_cards_row");
void seen_cards_visible(void);
__asm__(".text\n.globl _seen_cards_visible\n_seen_cards_visible:\n"
    " call *_seen_cards_game\n test %al, %al\n jne 1f\n"
    " testb $1, 0x44(%esi)\n je 1f\n" /* no card shown there: al is 0 */
    " mov 0x30(%esi), %ecx\n call *_seen_cards_row\n test %eax, %eax\n setne %al\n"
    "1: ret\n");

static int seen_cards_install(void) {
    static const BYTE expected[5] = {0xE8, 0xB3, 0xFC, 0xFE, 0xFF}; /* call 0x4FB7B0 */
    BYTE *base = (BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt = (IMAGE_NT_HEADERS32 *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if (nt->OptionalHeader.SizeOfImage < 0x42e000) return 0;
    BYTE *at = (BYTE *)game_address(YO3_SEEN_CALL);
    if (memcmp(at, expected, sizeof expected)) return 0;
    seen_cards_game = (void *)game_address(0x4fb7b0); seen_cards_row = (void *)game_address(0x523d40);
    DWORD previous, ignored;
    if (!VirtualProtect(at, 5, PAGE_EXECUTE_READWRITE, &previous)) return 0;
    LONG to = (LONG)((BYTE *)(uintptr_t)seen_cards_visible - (at + 5)); memcpy(at + 1, &to, 4);
    FlushInstructionCache(GetCurrentProcess(), at, 5); VirtualProtect(at, 5, previous, &ignored);
    return 1;
}
#endif
