#ifndef YO3_DECK_NAME_H
#define YO3_DECK_NAME_H
/* What a deck may be called: crates/yo3-proto/src/deck_name.rs's `tidy` in C, for the names typed in Edit Deck. Both are
 * tested on the same list, crates/yo3-proto/tests/deck_names.txt. No Windows here: deck-name-test.c. */
#include <string.h>
#define YO3_DECK_NAME_CHARS 32
#define YO3_DECK_NAME_BYTES 64
#define YO3_DECK_NAME_DEFAULT "New deck"

/* The character at `s` and its length in bytes; bytes that are no UTF-8 are taken one at a time as U+FFFD. */
static unsigned yo3_name_char(const unsigned char *s, int *length) {
    static const unsigned least[]={0,0,0x80,0x800,0x10000};
    int n=*s<0x80?1:*s>=0xc2 && *s<0xe0?2:*s>=0xe0 && *s<0xf0?3:*s>=0xf0 && *s<0xf5?4:0;
    unsigned c=n==1?*s:n?*s & (0x7f>>n):0;
    for(int i=1;i<n;++i) { if((s[i] & 0xc0)!=0x80) { n=0; break; } c=c<<6 | (s[i] & 0x3f); }
    if(!n || c<least[n] || c>0x10ffff || (c>=0xd800 && c<0xe000)) { *length=1; return 0xfffd; }
    *length=n; return c;
}
static int yo3_name_forbidden(unsigned c) { return c<0x20 || (c>=0x7f && c<0xa0) || (c<0x80 && strchr("\\/:*?\"<>|",(int)c)); }
static int yo3_name_invisible(unsigned c) {
    return c==0xad || (c>=0x200b && c<=0x200f) || (c>=0x2028 && c<=0x202e) || (c>=0x2060 && c<=0x206f) || (c>=0xfe00 && c<=0xfe0f)
        || c==0xfeff || c==0xfffd;
}
static int yo3_name_space(unsigned c) {
    return c==0x20 || c==0xa0 || c==0x1680 || (c>=0x2000 && c<=0x200a) || c==0x202f || c==0x205f || c==0x3000;
}
static char yo3_name_upper(char c) { return c>='a' && c<='z'?(char)(c-32):c; }
/* A name Windows keeps for a device, whatever comes after a dot. */
static int yo3_name_device(const char *name) {
    static const char *const kept[]={"CON","PRN","AUX","NUL"};
    size_t n=strcspn(name,"."); char base[5]={0};
    while(n && name[n-1]==' ') --n;
    if(n<3 || n>4) return 0;
    for(size_t i=0;i<n;++i) base[i]=yo3_name_upper(name[i]);
    for(int i=0;i<4;++i) if(!strcmp(base,kept[i])) return 1;
    return n==4 && (!strncmp(base,"COM",3) || !strncmp(base,"LPT",3)) && base[3]>='0' && base[3]<='9';
}
/* `out` without the spaces and dots at its end. */
static void yo3_name_end(char *out) { size_t n=strlen(out); while(n && (out[n-1]==' ' || out[n-1]=='.')) out[--n]=0; }

/* `given` as a name that works, in `out` (YO3_DECK_NAME_BYTES+1 bytes). 1 when that is another one. */
static int yo3_deck_name_tidy(const char *given, char *out) {
    size_t bytes=0; int chars=0, gap=0;
    for(int pass=0;pass<2;++pass) {
        const unsigned char *s=(const unsigned char *)given;
        bytes=0; chars=gap=0;
        if(pass) { memcpy(out,"Deck ",5); bytes=5; chars=5; }
        for(int n;*s;s+=n) {
            unsigned c=yo3_name_char(s,&n);
            if(yo3_name_invisible(c)) continue;
            if(yo3_name_forbidden(c) || yo3_name_space(c)) { gap=chars>(pass?5:0); continue; }
            if(c=='$' && chars==(pass?5:0)) continue;
            if(chars+gap>=YO3_DECK_NAME_CHARS || bytes+(size_t)(gap+n)>YO3_DECK_NAME_BYTES) break;
            if(gap) { out[bytes++]=' '; ++chars; gap=0; }
            memcpy(out+bytes,s,(size_t)n); bytes+=(size_t)n; ++chars;
        }
        out[bytes]=0;
        yo3_name_end(out);
        if(pass || !yo3_name_device(out)) break;
    }
    if(!*out) strcpy(out,YO3_DECK_NAME_DEFAULT);
    return strcmp(given,out)!=0;
}
#endif
