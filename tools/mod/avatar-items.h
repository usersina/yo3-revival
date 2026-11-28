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
 *   - the style's records: men's hair style s is the four records `back + 4 * s` of 0x78C360 (model index, texture index; the
 *     back hair style 0-3 picks the row), women's the three `back + 3 * s` (back 4-6) of 0x78C580, clothes style s the record s
 *     of 0x78CC20, read by Avatar Settings' scene, the lobby and the duels (3, 3 and 5 sites). Each table is copied into the DLL
 *     with room for the new styles (hair 0-191, clothes 0-236) and its sites repointed, all or none; the windows the avatar's
 *     reader and writer test a style with (0x468B00 hair front, 0x468AE0 clothes: styles in eax, the sex on the stack) jump to
 *     our own check, which also takes the new men's and women's styles. Style 21 has none of the game's items (its records are the
 *     leftover mh087's), the only men's hair style of the game's window no catalogue id uses. A style some id already maps to is
 *     never overwritten.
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
static char avi_paths[4 * YO3_AVI_MAX][MAX_PATH * 2 + 32];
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

static int avatar_disks_install(void), avatar_hair_install(void), avatar_clothes_install(void), avatar_face_install(void), avatar_acc_install(void);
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
    avatar_hair_install();
    avatar_clothes_install();
    avatar_face_install();
    avatar_acc_install();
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
static uintptr_t avi_disk_ok __attribute__((used)), avi_disk_fail __attribute__((used));
__attribute__((naked)) static void avi_disk_bound(void) {
    __asm__("cmpl $255,%ebx\n\tja 1f\n\tjmp *_avi_disk_ok\n1:\tjmp *_avi_disk_fail");
}
static int avatar_disks_install(void) {
    static const unsigned char bound[] = { 0x83, 0xfb, 0x34, 0x77 };       /* cmp ebx,0x34; ja rel8 */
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
    /* `cmp ebx,0x34; ja fail` (5 bytes with the jump's offset) becomes `jmp cave`: the cave tests the new bound (an 8-bit immediate cannot hold it). */
    avi_disk_ok = (uintptr_t)game_address(0x4DF8CD); avi_disk_fail = (uintptr_t)game_address(0x4DF8CD) + (signed char)limit[4];
    DWORD previous, ignored;
    if (!VirtualProtect(limit, 5, PAGE_EXECUTE_READWRITE, &previous)) return 0;
    int32_t rel = (int32_t)((uintptr_t)avi_disk_bound - ((uintptr_t)limit + 5));
    limit[0] = 0xE9; memcpy(limit + 1, &rel, 4);
    FlushInstructionCache(GetCurrentProcess(), limit, 5); VirtualProtect(limit, 5, previous, &ignored);
    return avi_disks_installed = 1;
}
/* Table reads that move to a copy: every site is `lea|mov reg, [index*8 + base]`, its three code bytes and the 32-bit displacement
 * (the table's base plus 0 or 4) checked first; all or none are patched. */
typedef struct { uintptr_t at; unsigned char code[3]; uint32_t disp; } AviRead;
static int avi_reads_check(const AviRead *sites, size_t n, const char *what) {
    for (size_t i = 0; i < n; ++i) {
        const unsigned char *site = (const unsigned char *)game_address(sites[i].at);
        uint32_t was = (uint32_t)(uintptr_t)game_address(sites[i].disp);
        if (memcmp(site, sites[i].code, 3) || memcmp(site + 3, &was, 4)) {
            card_profile_log("[YO3 MOD] avatar items: the %s read at 0x%X is not the expected code, no new %s", what, (unsigned)sites[i].at, what);
            return 0;
        }
    }
    return 1;
}
static int avi_reads_patch(const AviRead *sites, size_t n, uintptr_t original, const void *ours) {
    for (size_t i = 0; i < n; ++i) {
        unsigned char *site = (unsigned char *)game_address(sites[i].at);
        uint32_t to = (uint32_t)((uintptr_t)ours + (sites[i].disp - original));
        DWORD previous, ignored;
        if (!VirtualProtect(site + 3, 4, PAGE_EXECUTE_READWRITE, &previous)) return 0;
        memcpy(site + 3, &to, 4);
        FlushInstructionCache(GetCurrentProcess(), site, 7); VirtualProtect(site + 3, 4, previous, &ignored);
    }
    return 1;
}
/* A style window (a function the reader and writer call) jumps to ours: its first five bytes are `cmp dword [esp+4],0; jne`. */
static int avi_window_patch(uintptr_t at, const void *stub) {
    static const unsigned char head[] = { 0x83, 0x7c, 0x24, 0x04, 0x00, 0x75 };
    unsigned char *f = (unsigned char *)game_address(at);
    if (memcmp(f, head, sizeof head)) return 0;
    DWORD previous, ignored;
    if (!VirtualProtect(f, 5, PAGE_EXECUTE_READWRITE, &previous)) return 0;
    int32_t rel = (int32_t)((uintptr_t)stub - ((uintptr_t)f + 5));
    f[0] = 0xE9; memcpy(f + 1, &rel, 4);
    FlushInstructionCache(GetCurrentProcess(), f, 5); VirtualProtect(f, 5, previous, &ignored);
    return 1;
}
static int avi_window_check(uintptr_t at) {
    static const unsigned char head[] = { 0x83, 0x7c, 0x24, 0x04, 0x00, 0x75 };
    return !memcmp(game_address(at), head, sizeof head);
}
/* The windows' replacements: eax = style, [esp+4] = sex, as the game's; they call the C check with (category, style, sex) and return its answer in eax. */
static int __attribute__((used, noinline, cdecl)) avi_window_c(int category, unsigned style, int sex) { return yo3_avi_window(category, style, sex); }
__attribute__((naked)) static void avi_window_hair(void) {
    __asm__("pushl 4(%esp)\n\tpushl %eax\n\tpushl $1\n\tcall _avi_window_c\n\taddl $12,%esp\n\tret");
}
__attribute__((naked)) static void avi_window_clothes(void) {
    __asm__("pushl 4(%esp)\n\tpushl %eax\n\tpushl $6\n\tcall _avi_window_c\n\taddl $12,%esp\n\tret");
}

