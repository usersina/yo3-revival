#ifndef YO3_PATH_SPELL_H
#define YO3_PATH_SPELL_H
/* A game folder Windows' ANSI code page can't spell (Chinese letters on an English Windows): the game opens its files
 * with ANSI paths, so from there it can't find its first Flash file and crashes (0xC0000005), the original game too
 * (Windows 11, 2026-12-04). Through the folder's short (8.3) name, plain ASCII, it runs. The injector (launch.c) starts
 * PLAY's game that way; the direct-start loader (loader-start.h) restarts a game opened from its own shortcut. */
#include <windows.h>

/* Whether Windows' ANSI code page spells `path` without losing a character. */
static int yo3_ansi_spells(const wchar_t *path) {
    BOOL lost = FALSE;
    return WideCharToMultiByte(CP_ACP, WC_NO_BEST_FIT_CHARS, path, -1, NULL, 0, NULL, &lost) > 0 && !lost;
}

/* `path`'s short name into `out` when Windows' code page can't spell `path`: 1 when `out` is a spelled short name, 0
 * when `path` needs none (`out` is `path`), -1 when it needs one and has none (8.3 names off for the drive). */
static int yo3_spelled_path(const wchar_t *path, wchar_t *out, DWORD size) {
    if (yo3_ansi_spells(path)) { lstrcpynW(out, path, (int)size); return 0; }
    DWORD n = GetShortPathNameW(path, out, size);
    if (n && n < size && yo3_ansi_spells(out)) return 1;
    lstrcpynW(out, path, (int)size); return -1;
}
#endif
