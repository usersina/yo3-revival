#ifndef YO3_CARD_SEARCH_H
#define YO3_CARD_SEARCH_H
/* Issue #54: the card search ignores case. Edit Deck's Search Text and the card lists at Blister's (trade and rental)
 * both call TextSearchExecute (0x4955C0, 0x466FA0), which filters the list shown with 0x416C10: a card stays when the
 * text is in its name (0x5374B0, or its reading 0x537570) or, with Card Text ticked, its text (0x537510), compared by
 * msvcrt's wcsstr. So "red" finds nothing while "Red" finds Red-Eyes. The matcher loads wcsstr into edi twice
 * (0x416D40, 0x416DDD: `mov edi, [0x758580]`) and is called from nowhere else; both loads are redirected to
 * the matcher in card-search-logic.h: every word of the query, in any order, ignoring case and punctuation, found in the
 * name or the text (one word in each counts: the name's tests note the words they found for the text's, card_search_match).
 * Edit Deck's search starts from the whole trunk: Konami's filtered the list shown, so a second search searched the
 * first one's results. Its TextSearchExecute (0x466FA0) first runs the game's own Reset (KabanSortExec 13, 0x465D50:
 * the master list [trunk+0x68] copied over the shown one [trunk+0x64], every filter's choices cleared) and unlights
 * every filter's button, as the Reset button does, then sorts again by the last sort chosen. Blister's lists the same
 * way (below), without the sort.
 * Live: docs/client-internals.md "Card search". */
#include "card-search-logic.h"
#include "detour.h"
#include "gfx.h"

static const DWORD yo3_card_search_loads[]={0x16d40,0x16ddd};

/* The matcher both loads put in edi. Which test calls it is told by where the call returns to: the names' (0x416DB1
 * after 0x537570's reading, 0x416E83 after 0x5374B0's name) and the text's (0x416E03). With Card Name ticked the text's test
 * runs on the edi the names' load set (0x416DE3 is past the second load), so the loads alone can't tell. The game's
 * own tests of the query (wcsstr of its literals L"$R", L"$", L"(", L")") and anything else get the plain matcher. */
static wchar_t *__attribute__((cdecl, noinline)) card_search_match(const wchar_t *haystack, const wchar_t *needle) {
    const void *back = __builtin_return_address(0);
    if (back == game_address(0x416e03)) return yo3_search_text(haystack, needle);
    if (back == game_address(0x416db1) || back == game_address(0x416e83)) return yo3_search_name(haystack, needle);
    return yo3_wcsistr(haystack, needle);
}

typedef int (__cdecl *CardSearchCallback)(void *);
static CardSearchCallback card_search_text_original, card_search_sort_original;
/* The trunk's last sort (KabanSortExec's arguments: id, ascending, min, max), kept while it holds: a search's Reset
 * would lose it. Only the pure sorts (ids 1, 3, 9-12): 0, 7 and 8 also filter by a range, which a search clears as
 * Reset does; 13 is Reset itself. */
static GfxValue card_search_sort[4];
static int card_search_sorted;
static int card_search_pure_sort(int id) { return id == 1 || id == 3 || (id >= 9 && id <= 12); }
static const GfxValue *card_search_args(const BYTE *params, unsigned *count) {
    *count = *(const unsigned *)(params + 0x1c);
    return *(const GfxValue *const *)(params + 0x18);
}
/* KabanSortExec (0x465D50, an FxDelegate callback): notes a pure sort, forgets it on any other choice (Reset, a range). */
static int __cdecl __attribute__((force_align_arg_pointer)) card_search_sort_exec(BYTE *params) {
    unsigned count; const GfxValue *args = card_search_args(params, &count);
    if (args && count >= 2 && (args[0].type & 0x8f) == 3) {
        int id = (int)args[0].v.number;
        card_search_sorted = card_search_pure_sort(id);
        if (card_search_sorted) { /* Card Name's dialog sends [1, ascending] alone; a pure sort reads no more. */
            memset(card_search_sort, 0, sizeof card_search_sort);
            memcpy(card_search_sort, args, (count < 4 ? count : 4) * sizeof *args);
        }
    }
    return card_search_sort_original(params);
}
/* KabanSort (0x465A30, the button bar's callback, [id]): 13 is the Reset button, which brings back the default order. */
static CardSearchCallback card_search_button_original;
static int __cdecl __attribute__((force_align_arg_pointer)) card_search_button(BYTE *params) {
    unsigned count; const GfxValue *args = card_search_args(params, &count);
    if (args && count >= 1 && (args[0].type & 0x8f) == 3 && args[0].v.number == 13) card_search_sorted = 0;
    return card_search_button_original(params);
}
/* KabanSortExec with these arguments and the given call's params (the trunk at +0x10), past our own note-taking. */
static void card_search_sort_call(const BYTE *params, GfxValue *args) {
    BYTE call[0x20];
    memcpy(call, params, sizeof call);
    *(GfxValue **)(call + 0x18) = args;
    *(unsigned *)(call + 0x1c) = 4;
    card_search_sort_original(call);
}
/* Edit Deck's TextSearchExecute (an FxDelegate callback: the trunk at params+0x10, the arguments at +0x18, their
 * count at +0x1C): the game's Reset first ([13, false, 0, 0]), every filter's button unlit as the Reset button leaves
 * them, the last pure sort again (lighting its button), then the search (lighting Search Text's). */
