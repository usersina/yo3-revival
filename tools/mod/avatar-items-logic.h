/* New avatar items (the launcher's `avatar/items.txt`): the manifest's parsing and the tables' arithmetic, without the game.
 *
 * Each line is `item ID CATEGORY STYLE MODEL TEXTURE`: the catalogue id (a free row of `data/extra/yo3pbininfo.bin`, below
 * 0x4FA, which the launcher's copy of the catalogue gives its name and kind), the part's category (1 = hair, 6 = clothes,
 * 8 = duel disks, the three the DLL knows; the style's range says men's or women's), the style number the game's tables put it at, and the stems of its files in the folder's `avatar/`
 * (`MODEL.mdl`, `TEXTURE.png`). Blank lines and lines starting with `#` are ignored; a line that is wrong is skipped. */
#ifndef YO3_AVATAR_ITEMS_LOGIC_H
#define YO3_AVATAR_ITEMS_LOGIC_H
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#define YO3_AVI_MAX 256
#define YO3_AVI_CATALOGUE_IDS 0x4FA   /* ids at or above this never reach the screen (0x427AA0) */
#define YO3_AVI_HAIR 1                /* category 1: Hair Style (Front) */
#define YO3_AVI_HAIR_FREE 21          /* the one men's style of the game's window no item uses */
#define YO3_AVI_HAIR_STYLES 192       /* styles 0-191: the game's men's 0-32 and women's 33-63 (windows 0x468B00), new men's 64-127, new women's 128-191 */
#define YO3_AVI_HAIR_MEN_FIRST 64
#define YO3_AVI_HAIR_WOMEN_FIRST 128
#define YO3_AVI_HAIR_BACKS 4          /* a men's hair record is `back + 4 * style` (the back hair style 0-3 picks the row), women's `back + 3 * style` (back 4-6) */
#define YO3_AVI_EYES 4                /* category 4: Eyes; category 5: Mouth. A face model is one per (eyes, mouth) pair, `mouth + 3 * eyes` (men's) from 0x78C780, `mouth + 2 * eyes`
                                       * (women's) from 0x78CAF8, and its texture comes in three skin tones (the row's texture index + the skin colour) */
#define YO3_AVI_MOUTH 5
#define YO3_AVI_EYE_STYLES 96         /* eyes 0-95: the game's men's 0-8 and women's 9-16, new men's 17-55, new women's 56-95 (window 0x468B40) */
#define YO3_AVI_EYE_MEN_FIRST 17
#define YO3_AVI_EYE_WOMEN_FIRST 56
#define YO3_AVI_MOUTH_STYLES 48       /* mouths 0-47: the game's men's 0-2 and women's 3-4, new men's 5-25, new women's 26-47 (window 0x468B60) */
#define YO3_AVI_MOUTH_MEN_FIRST 5
#define YO3_AVI_MOUTH_WOMEN_FIRST 26
#define YO3_AVI_ACC1 2                /* categories 2 and 9: Facial Accessory 1 (slot 1) and 2 (slot 2, the glasses); one table of styles, `style * 8` from 0x78D130 */
#define YO3_AVI_ACC2 9
#define YO3_AVI_ACC_GAME 55           /* the game's 55 rows: glasses 0-13 (both sexes), men's slot 1 14-36 and slot 2 {27, 28, 34, 37-40}, women's slot 1 41-50 and slot 2 {44, 48, 51-54} */
#define YO3_AVI_ACC_STYLES 184        /* new: slot 1 men's 55-86, women's 87-118; slot 2 men's 119-150, women's 151-182 */
#define YO3_AVI_ACC1_MEN_FIRST 55
#define YO3_AVI_ACC1_WOMEN_FIRST 87
#define YO3_AVI_ACC2_MEN_FIRST 119
#define YO3_AVI_ACC2_WOMEN_FIRST 151
#define YO3_AVI_CLOTHES 6             /* category 6: Clothes */
#define YO3_AVI_CLOTHES_GAME 109      /* the game's table: men's styles 0-60, women's 61-108 (0x78CC20) */
#define YO3_AVI_CLOTHES_MEN_FIRST 109
#define YO3_AVI_CLOTHES_WOMEN_FIRST 173
#define YO3_AVI_CLOTHES_STYLES 237    /* styles 0-236: new men's 109-172, new women's 173-236 */
#define YO3_AVI_DISK 8                /* category 8: Duel Disk */
#define YO3_AVI_DISK_GAME 108         /* the game's table of 108 rows: disks 0-52, then the facial accessories' (0x78CF88-0x78D2E8) */
#define YO3_AVI_DISK_FIRST 108        /* a new disk's style: a row of the DLL's copy of that table, after the game's */
#define YO3_AVI_DISK_LAST 255         /* (the disk reader's bound, 0x4DF8C8, becomes a cave that tests this) */
#define YO3_AVI_BACK 7                /* category 7: Hair Style (Back) */
#define YO3_AVI_BACK_STYLES 72        /* back styles 0-71: the game's men's 0-3 and women's 4-6, new men's 7-38, new women's 39-71 (window 0x468B20) */
#define YO3_AVI_BACK_MEN_FIRST 7
#define YO3_AVI_BACK_WOMEN_FIRST 39

