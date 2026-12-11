#ifndef YO3_PLAYER_SELECT_H
#define YO3_PLAYER_SELECT_H
/* Select Player (#132): the guard of player-select-logic.h on the game's code, and its steps in the log.
 *
 * LoginWindow (vtable 0x7A684C) answers login.swf's calls; each handler takes the call's arguments at [esp+4] and
 * returns with a plain `ret`; the window is [[esp+4]+0x10] - 0x2C. Its one model viewer, AvatarViewer, is at +0xA4:
 * +0x88 its load step (9 shown, 0xB failed), +0x8C the pending request (non-zero while a model part loads on the
 * resource service's thread), +0x130 its own state. Hooked, each where its first bytes are the expected ones:
 *   - goSelect 0x46B840, goDelete 0x46B980 (`push ebp; mov ebp,esp; and esp,-8`), goCansel/goMain 0x46BB60,
 *     goAvatar 0x46BC70, hideAvator 0x46C030 (`mov e?x,[esp+4]; mov eax,[e?x+0x10]`): a pick, recorded, then the game's;
 *   - goROverS 0x46BBE0: a hover, the list is live;
 *   - goROver 0x46BBB0's call at 0x46BBD1 of the model load 0x46C130 (ESI the window, EDI the slot): skipped after a pick;
 *   - LoginWindow's frame handler 0x469440 (__thiscall): what each frame sees, for the log;
 *   - its close at 0x46967D (`mov byte [esi+0x28],1; mov byte [edx+0x28],1`: the window and its viewer, EDX the
 *     viewer), reached once the select reply came and the fade is done: postponed while the viewer's request is
 *     pending. Closing then deletes the viewer, whose destructor cancels the request and spins on the main thread
 *     until the loader thread ends (0x4DCA00 → 0x4E9160), which a slow PC can't finish quickly.
 * A watchdog thread (started at the first call) says when the game stopped drawing frames on this screen and when it
 * drew again: a main thread spinning in that wait runs no game code that could say it. */
#include <windows.h>
#include <stdio.h>
#include "detour.h"
#include "player-select-logic.h"

static void mod_log(const char *format, ...);

static Yo3PlayerSelect ps;
static volatile LONG ps_frame_at, ps_watching; /* GetTickCount of the last frame on this screen; 1 while it is open */
static char ps_last[200];                     /* the last step, for the watchdog */
static int ps_model_allowed __attribute__((used)), ps_close_ok __attribute__((used));
static void *ps_load __attribute__((used)), *ps_close_back __attribute__((used)), *ps_frame_original __attribute__((used));
static void *ps_select_original __attribute__((used)), *ps_delete_original __attribute__((used)),
            *ps_cancel_original __attribute__((used)), *ps_avatar_original __attribute__((used)),
            *ps_empty_original __attribute__((used)), *ps_hover_original __attribute__((used));

static uintptr_t ps_window_of(const void *args) {
    uint32_t field = args ? *(const uint32_t *)((const BYTE *)args + 0x10) : 0;
    return field ? field - 0x2c : 0;
}
static int ps_loading(uintptr_t viewer) { return viewer && *(uint32_t *)(viewer + 0x8c) != 0; }
static void ps_viewer(uintptr_t window, char *out, size_t size) {
    uintptr_t viewer = window ? *(uintptr_t *)(window + 0xa4) : 0;
    if (!viewer) { snprintf(out, size, "no model viewer"); return; }
    int step = *(int *)(viewer + 0x88), state = *(int *)(viewer + 0x130);
    snprintf(out, size, "model %s (step %d, state %d)", ps_loading(viewer) ? "LOADING" : step == 9 ? "shown" : step == 0xb ? "failed" : "idle", step, state);
}
static void ps_step(uintptr_t window, const char *what) {
    char viewer[80]; ps_viewer(window, viewer, sizeof viewer);
    snprintf(ps_last, sizeof ps_last, "%s; %s", what, viewer);
    mod_log("[YO3 MOD] select player: %s", ps_last);
}

static DWORD WINAPI ps_watchdog(void *unused) {
    (void)unused; int silent = 0; DWORD since = 0;
    for (;;) {
        Sleep(1000);
        DWORD now = GetTickCount(), last = (DWORD)ps_frame_at;
        if (!ps_watching) { silent = 0; continue; }
        if (!silent && now - last >= 5000) { silent = 1; since = last; mod_log("[YO3 MOD] select player: the game has drawn no frame for %lu s; last step: %s", (unsigned long)((now - last) / 1000), ps_last); }
        else if (silent && last != since) { silent = 0; mod_log("[YO3 MOD] select player: the game draws again after %lu s", (unsigned long)((last - since) / 1000)); }
    }
    return 0;
}
static void ps_started(void) {
    static int started;
    ps_frame_at = (LONG)GetTickCount(); ps_watching = 1;
    if (started) return;
    started = 1;
    HANDLE thread = CreateThread(NULL, 0, ps_watchdog, NULL, 0, NULL);
    if (thread) CloseHandle(thread);
}

