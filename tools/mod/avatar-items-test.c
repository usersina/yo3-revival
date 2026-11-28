/* The new avatar items' manifest (avatar-items-logic.h), without the game. */
#include <assert.h>
#include <stdio.h>
#include "avatar-items-logic.h"

int main(void) {
    Yo3AviItem it[8];
    const char *ok = "# comment\n\nitem 50 1 21 mh900 mh9000\r\nitem 51 1 64 hairB hairB0\nitem 50 1 19 dup dup0\n";
    assert(yo3_avi_parse(ok, strlen(ok), it, 8) == 2);
    assert(it[0].id == 50 && it[0].category == 1 && it[0].style == 21 && !strcmp(it[0].model, "mh900") && !strcmp(it[0].texture, "mh9000"));
    assert(it[1].id == 51 && it[1].style == 64);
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
    /* hair and clothes: new styles by range, the windows keep the game's and add the sex's own */
    const char *more = "item 52 1 64 mh901 mh9010\nitem 53 1 191 mh902 mh9020\nitem 54 6 109 mc900 mc9000\nitem 55 6 236 mc901 mc9010\n";
    assert(yo3_avi_parse(more, strlen(more), it, 8) == 4);
    const char *bad2[] = { "item 52 1 192 a b", "item 52 1 63 a b", "item 52 1 20 a b", "item 54 6 108 a b", "item 54 6 237 a b" };
    for (size_t i = 0; i < sizeof bad2 / sizeof *bad2; ++i) assert(yo3_avi_parse(bad2[i], strlen(bad2[i]), it, 8) == 0);
    assert(!yo3_avi_women(1, 21) && !yo3_avi_women(1, 127) && yo3_avi_women(1, 128) && !yo3_avi_women(6, 172) && yo3_avi_women(6, 173));
    assert(yo3_avi_window(1, 0, 0) && yo3_avi_window(1, 32, 0) && !yo3_avi_window(1, 33, 0) && yo3_avi_window(1, 64, 0) && yo3_avi_window(1, 127, 0) && !yo3_avi_window(1, 128, 0));
    assert(!yo3_avi_window(1, 32, 1) && yo3_avi_window(1, 33, 1) && yo3_avi_window(1, 63, 1) && !yo3_avi_window(1, 64, 1) && yo3_avi_window(1, 128, 1) && yo3_avi_window(1, 191, 1) && !yo3_avi_window(1, 192, 1));
    assert(yo3_avi_window(6, 60, 0) && !yo3_avi_window(6, 61, 0) && yo3_avi_window(6, 109, 0) && yo3_avi_window(6, 172, 0) && !yo3_avi_window(6, 173, 0) && !yo3_avi_window(6, (unsigned)-1, 0));
    assert(!yo3_avi_window(6, 60, 1) && yo3_avi_window(6, 61, 1) && yo3_avi_window(6, 108, 1) && !yo3_avi_window(6, 109, 1) && yo3_avi_window(6, 173, 1) && yo3_avi_window(6, 236, 1) && !yo3_avi_window(6, 237, 1));
    assert(!yo3_avi_window(8, 0, 0) && !yo3_avi_window(2, 0, 0));
    assert(yo3_avi_hair_record_women(128, 4) == 388 && yo3_avi_hair_record_women(191, 6) + 1 <= YO3_AVI_HAIR_WOMEN_ROWS && yo3_avi_hair_record(191, 3) + 1 == 4 * YO3_AVI_HAIR_STYLES);
    puts("avatar items: ok");
    return 0;
}
