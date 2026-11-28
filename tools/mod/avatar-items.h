/* New avatar items (docs/client-internals.md "Adding an avatar item"): the connection DLL extends the client's own tables
 * in memory, from the launcher's `avatar/items.txt` (avatar-items-logic.h has the format).
 *   - the file names. The avatar's parts are loaded by an index into two pointer tables: 283 model paths at 0x7F5BD0 (read
 *     at 12 sites: 8 for models, 4 for the textures' table at 0x7F6040 with its 435 entries). Both tables sit among other
 *     data and cannot grow, so the 12 reads take tables of our own (the game's entries, then the items'), as the NPC bodies'.
 *     An item's entries are the full paths of its files, which the resource manager (it looks in the archives first) opens
 *     from the disk.
 *   - the catalogue id's style: the 8-byte entries at 0x78D2E8 ({category, style}; 0x427AA0 reads the style for an id below
 *     0x4FA). A free id (its entry is {0, -1}) gets the item's.
 *     (The id table and the records are read-only data: the DLL makes them writable first.)
 *   - the style's records: men's hair style s is the four records `colour + 4 * s` of 0x78C360 (model index, texture index),
 *     read by Avatar Settings' scene, the lobby and the duels. Style 21 has none of the game's items (its records are the
 *     leftover mh087's), the only men's hair style no catalogue id uses: the first item takes it. A style some id already
 *     maps to is never overwritten.
 *   - a duel disk style's record: the Duel Disk category is 8 (53 disks per sex, all in the shop; the Settings button
 *     "Duel Disk"), its table 0x78CF88 has 108 rows (disks 0-52, then the glasses' and accessories' files) and is read at six
 *     places: our copy of 128 rows takes those reads, with the reader's bound 0x34 raised to 127; a new disk is a style 108-127.
 * The catalogue row itself (kind, category, name text) comes in the launcher's copy of `data/extra/yo3pbininfo.bin`, which
 * the open hook serves in place of the game's. Anything that is not the expected code or data leaves the game alone. */
#ifndef YO3_AVATAR_ITEMS_H
#define YO3_AVATAR_ITEMS_H
#include "avatar-items-logic.h"

#define YO3_AVI_MODELS 283
#define YO3_AVI_TEXTURES 435
static const char *avi_models[YO3_AVI_MODELS + YO3_AVI_MAX];
static const char *avi_textures[YO3_AVI_TEXTURES + YO3_AVI_MAX];
static char avi_paths[2 * YO3_AVI_MAX][MAX_PATH * 2 + 32];
static int avi_models_used = YO3_AVI_MODELS, avi_textures_used = YO3_AVI_TEXTURES, avi_paths_used, avi_installed;
static unsigned avi_items_added;

static const struct { uintptr_t at; unsigned char code[3]; int texture; } avi_sites[] = {
    { 0x4DDE3F, { 0x8b, 0x34, 0x95 }, 0 }, { 0x4DDFDE, { 0x8b, 0x34, 0x85 }, 0 }, { 0x4DE2D0, { 0x8b, 0x34, 0x85 }, 0 },
    { 0x4DE5A3, { 0x8b, 0x34, 0x85 }, 0 }, { 0x4DEA08, { 0x8b, 0x3c, 0x85 }, 0 }, { 0x4DFF32, { 0x8b, 0x34, 0x85 }, 0 },
    { 0x4E3239, { 0x8b, 0x04, 0x85 }, 0 }, { 0x4E35F8, { 0x8b, 0x04, 0x85 }, 0 },
    { 0x4DFDE4, { 0x8b, 0x14, 0x95 }, 1 }, { 0x4DFE62, { 0x8b, 0x04, 0x85 }, 1 }, { 0x4E3694, { 0x8b, 0x14, 0x95 }, 1 },
    { 0x4E3870, { 0x8b, 0x04, 0x85 }, 1 },
};
#define YO3_AVI_MODEL_TABLE 0x7F5BD0
#define YO3_AVI_TEXTURE_TABLE 0x7F6040
#define YO3_AVI_HAIR_RECORDS 0x78C360
#define YO3_AVI_DISK_RECORDS 0x78CF88
#define YO3_AVI_ID_STYLES 0x78D2E8

