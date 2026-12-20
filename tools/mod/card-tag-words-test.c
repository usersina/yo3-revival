/* The card tags' words in the game's language (card-tag-words.h), without the game. */
#include <assert.h>
#include "card-tag-words.h"

int main(void) {
    char words[256], note[512];
    yo3_tag_words(words, sizeof words, 1, NULL);
    assert(!strcmp(words, "Destiny|Ace|Trump|$14141|$14142|$14143|$14144"));
    const char *const german[4] = { "Tag A", "Tag B", "", "Ta|g" };
    yo3_tag_words(words, sizeof words, 2, german);
    assert(!strcmp(words, "Schicksal|Ass|Trumpf|Tag A|Tag B|$14143|$14144"));
    /* Chinese and anything unknown: English. */
    yo3_tag_words(words, sizeof words, 7, NULL);
    assert(!strncmp(words, "Destiny|", 8));
    yo3_tag_words(words, sizeof words, -1, NULL);
    assert(!strncmp(words, "Destiny|", 8));
    assert(!strcmp(yo3_tag_word(1, 0), "\xe3\x82\xa8\xe3\x83\xbc\xe3\x82\xb9"));
    assert(!strcmp(yo3_tag_word(3, 1), ""));
    yo3_tag_moved_note(note, sizeof note, 1, 1, "Gaia The Fierce Knight");
    assert(!strcmp(note, "Ace moved from Gaia The Fierce Knight: a player has one."));
    yo3_tag_moved_note(note, sizeof note, 3, 2, "Kuriboh");
    assert(!strcmp(note, "Atout retir\xc3\xa9 de Kuriboh : un joueur n'en a qu'une."));
    for (int language = 0; language < 8; ++language) {
        yo3_tag_moved_note(note, sizeof note, language, 1, "X");
        assert(strstr(note, "X") && strstr(note, yo3_tag_word(1, language)));
    }
    /* The More cards' rows from the server (#146): runs, a line each; past the array and broken lines are skipped. */
    unsigned char rows[20];
    assert(yo3_more_rows("3-5\n9-9\nnope\n7-6\n18-25\n", rows, sizeof rows) == 6);
    assert(rows[3] && rows[4] && rows[5] && rows[9] && rows[18] && rows[19] && !rows[2] && !rows[6] && !rows[7] && !rows[17]);
    assert(yo3_more_rows("", rows, sizeof rows) == 0 && !rows[3]);
    puts("PASS: the card tags' words follow the game's language, Tag A-D the game's own texts");
    return 0;
}