static void __attribute__((used)) ps_pick(const void *args, int pick) {
    uintptr_t window = ps_window_of(args); if (!window) return;
    ps_started();
    yo3_select_pick(&ps, window, pick, GetTickCount());
    char what[64]; snprintf(what, sizeof what, "clicked %s", yo3_pick_name(pick)); ps_step(window, what);
}
static void __attribute__((used)) ps_hover(const void *args) {
    uintptr_t window = ps_window_of(args); if (!window) return;
    ps_started();
    int was = ps.window == window ? ps.pick : YO3_PICK_NONE;
    yo3_select_hover(&ps, window);
    if (was != YO3_PICK_NONE) ps_step(window, "the list is back");
}
static void __attribute__((used)) ps_model(uintptr_t window, int slot) {
    ps_started();
    ps_model_allowed = yo3_select_model(&ps, window);
    char what[96];
    snprintf(what, sizeof what, ps_model_allowed ? "loads player %d's model" : "player %d's model not loaded: %s was clicked first", slot + 1, yo3_pick_name(ps.pick));
    ps_step(window, what);
}
static void __attribute__((used)) ps_close(uintptr_t window, uintptr_t viewer) {
    uint32_t now = GetTickCount(); uint32_t waited = ps.window == window && ps.held_since ? now - ps.held_since : 0;
    int decision = yo3_select_close(&ps, window, ps_loading(viewer), now);
    ps_close_ok = decision != YO3_CLOSE_WAIT;
    if (decision == YO3_CLOSE_WAIT && waited == 0) ps_step(window, "the screen waits for the model to finish loading before it closes");
    else if (decision == YO3_CLOSE_GIVE_UP) ps_step(window, "the model is still loading after 20 s; the screen closes anyway");
    else if (decision == YO3_CLOSE_NOW) {
        char what[96]; snprintf(what, sizeof what, waited ? "the screen closes (waited %lu ms for the model)" : "the screen closes", (unsigned long)waited);
        ps_step(window, what); ps_watching = 0;
    }
}
static void __attribute__((used)) ps_frame(uintptr_t window) {
    if (!ps_watching || ps.window != window) return;
    ps_frame_at = (LONG)GetTickCount();
    if (yo3_select_stuck(&ps, window, (uint32_t)ps_frame_at)) {
        uintptr_t effect = *(uintptr_t *)(window + 0x90), reply = *(uintptr_t *)(window + 0xac);
        BYTE *fading = effect ? *(BYTE **)(effect + 0x40) : NULL;
        char what[160];
        snprintf(what, sizeof what, "still open 20 s after %s was clicked (closing %d, picked %d, fade %s, select reply %s)", yo3_pick_name(ps.pick),
                 *(BYTE *)(window + 0x34), *(BYTE *)(window + 0x37), !fading ? "none" : *fading ? "running" : "done",
                 !reply ? "none" : *(int32_t *)(reply + 0x38) == -1 ? "awaited" : "in");
        ps_step(window, what);
    }
}

/* Each stub keeps every register and the stack as the game left them (the handlers' callers and the game's own code
 * after them rely on them), records, then goes on to the game's code. */