static int avatar_disks_install(void);
/* The 12 table reads take our tables, all or none. */
static int avatar_items_install(void) {
    BYTE *base = (BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt = (IMAGE_NT_HEADERS32 *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if (nt->OptionalHeader.SizeOfImage < 0x3F7000) return 1;              /* the contract fixtures are not the game (the size is relative to the image base 0x400000) */
    for (size_t i = 0; i < sizeof avi_sites / sizeof *avi_sites; ++i) {
        const unsigned char *site = (const unsigned char *)game_address(avi_sites[i].at);
        uint32_t was = (uint32_t)(uintptr_t)game_address(avi_sites[i].texture ? YO3_AVI_TEXTURE_TABLE : YO3_AVI_MODEL_TABLE);
        if (memcmp(site, avi_sites[i].code, 3) || memcmp(site + 3, &was, 4)) {
            card_profile_log("[YO3 MOD] avatar items: the table read at 0x%X is not the expected code, left alone", (unsigned)avi_sites[i].at);
            return 1;
        }
    }
    memcpy(avi_models, game_address(YO3_AVI_MODEL_TABLE), YO3_AVI_MODELS * sizeof avi_models[0]);
    memcpy(avi_textures, game_address(YO3_AVI_TEXTURE_TABLE), YO3_AVI_TEXTURES * sizeof avi_textures[0]);
    for (size_t i = 0; i < sizeof avi_sites / sizeof *avi_sites; ++i) {
        unsigned char *site = (unsigned char *)game_address(avi_sites[i].at);
        uint32_t to = (uint32_t)(uintptr_t)(avi_sites[i].texture ? (void *)avi_textures : (void *)avi_models);
        DWORD previous, ignored;
        if (!VirtualProtect(site + 3, 4, PAGE_EXECUTE_READWRITE, &previous)) return 1;
        memcpy(site + 3, &to, 4);
        FlushInstructionCache(GetCurrentProcess(), site, 7); VirtualProtect(site + 3, 4, previous, &ignored);
    }
    avi_installed = 1;
    avatar_disks_install();
    return 1;
}
/* The records and the id table are read-only data (.rdata, 0x758000-0x7F1000): writable for the changes, as the code is. */
static int avi_unlock(void *at, size_t n) {
    DWORD previous;
    return VirtualProtect(at, n, PAGE_READWRITE, &previous);
}
/* The duel disk table (0x78CF88, `style * 8`: model index, texture index) is read at 4 places for the model and 2 for the texture
 * (base + 4): the game's 108 rows (its disks 0-52, which the catalogue's category 8 uses, then the facial accessories') are copied into
 * a table of 128 rows for new disks to extend. The reader 0x4DF8B0 refuses a style above 0x34 (`cmp ebx,0x34`), which becomes 127. */
static uint32_t avi_disks[(YO3_AVI_DISK_LAST + 1) * 2];
static const struct { uintptr_t at; unsigned char code[3]; int texture; } avi_disk_sites[] = {
    { 0x4DE589, { 0x8b, 0x04, 0xed }, 0 }, { 0x4DE590, { 0x8d, 0x2c, 0xed }, 0 }, { 0x4DF8CD, { 0x8b, 0x3c, 0xdd }, 0 },
    { 0x4E3814, { 0x8d, 0x04, 0xd5 }, 0 }, { 0x4DE6A9, { 0x8b, 0x04, 0xc5 }, 1 }, { 0x4DF8FC, { 0x8b, 0x0c, 0xdd }, 1 },
};
static int avi_disks_installed;
static int avatar_disks_install(void) {
    static const unsigned char bound[] = { 0x83, 0xfb, 0x34, 0x77 };       /* cmp ebx,0x34; ja */
    unsigned char *limit = (unsigned char *)game_address(0x4DF8C8);
    if (memcmp(limit, bound, sizeof bound)) { card_profile_log("[YO3 MOD] avatar items: the disk reader is not the expected code, no new disks"); return 0; }
    for (size_t i = 0; i < sizeof avi_disk_sites / sizeof *avi_disk_sites; ++i) {
        const unsigned char *site = (const unsigned char *)game_address(avi_disk_sites[i].at);
        uint32_t was = (uint32_t)(uintptr_t)game_address(YO3_AVI_DISK_RECORDS + 4 * avi_disk_sites[i].texture);
        if (memcmp(site, avi_disk_sites[i].code, 3) || memcmp(site + 3, &was, 4)) {
            card_profile_log("[YO3 MOD] avatar items: the disk table read at 0x%X is not the expected code, no new disks", (unsigned)avi_disk_sites[i].at);
            return 0;
        }
    }
    memcpy(avi_disks, game_address(YO3_AVI_DISK_RECORDS), YO3_AVI_DISK_GAME * 8);
    for (size_t i = 0; i < sizeof avi_disk_sites / sizeof *avi_disk_sites; ++i) {
        unsigned char *site = (unsigned char *)game_address(avi_disk_sites[i].at);
        uint32_t to = (uint32_t)(uintptr_t)avi_disks + 4 * avi_disk_sites[i].texture;
        DWORD previous, ignored;
        if (!VirtualProtect(site + 3, 4, PAGE_EXECUTE_READWRITE, &previous)) return 0;
        memcpy(site + 3, &to, 4);
        FlushInstructionCache(GetCurrentProcess(), site, 7); VirtualProtect(site + 3, 4, previous, &ignored);
    }
    DWORD previous, ignored;
    if (VirtualProtect(limit + 2, 1, PAGE_EXECUTE_READWRITE, &previous)) { limit[2] = YO3_AVI_DISK_LAST; VirtualProtect(limit + 2, 1, previous, &ignored); }
    FlushInstructionCache(GetCurrentProcess(), limit, 4);
    return avi_disks_installed = 1;
}
/* A style of `category` no catalogue id maps to (a new disk's style is beyond the game's rows: free unless a manifest line took it). */
static int avi_style_free(int category, int style) {
    const int32_t *ids = (const int32_t *)game_address(YO3_AVI_ID_STYLES);
    for (int id = 0; id < YO3_AVI_CATALOGUE_IDS; ++id)
        if (ids[2 * id] == category && ids[2 * id + 1] == style) return 0;
    return 1;
}
static int avi_add_path(const char *folder, const char *stem, const char *ext, const char **out) {
    if (avi_paths_used >= 2 * YO3_AVI_MAX) return 0;
    char *path = avi_paths[avi_paths_used];
    snprintf(path, sizeof avi_paths[0], "%s/avatar/%s.%s", folder, stem, ext);
    if (GetFileAttributesA(path) == INVALID_FILE_ATTRIBUTES) return 0;
    ++avi_paths_used; *out = path;
    return 1;
}
/* The folder's manifest: each item whose files are there, whose id is free and whose style is free joins the tables. */
static void avatar_items_point(const char *folder) {
    if (!avi_installed) return;
    char file[MAX_PATH * 2 + 32], text[4096]; DWORD n = 0;
    snprintf(file, sizeof file, "%s/avatar/items.txt", folder);
    HANDLE f = CreateFileA(file, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    if (f == INVALID_HANDLE_VALUE) return;
    BOOL ok = ReadFile(f, text, sizeof text, &n, NULL); CloseHandle(f);
    if (!ok) return;
    Yo3AviItem items[YO3_AVI_MAX];
    int count = yo3_avi_parse(text, n, items, YO3_AVI_MAX);
    int32_t *ids = (int32_t *)game_address(YO3_AVI_ID_STYLES);
    uint32_t *records = (uint32_t *)game_address(YO3_AVI_HAIR_RECORDS);
    if (!avi_unlock(ids, 8 * YO3_AVI_CATALOGUE_IDS) || !avi_unlock(records, 8 * 4 * YO3_AVI_HAIR_MALE_STYLES)) {
        card_profile_log("[YO3 MOD] avatar items: the game's tables are not writable, left alone"); return;
    }
    for (int k = 0; k < count; ++k) {
        const Yo3AviItem *it = &items[k];
        if (ids[2 * it->id] != 0 || ids[2 * it->id + 1] != -1) { card_profile_log("[YO3 MOD] avatar items: id %d is the game's, skipped", it->id); continue; }
        if (!avi_style_free(it->category, it->style)) { card_profile_log("[YO3 MOD] avatar items: style %d of id %d is the game's, skipped", it->style, it->id); continue; }
        if (it->category == YO3_AVI_DISK && !avi_disks_installed) { card_profile_log("[YO3 MOD] avatar items: id %d is a disk and the disk table could not be extended, skipped", it->id); continue; }
        const char *model, *texture;
        if (avi_models_used >= YO3_AVI_MODELS + YO3_AVI_MAX || avi_textures_used >= YO3_AVI_TEXTURES + YO3_AVI_MAX ||
            !avi_add_path(folder, it->model, "mdl", &model) || !avi_add_path(folder, it->texture, "png", &texture)) {
            card_profile_log("[YO3 MOD] avatar items: id %d has no files in %s/avatar, skipped", it->id, folder); continue;
        }
        int m = avi_models_used++, t = avi_textures_used++;
        avi_models[m] = model; avi_textures[t] = texture;
        if (it->category == YO3_AVI_DISK) {
            size_t r = yo3_avi_disk_record(it->style);
            avi_disks[2 * r] = (uint32_t)m; avi_disks[2 * r + 1] = (uint32_t)t;
        } else for (int c = 0; c < YO3_AVI_HAIR_COLOURS; ++c) {
            size_t r = yo3_avi_hair_record(it->style, c);
            records[2 * r] = (uint32_t)m; records[2 * r + 1] = (uint32_t)t;
        }
        ids[2 * it->id] = it->category; ids[2 * it->id + 1] = it->style;
        ++avi_items_added;
        card_profile_log("[YO3 MOD] avatar items: id %d is %s style %d (%s, %s)", it->id, it->category == YO3_AVI_DISK ? "duel disk" : "men's hair", it->style, model, texture);
    }
}
#endif
