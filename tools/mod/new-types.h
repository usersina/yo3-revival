#ifndef YO3_NEW_TYPES_H
#define YO3_NEW_TYPES_H
/* The Types no card of the game has (Illusion 25, Creator God 26, Wyrm 27, Yokai 28: the server's numbers for the added cards'
 * Types, after the Spells' 23 and Traps' 24). The game reads a card's race as 5 bits and treats 23 and above as a Spell
 * or Trap, whose picture and words come from its subtype; these patches make 25 to 28 monsters again, give them their
 * names (the duel text bank's 500 + race ends at 527) and an attack effect, and the Flash hook (duel-numbers.h) draws
 * their pictures where the movies have none. Each patch checks the game's own bytes first and leaves the code alone
 * when they differ: without it the card shows as the game would (no Type, or a Spell's words). Rules in
 * new-types-logic.h, tested by new-types-test.c. Evidence: docs/client-internals.md, "Types the game never had". */
#include "detour.h"
#include "gfx.h"
#include "new-types-logic.h"
#include "type-pictures.h"
#include "flash-movies.h"

static int new_types_language = 1;            /* the game's language index (language.h sets it), English until then */
const wchar_t *new_types_names[YO3_NEW_TYPES]; /* read by the stubs below */
void *new_types_back[16];                      /* where each stub goes on in the game (game_address) */
int new_types_filter[YO3_NEW_TYPES];           /* Filter by Type's buttons for 25 to 28, while a search runs */
int new_types_effect[YO3_NEW_TYPES];             /* the race whose attack effect each plays */

static char new_types_utf8[YO3_NEW_TYPES][64];  /* the names as the Flash movies take text */
static void new_types_set_language(int language) {
    new_types_language = language;
    for (int i = 0; i < YO3_NEW_TYPES; ++i) {
        new_types_names[i] = yo3_new_type_name(i, language);
        if (!WideCharToMultiByte(CP_UTF8, 0, new_types_names[i], -1, new_types_utf8[i], sizeof new_types_utf8[i], NULL, NULL))
            new_types_utf8[i][0] = 0;
    }
}

/* "Is the dword at `slot` 25 to 28": carry set when so (eax kept; pop leaves the flags). */
#define NT_TEST(slot) "pushl %eax\n\tmovl " slot "(%esp),%eax\n\tsubl $25,%eax\n\tcmpl $4,%eax\n\tpopl %eax\n\t"

/* 0x453D06 in the duel panel (0x453740): `cmp dword [esp+0x34],0x17; jge 0x453E4D` sends 23 and above to the
 * Spell/Trap branch; 25 to 28 stay with the monsters (go on at 0x453D11). */
__attribute__((naked)) static void nt_duel_panel(void) {
    __asm__(NT_TEST("0x38") "jb 1f\n\tcmpl $0x17,0x34(%esp)\n\tjge 2f\n"
            "1:\tjmp *_new_types_back+0\n2:\tjmp *_new_types_back+4");
}
/* 0x4553B8, later in the duel panel (0x453740): `cmp [esp+0x34],0x17; jl +0xB; mov edx,[esp+0x54]; add edx,0x17;
 * mov [esp+0x34],edx` turns 23 and above into 23 + subtype; 25 to 28 are left as they are (go on at 0x4553CA). */
