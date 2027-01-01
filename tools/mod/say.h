#ifndef YO3_SAY_H
#define YO3_SAY_H
/* The words the DLL itself shows, in the game's language: yo3_tr("...") by the English text, from words.h (words.py makes
 * it of crates/yo3-proto/src/words.txt and the calls here, so a key is always written out in the call). */
#include <string.h>
#include "words.h"
static int card_tags_language_now(void);

static const char *yo3_tr_in(const char *key, int language) {
    for(size_t i=0;i<sizeof yo3_words/sizeof *yo3_words;++i)
        if(!strcmp(yo3_words[i].key,key)) return yo3_words[i].said[language>=0 && language<7?language:1];
    return key;
}
static const char *yo3_tr(const char *key) { return yo3_tr_in(key,card_tags_language_now()); }

/* `text` with its {0} and {1} filled in, each where the language has it; cut at a whole letter when `out` is too small. */
static void yo3_fill(char *out, size_t size, const char *text, const char *first, const char *second) {
    const char *with[2]={first,second};
    size_t at=0;
    while(*text) {
        const char *from=text; size_t n=1;
        if(text[0]=='{' && (text[1]=='0' || text[1]=='1') && text[2]=='}' && with[text[1]-'0']) { from=with[text[1]-'0']; n=strlen(from); text+=3; }
        else ++text;
        if(at+n>=size) { n=size-1-at; text=""; }
        memcpy(out+at,from,n); at+=n;
    }
    /* Only a cut can end inside a letter. */
    size_t start=at;
    while(start && ((unsigned char)out[start-1]&0xc0)==0x80) --start;
    if(start && (unsigned char)out[start-1]>=0xc0) {
        unsigned char lead=(unsigned char)out[start-1]; size_t want=lead>=0xf0?4:lead>=0xe0?3:2;
        if(at-start+1<want) at=start-1;
    }
    out[at]=0;
}
#ifdef YO3_GFX_H
/* What our movies' tr("...") reads (flash/shared/words.as): set before one is loaded into `movie`. */
static void yo3_say_in(void *movie) { gfx_set(movie,"_root.yo3Lang",gfx_num(card_tags_language_now())); }
#endif
#endif
