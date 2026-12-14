#ifndef YO3_CARD_SEARCH_H
#define YO3_CARD_SEARCH_H
/* Issue #54: the card search ignores case. Edit Deck's Search Text and the card lists at Blister's (trade and rental)
 * both call TextSearchExecute (0x4955C0, 0x466FA0), which filters the list shown with 0x416C10: a card stays when the
 * text is in its name (0x5374B0, or its reading 0x537570) or, with Card Text ticked, its text (0x537510), compared by
 * msvcrt's wcsstr. So "red" finds nothing while "Red" finds Red-Eyes. The matcher loads wcsstr into edi twice
 * (0x416D40, 0x416DDD: `mov edi, [0x758580]`) and is called from nowhere else; both loads are redirected to
 * yo3_wcsistr (card-search-logic.h): every word of the query, in any order, ignoring case and punctuation.
 * Edit Deck's search starts from the whole trunk: Konami's filtered the list shown, so a second search searched the
 * first one's results. Its TextSearchExecute (0x466FA0) first runs the game's own Reset (KabanSortExec 13, 0x465D50:
 * the master list [trunk+0x68] copied over the shown one [trunk+0x64], every filter's choices cleared) and unlights
 * every filter's button, as the Reset button does.
 * Live: docs/client-internals.md "Card search". */
#include "card-search-logic.h"
#include "detour.h"
#include "gfx.h"

static const DWORD yo3_card_search_loads[]={0x16d40,0x16ddd};

typedef int (__cdecl *CardSearchCallback)(void *);
static CardSearchCallback card_search_text_original;
/* Edit Deck's TextSearchExecute (an FxDelegate callback: the trunk at params+0x10, the arguments at +0x18, their
 * count at +0x1C): the game's Reset first, with the same params and the arguments [13, false, 0, 0]. */
static int __cdecl __attribute__((force_align_arg_pointer)) card_search_text(BYTE *params) {
    BYTE reset[0x20];
    GfxValue args[4] = { gfx_num(13), gfx_bool(0), gfx_num(0), gfx_num(0) };
    memcpy(reset, params, sizeof reset);
    *(GfxValue **)(reset + 0x18) = args;
    *(unsigned *)(reset + 0x1c) = 4;
    ((CardSearchCallback)game_address(0x465d50))(reset);
    /* As the Reset button leaves it: every filter's button unlit (0x4685E0, stdcall(trunk, id, on): the button bar's
     * KabanSearchReturn), Reset's own too; the search then lights Search Text's. */
    BYTE *trunk = *(BYTE **)(params + 0x10);
    if (trunk)
        for (int id = 0; id <= 13; ++id)
            ((void (__stdcall *)(void *, int, int))game_address(0x4685e0))(trunk - 0x2c, id, 0);
    return card_search_text_original(params);
}

static int card_search_install(void) {
    BYTE *base=(BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt=(IMAGE_NT_HEADERS32 *)(base+((IMAGE_DOS_HEADER *)base)->e_lfanew);
    /* As deck-upload.h: the contract fixtures keep their own code at this address. */
    if(nt->OptionalHeader.SizeOfImage<0x42e000) return 1;
    unsigned long iat=(unsigned long)(uintptr_t)game_address(0x758580);
    for(size_t i=0;i<sizeof yo3_card_search_loads/sizeof *yo3_card_search_loads;++i)
        if(!yo3_card_search_load_ok(base+yo3_card_search_loads[i],iat)) return 0;
    for(size_t i=0;i<sizeof yo3_card_search_loads/sizeof *yo3_card_search_loads;++i) {
        BYTE *site=base+yo3_card_search_loads[i]; DWORD previous, ignored;
        if(!VirtualProtect(site,6,PAGE_EXECUTE_READWRITE,&previous)) return 0;
        yo3_card_search_load(site,(unsigned long)(uintptr_t)yo3_wcsistr);
        FlushInstructionCache(GetCurrentProcess(),site,6);
        if(!VirtualProtect(site,6,previous,&ignored)) return 0;
    }
    /* Both callbacks open with `push ebp; mov ebp, esp; and esp, -8; push -1`. Without them a search narrows, as before. */
    static const BYTE frame[] = { 0x55, 0x8b, 0xec, 0x83, 0xe4, 0xf8, 0x6a, 0xff };
    if (memcmp(game_address(0x465d50), frame, sizeof frame)
        || !yo3_detour(0x466fa0, frame, 6, (void *)card_search_text, (void **)&card_search_text_original))
        starter_log("[YO3 MOD] card search: Edit Deck's search or Reset is not the expected code; a search narrows the last one\r\n");
    return 1;
}
#endif
