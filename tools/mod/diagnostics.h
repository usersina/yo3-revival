#ifndef YO3_DIAGNOSTICS_H
#define YO3_DIAGNOSTICS_H
/* What a report needs to show how far a game got and why it stopped (#108, and any start that goes wrong later):
 *   - the game's own trace reaches the log line by line: the game prints it with MSVCR90's printf (the trace at
 *     0x4020C0, Irrlicht's at 0x53C9A0), and stdout into a pipe is fully buffered, so its lines came in large chunks,
 *     the last steps before a hang or crash never. The DLL turns the game's own stdout's buffering off (MSVCR90's setvbuf,
 *     resolved by name: the game doesn't import it; the DLL's CRT is another copy with another stdout).
 *   - every Flash movie the game loads, and whether it loaded: 0x5BC830 (__thiscall loader, path, flags, third; ret 0xC)
 *     is the only call that makes a movie definition (the font library, every screen through 0x4EFE60, the cursor), and
 *     returns 0 when it can't. The screens loaded are how far a start got.
 *   - the language the game picks by default and whether its font is installed: 0x40DE50 maps GetUserDefaultLangID to
 *     the table 0x74E820 fills (Japanese MS Gothic, English and the other European languages Arial, Korean Dotum, Chinese
 *     MingLiU), used when the game's saved settings have no "lang" (0x40B86A); 0x5C22F0 looks the face up with
 *     EnumFontFamiliesExW and creates no font without it.
 *   - the game's own error boxes (MessageBoxW: Direct3D failing at start, 0x40A93B), whose text a player may not read.
 * Never a reason to refuse the game: each piece is skipped when the code or the import isn't the expected one. */
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include "detour.h"

static void mod_log(const char *format, ...);

static void diag_trace_unbuffered(void) {
    HMODULE crt = GetModuleHandleA("msvcr90.dll");
    char *(__cdecl *iob)(void) = crt ? (void *)GetProcAddress(crt, "__iob_func") : NULL;
    int (__cdecl *buffering)(void *, char *, int, size_t) = crt ? (void *)GetProcAddress(crt, "setvbuf") : NULL;
    int (__cdecl *flush)(void *) = crt ? (void *)GetProcAddress(crt, "fflush") : NULL;
    if (!iob || !buffering || !flush) { mod_log("[YO3 MOD] diagnostics: the game's trace stays buffered (no MSVCR90)"); return; }
    void *out = iob() + 32; /* MSVCR90's _iob[1]: a FILE is 32 bytes */
    flush(out);
    if (buffering(out, NULL, 0x0004 /* _IONBF */, 0)) mod_log("[YO3 MOD] diagnostics: the game's trace stays buffered (setvbuf refused)");
}

static const struct { WORD primary; char letter; const char *language, *font; } diag_languages[] = {
    {0x11, 'J', "Japanese", "MS Gothic"}, {0x07, 'G', "German", "Arial"}, {0x0c, 'F', "French", "Arial"},
    {0x10, 'I', "Italian", "Arial"}, {0x0a, 'S', "Spanish", "Arial"}, {0x12, 'K', "Korean", "Dotum"},
    {0x04, 'C', "Chinese", "MingLiU"},
};
/* The language's own archives beside the game (package/lang000_X.ypk, lang001_X.ypk: its texts and card files, e.g.
 * data/text/txttbl_E.bin); the released game has none for Chinese. */
