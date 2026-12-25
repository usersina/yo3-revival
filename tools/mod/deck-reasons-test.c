/* The "no valid Decks" dialog's words (deck-reasons-logic.h), without the game. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "deck-reasons-logic.h"

int main(void) {
    wchar_t out[64];
    /* The launcher's last line (type !deck) gives way to the reason. */
    assert(deck_reason_words(L"None valid.\nType !deck.", L"A: bad", out, 64) && !wcscmp(out, L"None valid.\nA: bad"));
    /* The game's own text, unchanged by the launcher; a reason of several lines. */
    assert(deck_reason_words(L"None valid.", L"A: bad\nB: bad", out, 64) && !wcscmp(out, L"None valid.\nA: bad\nB: bad"));
    /* The game's own line breaks stay. */
    assert(deck_reason_words(L"None\nvalid.\nType !deck.", L"A", out, 64) && !wcscmp(out, L"None\nvalid.\nA"));
    assert(!deck_reason_words(L"None valid.", L"", out, 64) && !deck_reason_words(NULL, L"A", out, 64));
    /* Exactly full, and one short. */
    assert(deck_reason_words(L"abc", L"de", out, 7) && !deck_reason_words(L"abc", L"de", out, 6));
    puts("deck reasons: PASS");
    return 0;
}
