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
        "item 51 8 107 a b", "item 51 8 256 a b", "item 51 7 108 a b", "item 51 6 7 a b",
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
    assert(!yo3_avi_window(8, 0, 0) && !yo3_avi_window(3, 0, 0));
    assert(yo3_avi_hair_record_women(128, 4) == 388 && yo3_avi_hair_record_women(191, 6) + 1 <= YO3_AVI_HAIR_WOMEN_ROWS && yo3_avi_hair_record(191, 3) + 1 == 4 * YO3_AVI_HAIR_STYLES);
        /* back hair: new men's 7-38, women's 39-70 */
    const char *backs = "item 60 7 7 hb1 hb10\nitem 61 7 71 hb2 hb20\n";
    assert(yo3_avi_parse(backs, strlen(backs), it, 8) == 2);
    const char *badb[] = { "item 60 7 6 a b", "item 60 7 72 a b" };
    for (size_t i = 0; i < sizeof badb / sizeof *badb; ++i) assert(yo3_avi_parse(badb[i], strlen(badb[i]), it, 8) == 0);
    assert(!yo3_avi_women(7, 38) && yo3_avi_women(7, 39));
    assert(yo3_avi_window(7, 0, 0) && yo3_avi_window(7, 3, 0) && !yo3_avi_window(7, 4, 0) && !yo3_avi_window(7, 6, 0) && yo3_avi_window(7, 7, 0) && yo3_avi_window(7, 38, 0) && !yo3_avi_window(7, 39, 0));
    assert(!yo3_avi_window(7, 3, 1) && yo3_avi_window(7, 4, 1) && yo3_avi_window(7, 6, 1) && !yo3_avi_window(7, 7, 1) && yo3_avi_window(7, 39, 1) && yo3_avi_window(7, 71, 1) && !yo3_avi_window(7, 72, 1) && !yo3_avi_window(7, (unsigned)-1, 1));
    assert(yo3_avi_hair_row(191, 71) + 1 == YO3_AVI_HAIR_ROWS && yo3_avi_hair_row(1, 0) == YO3_AVI_BACK_STYLES);
        /* eyes and mouth: new men's eyes 17-55, women's 56-95; mouths 5-25 and 26-47 */
    const char *faces = "item 70 4 17 fm1 fm10\nitem 71 4 95 fm2 fm20\nitem 72 5 5 fm3 fm30\nitem 73 5 47 fm4 fm40\n";
    assert(yo3_avi_parse(faces, strlen(faces), it, 8) == 4);
    const char *badf[] = { "item 70 4 16 a b", "item 70 4 96 a b", "item 70 5 4 a b", "item 70 5 48 a b" };
    for (size_t i = 0; i < sizeof badf / sizeof *badf; ++i) assert(yo3_avi_parse(badf[i], strlen(badf[i]), it, 8) == 0);
    assert(!yo3_avi_women(4, 55) && yo3_avi_women(4, 56) && !yo3_avi_women(5, 25) && yo3_avi_women(5, 26));
    assert(yo3_avi_window(4, 8, 0) && !yo3_avi_window(4, 9, 0) && yo3_avi_window(4, 17, 0) && yo3_avi_window(4, 55, 0) && !yo3_avi_window(4, 56, 0));
    assert(!yo3_avi_window(4, 8, 1) && yo3_avi_window(4, 9, 1) && yo3_avi_window(4, 16, 1) && !yo3_avi_window(4, 17, 1) && yo3_avi_window(4, 56, 1) && yo3_avi_window(4, 95, 1) && !yo3_avi_window(4, 96, 1));
    assert(yo3_avi_window(5, 2, 0) && !yo3_avi_window(5, 3, 0) && yo3_avi_window(5, 5, 0) && yo3_avi_window(5, 25, 0) && !yo3_avi_window(5, 26, 0));
    assert(!yo3_avi_window(5, 2, 1) && yo3_avi_window(5, 3, 1) && yo3_avi_window(5, 4, 1) && !yo3_avi_window(5, 5, 1) && yo3_avi_window(5, 26, 1) && yo3_avi_window(5, 47, 1) && !yo3_avi_window(5, 48, 1));
    assert(yo3_avi_face_row(95, 47) + 1 == YO3_AVI_FACE_ROWS && yo3_avi_face_row(1, 0) == YO3_AVI_MOUTH_STYLES);
        /* facial accessories: new slot 1 men's 55-86, women's 87-118, slot 2 men's 119-150, women's 151-182; the game's own rules kept */
    const char *accs = "item 80 2 55 ac1 ac10\nitem 81 2 118 ac2 ac20\nitem 82 9 119 ac3 ac30\nitem 83 9 182 ac4 ac40\n";
    assert(yo3_avi_parse(accs, strlen(accs), it, 8) == 4);
    const char *bada[] = { "item 80 2 54 a b", "item 80 2 119 a b", "item 80 9 118 a b", "item 80 9 184 a b" };
    for (size_t i = 0; i < sizeof bada / sizeof *bada; ++i) assert(yo3_avi_parse(bada[i], strlen(bada[i]), it, 8) == 0);
    assert(!yo3_avi_women(2, 86) && yo3_avi_women(2, 87) && !yo3_avi_women(9, 150) && yo3_avi_women(9, 151));
    assert(yo3_avi_window(2, 0, 0) && yo3_avi_window(2, 14, 0) && yo3_avi_window(2, 26, 0) && !yo3_avi_window(2, 27, 0) && !yo3_avi_window(2, 34, 0) && yo3_avi_window(2, 36, 0) && !yo3_avi_window(2, 37, 0) &&
           !yo3_avi_window(2, 41, 0) && yo3_avi_window(2, 55, 0) && yo3_avi_window(2, 86, 0) && !yo3_avi_window(2, 87, 0) && !yo3_avi_window(2, 5, 0));
    assert(yo3_avi_window(2, 41, 1) && !yo3_avi_window(2, 44, 1) && yo3_avi_window(2, 50, 1) && !yo3_avi_window(2, 51, 1) && !yo3_avi_window(2, 14, 1) && yo3_avi_window(2, 87, 1) && yo3_avi_window(2, 118, 1) && !yo3_avi_window(2, 119, 1) && !yo3_avi_window(2, 86, 1));
    assert(yo3_avi_window(9, 0, 0) && yo3_avi_window(9, 13, 0) && !yo3_avi_window(9, 14, 0) && yo3_avi_window(9, 27, 0) && yo3_avi_window(9, 40, 0) && !yo3_avi_window(9, 41, 0) && yo3_avi_window(9, 119, 0) && yo3_avi_window(9, 150, 0) && !yo3_avi_window(9, 151, 0) && !yo3_avi_window(9, 55, 0));
    assert(yo3_avi_window(9, 44, 1) && yo3_avi_window(9, 54, 1) && !yo3_avi_window(9, 55, 1) && !yo3_avi_window(9, 40, 1) && yo3_avi_window(9, 151, 1) && yo3_avi_window(9, 182, 1) && !yo3_avi_window(9, 184, 1) && !yo3_avi_window(9, 119, 1));
    puts("avatar items: ok");
    return 0;
}
