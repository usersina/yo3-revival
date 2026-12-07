#ifndef YO3_LANGUAGE_LOGIC_H
#define YO3_LANGUAGE_LOGIC_H
/* The language fallback's rules (#108), without the game or Windows; language-test.c tests them, language.h hooks.
 * The game's language index (its saved setting "lang", or by default 0x40DE50 from Windows' user language) picks a
 * letter from the table 0x74E820 fills, and the letter picks the files (data/text/txttbl_X.bin, CARD_Name_X.bin… in
 * package/lang00N_X.ypk). The released game has no Chinese files, so on a Chinese Windows it starts to a black screen. */
#include <stdint.h>
#include <string.h>

/* 0x74E820: 0 Japanese, 1 English, 2 German, 3 French, 4 Italian, 5 Spanish, 6 Korean, 7 Chinese. */
static char yo3_language_letter(int index) {
    static const char letters[] = "JEGFISKC";
    return index >= 0 && index < 8 ? letters[index] : 0;
}

/* The index to use: a language whose files aren't beside the game becomes English (1), when English's are. -1 (the
 * getter's "not saved") and anything not a language index pass through. */
static int yo3_language_usable(int index, int (*present)(char letter, void *context), void *context) {
    char letter = yo3_language_letter(index);
    if (!letter || present(letter, context) || !present('E', context)) return index;
    return 1;
}

/* 0x40DE50, the index the game takes without a saved `lang`: Windows' user language (GetUserDefaultLangID() & 0x3FF). */
static int yo3_language_default(unsigned langid) {
    switch (langid & 0x3ff) {
    case 0x11: return 0; case 0x07: return 2; case 0x0c: return 3; case 0x10: return 4;
    case 0x0a: return 5; case 0x12: return 6; case 0x04: return 7; default: return 1;
    }
}

/* MSVC 2008's std::string, as the game passes it by value: an empty allocator's 4 bytes, the text inline below 16
 * characters (capacity < 16) or else a pointer, its size and capacity: 0x1C bytes. */
typedef struct {
    uint32_t allocator;
    union { char buffer[16]; const char *pointer; } text;
    uint32_t size, capacity;
} Yo3MsvcString;

static int yo3_msvc_string_is(const Yo3MsvcString *s, const char *text) {
    size_t n = strlen(text);
    if (s->size != n) return 0;
    const char *chars = s->capacity < 16 ? s->text.buffer : s->text.pointer;
    return chars && !memcmp(chars, text, n);
}
#endif
