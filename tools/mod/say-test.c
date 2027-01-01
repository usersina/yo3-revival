/* yo3_tr and yo3_fill (say.h) under Wine: each language's text, and names that are long or look like a place to fill. */
#include <stdio.h>
#include "say.h"
static int language=1;
static int card_tags_language_now(void) { return language; }
static int fails;
static void same(const char *got, const char *want) { if(strcmp(got,want)) { printf("got  %s\nwant %s\n",got,want); ++fails; } }
int main(void) {
    char out[64];
    same(yo3_tr("Partner"),"Partner");
    language=3; same(yo3_tr("Partner"),"Partenaire");
    language=7; same(yo3_tr("Partner"),"Partner"); /* Chinese plays in English */
    same(yo3_tr_in("no such row",2),"no such row");
    yo3_fill(out,sizeof out,"{1} vs {0}{","{1}","Yugi"); same(out,"Yugi vs {1}{");
    yo3_fill(out,8,"{0}","abcdef\xe3\x81\x82",NULL); same(out,"abcdef"); /* the letter cut is left out whole */
    yo3_fill(out,10,"{0}","abcdef\xe3\x81\x82",NULL); same(out,"abcdef\xe3\x81\x82");
    yo3_fill(out,4,"abcdef",NULL,NULL); same(out,"abc");
    puts(fails?"FAIL":"PASS");
    return fails!=0;
}