__attribute__((naked)) static void nt_panel_race(void) {
    __asm__(NT_TEST("0x38") "jb 1f\n\tcmpl $0x17,0x34(%esp)\n\tjl 1f\n\t"
            "movl 0x54(%esp),%edx\n\taddl $0x17,%edx\n\tmovl %edx,0x34(%esp)\n"
            "1:\tjmp *_new_types_back+8");
}
/* 0x4565A5 in the hover panel: `cmp [esp+0x38],0x17; jl 0x4565C4` (the monster's ATK/DEF); 25 to 28 take it too. */
__attribute__((naked)) static void nt_hover_stats(void) {
    __asm__(NT_TEST("0x3c") "jb 1f\n\tcmpl $0x17,0x38(%esp)\n\tjl 1f\n\tjmp *_new_types_back+12\n"
            "1:\tjmp *_new_types_back+16");
}
/* 0x464654 in the Trunk's list (0x464500): `cmp eax,0x17; mov [esp+0x30],eax; jl 0x46466C` (else 23 + subtype). */
__attribute__((naked)) static void nt_trunk_race(void) {
    __asm__("movl %eax,0x30(%esp)\n\tcmpl $0x17,%eax\n\tjl 1f\n\t"
            "pushl %eax\n\tsubl $25,%eax\n\tcmpl $4,%eax\n\tpopl %eax\n\tjb 1f\n\tjmp *_new_types_back+20\n"
            "1:\tjmp *_new_types_back+24");
}
/* 0x4560B6 in the hover panel: `add eax,ecx; push eax; lea ecx,[esp+0x94]` pushes the Type's name (the text bank's
 * 500 + race, the race at [esp+0x38]); 25 to 28 push ours (go on at 0x4560C0). */
__attribute__((naked)) static void nt_hover_name(void) {
    __asm__("addl %ecx,%eax\n\tmovl 0x38(%esp),%ecx\n\tsubl $25,%ecx\n\tcmpl $4,%ecx\n\tjae 1f\n\t"
            "movl _new_types_names(,%ecx,4),%ecx\n\ttestl %ecx,%ecx\n\tjz 1f\n\tmovl %ecx,%eax\n"
            "1:\tpushl %eax\n\tleal 0x94(%esp),%ecx\n\tjmp *_new_types_back+28");
}
/* 0x5375D0, the duel panel's Type name (eax the race, 0 for "?"; returns the text bank's 500 + race): `push ecx;
 * push ebx; push edi; test eax,eax`. 25 to 28 return ours; anything else goes on at 0x5375D5. */
__attribute__((naked)) static void nt_duel_name(void) {
    __asm__("pushl %eax\n\tsubl $25,%eax\n\tcmpl $4,%eax\n\tjae 1f\n\t"
            "movl _new_types_names(,%eax,4),%eax\n\ttestl %eax,%eax\n\tjz 1f\n\taddl $4,%esp\n\tret\n"
            "1:\tpopl %eax\n\tpushl %ecx\n\tpushl %ebx\n\tpushl %edi\n\ttestl %eax,%eax\n\tjmp *_new_types_back+32");
}
/* 0x4F8A60 in the attack (0x4F8960): `setne cl; inc eax; test eax,eax; jle 0x4F8A80`, eax the attacker's race: its
 * effect is race + 1 into a table of 23. 25 to 28 borrow another race's (yo3_new_type_effect_race). */
__attribute__((naked)) static void nt_attack_effect(void) {
    __asm__("setne %cl\n\tpushl %eax\n\tsubl $25,%eax\n\tcmpl $4,%eax\n\tjae 1f\n\t"
            "movl _new_types_effect(,%eax,4),%eax\n\tmovl %eax,(%esp)\n"
            "1:\tpopl %eax\n\tincl %eax\n\ttestl %eax,%eax\n\tjle 2f\n\tjmp *_new_types_back+36\n"
            "2:\tjmp *_new_types_back+40");
}

/* 0x41805E in the Type filter (0x417F80, a card kept when its race's flag is set): `cmp edx,0x17; jge 0x41809C` drops
 * 23 and above; 25 to 28 are kept when their button is (new_types_filter). Below 23 goes on at 0x418063. */
__attribute__((naked)) static void nt_filter_test(void) {
    __asm__("cmpl $0x17,%edx\n\tjl 1f\n\tpushl %edx\n\tsubl $25,%edx\n\tcmpl $4,%edx\n\tjae 2f\n\t"
            "cmpl $1,_new_types_filter(,%edx,4)\n\tpopl %edx\n\tje 3f\n\tjmp *_new_types_back+48\n"
            "2:\tpopl %edx\n\tjmp *_new_types_back+48\n3:\tjmp *_new_types_back+52\n1:\tjmp *_new_types_back+44");
}

