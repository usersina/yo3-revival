/* The language fallback's rules (language-logic.h), without the game: each language index's letter, the game's
 * std::string key read inline and from the heap, and which languages fall back to English (#108). */
#include <assert.h>
#include <stdlib.h>
#include <string.h>
#include "language-logic.h"

static const char *present_letters;
static int present(char letter, void *context) { (void)context; return letter && strchr(present_letters, letter) != NULL; }

int main(void) {
    /* 0x74E820's table: J E G F I S K C */
    const char letters[] = "JEGFISKC";
    for (int i = 0; i < 8; ++i) assert(yo3_language_letter(i) == letters[i]);
    assert(!yo3_language_letter(-1) && !yo3_language_letter(8));

    /* The released game: lang001_X.ypk for J E G F I S K, none for C. */
    present_letters = "JEGFISK";
    for (int i = 0; i < 7; ++i) assert(yo3_language_usable(i, present, NULL) == i);
    assert(yo3_language_usable(7, present, NULL) == 1); /* Chinese: English instead */
    assert(yo3_language_usable(-1, present, NULL) == -1); /* "not saved yet" passes through */
    assert(yo3_language_usable(42, present, NULL) == 42); /* not a language index: left alone */
    present_letters = "JEGFISKC"; /* a game that has Chinese files keeps Chinese */
    assert(yo3_language_usable(7, present, NULL) == 7);
    present_letters = "J"; /* nothing to fall back to: unchanged */
    assert(yo3_language_usable(7, present, NULL) == 7);

    /* MSVC 2008's std::string: 4 bytes of allocator, 16 of buffer or a pointer, size, capacity (inline below 16). */
    Yo3MsvcString key; memset(&key, 0, sizeof key); assert(sizeof key == 0x1c);
    memcpy(key.text.buffer, "lang", 5); key.size = 4; key.capacity = 15;
    assert(yo3_msvc_string_is(&key, "lang") && !yo3_msvc_string_is(&key, "lan") && !yo3_msvc_string_is(&key, "language"));
    memcpy(key.text.buffer, "screen", 7); key.size = 6;
    assert(!yo3_msvc_string_is(&key, "lang"));
    char *heap = malloc(32); strcpy(heap, "a key longer than sixteen");
    key.text.pointer = heap; key.size = strlen(heap); key.capacity = 31;
    assert(yo3_msvc_string_is(&key, "a key longer than sixteen") && !yo3_msvc_string_is(&key, "lang"));
    free(heap);
    /* Without a saved language: Windows' user language, as 0x40DE50 (sublanguages alike; anything else English). */
    assert(yo3_language_default(0x0411) == 0 && yo3_language_default(0x0407) == 2 && yo3_language_default(0x0c0c) == 3);
    assert(yo3_language_default(0x0410) == 4 && yo3_language_default(0x0c0a) == 5 && yo3_language_default(0x0412) == 6);
    assert(yo3_language_default(0x0804) == 7 && yo3_language_default(0x0409) == 1 && yo3_language_default(0x0419) == 1);
    return 0;
}