#define PS_PICK(name, pick) static void __attribute__((naked)) ps_##name##_hook(void) { \
    __asm__ volatile("pushal; pushl $" #pick "; pushl 40(%esp); call _ps_pick; addl $8,%esp; popal; jmp *_ps_" #name "_original"); }
PS_PICK(select, 1)
PS_PICK(empty, 2)
PS_PICK(cancel, 3)
PS_PICK(avatar, 4)
PS_PICK(delete, 5)
static void __attribute__((naked)) ps_hover_hook(void) {
    __asm__ volatile("pushal; pushl 36(%esp); call _ps_hover; addl $4,%esp; popal; jmp *_ps_hover_original");
}
/* Called in place of the model load 0x46C130 (ESI the window, EDI the slot): loads it, or returns to goROver. */
static void __attribute__((naked)) ps_model_hook(void) {
    __asm__ volatile("pushal; pushl %edi; pushl %esi; call _ps_model; addl $8,%esp; popal\n"
        "cmpl $0,_ps_model_allowed; je 1f; jmp *_ps_load\n1: ret");
}
/* In place of the two close stores (ESI the window, EDX the viewer), then back at 0x469685. */
static void __attribute__((naked)) ps_close_hook(void) {
    __asm__ volatile("pushal; pushl %edx; pushl %esi; call _ps_close; addl $8,%esp; popal\n"
        "cmpl $0,_ps_close_ok; je 1f; movb $1,0x28(%esi); movb $1,0x28(%edx)\n1: jmp *_ps_close_back");
}
static void __attribute__((naked)) ps_frame_hook(void) {
    __asm__ volatile("pushal; pushl %ecx; call _ps_frame; addl $4,%esp; popal; jmp *_ps_frame_original");
}

/* Writes `n` bytes at the game's `address` when they are `expected` now. */
static int ps_patch(uint32_t address, const BYTE *expected, const BYTE *bytes, size_t n) {
    BYTE *site = (BYTE *)game_address(address); DWORD previous;
    if (memcmp(site, expected, n) || !VirtualProtect(site, n, PAGE_EXECUTE_READWRITE, &previous)) return 0;
    memcpy(site, bytes, n); FlushInstructionCache(GetCurrentProcess(), site, n);
    DWORD ignored; VirtualProtect(site, n, previous, &ignored); return 1;
}
static void ps_jump(BYTE *out, uint32_t from, void *to, size_t n) {
    memset(out, 0x90, n); out[0] = 0xe9; LONG rel = (LONG)((BYTE *)to - ((BYTE *)game_address(from) + 5)); memcpy(out + 1, &rel, 4);
}

/* From DllMain, the game suspended. All or nothing for the guard (a model dropped without the close waiting, or the
 * reverse, is fine, but a half-patched screen isn't worth it); never a reason to refuse the game. */
static void player_select_install(void) {
    BYTE *base = (BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt = (IMAGE_NT_HEADERS32 *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if (nt->OptionalHeader.SizeOfImage < 0x42e000) return; /* contract fixtures: no game to look at */
    static const BYTE framed[] = {0x55, 0x8b, 0xec, 0x83, 0xe4, 0xf8};
    static const BYTE by_ecx[] = {0x8b, 0x4c, 0x24, 0x04, 0x8b, 0x41, 0x10};
    static const BYTE by_eax[] = {0x8b, 0x44, 0x24, 0x04, 0x8b, 0x40, 0x10};
    static const BYTE call_load[] = {0xe8, 0x5a, 0x05, 0x00, 0x00};       /* 0x46BBD1: call 0x46C130 */
    static const BYTE close[] = {0xc6, 0x46, 0x28, 0x01, 0xc6, 0x42, 0x28, 0x01};
    BYTE *load_site = (BYTE *)game_address(0x46bbd1), *close_site = (BYTE *)game_address(0x46967d);
    if (memcmp(load_site, call_load, sizeof call_load) || memcmp(close_site, close, sizeof close)
        || memcmp(game_address(0x46b840), framed, 6) || memcmp(game_address(0x46b980), framed, 6)
        || memcmp(game_address(0x46bb60), by_eax, 7) || memcmp(game_address(0x46c030), by_eax, 7)
        || memcmp(game_address(0x46bbe0), by_ecx, 7) || memcmp(game_address(0x46bc70), by_ecx, 7)
        || memcmp(game_address(0x469440), framed, 6)) {
        mod_log("[YO3 MOD] select player: not the expected game code; the screen is left as it is");
        return;
    }
    ps_load = game_address(0x46c130); ps_close_back = game_address(0x469685);
    BYTE call[5]; memcpy(call, call_load, 5); LONG rel = (LONG)((BYTE *)ps_model_hook - (load_site + 5)); memcpy(call + 1, &rel, 4);
    BYTE jump[8]; ps_jump(jump, 0x46967d, (void *)ps_close_hook, sizeof jump);
    int ok = yo3_detour(0x46b840, framed, 6, (void *)ps_select_hook, &ps_select_original)
          && yo3_detour(0x46b980, framed, 6, (void *)ps_delete_hook, &ps_delete_original)
          && yo3_detour(0x46bb60, by_eax, 7, (void *)ps_cancel_hook, &ps_cancel_original)
          && yo3_detour(0x46c030, by_eax, 7, (void *)ps_empty_hook, &ps_empty_original)
          && yo3_detour(0x46bc70, by_ecx, 7, (void *)ps_avatar_hook, &ps_avatar_original)
          && yo3_detour(0x46bbe0, by_ecx, 7, (void *)ps_hover_hook, &ps_hover_original)
          && yo3_detour(0x469440, framed, 6, (void *)ps_frame_hook, &ps_frame_original)
          && ps_patch(0x46bbd1, call_load, call, sizeof call)
          && ps_patch(0x46967d, close, jump, sizeof jump);
    if (!ok) mod_log("[YO3 MOD] select player: a hook could not be written; the screen may be partly guarded");
}
#endif