typedef struct { int id, category, style; char model[24], texture[24]; } Yo3AviItem;

static int yo3_avi_name_ok(const char *s) {
    size_t n = strlen(s);
    if (!n || n > 16) return 0;
    for (size_t i = 0; i < n; ++i) {
        char c = s[i];
        if (!((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '_' || c == '-')) return 0;
    }
    return 1;
}
/* The styles a category's table has room for (a new men's hair 64-127 or the free 21, a new women's 128-191; new clothes 109-236). */
static int yo3_avi_style_ok(int category, int style) {
    if (category == YO3_AVI_HAIR) return style == YO3_AVI_HAIR_FREE || (style >= YO3_AVI_HAIR_MEN_FIRST && style < YO3_AVI_HAIR_STYLES);
    if (category == YO3_AVI_CLOTHES) return style >= YO3_AVI_CLOTHES_MEN_FIRST && style < YO3_AVI_CLOTHES_STYLES;
    if (category == YO3_AVI_DISK) return style >= YO3_AVI_DISK_FIRST && style <= YO3_AVI_DISK_LAST;
    if (category == YO3_AVI_BACK) return style >= YO3_AVI_BACK_MEN_FIRST && style < YO3_AVI_BACK_STYLES;
    if (category == YO3_AVI_ACC1) return style >= YO3_AVI_ACC1_MEN_FIRST && style < YO3_AVI_ACC2_MEN_FIRST;
    if (category == YO3_AVI_ACC2) return style >= YO3_AVI_ACC2_MEN_FIRST && style < YO3_AVI_ACC_STYLES;
    if (category == YO3_AVI_EYES) return style >= YO3_AVI_EYE_MEN_FIRST && style < YO3_AVI_EYE_STYLES;
    if (category == YO3_AVI_MOUTH) return style >= YO3_AVI_MOUTH_MEN_FIRST && style < YO3_AVI_MOUTH_STYLES;
    return 0;
}
static int yo3_avi_women(int category, int style) {
    return category == YO3_AVI_HAIR ? style >= YO3_AVI_HAIR_WOMEN_FIRST : category == YO3_AVI_CLOTHES ? style >= YO3_AVI_CLOTHES_WOMEN_FIRST :
           category == YO3_AVI_BACK ? style >= YO3_AVI_BACK_WOMEN_FIRST : category == YO3_AVI_EYES ? style >= YO3_AVI_EYE_WOMEN_FIRST :
           category == YO3_AVI_MOUTH ? style >= YO3_AVI_MOUTH_WOMEN_FIRST : category == YO3_AVI_ACC1 ? style >= YO3_AVI_ACC1_WOMEN_FIRST :
           category == YO3_AVI_ACC2 && style >= YO3_AVI_ACC2_WOMEN_FIRST;
}
/* The style windows (the client's 0x468AE0 clothes and 0x468B00 hair front, called by the avatar's reader 0x4DBDE0 and writer 0x46C750 with the
 * style in eax and the sex on the stack: 0 men, else women): the game's own range, or the sex's new styles. */
static int yo3_avi_window(int category, unsigned style, int sex) {
    if (category == YO3_AVI_HAIR) {
        if (!sex) return style <= 32 || (style >= YO3_AVI_HAIR_MEN_FIRST && style < YO3_AVI_HAIR_WOMEN_FIRST);
        return (style >= 33 && style <= 63) || (style >= YO3_AVI_HAIR_WOMEN_FIRST && style < YO3_AVI_HAIR_STYLES);
    }
    if (category == YO3_AVI_ACC1) {         /* slot 1: none, men's 14-36 but 27, 28, 34, women's 41-50 but 44, 48 (0x4DBBC0), or a new one */
        if (style == 0) return 1;
        if (!sex) return (style >= 14 && style <= 36 && style != 27 && style != 28 && style != 34) || (style >= YO3_AVI_ACC1_MEN_FIRST && style < YO3_AVI_ACC1_WOMEN_FIRST);
        return (style >= 41 && style <= 50 && style != 44 && style != 48) || (style >= YO3_AVI_ACC1_WOMEN_FIRST && style < YO3_AVI_ACC2_MEN_FIRST);
    }
    if (category == YO3_AVI_ACC2) {         /* slot 2: the glasses 0-13, men's 27, 28, 34, 37-40, women's 44, 48, 51-54 (0x4DBC00), or a new one */
        if (style <= 13) return 1;
        if (!sex) return style == 27 || style == 28 || style == 34 || (style >= 37 && style <= 40) || (style >= YO3_AVI_ACC2_MEN_FIRST && style < YO3_AVI_ACC2_WOMEN_FIRST);
        return style == 44 || style == 48 || (style >= 51 && style <= 54) || (style >= YO3_AVI_ACC2_WOMEN_FIRST && style < YO3_AVI_ACC_STYLES);
    }
    if (category == YO3_AVI_EYES) {
        if (!sex) return style <= 8 || (style >= YO3_AVI_EYE_MEN_FIRST && style < YO3_AVI_EYE_WOMEN_FIRST);
        return (style >= 9 && style <= 16) || (style >= YO3_AVI_EYE_WOMEN_FIRST && style < YO3_AVI_EYE_STYLES);
    }
    if (category == YO3_AVI_MOUTH) {
        if (!sex) return style <= 2 || (style >= YO3_AVI_MOUTH_MEN_FIRST && style < YO3_AVI_MOUTH_WOMEN_FIRST);
        return (style >= 3 && style <= 4) || (style >= YO3_AVI_MOUTH_WOMEN_FIRST && style < YO3_AVI_MOUTH_STYLES);
    }
    if (category == YO3_AVI_BACK) {
        if (!sex) return style <= 3 || (style >= YO3_AVI_BACK_MEN_FIRST && style < YO3_AVI_BACK_WOMEN_FIRST);
        return (style >= 4 && style <= 6) || (style >= YO3_AVI_BACK_WOMEN_FIRST && style < YO3_AVI_BACK_STYLES);
    }
    if (category == YO3_AVI_CLOTHES) {
        if (!sex) return style <= 60 || (style >= YO3_AVI_CLOTHES_MEN_FIRST && style < YO3_AVI_CLOTHES_WOMEN_FIRST);
        return (style >= 61 && style <= 108) || (style >= YO3_AVI_CLOTHES_WOMEN_FIRST && style < YO3_AVI_CLOTHES_STYLES);
    }
    return 0;
}
/* One line's item (0 when the line isn't an item or is wrong). */
static int yo3_avi_line(const char *line, size_t n, Yo3AviItem *out) {
    char text[160];
    if (n >= sizeof text) return 0;
    memcpy(text, line, n); text[n] = 0;
    char *tok[7]; int count = 0; char *p = text;
    while (*p && count < 7) {
        while (*p == ' ' || *p == '\t' || *p == '\r') ++p;
        if (!*p) break;
        tok[count++] = p;
        while (*p && *p != ' ' && *p != '\t' && *p != '\r') ++p;
        if (*p) *p++ = 0;
    }
    if (count != 6 || strcmp(tok[0], "item")) return 0;
    long v[3];
    for (int i = 0; i < 3; ++i) {
        char *e = tok[1 + i]; long x = 0;
        if (!*e) return 0;
        for (; *e; ++e) { if (*e < '0' || *e > '9' || x > 100000) return 0; x = x * 10 + (*e - '0'); }
        v[i] = x;
    }
    if (v[0] >= YO3_AVI_CATALOGUE_IDS || !yo3_avi_style_ok((int)v[1], (int)v[2])) return 0;
    if (!yo3_avi_name_ok(tok[4]) || !yo3_avi_name_ok(tok[5])) return 0;
    out->id = (int)v[0]; out->category = (int)v[1]; out->style = (int)v[2];
    strcpy(out->model, tok[4]); strcpy(out->texture, tok[5]);
    return 1;
}
/* The manifest's items, at most `max`; an id given twice keeps its first line. */
static int yo3_avi_parse(const char *text, size_t n, Yo3AviItem *items, int max) {
    int count = 0;
    for (size_t at = 0; at < n && count < max;) {
        size_t end = at;
        while (end < n && text[end] != '\n') ++end;
        Yo3AviItem item;
        if (yo3_avi_line(text + at, end - at, &item)) {
            int seen = 0;
            for (int i = 0; i < count; ++i) seen |= items[i].id == item.id;
            if (!seen) items[count++] = item;
        }
        at = end + 1;
    }
    return count;
}
/* The record of men's hair `style`, back hair style `back` (0-3) in the game's table at 0x78C360 (8 bytes: model index, texture index). */
static size_t yo3_avi_hair_record(int style, int back) { return (size_t)back + YO3_AVI_HAIR_BACKS * (size_t)style; }
/* The DLL's own tables of hair rows (the game's `back + 4 * style` and `back + 3 * style` do not leave room for more back styles): one row per
 * (front style, back style), `front * 72 + back`, for each sex. */
static size_t yo3_avi_hair_row(int front, int back) { return (size_t)front * YO3_AVI_BACK_STYLES + (size_t)back; }
#define YO3_AVI_HAIR_ROWS ((size_t)YO3_AVI_HAIR_STYLES * YO3_AVI_BACK_STYLES)
/* The face rows, `eyes * 48 + mouth`, for each sex. */
static size_t yo3_avi_face_row(int eyes, int mouth) { return (size_t)eyes * YO3_AVI_MOUTH_STYLES + (size_t)mouth; }
#define YO3_AVI_FACE_ROWS ((size_t)YO3_AVI_EYE_STYLES * YO3_AVI_MOUTH_STYLES)
/* Women's: row `back + 3 * style` (back hair style 4-6) of the table based at 0x78C580. */
static size_t yo3_avi_hair_record_women(int style, int back) { return (size_t)back + 3 * (size_t)style; }
#define YO3_AVI_HAIR_WOMEN_ROWS (3 * YO3_AVI_HAIR_STYLES + 7)
/* A duel disk style's record: row `style` of the table at 0x78CF88 (the DLL's copy of it). */
static size_t yo3_avi_disk_record(int style) { return (size_t)style; }
#endif
