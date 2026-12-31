/* deck-name.h on the list deck_name.rs is tested on: crates/yo3-proto/tests/deck_names.txt, its path the argument. */
#include <stdio.h>
#include <stdlib.h>
#include "deck-name.h"
static void plain(const char *s, char *out) {
    while(*s) {
        if(s[0]=='\\' && s[1]=='x') { char hex[3]={s[2],s[3],0}; *out++=(char)strtoul(hex,NULL,16); s+=4; }
        else *out++=*s++;
    }
    *out=0;
}
int main(int argc, char **argv) {
    FILE *file=argc>1?fopen(argv[1],"rb"):NULL;
    static char line[4096], given[4096], kept[4096];
    int cases=0, wrong=0;
    if(!file) { puts("FAIL: deck_names.txt can't be read"); return 1; }
    while(fgets(line,sizeof line,file)) {
        line[strcspn(line,"\r\n")]=0;
        char *tab=strchr(line,'\t'), out[YO3_DECK_NAME_BYTES+1], again[YO3_DECK_NAME_BYTES+1];
        if(*line=='#' || !tab) continue;
        *tab=0; plain(line,given); plain(tab+1,kept);
        int changed=yo3_deck_name_tidy(given,out);
        if(strcmp(out,kept) || changed!=(strcmp(given,kept)!=0) || yo3_deck_name_tidy(out,again)) { printf("FAIL: \"%s\" became \"%s\", not \"%s\"\n",given,out,kept); wrong=1; }
        ++cases;
    }
    fclose(file);
    if(wrong || cases<20) return 1;
    printf("PASS: %d deck names, as the server and the launcher have them\n",cases);
    return 0;
}