/* Puts a jump to `stub` over the `n` bytes at `at` when they are `was` (the rest nops). 1 when patched. */
static int nt_patch(uint32_t at, const BYTE *was, size_t n, void (*stub)(void)) {
    BYTE *site = (BYTE *)game_address(at); DWORD previous, ignored;
    if (n < 5 || n > 32 || memcmp(site, was, n)) return 0;
    if (!VirtualProtect(site, n, PAGE_EXECUTE_READWRITE, &previous)) return 0;
    BYTE jump[32]; memset(jump, 0x90, sizeof jump); jump[0] = 0xE9;
    LONG rel = (LONG)((BYTE *)stub - (site + 5)); memcpy(jump + 1, &rel, 4);
    memcpy(site, jump, n);
    VirtualProtect(site, n, previous, &ignored);
    FlushInstructionCache(GetCurrentProcess(), site, n);
    return 1;
}

static int new_types_patched;
static void new_types_hooks(void);
/* Never a reason to refuse the game: a site that isn't the expected code keeps the game's behaviour, and the log says
 * which. The jumps' targets are relative in the game's code, so each `was` holds the game's own displacement. */
static void new_types_install(void) {
    static const uint32_t backs[14] = { 0x453d11, 0x453e4d, 0x4553ca, 0x4565ac, 0x4565c4, 0x46465d, 0x46466c,
                                        0x4560c0, 0x5375d5, 0x4f8a68, 0x4f8a80, 0x418063, 0x41809c, 0x41806d };
    for (int i = 0; i < 14; ++i) new_types_back[i] = game_address(backs[i]);
    new_types_set_language(new_types_language);
    for (int i = 0; i < YO3_NEW_TYPES; ++i) new_types_effect[i] = yo3_new_type_effect_race(YO3_NEW_TYPE_FIRST + i);
    static const BYTE duel_panel[] = { 0x83,0x7c,0x24,0x34,0x17, 0x0f,0x8d,0x3c,0x01,0x00,0x00 };
    static const BYTE panel_race[] = { 0x83,0x7c,0x24,0x34,0x17, 0x7c,0x0b, 0x8b,0x54,0x24,0x54, 0x83,0xc2,0x17,
                                       0x89,0x54,0x24,0x34 };
    static const BYTE hover_stats[] = { 0x83,0x7c,0x24,0x38,0x17, 0x7c,0x18 };
    static const BYTE trunk_race[] = { 0x83,0xf8,0x17, 0x89,0x44,0x24,0x30, 0x7c,0x0f };
    static const BYTE hover_name[] = { 0x03,0xc1, 0x50, 0x8d,0x8c,0x24,0x94,0x00,0x00,0x00 };
    static const BYTE duel_name[] = { 0x51, 0x53, 0x57, 0x85,0xc0 };
    static const BYTE attack[] = { 0x0f,0x95,0xc1, 0x40, 0x85,0xc0, 0x7e,0x18 };
    static const BYTE filter[] = { 0x83,0xfa,0x17, 0x7d,0x39 };
    static const struct { const char *what; uint32_t at; const BYTE *was; size_t n; void (*stub)(void); } sites[] = {
        { "the duel panel's Type", 0x453d06, duel_panel, sizeof duel_panel, nt_duel_panel },
        { "the card panel's Type", 0x4553b8, panel_race, sizeof panel_race, nt_panel_race },
        { "the card panel's ATK/DEF", 0x4565a5, hover_stats, sizeof hover_stats, nt_hover_stats },
        { "the Trunk list's Type", 0x464654, trunk_race, sizeof trunk_race, nt_trunk_race },
        { "the card panel's Type name", 0x4560b6, hover_name, sizeof hover_name, nt_hover_name },
        { "the duel panel's Type name", 0x5375d0, duel_name, sizeof duel_name, nt_duel_name },
        { "the attack effect", 0x4f8a60, attack, sizeof attack, nt_attack_effect },
        { "Filter by Type", 0x41805e, filter, sizeof filter, nt_filter_test },
    };
    for (size_t i = 0; i < sizeof sites / sizeof *sites; ++i) {
        if (nt_patch(sites[i].at, sites[i].was, sites[i].n, sites[i].stub)) { new_types_patched |= 1 << i; continue; }
        char line[200];
        snprintf(line, sizeof line, "[YO3 MOD] new Types: %s (0x%X) is not the expected code; extension Types show as the game would there\r\n", sites[i].what, sites[i].at);
        starter_log(line);
    }
    new_types_hooks();
}