static void diag_packages(char letter, char *out, size_t size) {
    char folder[MAX_PATH]; DWORD n = GetModuleFileNameA(NULL, folder, sizeof folder);
    char *slash = n && n < sizeof folder ? strrchr(folder, '\\') : NULL;
    if (!slash) { snprintf(out, size, "unknown"); return; }
    *slash = 0; out[0] = 0;
    for (int part = 0; part < 2; ++part) {
        char path[MAX_PATH + 32]; snprintf(path, sizeof path, "%s\\package\\lang00%d_%c.ypk", folder, part, letter);
        snprintf(out + strlen(out), size - strlen(out), "%slang00%d_%c.ypk %s", part ? ", " : "", part, letter,
                 GetFileAttributesA(path) == INVALID_FILE_ATTRIBUTES ? "MISSING" : "present");
    }
}
static int CALLBACK diag_font_found(const LOGFONTW *font, const TEXTMETRICW *metric, DWORD type, LPARAM found) {
    (void)font; (void)metric; (void)type; *(int *)found = 1; return 0;
}
static int diag_font_installed(const char *face) {
    LOGFONTW wanted = {0}; wanted.lfCharSet = DEFAULT_CHARSET;
    MultiByteToWideChar(CP_ACP, 0, face, -1, wanted.lfFaceName, LF_FACESIZE);
    HMODULE gdi = LoadLibraryA("gdi32.dll"); /* the game's own; not one more import of the DLL */
    int (WINAPI *families)(HDC, LOGFONTW *, FONTENUMPROCW, LPARAM, DWORD) = gdi ? (void *)GetProcAddress(gdi, "EnumFontFamiliesExW") : NULL;
    HDC screen = families ? GetDC(NULL) : NULL; int found = -1;
    if (screen) { found = 0; families(screen, &wanted, diag_font_found, (LPARAM)&found, 0); ReleaseDC(NULL, screen); }
    return found;
}
static void diag_language(void) {
    LANGID id = GetUserDefaultLangID(); const char *language = "English", *font = "Arial"; char letter = 'E';
    for (size_t i = 0; i < sizeof diag_languages / sizeof *diag_languages; ++i)
        if ((id & 0x3ff) == diag_languages[i].primary) { language = diag_languages[i].language; font = diag_languages[i].font; letter = diag_languages[i].letter; }
    int installed = diag_font_installed(font); char packages[160]; diag_packages(letter, packages, sizeof packages);
    mod_log("[YO3 MOD] system: the game's default language %s (%c, Windows language 0x%04x): %s; drawn with %s: %s", language,
            letter, (unsigned)id, packages, font, installed > 0 ? "installed" : installed ? "unknown" : "NOT INSTALLED, its text may not show");
}

static void *(__fastcall *diag_movie_original)(void *loader, void *unused, const char *path, unsigned flags, void *third);
static LONG diag_movies;
/* Told each movie file the game is about to load, by who keeps a movie of it (tag-hall.h's icons). */
static void (*diag_movie_loading)(const char *path);
static void *__fastcall diag_movie(void *loader, void *unused, const char *path, unsigned flags, void *third) {
    if (diag_movie_loading && path) diag_movie_loading(path);
    void *movie = diag_movie_original(loader, unused, path, flags, third);
    LONG n = InterlockedIncrement(&diag_movies);
    if (n <= 400 || !movie) mod_log("[YO3 MOD] flash: %s %s", path && *path ? path : "(no path)", movie ? "loaded" : "FAILED to load");
    if (n == 400) mod_log("[YO3 MOD] flash: 400 movies loaded; only failures from now on");
    return movie;
}

static int (WINAPI *diag_box_original)(HWND, LPCWSTR, LPCWSTR, UINT);
static int WINAPI diag_box(HWND owner, LPCWSTR text, LPCWSTR title, UINT type) {
    char a[256] = "", b[512] = "";
    if (title) WideCharToMultiByte(CP_UTF8, 0, title, -1, a, sizeof a, NULL, NULL);
    if (text) WideCharToMultiByte(CP_UTF8, 0, text, -1, b, sizeof b, NULL, NULL);
    for (char *c = b; *c; ++c) if (*c == '\r' || *c == '\n') *c = ' ';
    mod_log("[YO3 MOD] game error box: \"%s\": %s", a, b);
    int answer = diag_box_original(owner, text, title, type);
    mod_log("[YO3 MOD] game error box closed (answer %d)", answer);
    return answer;
}

/* From DllMain, the game suspended: the hooks. */
static void diagnostics_install(void) {
    BYTE *base = (BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt = (IMAGE_NT_HEADERS32 *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if (nt->OptionalHeader.SizeOfImage < 0x42e000) return; /* contract fixtures: no game to look at */
    /* 0x5BC830: mov edx,[esp+4]; test edx,edx. */
    static const BYTE movie[] = {0x8b, 0x54, 0x24, 0x04, 0x85, 0xd2};
    if (!yo3_detour(0x5bc830, movie, sizeof movie, (void *)diag_movie, (void **)&diag_movie_original))
        mod_log("[YO3 MOD] diagnostics: the movie loader is not the expected code; movies go unlogged");
    if (!hook("MessageBoxW", (void *)diag_box, (void **)&diag_box_original))
        mod_log("[YO3 MOD] diagnostics: no MessageBoxW import; the game's error boxes go unlogged");
}
/* From Yo3ModReady, outside the loader lock and before the game runs. */
static void diagnostics_ready(void) {
    diag_trace_unbuffered();
    diag_language();
}
#endif
