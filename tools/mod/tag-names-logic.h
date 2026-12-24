#ifndef YO3_TAG_NAMES_LOGIC_H
#define YO3_TAG_NAMES_LOGIC_H
/* Who sits where in a tag duel (#97), from the lobby's last `room` (crates/yo3-server/src/front/tag_lobby.rs, told_to):
 * the game's own screens around a duel (its start box, janken, intro and result) know one opponent only. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define YO3_TAG_NAME 128
typedef struct {
    char name[4][YO3_TAG_NAME]; /* [0] your team's leader, [1] its partner, [2] the other team's, [3] its partner */
    int flag[4];                /* the duel's flag picture, 0 unknown */
    unsigned npc[4];            /* a computer's character, 0 a person */
    int you;                    /* your place, 0 or 1 */
    unsigned face[4];           /* a person's avatar as yo3_tag_avatar names it, 0 none told */
} Yo3TagWho;

/* `avatar1` as the lobby tells it, hex of big-endian u16s, into `out`; its name (never 0), or 0 when it isn't one. The
 * game's reader (0x4DBDE0) takes 17 at least, 41 with the cut-in motions. */
#define YO3_TAG_AVATAR 64
static unsigned yo3_tag_avatar(const char *hex, unsigned short out[YO3_TAG_AVATAR], unsigned *count) {
    size_t n=strspn(hex,"0123456789abcdef");
    unsigned name=2166136261u;
    *count=0;
    if(hex[n] || n%4 || n<17*4 || n>YO3_TAG_AVATAR*4) return 0;
    for(size_t i=0;i<n;i+=4) {
        char four[5]={hex[i],hex[i+1],hex[i+2],hex[i+3],0};
        out[(*count)++]=(unsigned short)strtoul(four,NULL,16);
    }
    for(size_t i=0;i<n;++i) name=(name^(unsigned char)hex[i])*16777619u;
    return name?name:1;
}

/* Field `n` (from 0) of the line at `line`, copied to `out`. */
static int yo3_tag_field(const char *line, unsigned n, char *out, size_t size) {
    size_t end=strcspn(line,"\n"), at=0;
    while(n) {
        while(at<end && line[at]!='|') ++at;
        if(at>=end) { out[0]=0; return 0; }
        ++at; --n;
    }
    size_t k=0;
    while(at<end && line[at]!='|') { if(k+1<size) out[k++]=line[at]; ++at; }
    out[k]=0;
    return 1;
}
/* 1 when `room` names four seats with both teams in them. `lead`: you lead your team whatever your seat (a duel against
 * the computers alone, where the game always starts with you). */
static int yo3_tag_who(const char *room, int lead, Yo3TagWho *who) {
    char f[YO3_TAG_NAME];
    memset(who,0,sizeof *who);
    if(strncmp(room,"room|",5) || !yo3_tag_field(room,4,f,sizeof f)) return 0;
    int mine=atoi(f)&3;
    for(const char *line=strchr(room,'\n'); line; line=strchr(line,'\n')) {
        ++line;
        if(strncmp(line,"seat|",5)) continue;
        yo3_tag_field(line,1,f,sizeof f);
        int seat=atoi(f)&3, theirs=seat/2!=mine/2;
        yo3_tag_field(line,2,f,sizeof f);
        int leads=atoi(f)==1;
        if(lead && !theirs) leads=seat==mine;
        yo3_tag_field(line,3,f,sizeof f);
        int npc=!strcmp(f,"npc");
        if(!npc && strcmp(f,"person")) continue;
        int at=theirs*2+!leads;
        if(npc) { yo3_tag_field(line,4,f,sizeof f); who->npc[at]=(unsigned)atoi(f); }
        yo3_tag_field(line,npc?5:4,who->name[at],YO3_TAG_NAME);
        yo3_tag_field(line,npc?6:9,f,sizeof f);
        who->flag[at]=atoi(f);
        char hex[YO3_TAG_AVATAR*4+2]; unsigned short looks[YO3_TAG_AVATAR]; unsigned count;
        if(!npc && yo3_tag_field(line,10,hex,sizeof hex)) who->face[at]=yo3_tag_avatar(hex,looks,&count);
        if(seat==mine) who->you=at&1;
    }
    return who->name[0][0] && who->name[2][0];
}
/* The place of the duelist a screen shows on a side (0 yours), -1 when it is neither of that team: not this duel. */
static int yo3_tag_place(const Yo3TagWho *who, int side, const char *shown) {
    for(int i=side*2;shown && i<side*2+2;++i) if(who->name[i][0] && !strcmp(who->name[i],shown)) return i;
    return -1;
}
/* `text` with a server text's HTML escapes (&amp; &lt; &gt;) undone, in place. */
static void yo3_tag_plain(char *text) {
    static const struct { const char *name; char c; } marks[]={{"&amp;",'&'},{"&lt;",'<'},{"&gt;",'>'}};
    char *to=text;
    for(const char *c=text; *c;) {
        unsigned i=0;
        while(i<3 && strncmp(c,marks[i].name,strlen(marks[i].name))) ++i;
        if(i<3) { *to++=marks[i].c; c+=strlen(marks[i].name); } else *to++=*c++;
    }
    *to=0;
}
/* The size a name of `units` characters fits `width` pixels at, from `size` down to 9 (Arial's glyphs average about
 * 0.55 of the size). */
static int yo3_tag_name_size(int units, double width, int size) {
    while(size>9 && units*size*0.55>width) --size;
    return size;
}
/* A side's name for a screen that shows one duelist: "Leader & Partner"; 0 for a lone one or another duel's. */
static int yo3_tag_pair(const Yo3TagWho *who, int side, const char *shown, char *out, size_t size) {
    if(yo3_tag_place(who,side,shown)<0 || !who->name[side*2+1][0]) return 0;
    snprintf(out,size,"%s & %s",who->name[side*2],who->name[side*2+1]);
    return 1;
}
#endif
