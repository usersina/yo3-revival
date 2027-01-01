#ifndef YO3_LANGUAGE_H
#define YO3_LANGUAGE_H
/* A language the game has no files for plays in English (#108). On a Chinese Windows the game's default language is
 * Chinese (0x40DE50), whose files the released game never had: it started to a black screen with only the cursor.
 * The setting "lang" is read through two getters of the game's settings (0x40A420), both stdcall (settings,
 * std::string key by value; ret 0x20), each returning the language index in eax (seen live: 7 on a Chinese Windows,
 * -1 before it is saved): 0x408F50 (from 0x40B7C3, 0x40B87D, 0x4CAC14, 0x4CB0B8: startup, the files and fonts) and
 * 0x409020 (from 0x436311 the chat window, 0x49E30F, 0x4D51C5, 0x4D81A6). Both start `push -1; push 0x734AD9` (an
 * exception handler's address, relocated with the image). A "lang" read whose language has no package/lang001_X.ypk
 * answers English; the saved setting stays as it is, so a game given that language's files later uses them. So does a
 * language whose font isn't installed (the table at 0x74E820: Japanese MS Gothic, Korean Dotum, Chinese MingLiU; 0x5C22F0
 * creates no font without it): seen on Windows 11 with a Korean format and no Korean fonts, the game in Korean with
 * every text an empty box. Windows installs those fonts with the language itself, not with a region's format. Never a
 * reason to refuse the game. */
#include <windows.h>
#include <stdio.h>
#include "detour.h"
#include "diagnostics.h"
#include "language-logic.h"

static void mod_log(const char *format, ...);

/* The face each language draws with (0x74E820's table: diagnostics.h's diag_languages). */
static const char *language_font(char letter) {
    for (size_t i = 0; i < sizeof diag_languages / sizeof *diag_languages; ++i)
        if (diag_languages[i].letter == letter) return diag_languages[i].font;
    return "Arial";
}
static int language_present_cache[8]; /* 0 unknown, 1 usable, 2 no files, 3 no font */
static int language_check(char letter) {
    char path[MAX_PATH + 32]; DWORD n = GetModuleFileNameA(NULL, path, MAX_PATH);
    char *slash = n && n < MAX_PATH ? strrchr(path, '\\') : NULL;
    if (!slash) return 1; /* can't tell: leave the game's choice */
    snprintf(slash + 1, sizeof path - (size_t)(slash + 1 - path), "package\\lang001_%c.ypk", letter);
    if (GetFileAttributesA(path) == INVALID_FILE_ATTRIBUTES) return 2;
    return letter == 'E' || diag_font_installed(language_font(letter)) != 0 ? 1 : 3; /* unknown (-1) counts as there */
}
static int language_present(char letter, void *context) {
    (void)context;
    static const char letters[] = "JEGFISKC";
    const char *at = strchr(letters, letter); int i = at ? (int)(at - letters) : -1;
    if (i < 0) return 1;
    if (!language_present_cache[i]) language_present_cache[i] = language_check(letter);
    return language_present_cache[i] == 1;
}

static LONG language_told;
static int language_answer(int index) {
    /* A testing aid: YO3_GAME_LANG=0 to 6 plays in that language, whatever is saved. */
    char forced[4];
    if (GetEnvironmentVariableA("YO3_GAME_LANG", forced, sizeof forced) == 1 && forced[0] >= '0' && forced[0] <= '6') index = forced[0] - '0';
    int usable = yo3_language_usable(index, language_present, NULL);
    /* The language the game plays in (unsaved: Windows' user language, as 0x40DE50), for the new Types' and the tags' names. */
    int playing = usable >= 0 ? usable : yo3_language_usable(yo3_language_default(GetUserDefaultLangID()), language_present, NULL);
    new_types_set_language(yo3_language_letter(playing) == 'C' ? 1 : playing);
    card_tags_set_language(yo3_language_letter(playing) == 'C' ? 1 : playing);
    if (usable != index && InterlockedExchange(&language_told, 1) == 0) {
        char letter = yo3_language_letter(index);
        if (language_present_cache[index] == 3)
            mod_log("[YO3 MOD] language: %s, the font of language %d (%c), is not installed; it plays in English", language_font(letter), index, letter);
        else
            mod_log("[YO3 MOD] language: the game has no files for language %d (%c); it plays in English", index, letter);
    }
    return usable;
}

typedef int (__stdcall *language_getter)(void *settings, Yo3MsvcString key);
static language_getter language_int_original, language_other_original;
/* The key is the caller's, handed on: the original destroys it, so it is read before and never touched after. */
static int __stdcall language_int(void *settings, Yo3MsvcString key) {
    int lang = yo3_msvc_string_is(&key, "lang");
    int value = language_int_original(settings, key);
    return lang ? language_answer(value) : value;
}
static int __stdcall language_other(void *settings, Yo3MsvcString key) {
    int lang = yo3_msvc_string_is(&key, "lang");
    int value = language_other_original(settings, key);
    return lang ? language_answer(value) : value;
}

static void language_install(void) {
    BYTE *base = (BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt = (IMAGE_NT_HEADERS32 *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if (nt->OptionalHeader.SizeOfImage < 0x42e000) return; /* contract fixtures: no game to look at */
    /* push -1; push 0x734AD9 (an exception handler's address: relocated with the image) */
    BYTE prologue[7] = {0x6a, 0xff, 0x68}; uint32_t handler = (uint32_t)game_address(0x734ad9); memcpy(prologue + 3, &handler, 4);
    if (!yo3_detour(0x408f50, prologue, sizeof prologue, (void *)language_int, (void **)&language_int_original)
        || !yo3_detour(0x409020, prologue, sizeof prologue, (void *)language_other, (void **)&language_other_original))
        mod_log("[YO3 MOD] language: the settings code is not the expected one; a language without files is not replaced");
}
#endif
