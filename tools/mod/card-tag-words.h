#ifndef YO3_CARD_TAG_WORDS_H
#define YO3_CARD_TAG_WORDS_H
/* The server's card tags in the game's language (card-tags.h), without the game. The game's own Tag A-D are its texts
 * $14141 to $14144 (the Tag dialog's own, deck_sort_tag.swf); Destiny, Ace and Trump have no text of the game's, so
 * they are ours. Languages as the game numbers them (language.h): J E G F I S K C; Chinese shows English, as the new
 * Types do. UTF-8, as the game's Flash texts. */
#include <stdio.h>
#include <string.h>

static int yo3_tag_language(int language) { return language >= 0 && language < 7 ? language : 1; }

/* Destiny, Ace and Trump (0 to 2). */
static const char *yo3_tag_word(int tag, int language) {
    static const char *const words[7][3] = {
        { "\xe3\x83\x87\xe3\x82\xb9\xe3\x83\x86\xe3\x82\xa3\xe3\x83\x8b\xe3\x83\xbc", "\xe3\x82\xa8\xe3\x83\xbc\xe3\x82\xb9", "\xe5\x88\x87\xe3\x82\x8a\xe6\x9c\xad" }, /* デスティニー エース 切り札 */
        { "Destiny", "Ace", "Trump" },
        { "Schicksal", "Ass", "Trumpf" },
        { "Destin", "As", "Atout" },
        { "Destino", "Asso", "Briscola" },
        { "Destino", "As", "Triunfo" },
        { "\xeb\x8d\xb0\xec\x8a\xa4\xed\x8b\xb0\xeb\x8b\x88", "\xec\x97\x90\xec\x9d\xb4\xec\x8a\xa4", "\xeb\xb9\x84\xec\x9e\xa5\xec\x9d\x98 \xec\xb9\xb4\xeb\x93\x9c" }, /* 데스티니 에이스 비장의 카드 */
    };
    return tag >= 0 && tag < 3 ? words[yo3_tag_language(language)][tag] : "";
}

/* The seven names the movies show, `|` between them: Destiny, Ace, Trump, then the game's Tag A-D, its texts $14141 to
 * $14144 as `tags` gives them (the DLL reads them from the game's table), or those ids when it has none (the game's
 * translator puts its words in place, but in its own font). */
static void yo3_tag_words(char *out, size_t cap, int language, const char *const tags[4]) {
    static const char *const ids[4] = { "$14141", "$14142", "$14143", "$14144" };
    const char *t[4];
    for (int i = 0; i < 4; ++i) t[i] = tags && tags[i] && tags[i][0] && !strchr(tags[i], '|') ? tags[i] : ids[i];
    snprintf(out, cap, "%s|%s|%s|%s|%s|%s|%s", yo3_tag_word(0, language), yo3_tag_word(1, language), yo3_tag_word(2, language),
             t[0], t[1], t[2], t[3]);
}

/* The help line's note when the player's Ace (tag 1) or Trump (2) moved to another card: `card` is the one it left, by
 * the game's own name for it. */
static void yo3_tag_moved_note(char *out, size_t cap, int language, int tag, const char *card) {
    static const char *const notes[7] = {
        "%s\xe3\x81\xaf%s\xe3\x81\x8b\xe3\x82\x89\xe7\xa7\xbb\xe3\x82\x8a\xe3\x81\xbe\xe3\x81\x97\xe3\x81\x9f\xef\xbc\x88\xe4\xb8\x80\xe4\xba\xba\xe4\xb8\x80\xe6\x9e\x9a\xef\xbc\x89\xe3\x80\x82", /* %sは%sから移りました（一人一枚）。 */
        "%s moved from %s: a player has one.",
        "%s wechselt von %s: Jeder Spieler hat nur eine Karte.",
        "%s retir\xc3\xa9 de %s : un joueur n'en a qu'une.",
        "%s spostato da %s: un giocatore ne ha uno solo.",
        "%s cambia desde %s: cada jugador tiene una.",
        "%s: %s\xec\x97\x90\xec\x84\x9c \xec\x98\xae\xea\xb2\xbc\xec\x8a\xb5\xeb\x8b\x88\xeb\x8b\xa4 (\xed\x94\x8c\xeb\xa0\x88\xec\x9d\xb4\xec\x96\xb4\xeb\x8b\xb9 \xed\x95\x9c \xec\x9e\xa5).", /* %s: %s에서 옮겼습니다 (플레이어당 한 장). */
    };
    snprintf(out, cap, notes[yo3_tag_language(language)], yo3_tag_word(tag, language), card ? card : "");
}
/* The printed cards the game never had (More cards, #146): the server's `/web/card-tags/more` answer, a `first-last`
 * line per run of CARD_Prop rows, into `rows` (`n` of them: 1 for a More card's row, else 0). The rows marked. */
static int yo3_more_rows(const char *text, unsigned char *rows, unsigned n) {
    int marked = 0;
    memset(rows, 0, n);
    for (const char *line = text; line && *line; ) {
        unsigned first, last;
        if (sscanf(line, "%u-%u", &first, &last) == 2 && first <= last)
            for (unsigned row = first; row <= last && row < n; ++row) if (!rows[row]) { rows[row] = 1; ++marked; }
        line = strchr(line, '\n');
        if (line) ++line;
    }
    return marked;
}
#endif