/* Hair: a front hair's records are one per (front style, back hair style): men's `back + 4 * front` from 0x78C360 (`mh060a/b/c`: the front's
 * mesh comes in a variant for each back style, the back hair being part of it), women's `back + 3 * front` (back 4-6) from 0x78C580. The code
 * computes the row in two or three instructions at six places and a row for more back styles does not fit it, so the DLL's own tables hold a row
 * for each (front, back) of 192 front and 72 back styles, `front * 72 + back`, and each place calls a stub that returns the row's address. The
 * game's rows are copied in (men's front 0-32 with back 0-3, women's front 33-63 with back 4-6); every other back style of a game front has the
 * front's default-back row (men's back 0, women's 4), so a new back style that no item gives a mesh looks as the default one. */
static uint32_t avi_hair_men[YO3_AVI_HAIR_ROWS * 2], avi_hair_women[YO3_AVI_HAIR_ROWS * 2], avi_hair_zero[2];
static uint32_t *__attribute__((used, noinline, cdecl)) avi_hair_row(unsigned front, unsigned back, int women) {
    if (front >= YO3_AVI_HAIR_STYLES || back >= YO3_AVI_BACK_STYLES) return avi_hair_zero;
    return (women ? avi_hair_women : avi_hair_men) + 2 * yo3_avi_hair_row((int)front, (int)back);
}
/* `row = avi_hair_row(front, back, women)` into `out`, every register but `out` kept (the game's code was two or three `lea`s). */
#define AVI_ROW_STUB(name, w, front, back, out) \
    __attribute__((naked)) static void name(void) { __asm__("pushl %edx\n\tpushl %ecx\n\tpushl %eax\n\tpushl $" #w "\n\tpushl %" #back "\n\tpushl %" #front \
        "\n\tcall _avi_hair_row\n\taddl $12,%esp\n\tmovl %eax,%" #out "\n\tpopl %eax\n\tpopl %ecx\n\tpopl %edx\n\tret"); }
#define AVI_ROW_STUB_EAX(name, w, front, back) \
    __attribute__((naked)) static void name(void) { __asm__("pushl %edx\n\tpushl %ecx\n\tpushl %eax\n\tpushl $" #w "\n\tpushl %" #back "\n\tpushl %" #front \
        "\n\tcall _avi_hair_row\n\taddl $12,%esp\n\taddl $4,%esp\n\tpopl %ecx\n\tpopl %edx\n\tret"); }
AVI_ROW_STUB(avi_row_men_a, 0, eax, ecx, ebp)
AVI_ROW_STUB(avi_row_men_b, 0, ebp, ebx, edi)
AVI_ROW_STUB_EAX(avi_row_men_c, 0, eax, ecx)
AVI_ROW_STUB(avi_row_women_a, 1, eax, ecx, ebp)
AVI_ROW_STUB(avi_row_women_b, 1, ebp, ebx, edi)
AVI_ROW_STUB_EAX(avi_row_women_c, 1, eax, ecx)
/* The six places: the row's instructions (10 bytes men's, 12 women's) become `call stub` and nops; each is compared byte for byte first. */
static const struct { uintptr_t at; unsigned char was[12]; size_t len; void (*stub)(void); } avi_row_sites[] = {
    { 0x4DE2AD, { 0x8d,0x2c,0x81, 0x8d,0x2c,0xed,0x60,0xc3,0x78,0x00 }, 10, avi_row_men_a },
    { 0x4DF683, { 0x8d,0x3c,0xab, 0x8d,0x3c,0xfd,0x60,0xc3,0x78,0x00 }, 10, avi_row_men_b },
    { 0x4E37A8, { 0x8d,0x04,0x81, 0x8d,0x04,0xc5,0x60,0xc3,0x78,0x00 }, 10, avi_row_men_c },
    { 0x4DE2B9, { 0x8d,0x2c,0x41,0x03,0xe8, 0x8d,0x2c,0xed,0x80,0xc5,0x78,0x00 }, 12, avi_row_women_a },
    { 0x4DF68F, { 0x8d,0x3c,0x6b,0x03,0xfd, 0x8d,0x3c,0xfd,0x80,0xc5,0x78,0x00 }, 12, avi_row_women_b },
    { 0x4E37C1, { 0x8d,0x14,0x41,0x03,0xd0, 0x8d,0x04,0xd5,0x80,0xc5,0x78,0x00 }, 12, avi_row_women_c },
};
/* The setters' own windows, inline (a vtable slot each: hair 0x4DF630, its front half 0x4DF760, its back half 0x4DF7D0, clothes 0x4DF2C0): `cmp reg,imm;
 * jbe ok` for men, `lea/add reg,-k; cmp reg,imm; ja fail` for women. The jump after each compare is made unconditional (`jbe` -> `jmp`) or never
 * taken (`ja` -> two nops), a bound's immediate becomes 0x7F: the reader and writer windows above are the checks. Each is checked first, all or none. */
typedef struct { uintptr_t at; unsigned char was[2], now[2]; } AviInline;
static const AviInline avi_inline[] = {
    { 0x4DF64F, { 0x76, 0x10 }, { 0xEB, 0x10 } }, { 0x4DF65F, { 0x77, 0xF0 }, { 0x90, 0x90 } },         /* hair 0x4DF630: front */
    { 0x4DF66C, { 0x76, 0x10 }, { 0xEB, 0x10 } }, { 0x4DF67C, { 0x77, 0xD3 }, { 0x90, 0x90 } },         /* its back */
    { 0x4DF77A, { 0x76, 0x0E }, { 0xEB, 0x0E } }, { 0x4DF788, { 0x77, 0xF2 }, { 0x90, 0x90 } },         /* 0x4DF760: front */
    { 0x4DF799, { 0xF8, 0x04 }, { 0xF8, 0x7F } }, { 0x4DF7B5, { 0xF8, 0x07 }, { 0xF8, 0x7F } },         /* its back (men's below 4, women's 4-6) */
    { 0x4DF7EA, { 0x76, 0x0E }, { 0xEB, 0x0E } }, { 0x4DF7F8, { 0x77, 0xF2 }, { 0x90, 0x90 } },         /* 0x4DF7D0: back */
    { 0x4DF80B, { 0x7C, 0x1C }, { 0xEB, 0x1C } },                                                      /* its front (men's below 33) */
};
static const AviInline avi_inline_clothes[] = {
    { 0x4DF2DE, { 0x76, 0x18 }, { 0xEB, 0x18 } }, { 0x4DF2F2, { 0x77, 0xEC }, { 0x90, 0x90 } },
};
static int avi_inline_apply(const AviInline *sites, size_t n) {
    for (size_t i = 0; i < n; ++i) if (memcmp(game_address(sites[i].at), sites[i].was, 2)) return 0;
    for (size_t i = 0; i < n; ++i) {
        unsigned char *at = (unsigned char *)game_address(sites[i].at);
        DWORD previous, ignored;
        if (!VirtualProtect(at, 2, PAGE_EXECUTE_READWRITE, &previous)) return 0;
        memcpy(at, sites[i].now, 2);
        FlushInstructionCache(GetCurrentProcess(), at, 2); VirtualProtect(at, 2, previous, &ignored);
    }
    return 1;
}
/* `call stub` over `len` bytes of code, the rest nops. */
static int avi_call_patch(uintptr_t at, const unsigned char *was, size_t len, void (*stub)(void)) {
    unsigned char *f = (unsigned char *)game_address(at);
    DWORD previous, ignored;
    if (!VirtualProtect(f, len, PAGE_EXECUTE_READWRITE, &previous)) return 0;
    int32_t rel = (int32_t)((uintptr_t)stub - ((uintptr_t)f + 5));
    f[0] = 0xE8; memcpy(f + 1, &rel, 4); memset(f + 5, 0x90, len - 5);
    FlushInstructionCache(GetCurrentProcess(), f, len); VirtualProtect(f, len, previous, &ignored);
    (void)was;
    return 1;
}
__attribute__((naked)) static void avi_window_back(void) {
    __asm__("pushl 4(%esp)\n\tpushl %eax\n\tpushl $7\n\tcall _avi_window_c\n\taddl $12,%esp\n\tret");
}
/* A site's bytes without the table's displacement, its last four (the image's relocation moves it). */
static int avi_row_matches(size_t i) {
    return !memcmp(game_address(avi_row_sites[i].at), avi_row_sites[i].was, avi_row_sites[i].len - 4);
}
static int avi_hair_installed, avi_clothes_installed;
static int avatar_hair_install(void) {
    for (size_t i = 0; i < sizeof avi_row_sites / sizeof *avi_row_sites; ++i)
        if (!avi_row_matches(i)) {
            card_profile_log("[YO3 MOD] avatar items: the hair row at 0x%X is not the expected code, no new hair", (unsigned)avi_row_sites[i].at); return 0;
        }
    if (!avi_window_check(0x468B00) || !avi_window_check(0x468B20)) return 0;
    const uint32_t *game_men = (const uint32_t *)game_address(0x78C360), *game_women = (const uint32_t *)game_address(0x78C580);
    for (int f = 0; f < 33; ++f)
        for (int b = 0; b < YO3_AVI_BACK_STYLES; ++b) {
            const uint32_t *row = game_men + 2 * yo3_avi_hair_record(f, b < YO3_AVI_HAIR_BACKS ? b : 0);
            memcpy(avi_hair_men + 2 * yo3_avi_hair_row(f, b), row, 8);
        }
    for (int f = 33; f < 64; ++f)
        for (int b = 0; b < YO3_AVI_BACK_STYLES; ++b) {
            const uint32_t *row = game_women + 2 * yo3_avi_hair_record_women(f, b >= 4 && b <= 6 ? b : 4);
            memcpy(avi_hair_women + 2 * yo3_avi_hair_row(f, b), row, 8);
        }
    for (size_t i = 0; i < sizeof avi_row_sites / sizeof *avi_row_sites; ++i)
        if (!avi_call_patch(avi_row_sites[i].at, avi_row_sites[i].was, avi_row_sites[i].len, avi_row_sites[i].stub)) return 0;
    if (!avi_window_patch(0x468B00, (const void *)avi_window_hair) || !avi_window_patch(0x468B20, (const void *)avi_window_back)) return 0;
    if (!avi_inline_apply(avi_inline, sizeof avi_inline / sizeof *avi_inline)) card_profile_log("[YO3 MOD] avatar items: the hair setters' own windows are not the expected code, left as they are");
    return avi_hair_installed = 1;
}
/* Eyes and mouth: a face model is one per (eyes, mouth) pair, `mouth + 3 * eyes` (men's, from 0x78C780) or `mouth + 2 * eyes` (women's, from 0x78CAF8), and
 * its texture index is the row's plus the skin colour (three skin tones in a row of the texture table). Three places compute the row: the helper 0x4DBC50
 * (eyes in eax, mouth in ecx, the sex on the stack, the row's address returned), the face texture's function 0x4DC270 (two inline copies) and the setter
 * 0x4DF400 (one, men's and women's together). Like the hair rows they become calls to stubs returning a row of our own tables of 96 eyes by 48 mouths. */
static uint32_t avi_face_men[YO3_AVI_FACE_ROWS * 2], avi_face_women[YO3_AVI_FACE_ROWS * 2], avi_face_zero[2];
static uint32_t *__attribute__((used, noinline, cdecl)) avi_face_row(unsigned eyes, unsigned mouth, int women) {
    if (eyes >= YO3_AVI_EYE_STYLES || mouth >= YO3_AVI_MOUTH_STYLES) return avi_face_zero;
    return (women ? avi_face_women : avi_face_men) + 2 * yo3_avi_face_row((int)eyes, (int)mouth);
}
__attribute__((naked)) static void avi_face_helper(void) {      /* 0x4DBC50 itself: eax eyes, ecx mouth, [esp+4] sex */
    __asm__("pushl %edx\n\tpushl 8(%esp)\n\tpushl %ecx\n\tpushl %eax\n\tcall _avi_face_row\n\taddl $12,%esp\n\tpopl %edx\n\tret");
}
__attribute__((naked)) static void avi_face_men_inline(void) {  /* 0x4DC2DA: edx eyes, [eax+0x28] mouth, row into edx */
    __asm__("pushl %eax\n\tpushl %ecx\n\tpushl $0\n\tpushl 0x28(%eax)\n\tpushl %edx\n\tcall _avi_face_row\n\taddl $12,%esp\n\tmovl %eax,%edx\n\tpopl %ecx\n\tpopl %eax\n\tret");
}
__attribute__((naked)) static void avi_face_women_inline(void) {  /* 0x4DC2EA */
    __asm__("pushl %eax\n\tpushl %ecx\n\tpushl $1\n\tpushl 0x28(%eax)\n\tpushl %edx\n\tcall _avi_face_row\n\taddl $12,%esp\n\tmovl %eax,%edx\n\tpopl %ecx\n\tpopl %eax\n\tret");
}
__attribute__((naked)) static void avi_face_setter(void) {      /* 0x4DF46D: eax sex, ebp eyes, ebx mouth, row into eax */
    __asm__("pushl %edx\n\tpushl %ecx\n\tpushl %eax\n\tpushl %ebx\n\tpushl %ebp\n\tcall _avi_face_row\n\taddl $12,%esp\n\tpopl %ecx\n\tpopl %edx\n\tret");
}
__attribute__((naked)) static void avi_window_eyes(void) {
    __asm__("pushl 4(%esp)\n\tpushl %eax\n\tpushl $4\n\tcall _avi_window_c\n\taddl $12,%esp\n\tret");
}
__attribute__((naked)) static void avi_window_mouth(void) {
    __asm__("pushl 4(%esp)\n\tpushl %eax\n\tpushl $5\n\tcall _avi_window_c\n\taddl $12,%esp\n\tret");
}
/* The inline places, compared byte for byte except the table displacements (`mask` 0). */
static const struct { uintptr_t at; unsigned char was[25], mask[25]; size_t len; void (*stub)(void); } avi_face_sites[] = {
    { 0x4DC2DA, { 0x8d,0x14,0x52,0x03,0x50,0x28,0x8d,0x14,0xd5,0,0,0,0 }, { 1,1,1,1,1,1,1,1,1,0,0,0,0 }, 13, avi_face_men_inline },
    { 0x4DC2EA, { 0x8b,0x78,0x28,0x8d,0x14,0x57,0x8d,0x14,0xd5,0,0,0,0 }, { 1,1,1,1,1,1,1,1,1,0,0,0,0 }, 13, avi_face_women_inline },
    { 0x4DF46D, { 0x85,0xc0,0x8d,0x04,0x6b,0x75,0x0b,0x03,0xc5,0x8d,0x04,0xc5,0,0,0,0,0xeb,0x07,0x8d,0x04,0xc5,0,0,0,0 },
      { 1,1,1,1,1,1,1,1,1,1,1,1,0,0,0,0,1,1,1,1,1,0,0,0,0 }, 25, avi_face_setter },
};
static const AviInline avi_inline_face[] = {                                                          /* the setter 0x4DF400's own windows */
    { 0x4DF430, { 0x76, 0x10 }, { 0xEB, 0x10 } }, { 0x4DF440, { 0x77, 0xF0 }, { 0x90, 0x90 } },
    { 0x4DF44D, { 0x76, 0x10 }, { 0xEB, 0x10 } }, { 0x4DF45D, { 0x77, 0xD3 }, { 0x90, 0x90 } },
};
static int avi_face_installed;
static int avatar_face_install(void) {
    for (size_t i = 0; i < sizeof avi_face_sites / sizeof *avi_face_sites; ++i) {
        const unsigned char *code = (const unsigned char *)game_address(avi_face_sites[i].at);
        for (size_t k = 0; k < avi_face_sites[i].len; ++k)
            if (avi_face_sites[i].mask[k] && code[k] != avi_face_sites[i].was[k]) {
                card_profile_log("[YO3 MOD] avatar items: the face row at 0x%X is not the expected code, no new eyes or mouths", (unsigned)avi_face_sites[i].at); return 0;
            }
    }
    if (!avi_window_check(0x468B40) || !avi_window_check(0x468B60) || !avi_window_check(0x4DBC50)) return 0;
    const uint32_t *game_men = (const uint32_t *)game_address(0x78C780), *game_women = (const uint32_t *)game_address(0x78CAF8);
    for (int e = 0; e < 9; ++e)
        for (int m = 0; m < YO3_AVI_MOUTH_STYLES; ++m)
            memcpy(avi_face_men + 2 * yo3_avi_face_row(e, m), game_men + 2 * (3 * e + (m < 3 ? m : 0)), 8);
    for (int e = 9; e < 17; ++e)
        for (int m = 0; m < YO3_AVI_MOUTH_STYLES; ++m)
            memcpy(avi_face_women + 2 * yo3_avi_face_row(e, m), game_women + 2 * (2 * e + (m >= 3 && m <= 4 ? m : 3)), 8);
    for (size_t i = 0; i < sizeof avi_face_sites / sizeof *avi_face_sites; ++i)
        if (!avi_call_patch(avi_face_sites[i].at, NULL, avi_face_sites[i].len, avi_face_sites[i].stub)) return 0;
    if (!avi_window_patch(0x4DBC50, (const void *)avi_face_helper) || !avi_window_patch(0x468B40, (const void *)avi_window_eyes) ||
        !avi_window_patch(0x468B60, (const void *)avi_window_mouth)) return 0;
    if (!avi_inline_apply(avi_inline_face, sizeof avi_inline_face / sizeof *avi_inline_face)) card_profile_log("[YO3 MOD] avatar items: the eyes setter's own windows are not the expected code, left as they are");
    return avi_face_installed = 1;
}
/* Facial accessories (categories 2 and 9): one table of styles, `style * 8` (model index, texture index) from 0x78D130, read at six places (the two setters
 * 0x4DF920 and 0x4DFBB0 and the loader). The two rule functions (slot 1 `0x4DBBC0`: style in eax, the sex on the stack; slot 2 `0x4DBC00`: style in eax,
 * the sex in ecx) decide which style fits which slot and sex, also for the reader of a saved avatar; they become calls of `yo3_avi_window`. The game's 55
 * rows are copied into a table of 184 styles. */
static uint32_t avi_acc[YO3_AVI_ACC_STYLES * 2];
static const AviRead avi_acc_sites[] = {
    { 0x4DFAD6, { 0x8b, 0x04, 0xed }, 0x78D130 }, { 0x4DFB25, { 0x8b, 0x0c, 0xed }, 0x78D130 }, { 0x4DFC2B, { 0x8d, 0x34, 0xed }, 0x78D130 },
    { 0x4E389C, { 0x8d, 0x04, 0xcd }, 0x78D130 }, { 0x4E38ED, { 0x8d, 0x0c, 0xf5 }, 0x78D130 }, { 0x4E392F, { 0x8d, 0x04, 0xf5 }, 0x78D130 },
};
__attribute__((naked)) static void avi_window_acc1(void) {       /* 0x4DBBC0 */
    __asm__("pushl 4(%esp)\n\tpushl %eax\n\tpushl $2\n\tcall _avi_window_c\n\taddl $12,%esp\n\tret");
}
__attribute__((naked)) static void avi_window_acc2(void) {       /* 0x4DBC00: the sex in ecx, the caller's registers kept */
    __asm__("pushl %edx\n\tpushl %ecx\n\tpushl %ecx\n\tpushl %eax\n\tpushl $9\n\tcall _avi_window_c\n\taddl $12,%esp\n\tpopl %ecx\n\tpopl %edx\n\tret");
}
static int avi_acc_installed;
static int avatar_acc_install(void) {
    static const unsigned char head1[] = { 0x85, 0xc0, 0x74, 0x30 }, head2[] = { 0x85, 0xc0, 0x7c, 0x05 };
    if (!avi_reads_check(avi_acc_sites, sizeof avi_acc_sites / sizeof *avi_acc_sites, "accessories") ||
        memcmp(game_address(0x4DBBC0), head1, sizeof head1) || memcmp(game_address(0x4DBC00), head2, sizeof head2)) {
        card_profile_log("[YO3 MOD] avatar items: the accessories' rules are not the expected code, no new accessories"); return 0;
    }
    memcpy(avi_acc, game_address(0x78D130), YO3_AVI_ACC_GAME * 8);
    if (!avi_reads_patch(avi_acc_sites, sizeof avi_acc_sites / sizeof *avi_acc_sites, 0x78D130, avi_acc)) return 0;
    for (int k = 0; k < 2; ++k) {
        unsigned char *f = (unsigned char *)game_address(k ? 0x4DBC00 : 0x4DBBC0);
        DWORD previous, ignored;
        int32_t rel = (int32_t)((uintptr_t)(k ? (void *)avi_window_acc2 : (void *)avi_window_acc1) - ((uintptr_t)f + 5));
        if (!VirtualProtect(f, 5, PAGE_EXECUTE_READWRITE, &previous)) return 0;
        f[0] = 0xE9; memcpy(f + 1, &rel, 4);
        FlushInstructionCache(GetCurrentProcess(), f, 5); VirtualProtect(f, 5, previous, &ignored);
    }
    return avi_acc_installed = 1;
}
/* Clothes: records `style` (8 bytes) from 0x78CC20, the game's 109 rows (men's 0-60, women's 61-108), read at 0x4DDFC4, 0x4DDFCB, 0x4DF2F9, 0x4E37F2
 * and (the texture, +4) 0x4DF3C8. The setter 0x4DF2C0 (a vtable slot) has the game's window inline too
 * (see avi_inline). */
static uint32_t avi_clothes[YO3_AVI_CLOTHES_STYLES * 2];
static const AviRead avi_clothes_sites[] = {
    { 0x4DDFC4, { 0x8b, 0x04, 0xed }, 0x78CC20 }, { 0x4DDFCB, { 0x8d, 0x2c, 0xed }, 0x78CC20 }, { 0x4DF2F9, { 0x8b, 0x2c, 0xf5 }, 0x78CC20 },
    { 0x4E37F2, { 0x8d, 0x0c, 0xc5 }, 0x78CC20 }, { 0x4DF3C8, { 0x8b, 0x0c, 0xf5 }, 0x78CC24 },
};
static int avatar_clothes_install(void) {
    if (!avi_reads_check(avi_clothes_sites, 5, "clothes") || !avi_window_check(0x468AE0)) return 0;
    memcpy(avi_clothes, game_address(0x78CC20), YO3_AVI_CLOTHES_GAME * 8);
    if (!avi_reads_patch(avi_clothes_sites, 5, 0x78CC20, avi_clothes)) return 0;
    if (!avi_window_patch(0x468AE0, (const void *)avi_window_clothes)) return 0;
    if (!avi_inline_apply(avi_inline_clothes, sizeof avi_inline_clothes / sizeof *avi_inline_clothes)) card_profile_log("[YO3 MOD] avatar items: the clothes setter's own window is not the expected code, left as it is");
    return avi_clothes_installed = 1;
}
/* A style of `category` no catalogue id maps to (a new disk's style is beyond the game's rows: free unless a manifest line took it). */
static int avi_style_free(int category, int style) {
    const int32_t *ids = (const int32_t *)game_address(YO3_AVI_ID_STYLES);
    for (int id = 0; id < YO3_AVI_CATALOGUE_IDS; ++id)
        if (ids[2 * id] == category && ids[2 * id + 1] == style) return 0;
    return 1;
}
static int avi_add_path(const char *folder, const char *stem, const char *ext, const char **out) {
    if (avi_paths_used >= 4 * YO3_AVI_MAX) return 0;
    char *path = avi_paths[avi_paths_used];
    int len = snprintf(path, sizeof avi_paths[0], "%s/avatar/%s.%s", folder, stem, ext);
    if (len < 0 || (size_t)len >= sizeof avi_paths[0]) return 0;
    if (GetFileAttributesA(path) == INVALID_FILE_ATTRIBUTES) return 0;
    ++avi_paths_used; *out = path;
    return 1;
}
/* The folder's manifest: each item whose files are there, whose id is free and whose style is free joins the tables. */
static void avatar_items_point(const char *folder) {
    if (!avi_installed) return;
    char file[MAX_PATH * 2 + 32]; static char text[32768]; DWORD n = 0;
    snprintf(file, sizeof file, "%s/avatar/items.txt", folder);
    HANDLE f = CreateFileA(file, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    if (f == INVALID_HANDLE_VALUE) return;
    BOOL ok = ReadFile(f, text, sizeof text, &n, NULL); CloseHandle(f);
    if (!ok) return;
    static Yo3AviItem items[YO3_AVI_MAX];
    int count = yo3_avi_parse(text, n, items, YO3_AVI_MAX);
    int32_t *ids = (int32_t *)game_address(YO3_AVI_ID_STYLES);
    if (!avi_unlock(ids, 8 * YO3_AVI_CATALOGUE_IDS)) {
        card_profile_log("[YO3 MOD] avatar items: the game's tables are not writable, left alone"); return;
    }
    /* Back hair and mouth items last: a new back style's (mouth's) column of every front's row is the item's mesh (applied after the fronts' own). */
    for (int k = 0, pass = 0; pass < 2; ++k) {
        if (k >= count) { ++pass; k = -1; continue; }
        const Yo3AviItem *it = &items[k];
        if ((it->category == YO3_AVI_BACK || it->category == YO3_AVI_MOUTH) != (pass == 1)) continue;
        if (ids[2 * it->id] != 0 || ids[2 * it->id + 1] != -1) { card_profile_log("[YO3 MOD] avatar items: id %d is the game's, skipped", it->id); continue; }
        if (!avi_style_free(it->category, it->style)) { card_profile_log("[YO3 MOD] avatar items: style %d of id %d is the game's, skipped", it->style, it->id); continue; }
        if ((it->category == YO3_AVI_DISK && !avi_disks_installed) || ((it->category == YO3_AVI_HAIR || it->category == YO3_AVI_BACK) && !avi_hair_installed) ||
            ((it->category == YO3_AVI_EYES || it->category == YO3_AVI_MOUTH) && !avi_face_installed) ||
            ((it->category == YO3_AVI_ACC1 || it->category == YO3_AVI_ACC2) && !avi_acc_installed) ||
            (it->category == YO3_AVI_CLOTHES && !avi_clothes_installed)) {
            card_profile_log("[YO3 MOD] avatar items: id %d is in a category whose table could not be extended, skipped", it->id); continue;
        }
        const char *model, *texture;
        int face = it->category == YO3_AVI_EYES || it->category == YO3_AVI_MOUTH;     /* a face's texture comes in three skin tones: `TEXTURE0.png` to `TEXTURE2.png` */
        int need = face ? 3 : 1;
        if (avi_models_used >= YO3_AVI_MODELS + YO3_AVI_MAX || avi_textures_used + need > YO3_AVI_TEXTURES + YO3_AVI_MAX || !avi_add_path(folder, it->model, "mdl", &model)) {
            card_profile_log("[YO3 MOD] avatar items: id %d has no files in %s/avatar, skipped", it->id, folder); continue;
        }
        const char *skins[3] = { 0, 0, 0 }; int have = 1;
        if (face) {
            for (int d = 0; d < 3 && have; ++d) {
                char stem[24]; snprintf(stem, sizeof stem, "%s%d", it->texture, d);
                have = avi_add_path(folder, stem, "png", &skins[d]);
            }
            texture = skins[0];
        } else have = avi_add_path(folder, it->texture, "png", &texture);
        if (!have) { card_profile_log("[YO3 MOD] avatar items: id %d has no files in %s/avatar, skipped", it->id, folder); continue; }
        int m = avi_models_used++, t = avi_textures_used;
        avi_models[m] = model;
        if (face) { for (int d = 0; d < 3; ++d) avi_textures[avi_textures_used++] = skins[d]; } else avi_textures[avi_textures_used++] = texture;
        if (it->category == YO3_AVI_DISK) {
            size_t r = yo3_avi_disk_record(it->style);
            avi_disks[2 * r] = (uint32_t)m; avi_disks[2 * r + 1] = (uint32_t)t;
        } else if (it->category == YO3_AVI_CLOTHES) {
            avi_clothes[2 * it->style] = (uint32_t)m; avi_clothes[2 * it->style + 1] = (uint32_t)t;
        } else if (it->category == YO3_AVI_ACC1 || it->category == YO3_AVI_ACC2) {
            avi_acc[2 * it->style] = (uint32_t)m; avi_acc[2 * it->style + 1] = (uint32_t)t;
        } else if (face) {
            uint32_t *table = yo3_avi_women(it->category, it->style) ? avi_face_women : avi_face_men;
            if (it->category == YO3_AVI_EYES) for (int mo = 0; mo < YO3_AVI_MOUTH_STYLES; ++mo) {
                size_t r = yo3_avi_face_row(it->style, mo);
                table[2 * r] = (uint32_t)m; table[2 * r + 1] = (uint32_t)t;
            } else for (int e = 0; e < YO3_AVI_EYE_STYLES; ++e) {
                size_t r = yo3_avi_face_row(e, it->style);
                table[2 * r] = (uint32_t)m; table[2 * r + 1] = (uint32_t)t;
            }
        } else if (it->category == YO3_AVI_BACK) {
            uint32_t *table = yo3_avi_women(7, it->style) ? avi_hair_women : avi_hair_men;
            for (int f = 0; f < YO3_AVI_HAIR_STYLES; ++f) {
                size_t r = yo3_avi_hair_row(f, it->style);
                table[2 * r] = (uint32_t)m; table[2 * r + 1] = (uint32_t)t;
            }
        } else {
            uint32_t *table = yo3_avi_women(1, it->style) ? avi_hair_women : avi_hair_men;
            for (int b = 0; b < YO3_AVI_BACK_STYLES; ++b) {
                size_t r = yo3_avi_hair_row(it->style, b);
                table[2 * r] = (uint32_t)m; table[2 * r + 1] = (uint32_t)t;
            }
        }
        ids[2 * it->id] = it->category; ids[2 * it->id + 1] = it->style;
        ++avi_items_added;
        card_profile_log("[YO3 MOD] avatar items: id %d is %s style %d (%s, %s)", it->id, it->category == YO3_AVI_DISK ? "duel disk" : it->category == YO3_AVI_ACC1 ? (yo3_avi_women(2, it->style) ? "women's accessory 1" : "men's accessory 1") : it->category == YO3_AVI_ACC2 ? (yo3_avi_women(9, it->style) ? "women's accessory 2" : "men's accessory 2") : it->category == YO3_AVI_EYES ? (yo3_avi_women(4, it->style) ? "women's eyes" : "men's eyes") : it->category == YO3_AVI_MOUTH ? (yo3_avi_women(5, it->style) ? "women's mouth" : "men's mouth") : it->category == YO3_AVI_BACK ? (yo3_avi_women(7, it->style) ? "women's back hair" : "men's back hair") : it->category == YO3_AVI_CLOTHES ? (yo3_avi_women(6, it->style) ? "women's clothes" : "men's clothes") : yo3_avi_women(1, it->style) ? "women's hair" : "men's hair", it->style, model, texture);
    }
}
#endif
