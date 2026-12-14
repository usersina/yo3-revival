#ifndef YO3_CARD_SEARCH_LOGIC_H
#define YO3_CARD_SEARCH_LOGIC_H
/* Issue #54, without the game: the card search's matcher, in wcsstr's place (card-search.h installs it): every word of
 * the query in any order, ignoring case and punctuation. */
#include <stddef.h>
#include <string.h>
#include <wctype.h>

/* Characters a search ignores on both sides: punctuation inside names and texts ("Red-Eyes", "B.", "Knight's"). */
static int yo3_search_ignored(wchar_t c) {
    static const wchar_t marks[]=L"-'.,:;!?\"()[]/\x2010\x2011\x2012\x2013\x2014\x2018\x2019\x201c\x201d\x30fb\xff65";
    return c && wcschr(marks,c)!=NULL;
}
static int yo3_search_space(wchar_t c) { return c==L' ' || c==L'\t' || c==0x3000; }
/* Whether the word needle[0..n) (spaces excluded, punctuation skipped) occurs in `haystack`, ignoring case and the
 * haystack's punctuation. */
static int yo3_search_word(const wchar_t *haystack, const wchar_t *word, size_t n) {
    for(; *haystack; ++haystack) {
        if(yo3_search_ignored(*haystack)) continue;
        const wchar_t *h=haystack; size_t k=0;
        for(;;) {
            while(k<n && yo3_search_ignored(word[k])) ++k;
            if(k==n) return 1;
            while(*h && yo3_search_ignored(*h)) ++h;
            if(!*h || towlower(*h)!=towlower(word[k])) break;
            ++h; ++k;
        }
    }
    return 0;
}
/* The card search's matcher, in wcsstr's place: `haystack` when every word of `needle` (split at spaces) occurs in it,
 * in any order, ignoring case (towlower in the C locale: A-Z) and punctuation; `haystack` for a needle of no words,
 * NULL otherwise or when either is NULL. The game only tests the answer against NULL. cdecl, as the game calls wcsstr. */
static wchar_t *__attribute__((cdecl)) yo3_wcsistr(const wchar_t *haystack, const wchar_t *needle) {
    if(!haystack || !needle) return NULL;
    while(*needle) {
        while(yo3_search_space(*needle)) ++needle;
        const wchar_t *word=needle;
        while(*needle && !yo3_search_space(*needle)) ++needle;
        size_t n=(size_t)(needle-word), letters=0;
        for(size_t k=0;k<n;++k) letters+=!yo3_search_ignored(word[k]);
        if(!n) continue;
        /* A word of punctuation alone ("$" stays as the game tests it; "-" matches as ever). */
        if(!letters) {
            int found=0;
            for(const wchar_t *h=haystack; *h && !found; ++h) found=!wcsncmp(h,word,n);
            if(!found) return NULL;
        } else if(!yo3_search_word(haystack,word,n)) return NULL;
    }
    return (wchar_t *)haystack;
}

/* The six bytes of `mov edi, dword ptr [wcsstr's import]` with that import slot at `iat`, the instruction the matcher
 * loads wcsstr with; and the replacement, `mov edi, imm32` (the case-blind matcher) and a nop. */
static int yo3_card_search_load_ok(const unsigned char *bytes, unsigned long iat) {
    unsigned char expected[6]={0x8b,0x3d};
    memcpy(expected+2,&iat,4);
    return !memcmp(bytes,expected,6);
}
static void yo3_card_search_load(unsigned char *out, unsigned long matcher) {
    out[0]=0xbf; memcpy(out+1,&matcher,4); out[5]=0x90;
}
#endif