/* `clip` (made with an empty `pic` inside when missing) shows `pic` at `x`,`y` at a quarter of its size (the pictures
 * are drawn at four times the screen's), or hides when `pic` is NULL. `shown` remembers what it holds. */
static void new_types_show(void *movie, const char *parent, const char *clip, int depth, Yo3Picture *pic, double x, double y,
                           Yo3Picture **shown) {
    char path[160];
    snprintf(path, sizeof path, "%s.%s._visible", parent, clip);
    if (!pic) { if (*shown) gfx_set(movie, path, gfx_bool(0)); *shown = NULL; return; }
    const char *file = picture_path(pic);
    int made = 0;
    if (!file || !picture_clip(movie, parent, clip, depth, &made)) return;
    if (made || *shown != pic) {
        GfxValue load[1] = { gfx_text(file) };
        snprintf(path, sizeof path, "%s.%s.pic.loadMovie", parent, clip);
        gfx_invoke(movie, path, load, 1);
    }
    snprintf(path, sizeof path, "%s.%s._x", parent, clip); gfx_set(movie, path, gfx_num(x));
    snprintf(path, sizeof path, "%s.%s._y", parent, clip); gfx_set(movie, path, gfx_num(y));
    snprintf(path, sizeof path, "%s.%s._xscale", parent, clip); gfx_set(movie, path, gfx_num(25));
    snprintf(path, sizeof path, "%s.%s._yscale", parent, clip); gfx_set(movie, path, gfx_num(25));
    snprintf(path, sizeof path, "%s.%s._visible", parent, clip); gfx_set(movie, path, gfx_bool(1));
    *shown = pic;
}

/* Before the movie gets a call: a card panel call for a new Type's monster goes with race 0 (no picture, ATK/DEF
 * shown); the duel field's setProp 2 of 25 to 28 with race 0 (an empty label). The rewritten arguments go in `out`. */
static int new_types_panel_type = -1;   /* the Type the panel call just sent was (-1 none) */
static int new_types_panel_call;
static int new_types_field_card = -1, new_types_field_type = -1, new_types_field_set;
static int new_types_trunk_pos, new_types_trunk_type = -1, new_types_trunk_call;
/* ---- The pictures: the card panel's Type, the Trunk's rows and the duel field's label ---- */

static Yo3Picture new_types_pictures[2][YO3_NEW_TYPES] = {
    { { "type-illusion", yo3_type_illusion_png, sizeof yo3_type_illusion_png, YO3_TYPE_ILLUSION_W, YO3_TYPE_ILLUSION_H, "", 0 },
      { "type-creator-god", yo3_type_creator_god_png, sizeof yo3_type_creator_god_png, YO3_TYPE_CREATOR_GOD_W, YO3_TYPE_CREATOR_GOD_H, "", 0 },
      { "type-wyrm", yo3_type_wyrm_png, sizeof yo3_type_wyrm_png, YO3_TYPE_WYRM_W, YO3_TYPE_WYRM_H, "", 0 },
      { "type-yokai", yo3_type_yokai_png, sizeof yo3_type_yokai_png, YO3_TYPE_YOKAI_W, YO3_TYPE_YOKAI_H, "", 0 } },
    { { "field-illusion", yo3_field_illusion_png, sizeof yo3_field_illusion_png, YO3_FIELD_ILLUSION_W, YO3_FIELD_ILLUSION_H, "", 0 },
      { "field-creator-god", yo3_field_creator_god_png, sizeof yo3_field_creator_god_png, YO3_FIELD_CREATOR_GOD_W, YO3_FIELD_CREATOR_GOD_H, "", 0 },
      { "field-wyrm", yo3_field_wyrm_png, sizeof yo3_field_wyrm_png, YO3_FIELD_WYRM_W, YO3_FIELD_WYRM_H, "", 0 },
      { "field-yokai", yo3_field_yokai_png, sizeof yo3_field_yokai_png, YO3_FIELD_YOKAI_W, YO3_FIELD_YOKAI_H, "", 0 } },
};

