/* New avatar items (the launcher's `avatar/items.txt`): the manifest's parsing and the tables' arithmetic, without the game.
 *
 * Each line is `item ID CATEGORY STYLE MODEL TEXTURE`: the catalogue id (a free row of `data/extra/yo3pbininfo.bin`, below
 * 0x4FA, which the launcher's copy of the catalogue gives its name and kind), the part's category (1 = men's hair, 8 = duel disks, the
 * two the DLL knows), the style number the game's tables put it at, and the stems of its files in the folder's `avatar/`
 * (`MODEL.mdl`, `TEXTURE.png`). Blank lines and lines starting with `#` are ignored; a line that is wrong is skipped. */
#ifndef YO3_AVATAR_ITEMS_LOGIC_H
#define YO3_AVATAR_ITEMS_LOGIC_H
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#define YO3_AVI_MAX 64
#define YO3_AVI_CATALOGUE_IDS 0x4FA   /* ids at or above this never reach the screen (0x427AA0) */
#define YO3_AVI_HAIR_MALE 1
#define YO3_AVI_HAIR_MALE_STYLES 33   /* the men's hair window, styles 0-32 (0x468B00) */
#define YO3_AVI_HAIR_COLOURS 4        /* a men's hair style's records, `colour + 4 * style` */
#define YO3_AVI_DISK 8                /* category 8: Duel Disk */
#define YO3_AVI_DISK_GAME 108         /* the game's table of 108 rows: disks 0-52, then the facial accessories' (0x78CF88-0x78D2E8) */
#define YO3_AVI_DISK_FIRST 108        /* a new disk's style: a row of the DLL's copy of that table, after the game's */
#define YO3_AVI_DISK_LAST 127         /* (the disk reader's bound, 0x4DF8C8, becomes this) */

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
/* The styles a category's table has room for. */
static int yo3_avi_style_ok(int category, int style) {
    if (category == YO3_AVI_HAIR_MALE) return style >= 0 && style < YO3_AVI_HAIR_MALE_STYLES;
    if (category == YO3_AVI_DISK) return style >= YO3_AVI_DISK_FIRST && style <= YO3_AVI_DISK_LAST;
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
/* The record of men's hair `style`, colour `colour` in the game's table at 0x78C360 (8 bytes: model index, texture index). */
static size_t yo3_avi_hair_record(int style, int colour) { return (size_t)colour + YO3_AVI_HAIR_COLOURS * (size_t)style; }
/* A duel disk style's record: row `style` of the table at 0x78CF88 (the DLL's copy of it). */
static size_t yo3_avi_disk_record(int style) { return (size_t)style; }
#endif
