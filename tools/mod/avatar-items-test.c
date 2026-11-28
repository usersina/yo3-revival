/* The new avatar items' manifest (avatar-items-logic.h), without the game. */
#include <assert.h>
#include <stdio.h>
#include "avatar-items-logic.h"

int main(void) {
    Yo3AviItem it[8];
    const char *ok = "# comment\n\nitem 50 1 21 mh900 mh9000\r\nitem 51 1 20 hairB hairB0\nitem 50 1 19 dup dup0\n";
    assert(yo3_avi_parse(ok, strlen(ok), it, 8) == 2);
    assert(it[0].id == 50 && it[0].category == 1 && it[0].style == 21 && !strcmp(it[0].model, "mh900") && !strcmp(it[0].texture, "mh9000"));
    assert(it[1].id == 51 && it[1].style == 20);
    const char *disks = "item 51 8 108 dd900 dd9000\nitem 52 8 127 dd901 dd9010\n";
    assert(yo3_avi_parse(disks, strlen(disks), it, 8) == 2 && it[0].category == 8 && it[1].style == 127);
    const char *bad[] = {
        "item 51 8 107 a b", "item 51 8 128 a b", "item 51 7 108 a b", "item 51 6 7 a b",
        "item 1274 1 21 a b", "item 50 1 33 a b", "item 50 2 21 a b", "item 50 1 21 a", "item 50 1 21 a b c", "thing 50 1 21 a b",
        "item x 1 21 a b", "item 50 1 21 ../a b", "item 50 1 21 a b.png", "item 50 1 21 aaaaaaaaaaaaaaaaa b", "item -1 1 21 a b",
    };
    for (size_t i = 0; i < sizeof bad / sizeof *bad; ++i) assert(yo3_avi_parse(bad[i], strlen(bad[i]), it, 8) == 0);
    assert(yo3_avi_parse(ok, strlen(ok), it, 1) == 1);                 /* room for one */
    assert(yo3_avi_disk_record(108) == 108);
    assert(yo3_avi_hair_record(0, 0) == 0 && yo3_avi_hair_record(21, 3) == 87);   /* style 21 at 0x78C600 + 3 * 8 */
    puts("avatar items: ok");
    return 0;
}