/* The declare-a-Type dialog (dlg_seltype.swf): `_root.dialog` lists bit n of `typeFlag` (the server's mask) as
 * `labelList[n]` while n < `typeMax`, and answers n. The game's 23 labels end at Divine-Beast (22): before it shows,
 * 23 and 24 (never in a mask) and our four names go after them, and `typeMax` follows. */
/* Our helper movies (flash/type-list and flash/type-filter, make-flash.py) in the temporary folder, each written once
 * (NULL when it can't be). */
typedef struct { const char *name; const unsigned char *bytes; unsigned size; char path[MAX_PATH * 2 + 64]; int tried; } NtMovie;
static NtMovie new_types_movies[2] = {
    { "type-list", yo3_type_list_swf, sizeof yo3_type_list_swf, "", 0 },
    { "type-filter", yo3_type_filter_swf, sizeof yo3_type_filter_swf, "", 0 },
};
static const char *new_types_movie_file(NtMovie *m) {
    if (m->tried) return m->path[0] ? m->path : NULL;
    m->tried = 1;
    char folder[MAX_PATH * 2]; DWORD n = GetTempPathA(sizeof folder, folder), written = 0;
    if (!n || n >= sizeof folder) return NULL;
    snprintf(m->path, sizeof m->path, "%syo3-revival-%s-%u.swf", folder, m->name, m->size);
    HANDLE f = CreateFileA(m->path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    BOOL ok = f != INVALID_HANDLE_VALUE && WriteFile(f, m->bytes, m->size, &written, NULL) && written == m->size;
    if (f != INVALID_HANDLE_VALUE) CloseHandle(f);
    if (!ok) {
        char line[160]; snprintf(line, sizeof line, "[YO3 MOD] new Types: could not write the movie %s\r\n", m->name);
        starter_log(line); m->path[0] = 0; return NULL;
    }
    for (char *c = m->path; *c; ++c) if (*c == '\\') *c = '/';
    return m->path;
}
/* `root`.yo3Types (made when missing) loads helper movie `m`. */
static void new_types_helper(void *movie, const char *root, NtMovie *m) {
    const char *file = new_types_movie_file(m);
    char path[96]; double v;
    if (!file) return;
    GfxValue make[2] = { gfx_text("yo3Types"), gfx_num(16100) }, load[1] = { gfx_text(file) };
    snprintf(path, sizeof path, "%s.yo3Types._x", root);
    if (!gfx_number(movie, path, &v)) { snprintf(path, sizeof path, "%s.createEmptyMovieClip", root); gfx_invoke(movie, path, make, 2); }
    snprintf(path, sizeof path, "%s.yo3Types.loadMovie", root);
    gfx_invoke(movie, path, load, 1);
}
/* The names and pictures a helper reads: `root`.yo3Name25 to yo3Name28 and yo3Pic25 to yo3Pic28. */
static void new_types_helper_data(void *movie, const char *root) {
    char path[64];
    for (int i = 0; i < YO3_NEW_TYPES; ++i) {
        const char *file = picture_path(&new_types_pictures[0][i]);
        snprintf(path, sizeof path, "%s.yo3Name%d", root, YO3_NEW_TYPE_FIRST + i);
        gfx_set(movie, path, gfx_text(new_types_utf8[i]));
        snprintf(path, sizeof path, "%s.yo3Pic%d", root, YO3_NEW_TYPE_FIRST + i);
        if (file) gfx_set(movie, path, gfx_text(file));
    }
}

static void new_types_dialog(void *movie) {
    double max, n;
    if (!gfx_number(movie, "_root.dialog.typeMax", &max) || max != 23) return;
    if (!gfx_number(movie, "_root.dialog.labelList.length", &n) || n != 23) return;
    GfxValue labels[2 + YO3_NEW_TYPES] = { gfx_text(""), gfx_text("") };
    for (int i = 0; i < YO3_NEW_TYPES; ++i) labels[2 + i] = gfx_text(new_types_utf8[i]);
    gfx_invoke(movie, "_root.dialog.labelList.push", labels, 2 + YO3_NEW_TYPES);
    if (gfx_number(movie, "_root.dialog.labelList.length", &n)) gfx_set(movie, "_root.dialog.typeMax", gfx_num(n));
    /* Their rows' pictures: the helper movie in `yo3Types`, reading the files from yo3Pic25 to yo3Pic28. */
    new_types_helper_data(movie, "_root.dialog");
    new_types_helper(movie, "_root.dialog", &new_types_movies[0]);
}

static const void *new_types_before(void *movie, const char *name, const void *args, unsigned count, Yo3Gfx *out, unsigned cap) {
    const Yo3Gfx *a = (const Yo3Gfx *)args;
    if (name && !strcmp(name, "call") && count >= 1 && new_types_patched) {
        const char *method = yo3_gfx_string(&a[0]);
        if (method && !strcmp(method, "showDialog")) new_types_dialog(movie);
    }
    Yo3TypePanel panel; int card; double race;
    new_types_panel_call = 0; new_types_field_set = 0; new_types_trunk_call = 0;
    if (!new_types_patched || count > cap) return args;
    if (yo3_type_panel_any(name, a, count)) {
        new_types_panel_call = 1;
        new_types_panel_type = yo3_type_panel(name, a, count, &panel) ? panel.type : -1;
        if (new_types_panel_type < 0) return args;
        if (out != a) memcpy(out, a, count * sizeof *out);
        out[panel.race_at].v.number = 0;
        return out;
    }
    if (yo3_type_trunk(name, a, count, &new_types_trunk_pos, &new_types_trunk_type)) {
        new_types_trunk_call = 1;
        if (new_types_trunk_type < 0) return args;
        if (out != a) memcpy(out, a, count * sizeof *out);
        out[YO3_TRUNK_RACE].v.number = 0;
        return out;
    }
    switch (yo3_field_type_call(name, a, count, &card, &race)) {
    case 1: new_types_field_card = card; break;
    case 2:
        new_types_field_set = 1;
        new_types_field_type = yo3_new_type(race);
        if (new_types_field_type < 0) break;
        if (out != a) memcpy(out, a, count * sizeof *out);
        out[2].v.number = 0;
        return out;
    }
    return args;
}

/* After the call: the picture inside the movie's own race picture (the panel's `_root.infwin.race`, the field label's
 * `mcMonstType`), at its corner: it shows, hides and moves with it (the panel's news tab hides the card's). */
static Yo3Picture *new_types_panel_shown, *new_types_field_shown[22], *new_types_trunk_shown[16];
static void new_types_after(void *movie) {
    char parent[48], path[96]; double v;
    if (new_types_panel_call && gfx_number(movie, "_root.infwin.race._x", &v))
        new_types_show(movie, "_root.infwin.race", "yo3Type", 16200,
                       new_types_panel_type < 0 ? NULL : &new_types_pictures[0][new_types_panel_type], 0, 0, &new_types_panel_shown);
    if (new_types_trunk_call) {
        snprintf(parent, sizeof parent, "_root.kaban.kbpnl.l0%d.race", new_types_trunk_pos);
        snprintf(path, sizeof path, "%s._x", parent);
        if (gfx_number(movie, path, &v))
            new_types_show(movie, parent, "yo3Type", 16200,
                           new_types_trunk_type < 0 ? NULL : &new_types_pictures[0][new_types_trunk_type], 0, 0,
                           &new_types_trunk_shown[new_types_trunk_pos]);
    }
    if (new_types_field_set && new_types_field_card >= 0 && new_types_field_card < 22) {
        snprintf(parent, sizeof parent, "_root.mcCard%d.mcMonstType", new_types_field_card);
        snprintf(path, sizeof path, "%s._x", parent);
        if (!gfx_number(movie, path, &v)) return;
        new_types_show(movie, parent, "yo3Type", 16300,
                       new_types_field_type < 0 ? NULL : &new_types_pictures[1][new_types_field_type], 0, 0,
                       &new_types_field_shown[new_types_field_card]);
    }
}

/* ---- Edit Deck's Filter by Type ---- */

/* FxDelegate callbacks are cdecl (FxDelegateArgs *): +0x14 the movie, +0x18 the arguments (docs/client-internals.md). */
static void *nt_args_movie(void *args) { return *(void **)((BYTE *)args + 0x14); }
/* Argument 0 as text, as RaceSearchExecute reads it (0x467BE0: a managed string's characters by reference). */
static const char *nt_args_text(void *args) {
    const Yo3Gfx *v = *(const Yo3Gfx **)((BYTE *)args + 0x18);
    return v && (v->type & 0x8f) == 4 ? yo3_gfx_string(v) : NULL;
}
typedef int (__cdecl *NtCallback)(void *);
static NtCallback nt_race_search_original[2], nt_help_text_original;
/* Another screen's helper loaded as a filter movie opens (card-tags.h: Filter by Tag). */
static void (*nt_help_text_next)(void *movie);
/* RaceSearchExecute (0x467BA0; 0x495460 its twin on the other screen with a Trunk): the buttons for 25 to 28 hold
 * while the game filters (0x417F80, only from these two), and none after. */
static int nt_race_search(int which, void *args) {
    yo3_type_filter_flags(nt_args_text(args), new_types_filter);
    int result = nt_race_search_original[which](args);
    memset(new_types_filter, 0, sizeof new_types_filter);
    return result;
}
static int __cdecl nt_race_search_0(void *args) { return nt_race_search(0, args); }
static int __cdecl nt_race_search_1(void *args) { return nt_race_search(1, args); }
/* setHelpText (0x4F08D0, every screen's): the filter's movie calls it as it opens (its frame 2), before it reads
 * GenreFlag; a movie with Divine-Beast's button (`_root.swin.lis.klis.l21`) and no helper yet gets ours. */
static int __cdecl nt_help_text(void *args) {
    void *movie = nt_args_movie(args); double v;
    if (movie && gfx_number(movie, "_root.swin.lis.klis.l21._x", &v) && !gfx_number(movie, "_root.yo3Types._x", &v)) {
        new_types_helper_data(movie, "_root");
        new_types_helper(movie, "_root", &new_types_movies[1]);
    }
    if (movie && nt_help_text_next) nt_help_text_next(movie);
    return nt_help_text_original(args);
}
static void new_types_hooks(void) {
    static const BYTE search[] = { 0x55, 0x8b,0xec, 0x83,0xe4,0xf8 }, help[] = { 0x81,0xec,0x04,0x02,0x00,0x00 };
    if (!(new_types_patched & (1 << 7))) return; /* the filter's test isn't ours: its buttons would do nothing */
    int ok = yo3_detour(0x467ba0, search, sizeof search, (void *)nt_race_search_0, (void **)&nt_race_search_original[0])
          && yo3_detour(0x4f08d0, help, sizeof help, (void *)nt_help_text, (void **)&nt_help_text_original);
    yo3_detour(0x495460, search, sizeof search, (void *)nt_race_search_1, (void **)&nt_race_search_original[1]);
    if (!ok) starter_log("[YO3 MOD] new Types: Filter by Type is not the expected code; it lists the game's 22 Types\r\n");
}
#endif