static int __cdecl __attribute__((force_align_arg_pointer)) card_search_text(BYTE *params) {
    GfxValue reset[4] = { gfx_num(13), gfx_bool(0), gfx_num(0), gfx_num(0) };
    card_search_sort_call(params, reset);
    BYTE *trunk = *(BYTE **)(params + 0x10);
    if (trunk)
        for (int id = 0; id <= 13; ++id)
            ((void (__stdcall *)(void *, int, int))game_address(0x4685e0))(trunk - 0x2c, id, 0);
    if (card_search_sorted) {
        GfxValue again[4];
        memcpy(again, card_search_sort, sizeof again);
        card_search_sort_call(params, again);
    }
    yo3_search_forget();
    return card_search_text_original(params);
}

/* Blister's lists (trade, rental): their TextSearchExecute (0x4955C0) filters the screen's shown list [screen+0x68] as
 * the trunk's does; their Reset is KabanSort 13 (0x494190: the master list [screen+0x6C] copied over it, the filters'
 * choices cleared, the list redrawn), and 0x494E80 (stdcall(screen, id, on)) their buttons' KabanSearchReturn. */
static CardSearchCallback card_search_blister_original;
static int __cdecl __attribute__((force_align_arg_pointer)) card_search_blister(BYTE *params) {
    BYTE call[0x20];
    GfxValue reset[1] = { gfx_num(13) };
    memcpy(call, params, sizeof call);
    *(GfxValue **)(call + 0x18) = reset;
    *(unsigned *)(call + 0x1c) = 1;
    ((CardSearchCallback)game_address(0x494190))(call);
    BYTE *screen = *(BYTE **)(params + 0x10);
    if (screen)
        for (int id = 0; id <= 13; ++id)
            ((void (__stdcall *)(void *, int, int))game_address(0x494e80))(screen - 0x2c, id, 0);
    yo3_search_forget();
    return card_search_blister_original(params);
}

/* The duel's card name search (The True Name, DuelCardListDialogEx's "search"): a CardTextFilter (made at 0x4C8220, the
 * only one) tests each card with its vtable's slot 1 (0x497760, thiscall(index), the query at +8, the card data at +4):
 * the card's id from the list index (0x5371E0: ecx the data, eax the index), its name (0x5374B0: esi the data, eax the
 * id), wcsstr. Our test, in that slot, also reads the effect text (0x537510, as the name) and asks yo3_name_search,
 * whose query our movie (flash/name-search) starts with YO3_NAME_FUZZY while Fuzzy is on. */
void *card_search_row, *card_search_name, *card_search_text_of;
static int __cdecl __attribute__((force_align_arg_pointer, used)) card_search_name_test(const wchar_t *name, const wchar_t *text, const wchar_t *query) {
    return yo3_name_search(name, text, query);
}
__attribute__((naked)) static void card_search_filter_test(void) {
    __asm__("pushl %esi\n\tpushl %edi\n\tpushl %ebx\n\tmovl %ecx,%edi\n\tmovl 16(%esp),%eax\n\tmovl 4(%edi),%ecx\n\t"
            "call *_card_search_row\n\tmovl %eax,%ebx\n\tmovl 4(%edi),%esi\n\tcall *_card_search_name\n\tpushl %eax\n\t"
            "movl %ebx,%eax\n\tcall *_card_search_text_of\n\tpopl %ecx\n\tpushl 8(%edi)\n\tpushl %eax\n\tpushl %ecx\n\t"
            "call _card_search_name_test\n\taddl $12,%esp\n\tpopl %ebx\n\tpopl %edi\n\tpopl %esi\n\tret $4");
}
/* Never a reason to refuse the game: without it the name search is the game's own (the name as typed). */
static void card_search_name_install(void) {
    void **slot = (void **)game_address(0x7a9e68);
    DWORD previous, ignored;
    if (*slot != game_address(0x497760) || !VirtualProtect(slot, sizeof *slot, PAGE_READWRITE, &previous)) {
        starter_log("[YO3 MOD] card search: the duel's name search is not the expected code; it keeps the game's own\r\n");
        return;
    }
    card_search_row = game_address(0x5371e0);
    card_search_name = game_address(0x5374b0);
    card_search_text_of = game_address(0x537510);
    *slot = (void *)card_search_filter_test;
    VirtualProtect(slot, sizeof *slot, previous, &ignored);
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
        yo3_card_search_load(site,(unsigned long)(uintptr_t)card_search_match);
        FlushInstructionCache(GetCurrentProcess(),site,6);
        if(!VirtualProtect(site,6,previous,&ignored)) return 0;
    }
    /* The three callbacks open with `push ebp; mov ebp, esp; and esp, -8; push -1`. Without them a search narrows, as before. */
    static const BYTE frame[] = { 0x55, 0x8b, 0xec, 0x83, 0xe4, 0xf8, 0x6a, 0xff };
    if (!yo3_detour(0x465a30, frame, 6, (void *)card_search_button, (void **)&card_search_button_original)
        || !yo3_detour(0x465d50, frame, 6, (void *)card_search_sort_exec, (void **)&card_search_sort_original)
        || !yo3_detour(0x466fa0, frame, 6, (void *)card_search_text, (void **)&card_search_text_original))
        starter_log("[YO3 MOD] card search: Edit Deck's search or Reset is not the expected code; a search narrows the last one\r\n");
    /* Blister's search opens with `push -1; push <its unwind table>` (an address in the image), its Reset as the trunk's. */
    BYTE blister[7] = { 0x6a, 0xff, 0x68 };
    uint32_t table = (uint32_t)(uintptr_t)game_address(0x747bce);
    memcpy(blister + 3, &table, 4);
    if (memcmp(game_address(0x494190), frame, 6)
        || !yo3_detour(0x4955c0, blister, sizeof blister, (void *)card_search_blister, (void **)&card_search_blister_original))
        starter_log("[YO3 MOD] card search: Blister's search or Reset is not the expected code; a search there narrows the last one\r\n");
    card_search_name_install();
    return 1;
}
#endif
