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
/* The words of `needle` (split at spaces) found in `haystack`, ignoring case (towlower in the C locale: A-Z) and
 * punctuation: a bit per word, the 32nd standing for every word from there on (found only when all of them are), and in
 * `*all` the bits of every word. A word of punctuation alone ("$" as the game tests it, "-") is matched as it is. */
static unsigned yo3_search_found(const wchar_t *haystack, const wchar_t *needle, unsigned *all) {
    unsigned found=0, rest=1; int index=0;
    *all=0;
    while(*needle) {
        while(yo3_search_space(*needle)) ++needle;
        const wchar_t *word=needle;
        while(*needle && !yo3_search_space(*needle)) ++needle;
        size_t n=(size_t)(needle-word), letters=0;
        if(!n) continue;
        for(size_t k=0;k<n;++k) letters+=!yo3_search_ignored(word[k]);
        int hit=0;
        if(!letters) {
            for(const wchar_t *h=haystack; *h && !hit; ++h) hit=!wcsncmp(h,word,n);
        } else hit=yo3_search_word(haystack,word,n);
        if(index<31) { *all|=1u<<index; if(hit) found|=1u<<index; ++index; }
        else { *all|=1u<<31; rest&=hit; }
    }
    if((*all>>31) && rest) found|=1u<<31;
    return found;
}
/* The card search's matcher, in wcsstr's place: `haystack` when every word of `needle` occurs in it, in any order,
 * ignoring case and punctuation; `haystack` for a needle of no words, NULL otherwise or when either is NULL. The game
 * only tests the answer against NULL. cdecl, as the game calls wcsstr. */
static wchar_t *__attribute__((cdecl)) yo3_wcsistr(const wchar_t *haystack, const wchar_t *needle) {
    if(!haystack || !needle) return NULL;
    unsigned all, found=yo3_search_found(haystack,needle,&all);
    return found==all ? (wchar_t *)haystack : NULL;
}
/* Name and effect text together ("champion fierce": one word in each). The game's filter (0x416C10) tests a card's
 * names first (its reading 0x537570, then its name 0x5374B0), then, when they fail, its text; the names' calls (yo3_search_name)
 * add the words they found to a note the text's call (yo3_search_text) counts as found. A match or the text's call ends
 * the card's note; the searches' own start forgets it (a search without Card Text leaves the last card's). */
static unsigned yo3_search_noted;
static void yo3_search_forget(void) { yo3_search_noted=0; }
static wchar_t *__attribute__((cdecl)) yo3_search_name(const wchar_t *haystack, const wchar_t *needle) {
    if(!haystack || !needle) return NULL;
    unsigned all, found=yo3_search_found(haystack,needle,&all);
    if(found==all) { yo3_search_noted=0; return (wchar_t *)haystack; }
    yo3_search_noted|=found;
    return NULL;
}
static wchar_t *__attribute__((cdecl)) yo3_search_text(const wchar_t *haystack, const wchar_t *needle) {
    unsigned noted=yo3_search_noted;
    yo3_search_noted=0;
    if(!haystack || !needle) return NULL;
    unsigned all, found=yo3_search_found(haystack,needle,&all)|noted;
    return found==all ? (wchar_t *)haystack : NULL;
}

/* The duel's card name search (The True Name's, DuelCardListDialogEx: its CardTextFilter 0x497760 tested the name alone
 * with wcsstr, case and all). Our movie (flash/name-search) starts the query with YO3_NAME_FUZZY when Fuzzy is on.
 * Fuzzy: every word, in any order, ignoring case and punctuation, in the name or the effect text, or in the name with a
 * typo (one letter wrong, missing, extra or two swapped, from 4 letters; two from 8), a word's start enough while it is
 * typed. Off: the name contains the text as typed, ignoring case. */
