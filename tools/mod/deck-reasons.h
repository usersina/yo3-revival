#ifndef YO3_DECK_REASONS_H
#define YO3_DECK_REASONS_H
/* "There are no valid Decks available." says why in the dialog itself. Five screens open it (UI text 0x295B: the duel's
 * deck check 0x4A1038, the NPC screen 0x4BD954, and 0x4B20C8, 0x4D0768 and 0x4DA5BF), each at once from its own check of
 * every deck (0x51AB00) under a banlist it has just loaded with 0x52DB30 (stdcall(manager, {vtable, id} by value)).
 * So the server tells the reasons ahead, REVIVAL_DECKREASONS with an item {regulation_id, reason} for each banlist no
 * deck of the player's passes (crates/yo3-server/src/front.rs, deck_reasons), and two detours put them together:
 *   0x52DB30 keeps the id of the banlist last loaded;
 *   0x51E6C0, the UI text lookup (stdcall(table, id) -> wchar_t *), answers 0x295B with the reason of that banlist under
 *   the game's sentence. No reason for it, or another build: the game's text as the launcher wrote it (!deck).
 * Installed after ui-probe.h, which detours the lookup too: the probe then watches through this one's answer.
 * Uses starter.h's message helpers. */
#include "deck-reasons-logic.h"
#define YO3_REVIVAL_DECKREASONS 0x7a1au
#define DECK_REASONS 96
#define DECK_REASON_UNITS 640
static struct { unsigned regulation; wchar_t text[DECK_REASON_UNITS]; } deck_reasons[DECK_REASONS];
static unsigned deck_reason_count, deck_reason_banlist;
static wchar_t *(__attribute__((stdcall)) *deck_reason_lookup)(void *, unsigned);
static void *(__attribute__((stdcall)) *deck_reason_load)(void *, DWORD, unsigned);

/* On the game's dispatch thread, as every front message. */
static void deck_reasons_reply(void *message) {
    if (game_uint(game_field(game_get(message, 0x68), "request")) != YO3_REVIVAL_DECKREASONS) return;
    static char text[DECK_REASON_UNITS * 3];
    void **items = NULL;
    unsigned count = game_items(message, &items);
    deck_reason_count = 0;
    for (unsigned i = 0; i < count && deck_reason_count < DECK_REASONS; ++i) {
        void *map = game_get(items[i], 0x68);
        if (!game_text(map, "reason", text, sizeof text)
            || !MultiByteToWideChar(CP_UTF8, 0, text, -1, deck_reasons[deck_reason_count].text, DECK_REASON_UNITS)) continue;
        deck_reasons[deck_reason_count++].regulation = game_uint(game_field(map, "regulation_id"));
    }
}

static void *__attribute__((stdcall, force_align_arg_pointer)) deck_reason_banlist_loaded(void *manager, DWORD vtable, unsigned id) {
    deck_reason_banlist = id;
    return deck_reason_load(manager, vtable, id);
}

static wchar_t *__attribute__((stdcall, force_align_arg_pointer)) deck_reason_text(void *table, unsigned id) {
    wchar_t *text = deck_reason_lookup(table, id);
    if (id != 0x295b || !text || !text[0]) return text;
    static wchar_t words[DECK_REASON_UNITS + 256];
    for (unsigned i = 0; i < deck_reason_count; ++i)
        if (deck_reasons[i].regulation == deck_reason_banlist)
            return deck_reason_words(text, deck_reasons[i].text, words, sizeof words / sizeof *words) ? words : text;
    return text;
}

static int deck_reasons_install(void) {
    BYTE *base = (BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt = (IMAGE_NT_HEADERS32 *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if (nt->OptionalHeader.SizeOfImage < 0x42e000) return 1; /* contract fixtures */
    BYTE load[7] = {0x6a, 0xff, 0x68}; /* push -1; push 0x742EE3 (its exception handler, moved with the image) */
    DWORD handler = (DWORD)(uintptr_t)game_address(0x742ee3);
    memcpy(load + 3, &handler, 4);
    if (!yo3_detour(0x52db30, load, sizeof load, (void *)deck_reason_banlist_loaded, (void **)&deck_reason_load)) return 0;
    if (ui_hooked) { /* the probe has the lookup: this one goes between it and the game's */
        deck_reason_lookup = (void *)ui_lookup;
        ui_lookup = (void *)deck_reason_text;
        return 1;
    }
    static const BYTE lookup[] = {0x55, 0x8b, 0xec, 0x83, 0xe4, 0xf8, 0x83, 0xec, 0x0c};
    return yo3_detour(0x51e6c0, lookup, sizeof lookup, (void *)deck_reason_text, (void **)&deck_reason_lookup);
}
#endif
