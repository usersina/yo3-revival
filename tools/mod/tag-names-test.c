/* Who sits where in a tag duel, read from the lobby's words (tag-names-logic.h). */
#include <assert.h>
#include <stdio.h>
#include "tag-names-logic.h"
int main(void) {
    static const char room[]="room|7|starting|0|2|1|20|8000|8000\nstatus|0|The duel is starting...\n"
        "seat|0|1|person|Sina|12|ready|-|-|77\nseat|1|0|npc|121|Yami Yugi|201\nseat|2|1|person|Marik_99|9|ready|Deck|-|3\nseat|3|0|person|Tea|4|ready|Hearts|-|0\n";
    Yo3TagWho who; char out[300];
    assert(yo3_tag_who(room,0,&who));
    assert(!strcmp(who.name[0],"Marik_99") && !strcmp(who.name[1],"Tea") && !strcmp(who.name[2],"Sina") && !strcmp(who.name[3],"Yami Yugi"));
    assert(who.you==0 && who.npc[3]==121 && !who.npc[0] && who.flag[0]==3 && who.flag[2]==77 && who.flag[3]==201);
    assert(yo3_tag_pair(&who,1,"Sina",out,sizeof out) && !strcmp(out,"Sina & Yami Yugi"));
    assert(yo3_tag_pair(&who,0,"Tea",out,sizeof out) && !strcmp(out,"Marik_99 & Tea"));
    assert(!yo3_tag_pair(&who,1,"Kuriboss",out,sizeof out));  /* another duel */
    assert(yo3_tag_place(&who,1,NULL)==-1);
    /* From the second seat, against the computers alone: you lead. One against two has no partner. */
    static const char lone[]="room|7|open|0|1|0|20|8000|16000\nstatus|1|x\nseat|0|1|npc|120|Seto Kaiba|201\nseat|1|0|person|Sina|1|waiting|D|-|3\nseat|2|0|empty\nseat|3|1|npc|123|Joey|201\n";
    assert(yo3_tag_who(lone,1,&who) && who.you==0 && !strcmp(who.name[0],"Sina") && !strcmp(who.name[1],"Seto Kaiba") && !strcmp(who.name[2],"Joey"));
    assert(!yo3_tag_pair(&who,1,"Joey",out,sizeof out));
    assert(yo3_tag_who(lone,0,&who) && who.you==1 && !strcmp(who.name[0],"Seto Kaiba"));
    assert(!yo3_tag_who("none",0,&who));
    assert(!yo3_tag_who("room|7|open|0|0|0|20|8000|8000\nstatus|0|x\nseat|0|1|person|Sina|1|waiting|D|-|3\nseat|1|0|empty\nseat|2|1|empty\nseat|3|0|empty\n",0,&who));
    /* A person's avatar, and its name: the same look is the same name. */
    char hex[41*4+1]="", seats[700]; unsigned short looks[YO3_TAG_AVATAR]; unsigned count;
    for(int i=0;i<41;++i) sprintf(hex+i*4,"%04x",i==11?0x00ff:i%3);
    unsigned name=yo3_tag_avatar(hex,looks,&count);
    assert(name && count==41 && looks[1]==1 && looks[11]==0xff);
    assert(!yo3_tag_avatar("",looks,&count) && !yo3_tag_avatar("0001",looks,&count) && !yo3_tag_avatar(hex+1,looks,&count));
    snprintf(seats,sizeof seats,"room|7|duel|0|1|0|20|8000|8000\nstatus|1|x\nseat|0|1|person|Sina|1|ready|D|-|3|%s\nseat|1|0|person|Tea|1|ready|D|-|3|\n"
        "seat|2|1|npc|123|Joey|201\nseat|3|0|person|Mai|1|ready|D|-|3|%s\n",hex,hex);
    assert(yo3_tag_who(seats,0,&who) && who.you==1 && who.face[0]==name && !who.face[1] && !who.face[2] && who.face[3]==name);
    char escaped[]="A &amp; B &lt;x&gt; & &amp;lt;";
    yo3_tag_plain(escaped);
    assert(!strcmp(escaped,"A & B <x> & &lt;"));
    assert(yo3_tag_name_size(10,267,20)==20 && yo3_tag_name_size(40,267,20)==12 && yo3_tag_name_size(400,267,20)==9);
    puts("tag names: ok");
    return 0;
}
