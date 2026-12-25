#ifndef YO3_DECK_REASONS_LOGIC_H
#define YO3_DECK_REASONS_LOGIC_H
/* The words of deck-reasons.h: the game's "There are no valid Decks available." with why. */
#include <string.h>
#include <wchar.h>
/* `out`: the game's text (whose last line, the launcher's "type !deck", gives way) with `reason` under it; the text
 * alone when there is no reason. 0 when it doesn't fit: `out` is then not to be used. */
static int deck_reason_words(const wchar_t *text, const wchar_t *reason, wchar_t *out, size_t units) {
    if (!text || !reason || !reason[0]) return 0;
    const wchar_t *end = wcsrchr(text, L'\n');
    size_t first = end ? (size_t)(end - text) : wcslen(text), more = wcslen(reason);
    if (first + 1 + more + 1 > units) return 0;
    memcpy(out, text, first * sizeof *out);
    out[first] = L'\n';
    memcpy(out + first + 1, reason, (more + 1) * sizeof *out);
    return 1;
}
#endif