#define YO3_NAME_FUZZY L'\x01'
enum { YO3_TYPO_MAX = 32 };
/* The letters of s[0..n) (punctuation skipped), lowercase, into out (at most YO3_TYPO_MAX): their count. */
static size_t yo3_search_letters(const wchar_t *s, size_t n, wchar_t *out) {
    size_t m=0;
    for(size_t k=0;k<n && m<YO3_TYPO_MAX;++k) if(!yo3_search_ignored(s[k])) out[m++]=(wchar_t)towlower(s[k]);
    return m;
}
/* The edits from a to b (a letter changed, added, removed, or two neighbours swapped), up to `most`; most + 1 beyond. */
static int yo3_search_edits(const wchar_t *a, size_t na, const wchar_t *b, size_t nb, int most) {
    int d[YO3_TYPO_MAX+1][YO3_TYPO_MAX+1];
    for(size_t i=0;i<=na;++i) d[i][0]=(int)i;
    for(size_t j=0;j<=nb;++j) d[0][j]=(int)j;
    for(size_t i=1;i<=na;++i) {
        for(size_t j=1;j<=nb;++j) {
            int v=d[i-1][j-1]+(a[i-1]!=b[j-1]);
            if(d[i-1][j]+1<v) v=d[i-1][j]+1;
            if(d[i][j-1]+1<v) v=d[i][j-1]+1;
            if(i>1 && j>1 && a[i-1]==b[j-2] && a[i-2]==b[j-1] && d[i-2][j-2]+1<v) v=d[i-2][j-2]+1;
            d[i][j]=v;
        }
    }
    return d[na][nb]>most ? most+1 : d[na][nb];
}
/* Where a name's words part for a typo: spaces, hyphens and slashes ("Blue-Eyes" is two words). */
static int yo3_search_part(wchar_t c) { return yo3_search_space(c) || c==L'-' || c==L'/' || (c>=0x2010 && c<=0x2014); }
/* Whether the word w[0..n) is, give or take a typo, one of the name's words or the start of one. */
static int yo3_search_typo(const wchar_t *name, const wchar_t *w, size_t n) {
    wchar_t q[YO3_TYPO_MAX], h[YO3_TYPO_MAX];
    size_t nq=yo3_search_letters(w,n,q);
    if(nq<4) return 0;
    int most=nq>=8 ? 2 : 1;
    while(*name) {
        while(yo3_search_part(*name)) ++name;
        const wchar_t *start=name;
        while(*name && !yo3_search_part(*name)) ++name;
        size_t nh=yo3_search_letters(start,(size_t)(name-start),h);
        if(!nh) continue;
        size_t low=nq>1 ? nq-1 : 1, high=nq+1;
        for(size_t len=low; len<=high; ++len) {
            size_t take=len<nh ? len : nh;
            if(yo3_search_edits(q,nq,h,take,most)<=most) return 1;
            if(take==nh) break;
        }
    }
    return 0;
}
/* The duel's name search: 1 when the card (its name and effect text, either may be NULL) answers the query. */
static int yo3_name_search(const wchar_t *name, const wchar_t *text, const wchar_t *query) {
    if(!query) return 1;
    if(!name) name=L"";
    if(!text) text=L"";
    if(*query!=YO3_NAME_FUZZY) {
        if(!*query) return 1;
        for(const wchar_t *h=name; *h; ++h) {
            const wchar_t *a=h, *b=query;
            while(*a && *b && towlower(*a)==towlower(*b)) { ++a; ++b; }
            if(!*b) return 1;
        }
        return 0;
    }
    ++query;
    while(*query) {
        while(yo3_search_space(*query)) ++query;
        const wchar_t *word=query;
        while(*query && !yo3_search_space(*query)) ++query;
        size_t n=(size_t)(query-word), letters=0;
        if(!n) continue;
        for(size_t k=0;k<n;++k) letters+=!yo3_search_ignored(word[k]);
        int hit=0;
        if(!letters) {
            for(const wchar_t *h=name; *h && !hit; ++h) hit=!wcsncmp(h,word,n);
            for(const wchar_t *h=text; *h && !hit; ++h) hit=!wcsncmp(h,word,n);
        } else hit=yo3_search_word(name,word,n) || yo3_search_word(text,word,n) || yo3_search_typo(name,word,n);
        if(!hit) return 0;
    }
    return 1;
}

/* The name search's placeholder, UTF-8, for each mode (Fuzzy on, off), in the game's language (J E G F I S K, as
 * language.h numbers them; any other shows English). */
static const char *yo3_name_search_hint(int language, int fuzzy) {
    static const char *const hints[7][2] = {
        { "カード名（完全一致）", "カード名・効果（順不同）" },
        { "Exact card name", "Name or effect, any order" },
        { "Genauer Kartenname", "Name oder Effekt, beliebig" },
        { "Nom exact de la carte", "Nom ou effet, tout ordre" },
        { "Nome esatto della carta", "Nome o effetto, ogni ordine" },
        { "Nombre exacto de la carta", "Nombre o efecto, cualquier orden" },
        { "정확한 카드 이름", "이름이나 효과 (순서 무관)" },
    };
    return hints[language >= 0 && language < 7 ? language : 1][fuzzy ? 1 : 0];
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
