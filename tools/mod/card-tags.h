#ifndef YO3_CARD_TAGS_H
#define YO3_CARD_TAGS_H
/* Card tags in Edit Deck (crates/yo3-server/src/card_tags.rs; docs/client-internals.md, "Edit Deck's Tags").
 *
 * The game keeps one mark byte per card row in its trunk (KabanSelect+0x457E, 0x2000 bytes), 0 to 4 for its own Tag A-D,
 * loads it from the PC (0x465210, stdcall(object)) and sets it from a row's right-click (MarkSet, 0x465040, an FxDelegate
 * callback). With the server's tags the byte holds several: bit 7 says it is ours, then Tag A-D (1, 2, 4, 8), Destiny
 * (16), Ace (32) and Trump (64).
 *  - After the game loads the PC's bytes, the server's tags replace them (`/web/card-tags`: `row|byte` lines); a byte the
 *    game had (1 to 4, from before) is first sent to the server as Tag A-D.
 *  - Our movie (flash/card-tags, in the Edit Deck movie's _root.yo3CardTags, loaded as the trunk lists its first card)
 *    shows each tag as a copy of the row's own pill, and makes a row's right-click open the game's own Tag dialog
 *    (KabanSort 6, Filter by Tag's) for its card: MarkSet(card, 512) first names the card (its place in the trunk's list,
 *    as the game's MarkSet takes it). MarkSet below 256 stays the game's.
 *  - The Tag dialog (deck_sort_tag.swf) gets Destiny, Ace and Trump's buttons (flash/tag-filter, loaded as it opens,
 *    from new-types.h's setHelpText hook). Tagging a card, the dialog starts on the card's tags (GenreFlag), its texts
 *    read "Tag" and "OK" (the game's 14140 and 10102, for 14150 "Tag / New" and 14104 "Filter", through GFx's
 *    translator 0x406740), and OK's TagSearchExecute sets the card's tags (`/web/card-tags/set?row=R&mask=M`) instead of
 *    filtering: the rows that changed go into the byte array and to the trunk movie's yo3Changed by place in the list
 *    (or "!why", shown in the help line). Cancel (RReadCansel 0x4687D0) forgets the card.
 *  - Filter by Tag keeps a card when any of its tags is chosen (0x417EDA).
 *  - The save's answer also carries `=ACE TRUMP` when they changed (into the game's record: the next duel's ace and
 *    trump moments) and `#` notes for the help line (an Ace or Trump that left another card).
 *  - The deck's cards (deck_edit.swf, a movie of its own): flash/deck-tags draws their tags as small tabs, gives the
 *    game's right-click hint and opens the Tag dialog on a right-click, through the deck editor's CardSelect (0x4414C0)
 *    with arguments the game never sends (514 pick row R, 516 every tagged row). KabanSelect's destructor (0x7A6074
 *    slot 0) ends the trunk's movies' use.
 *  - The info panel (infowin.swf) shows a card's tags as pills with their names above its ATK/DEF line while a trunk is
 *    open (flash/info-tags); the card is the one whose text card-profile.h's wrap of 0x537510 last saw.
 *  - More cards (#146, the printed cards the game never had; the server's `/web/card-tags/more`, `first-last` row lines):
 *    a trunk row of one shows "MORE!" (tools/mod/art/more-mark.svg) where the game shows its "NEW!", the info panel and
 *    the deck's cards a "More" pill (bit 128, which no tag uses), and Filter by Tag a More button (its tenth character).
 * Without the server's route (an older server) nothing changes: the game's own Tag A-D, kept on the PC. */
#include "detour.h"
#include "gfx.h"
#include "flash-movies.h"
#include "card-tag-words.h"
#include "tag-pictures.h"

#define CARD_TAGS_ROWS 0x2000
#define CARD_TAGS_OURS 0x80
static int card_tags_ready;                  /* the server's tags are in the byte array */
static int card_tags_disabled;               /* Filter by Tag couldn't be patched: the game's own tags only */
static BYTE *card_tags_object;               /* the KabanSelect whose bytes they are */
#define CARD_TAGS_MORE 0x80                  /* a More card, in the panel's and the deck's masks (#146) */
static BYTE card_tags_more[CARD_TAGS_ROWS];  /* 1 for a More card's row */
static int card_tags_more_count;             /* the server's More rows (0: no mark, no button) */
static Yo3Picture card_tags_more_mark = { "more-mark", yo3_more_mark_png, sizeof yo3_more_mark_png, YO3_MORE_MARK_W, YO3_MORE_MARK_H, "", 0 };
static Yo3Picture *card_tags_more_shown[16]; /* each trunk row's mark */
static int card_tags_language = 1;          /* the game's language (language.h sets it), English until then */
static void card_tags_set_language(int language) { card_tags_language = language; }
/* The card table the game's getters take in ESI, kept by card-profile.h's text wrapper as the game reads a text. */
static void *card_text_table __attribute__((used));
/* The game's own name for a card (0x5374B0: EAX the Konami id, ESI the card table), in UTF-8; empty before the game read
 * any card's text. */
static void card_tags_card_name(unsigned cid, char *out, int cap) {
    out[0] = 0;
    if (!card_text_table) return;
    const wchar_t *name;
    __asm__ volatile("push %%esi\n\tmov %%ebx, %%esi\n\tcall *%%edi\n\tpop %%esi"
                     : "=a"(name) : "a"(cid), "b"(card_text_table), "D"(game_address(0x5374b0)) : "ecx", "edx", "memory", "cc");
    if (name && !WideCharToMultiByte(CP_UTF8, 0, name, -1, out, cap, NULL, NULL)) out[0] = 0;
}
/* One of the game's UI texts in UTF-8 (0x51E6C0, stdcall(table, id), on the game object's (0x406680) table at +0xC,
 * then +0x10, as its translator 0x40DC20 looks one up); empty when it has none. */
static void card_tags_game_text(unsigned id, char *out, int cap) {
    out[0] = 0;
    BYTE *game = ((BYTE *(*)(void))game_address(0x406680))();
    const wchar_t *(__stdcall *text)(void *, unsigned) = (const wchar_t *(__stdcall *)(void *, unsigned))game_address(0x51e6c0);
    if (!game) return;
    const wchar_t *w = text(*(void **)(game + 0xc), id);
    if (!w || !*w) w = text(*(void **)(game + 0x10), id);
    if (!w || !WideCharToMultiByte(CP_UTF8, 0, w, -1, out, cap, NULL, NULL)) out[0] = 0;
}
/* The movies' names of the tags in the game's language, `_root.yo3TagWords` (card-tag-words.h): Tag A-D the game's own. */
static void card_tags_words_to(void *movie) {
    static char words[512], tag[4][64];
    const char *tags[4];
    for (int i = 0; i < 4; ++i) { card_tags_game_text(14141 + i, tag[i], sizeof tag[i]); tags[i] = tag[i]; }
    yo3_tag_words(words, sizeof words, card_tags_language, tags);
    gfx_set(movie, "_root.yo3TagWords", gfx_text(words));
}
static int card_tags_pick = -1;              /* the card the Tag dialog tags (its row), or -1: filtering */
static int card_tags_pick_spell;             /* the picked card is a Spell or Trap: no Ace in the dialog */
void *card_tags_alive;                       /* the KabanSelect alive now: its destructor clears it (card_tags_gone) */
static void *card_tags_kaban_movie;          /* the trunk's movie (our yo3CardTags in it), while card_tags_alive */
static void *card_tags_deck_movie;           /* the deck's movie (our yo3DeckPills in it), while card_tags_alive */
static BYTE card_tags_by_cid[0x4000];        /* each Konami id's tags, the OR of its tagged rows: the card text's line */
static const uint32_t *card_tags_table;      /* CARD_Prop, 8 bytes a row (card-profile.h hands it over) */
static unsigned card_tags_table_rows;
static unsigned card_tags_panel_cid;         /* the card whose text the info panel fetched last */
static void card_tags_changed(void);
typedef void (__attribute__((stdcall)) *CardTagsLoad)(void *);
typedef void (__cdecl *CardTagsMarkSet)(BYTE *);
static CardTagsLoad card_tags_load_original;
static CardTagsMarkSet card_tags_mark_set_original;
static void (*card_tags_invoke_next)(void *, const char *, const void *, unsigned);

/* A GET on the server's card tags through the launcher's relay: the body in `body` (NUL-ended), its length, or -1. */
static int card_tags_get(const char *route, char *body, int size) {
    static char reply[65536], request[512];
    if (!cookie_hex[0]) return -1;
    int n = snprintf(request, sizeof request, "GET /session/%s/web/card-tags%s HTTP/1.0\r\nConnection: close\r\n\r\n", cookie_hex, route);
    int got = n > 0 && n < (int)sizeof request ? helper_request(request, n, reply, sizeof reply, 5000) : 0;
    if (got < 12 || memcmp(reply + 9, "200", 3)) return -1;
    const char *at = strstr(reply, "\r\n\r\n");
    if (!at) return -1;
    at += 4;
    int len = (int)(got - (at - reply));
    if (len >= size) len = size - 1;
    memcpy(body, at, len); body[len] = 0;
    return len;
}

/* `row|byte` lines into the byte array (bit 7 set on a tagged row, 0 on one without). The rows written. */
static int card_tags_apply(BYTE *marks, const char *text) {
    int written = 0;
    for (const char *line = text; line && *line; ) {
        unsigned row, mask;
        if (sscanf(line, "%u|%u", &row, &mask) == 2 && row < CARD_TAGS_ROWS) {
            marks[row] = (mask & 0x7f) ? (BYTE)((mask & 0x7f) | CARD_TAGS_OURS) : 0;
            ++written;
        }
        line = strchr(line, '\n');
        if (line) ++line;
    }
    return written;
}

static void __attribute__((stdcall, force_align_arg_pointer)) card_tags_load(void *object) {
    card_tags_load_original(object);
    card_tags_ready = 0;
    card_tags_object = (BYTE *)object;
    card_tags_alive = object;
    card_tags_kaban_movie = card_tags_deck_movie = NULL;
    card_tags_pick = -1;
    if (!object || card_tags_disabled) return;
    BYTE *marks = card_tags_object + 0x457e;
    static char body[65536];
    if (card_tags_get("", body, sizeof body) < 0) {
        /* Bytes another server's tags left in the PC's file mean nothing to the game here: no tag. */
        for (unsigned row = 0; row < CARD_TAGS_ROWS; ++row) if (marks[row] & CARD_TAGS_OURS) marks[row] = 0;
        starter_log("[YO3 MOD] card tags: the server has none to give; Edit Deck keeps the game's own tags\r\n");
        return;
    }
    /* The game's own tags from before (1 to 4, Tag A-D) go to the server once. */
    char route[64], answer[256]; int imported = 0;
    for (unsigned row = 0; row < CARD_TAGS_ROWS; ++row) {
        if (marks[row] < 1 || marks[row] > 4) continue;
        snprintf(route, sizeof route, "/set?row=%u&mask=%u", row, 1u << (marks[row] - 1));
        if (card_tags_get(route, answer, sizeof answer) >= 0) ++imported;
    }
    if (imported && card_tags_get("", body, sizeof body) < 0) return;
    for (unsigned row = 0; row < CARD_TAGS_ROWS; ++row)
        if (marks[row] & CARD_TAGS_OURS || (marks[row] >= 1 && marks[row] <= 4)) marks[row] = 0;
    int rows = card_tags_apply(marks, body);
    card_tags_more_count = card_tags_get("/more", body, sizeof body) < 0 ? 0 : yo3_more_rows(body, card_tags_more, CARD_TAGS_ROWS);
    if (!card_tags_more_count) memset(card_tags_more, 0, sizeof card_tags_more);
    card_tags_ready = 1;
    card_tags_changed();
    char line[128];
    snprintf(line, sizeof line, "[YO3 MOD] card tags: %d tagged cards from the server (%d of the game's own sent), %d More cards' rows\r\n",
             rows, imported, card_tags_more_count);
    starter_log(line);
}

/* The trunk's list (KabanSelect+0x64): entries of 0x30 bytes from +0x38 to +0x3C, the card's row the first word (as
 * 0x418530 reads it, MarkSet's own lookup). Its number of entries, and the row of entry `index` (-1 past the end). */
static unsigned card_tags_count(BYTE *object) {
    BYTE *list = object ? *(BYTE **)(object + 0x64) : NULL;
    if (!list) return 0;
    BYTE *first = *(BYTE **)(list + 0x38), *end = *(BYTE **)(list + 0x3c);
    return first && end > first ? (unsigned)((end - first) / 0x30) : 0;
}
static int card_tags_row(BYTE *object, unsigned index) {
    if (index >= card_tags_count(object)) return -1;
    BYTE *first = *(BYTE **)(*(BYTE **)(object + 0x64) + 0x38);
    return *(WORD *)(first + index * 0x30);
}
/* The server's `row|byte` lines as the movie knows its rows, `index|byte` (each list entry of a changed row). */
static void card_tags_by_index(BYTE *object, const char *rows, char *out, size_t cap) {
    static BYTE changed[CARD_TAGS_ROWS], has[CARD_TAGS_ROWS];
    memset(has, 0, sizeof has);
    for (const char *line = rows; line && *line; ) {
        unsigned row, mask;
        if (sscanf(line, "%u|%u", &row, &mask) == 2 && row < CARD_TAGS_ROWS) { has[row] = 1; changed[row] = (BYTE)mask; }
        line = strchr(line, '\n');
        if (line) ++line;
    }
    size_t at = 0; out[0] = 0;
    unsigned n = card_tags_count(object);
    for (unsigned i = 0; i < n && at + 16 < cap; ++i) {
        int row = card_tags_row(object, i);
        if (row >= 0 && has[row]) at += (size_t)snprintf(out + at, cap - at, "%u|%u\n", i, changed[row]);
    }
}

/* MarkSet(card, 512, or 513 for a Spell or Trap): the trunk movie names the card whose Tag dialog opens next; anything
 * below 256 is the game's own. */
static void __cdecl __attribute__((force_align_arg_pointer)) card_tags_mark_set(BYTE *params) {
    const GfxValue *args = *(const GfxValue **)(params + 0x18);
    unsigned count = *(unsigned *)(params + 0x1c);
    if (!args || count < 2 || (args[0].type & 0x8f) != 3 || (args[1].type & 0x8f) != 3 || args[1].v.number < 256) {
        card_tags_mark_set_original(params);
        return;
    }
    BYTE *handler = *(BYTE **)(params + 0x10);
    BYTE *object = handler ? handler - 0x2c : NULL;
    double index = args[0].v.number;
    card_tags_pick = -1;
    double what = args[1].v.number;
    if (!card_tags_ready || object != card_tags_object || (what != 512 && what != 513) || index < 0 || card_tags_row(object, (unsigned)index) < 0) return;
    card_tags_pick = card_tags_row(object, (unsigned)index);
    card_tags_pick_spell = what == 513;
    card_tags_kaban_movie = *(void **)(params + 0x14);
}

/* The dialog's 9 characters (Tag A-D, New Card, No Tag, Destiny, Ace, Trump) as a card's tags, and back. */
static unsigned card_tags_mask_of(const char *flags) {
    unsigned mask = 0, n = flags ? (unsigned)strlen(flags) : 0;
    for (unsigned k = 0; k < 4; ++k) if (k < n && flags[k] == '1') mask |= 1u << k;
    for (unsigned k = 0; k < 3; ++k) if (6 + k < n && flags[6 + k] == '1') mask |= 16u << k;
    return mask;
}
static void card_tags_flags_of(unsigned mask, char flags[10]) {
    for (unsigned k = 0; k < 4; ++k) flags[k] = mask & (1u << k) ? '1' : '0';
    flags[4] = flags[5] = '0';
    for (unsigned k = 0; k < 3; ++k) flags[6 + k] = mask & (16u << k) ? '1' : '0';
    flags[9] = 0;
}

/* The game's own record of the selected player: UserData (static at 0x82EC78) holds its PlayerData at +0x28, whose data
 * set (an EasyMultiPlayDataSet, vtable 0x793B5C) is at +4. Every duel copies it into side 0's PlayerData, where the ace's
 * summon effect (0x514E5C), its attack line (0x4F8430), the trump card's motion and the surprise when either leaves
 * (0x514A15) read `ace_monster` and `trump_card` (0x409020). The game sets a field with the data set's own set-int
 * (0x408640: thiscall, a std::string by value then the int, `ret 0x20`; find, else insert), the key built by msvcp90's
 * std::string(const char *) through the game's import at 0x7583CC, as 0x514DFD builds "ace_monster". */
void *card_tags_string_ctor, *card_tags_set_int_fn;
static void card_tags_set_int(BYTE *set, const char *key, unsigned value) {
    __asm__ volatile (
        "push %[value]\n\t"
        "sub $0x1c, %%esp\n\t"
        "mov %%esp, %%ecx\n\t"
        "push %[key]\n\t"
        "call *%[ctor]\n\t"
        "mov %[set], %%ecx\n\t"
        "call *%[setter]\n\t"
        : : [value]"D"(value), [key]"S"(key), [set]"b"(set), [ctor]"m"(card_tags_string_ctor), [setter]"m"(card_tags_set_int_fn)
        : "eax", "ecx", "edx", "memory", "cc");
}

/* After a change, the player's Ace and Trump (the save's `=ACE TRUMP` line) into the game's record (the next duel's side
 * 0); without this they would reach the game only with the record after a duel. */
static void card_tags_set_record(unsigned ace, unsigned trump) {
    static const BYTE head[] = { 0x6a,0xff }, frame[] = { 0x83,0xec,0x2c };
    BYTE *setter = game_address(0x408640), *set = (BYTE *)game_address(0x82ec78) + 0x2c;
    void *ctor = *(void **)game_address(0x7583cc);
    if (memcmp(setter, head, sizeof head) || memcmp(setter + 0xe, frame, sizeof frame) || !ctor
        || *(void **)set != game_address(0x793b5c)) {
        starter_log("[YO3 MOD] card tags: the player's record is not the expected one; Ace and Trump reach duels after the next one\r\n");
        return;
    }
    card_tags_string_ctor = ctor;
    card_tags_set_int_fn = setter;
    card_tags_set_int(set, "ace_monster", ace);
    card_tags_set_int(set, "trump_card", trump);
}

/* A row's Konami id and whether it is a Spell or Trap (CARD_Prop: word a bits 0-13, word b's kind bits 3-7, 13 or 14). */
static int card_tags_cid(unsigned row) { return card_tags_table && row < card_tags_table_rows ? (int)(card_tags_table[row * 2] & 0x3fff) : -1; }
static int card_tags_is_spell(unsigned row) {
    unsigned kind = card_tags_table && row < card_tags_table_rows ? (card_tags_table[row * 2 + 1] >> 3) & 0x1f : 0;
    return kind == 13 || kind == 14;
}
/* After the byte array changes: each Konami id's tags again, and the deck's movie told every tagged row. */
static void card_tags_changed(void) {
    memset(card_tags_by_cid, 0, sizeof card_tags_by_cid);
    if (!card_tags_object) return;
    const BYTE *marks = card_tags_object + 0x457e;
    static char listing[CARD_TAGS_ROWS * 10];
    size_t at = 0;
    for (unsigned row = 0; row < CARD_TAGS_ROWS; ++row) {
        unsigned mask = (marks[row] & CARD_TAGS_OURS ? marks[row] & 0x7f : 0) | (card_tags_more[row] ? CARD_TAGS_MORE : 0);
        if (!mask) continue;
        int cid = card_tags_cid(row);
        if (cid >= 0) card_tags_by_cid[cid] |= (BYTE)mask;
        if (at + 16 < sizeof listing) at += (size_t)snprintf(listing + at, sizeof listing - at, "%u|%u\n", row, mask);
    }
    listing[at] = 0;
    if (card_tags_alive && card_tags_deck_movie) gfx_set(card_tags_deck_movie, "_root.yo3DeckTags", gfx_text(listing));
}

/* OK in the Tag dialog for the picked card: its tags set on the server, the byte array and the trunk movie told. */
static void card_tags_set_picked(const char *flags) {
    static char body[8192], answer[16384];
    char route[64];
    int row = card_tags_pick;
    if (row < 0 || row >= CARD_TAGS_ROWS) return;
    snprintf(route, sizeof route, "/set?row=%d&mask=%u", row, card_tags_mask_of(flags));
    if (card_tags_get(route, body, sizeof body) < 0) snprintf(answer, sizeof answer, "!The server didn't answer. Try again.");
    else if (body[0] == '!') snprintf(answer, sizeof answer, "%s", body);
    else {
        /* The rows the Ace and Trump were on before (the trunk's bytes), for a note in the game's language. */
        BYTE *marks = card_tags_object + 0x457e;
        int before[2] = { -1, -1 };
        for (int r = 0; r < CARD_TAGS_ROWS; ++r)
            for (int t = 0; t < 2; ++t)
                if (before[t] < 0 && (marks[r] & CARD_TAGS_OURS) && (marks[r] & (32 << t))) before[t] = r;
        card_tags_apply(marks, body);
        card_tags_by_index(card_tags_object, body, answer, sizeof answer);
        /* `=ACE TRUMP` into the game's record. An Ace or Trump that left another card: a note for the help line, ours in
         * the game's language with the game's name of that card, else the server's `#` line (English). */
        char own[2][512] = { "", "" };
        for (int t = 0; t < 2; ++t) {
            int r = before[t];
            if (r < 0 || (marks[r] & (32 << t)) || !card_tags_table) continue;
            int now = -1;
            for (int k = 0; k < CARD_TAGS_ROWS && now < 0; ++k) if ((marks[k] & CARD_TAGS_OURS) && (marks[k] & (32 << t))) now = k;
            if (now < 0 || card_tags_cid((unsigned)now) == card_tags_cid((unsigned)r)) continue;
            char name[256];
            card_tags_card_name(card_tags_cid((unsigned)r), name, sizeof name);
            if (name[0]) {
                own[t][0] = '#';
                yo3_tag_moved_note(own[t] + 1, sizeof own[t] - 1, card_tags_language, t + 1, name);
                char line[96];
                snprintf(line, sizeof line, "[YO3 MOD] card tags: the %s moved; its note in language %d\r\n", t ? "Trump" : "Ace", card_tags_language);
                starter_log(line);
            }
        }
        for (const char *line = body; line && *line; ) {
            unsigned ace, trump;
            if (*line == '=' && sscanf(line + 1, "%u %u", &ace, &trump) == 2) card_tags_set_record(ace, trump);
            const char *end = strchr(line, '\n');
            size_t n = end ? (size_t)(end - line) : strlen(line), at = strlen(answer);
            int replaced = *line == '#' && ((own[0][0] && !strncmp(line, "#Ace ", 5)) || (own[1][0] && !strncmp(line, "#Trump ", 7)));
            if (*line == '#' && !replaced && at + n + 2 < sizeof answer) { memcpy(answer + at, line, n); answer[at + n] = '\n'; answer[at + n + 1] = 0; }
            line = end ? end + 1 : NULL;
        }
        for (int t = 0; t < 2; ++t) {
            size_t at = strlen(answer), n = strlen(own[t]);
            if (n && at + n + 2 < sizeof answer) { memcpy(answer + at, own[t], n); answer[at + n] = '\n'; answer[at + n + 1] = 0; }
        }
        card_tags_changed();
    }
    char *end = answer + strlen(answer);
    while (end > answer && (end[-1] == '\n' || end[-1] == '\r') && answer[0] == '!') *--end = 0;
    if (card_tags_alive && card_tags_kaban_movie) { GfxValue text = gfx_text(answer); gfx_invoke(card_tags_kaban_movie, "_root.yo3Changed", &text, 1); }
}

/* One of our movies' file in the temporary folder, written once (NULL when it can't be). */
static const char *card_tags_file(const char *name, const unsigned char *bytes, unsigned size, char *path, size_t cap, int *tried) {
    if (*tried) return path[0] ? path : NULL;
    *tried = 1;
    char folder[MAX_PATH * 2]; DWORD n = GetTempPathA(sizeof folder, folder), written = 0;
    if (!n || n >= sizeof folder) { path[0] = 0; return NULL; }
    snprintf(path, cap, "%syo3-revival-%s-%u.swf", folder, name, size);
    HANDLE f = CreateFileA(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    BOOL ok = f != INVALID_HANDLE_VALUE && WriteFile(f, bytes, size, &written, NULL) && written == size;
    if (f != INVALID_HANDLE_VALUE) CloseHandle(f);
    if (!ok) { starter_log("[YO3 MOD] card tags: could not write a movie\r\n"); path[0] = 0; return NULL; }
    for (char *c = path; *c; ++c) if (*c == '\\') *c = '/';
    return path;
}
static const char *card_tags_movie_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("card-tags", yo3_card_tags_swf, sizeof yo3_card_tags_swf, path, sizeof path, &tried);
}
static const char *card_tags_deck_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("deck-tags", yo3_deck_tags_swf, sizeof yo3_deck_tags_swf, path, sizeof path, &tried);
}
static const char *card_tags_info_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("info-tags", yo3_info_tags_swf, sizeof yo3_info_tags_swf, path, sizeof path, &tried);
}
static const char *card_tags_filter_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("tag-filter", yo3_tag_filter_swf, sizeof yo3_tag_filter_swf, path, sizeof path, &tried);
}

/* Filter by Tag. The game's filter (0x417E40) keeps a card when `flags[mark] == 1` (`cmp [edi+eax*4],1` at 0x417EDA):
 * flags[0] No Tag, 1 to 4 Tag A-D, 5 New (TagSearchExecute 0x467900 reads its string's characters 0 to 3 as Tag A-D,
 * 4 New, 5 No Tag). A byte of ours would index past the six; this test keeps a card of ours when any of its tags is
 * chosen, Destiny, Ace and Trump from the string's characters 6 to 8 (our movie's three buttons). */
int card_tags_filter_extra[3], card_tags_filter_more;
void *card_tags_back[2];                     /* 0x417F03 (kept), 0x417EE0 (not: the New test) */
__attribute__((used, force_align_arg_pointer)) int card_tags_keeps(unsigned mark, const int *flags, const BYTE *entry) {
    /* More (#146): not a tag of the byte but of the card's row, the list entry's first word (ESI at the test). */
    if (card_tags_filter_more && entry && *(const WORD *)entry < CARD_TAGS_ROWS && card_tags_more[*(const WORD *)entry]) return 1;
    if (!(mark & CARD_TAGS_OURS)) return mark <= 4 ? flags[mark] == 1 : flags[0] == 1;
    unsigned mask = mark & 0x7f;
    for (int k = 0; k < 4; ++k) if (mask & (1u << k) && flags[1 + k] == 1) return 1;
    for (int k = 0; k < 3; ++k) if (mask & (16u << k) && card_tags_filter_extra[k]) return 1;
    return !(mask & 0x0f) && flags[0] == 1; /* only Destiny, Ace or Trump: none of the game's tags */
}
__attribute__((naked)) static void card_tags_filter_test(void) {
    __asm__("pushl %ecx\n\tpushl %edx\n\tpushl %esi\n\tpushl %edi\n\tpushl %eax\n\tcall _card_tags_keeps\n\taddl $12,%esp\n\t"
            "popl %edx\n\tpopl %ecx\n\ttestl %eax,%eax\n\tjz 1f\n\tjmp *_card_tags_back\n1:\tjmp *_card_tags_back+4");
}
typedef int (__cdecl *CardTagsCallback)(void *);
static CardTagsCallback card_tags_search_original;
static int __cdecl __attribute__((force_align_arg_pointer)) card_tags_search(BYTE *params) {
    const GfxValue *args = *(const GfxValue **)(params + 0x18);
    unsigned count = *(unsigned *)(params + 0x1c);
    const char *flags = NULL;
    if (args && count >= 1 && (args[0].type & 0x8f) == 4)
        flags = (args[0].type & 0x40) ? (args[0].v.data ? *(const char **)args[0].v.data : NULL) : args[0].v.text;
    if (card_tags_pick >= 0) { card_tags_set_picked(flags); return 0; } /* tagging a card: no filter */
    for (int k = 0; k < 3; ++k) card_tags_filter_extra[k] = flags && strlen(flags) > (size_t)(6 + k) && flags[6 + k] == '1';
    card_tags_filter_more = flags && strlen(flags) > 9 && flags[9] == '1';
    int result = card_tags_search_original(params);
    memset(card_tags_filter_extra, 0, sizeof card_tags_filter_extra);
    card_tags_filter_more = 0;
    return result;
}
/* RReadCansel (0x4687D0, every filter dialog's Cancel, and OK's close when tagging): the picked card is forgotten. */
static CardTagsCallback card_tags_cancel_original;
static int __cdecl __attribute__((force_align_arg_pointer)) card_tags_cancel(BYTE *params) {
    card_tags_pick = -1;
    return card_tags_cancel_original(params);
}
/* GFx's translator (GFxTranslatorImpl::Translate, 0x406740, thiscall(info)), `info`'s first field the `$id` key: while
 * the Tag dialog tags a card, its title and button read the game's "Tag" and "OK". */
typedef int (__attribute__((thiscall)) *CardTagsTranslate)(void *, const wchar_t **);
static CardTagsTranslate card_tags_translate_original;
static int __attribute__((thiscall, force_align_arg_pointer)) card_tags_translate(void *self, const wchar_t **info) {
    const wchar_t *key = info ? *info : NULL, *swap = NULL;
    if (card_tags_pick >= 0 && key) {
        if (!wcscmp(key, L"$14104")) swap = L"$10102";      /* Filter -> OK */
        else if (!wcscmp(key, L"$14150")) swap = L"$14140"; /* Tag / New -> Tag */
    }
    if (!swap) return card_tags_translate_original(self, info);
    *info = swap;
    int result = card_tags_translate_original(self, info);
    *info = key;
    return result;
}
/* The filter's movie (deck_sort_tag.swf: its six buttons, `_root.tileid`) gets our three buttons while the server's
 * tags are in; tagging a card, it starts on the card's tags. */
static void card_tags_help_text(void *movie) {
    double v;
    if (!card_tags_ready || !gfx_number(movie, "_root.swin.lis.klis.l5._x", &v) || gfx_number(movie, "_root.swin.lis.klis.l6._x", &v)
        || !gfx_number(movie, "_root.tileid.length", &v) || v != 6 || gfx_number(movie, "_root.yo3TagFilter._x", &v)) return;
    const char *file = card_tags_filter_file();
    if (!file) return;
    int row = card_tags_pick;
    if (row >= 0 && row < CARD_TAGS_ROWS) {
        static char flags[10];
        BYTE mark = card_tags_object[0x457e + row];
        card_tags_flags_of(mark & CARD_TAGS_OURS ? mark & 0x7f : 0, flags);
        gfx_set(movie, "_root.GenreFlag", gfx_text(flags));
        gfx_set(movie, "_root.yo3TagCard", gfx_num(card_tags_pick_spell ? 2 : 1));
    }
    card_tags_words_to(movie);
    gfx_set(movie, "_root.yo3More", gfx_num(card_tags_more_count > 0));
    GfxValue make[2] = { gfx_text("yo3TagFilter"), gfx_num(16100) }, load[1] = { gfx_text(file) };
    gfx_invoke(movie, "_root.createEmptyMovieClip", make, 2);
    gfx_invoke(movie, "_root.yo3TagFilter.loadMovie", load, 1);
}

/* After every Flash invoke: the trunk's first row (KabanGet's answer, a `respond` of 18 arguments) loads our movie into
 * the Edit Deck movie, once, when the server's tags are in. */
static void card_tags_after_invoke(void *movie, const char *name, const void *args, unsigned count) {
    int pos, type; double v;
    /* A trunk row's "MORE!" (#146), where the row shows its "NEW!" (`mc_new`), in Edit Deck's trunk: KabanGet's answer
     * names the card by its place in the trunk's list (argument 2), an empty row by no file name (argument 4). */
    if (card_tags_more_count && card_tags_alive && yo3_type_trunk(name, (const Yo3Gfx *)args, count, &pos, &type)) {
        const Yo3Gfx *a = (const Yo3Gfx *)args;
        char parent[48], path[96]; double x = 0, y = 0;
        int row = yo3_gfx_string(&a[4]) && (a[2].type & 0x8f) == 3 && a[2].v.number >= 0
                  ? card_tags_row(card_tags_object, (unsigned)a[2].v.number) : -1;
        snprintf(parent, sizeof parent, "_root.kaban.kbpnl.l0%d", pos);
        snprintf(path, sizeof path, "%s.mc_new._x", parent);
        if (gfx_number(movie, path, &x)) {
            snprintf(path, sizeof path, "%s.mc_new._y", parent);
            gfx_number(movie, path, &y);
            /* A card that is new too keeps the game's "NEW!" there, and "MORE!" goes just left of it. */
            const GfxValue *newc = (const GfxValue *)args + 17;
            int fresh = (newc->type & 0x8f) == 2 ? newc->v.flag != 0 : (newc->type & 0x8f) == 3 && newc->v.number != 0;
            new_types_show(movie, parent, "yo3More", 16290, row >= 0 && card_tags_more[row] ? &card_tags_more_mark : NULL,
                           fresh ? x - YO3_MORE_MARK_W : x, y, &card_tags_more_shown[pos]);
            /* Drawn at the screen's size, as the game's own "NEW!" (scaled pictures lose their thin outline). */
            if (card_tags_more_shown[pos]) {
                snprintf(path, sizeof path, "%s.yo3More._xscale", parent); gfx_set(movie, path, gfx_num(100));
                snprintf(path, sizeof path, "%s.yo3More._yscale", parent); gfx_set(movie, path, gfx_num(100));
            }
        }
    }
    if (card_tags_ready && yo3_type_trunk(name, (const Yo3Gfx *)args, count, &pos, &type)
        && gfx_number(movie, "_root.kaban._x", &v) && !gfx_number(movie, "_root.yo3CardTags._x", &v)) {
        const char *file = card_tags_movie_file();
        if (file) {
            GfxValue make[2] = { gfx_text("yo3CardTags"), gfx_num(16110) }, load[1] = { gfx_text(file) };
            gfx_invoke(movie, "_root.createEmptyMovieClip", make, 2);
            gfx_invoke(movie, "_root.yo3CardTags.loadMovie", load, 1);
            card_tags_kaban_movie = movie;
        }
    }
    /* The deck's movie (deck_edit.swf) as it gets its cards (MainDeckGet's answers come as `respond`, as the trunk's):
     * our deck movie, once, for the tags on the Main, Extra and Side Deck's cards and their right-click. */
    if (card_tags_ready && card_tags_alive && name && !strcmp(name, "respond")
        && gfx_number(movie, "_root.mdeckbg._x", &v) && !gfx_number(movie, "_root.yo3DeckPills._x", &v)) {
        const char *file = card_tags_deck_file();
        if (file) {
            GfxValue make[2] = { gfx_text("yo3DeckPills"), gfx_num(16120) }, load[1] = { gfx_text(file) };
            gfx_invoke(movie, "_root.createEmptyMovieClip", make, 2);
            gfx_invoke(movie, "_root.yo3DeckPills.loadMovie", load, 1);
        }
    }
    /* The info panel's card (infowin.swf's setCardText, through FxDelegate's `call` with the name first; setDuelCardText in
     * a duel): while a trunk is open, the card's
     * tags as pills above its ATK/DEF line (flash/info-tags, in the panel's movie as _root.yo3InfoTags). */
    const GfxValue *given = (const GfxValue *)args;
    const char *callee = NULL;
    if (name && !strcmp(name, "call") && given && count >= 1 && (given[0].type & 0x8f) == 4)
        callee = (given[0].type & 0x40) ? (given[0].v.data ? *(const char **)given[0].v.data : NULL) : given[0].v.text;
    int card = callee && !strcmp(callee, "setCardText"), duel = callee && !strcmp(callee, "setDuelCardText");
    if ((card || duel) && card_tags_ready && gfx_number(movie, "_root.infwin.atkdef._y", &v)) {
        unsigned cid = card_tags_panel_cid;
        int mask = card && card_tags_alive && cid < sizeof card_tags_by_cid ? card_tags_by_cid[cid] : 0;
        if (mask && !gfx_number(movie, "_root.yo3InfoTags._x", &v)) {
            const char *file = card_tags_info_file();
            if (file) {
                card_tags_words_to(movie);
                GfxValue make[2] = { gfx_text("yo3InfoTags"), gfx_num(16130) }, load[1] = { gfx_text(file) };
                gfx_invoke(movie, "_root.createEmptyMovieClip", make, 2);
                gfx_invoke(movie, "_root.yo3InfoTags.loadMovie", load, 1);
            }
        }
        gfx_set(movie, "_root.yo3InfoTagsMask", gfx_num(mask));
    }
    if (card_tags_invoke_next) card_tags_invoke_next(movie, name, args, count);
}

/* The deck editor's CardSelect (0x4414C0, its info panel's card; [cid, 1] on a hover, [cid, 0], [-1, 1]): our deck movie
 * speaks through it with a second argument of 512 and above, which the game never sends: 516 asks for every tagged row
 * (set into its `_root.yo3DeckTags`), 514 opens the Tag dialog for card row R, through the trunk's movie (KabanSort 6
 * is the trunk's callback). */
static CardTagsCallback card_tags_deck_select_original;
static int __cdecl __attribute__((force_align_arg_pointer)) card_tags_deck_select(BYTE *params) {
    const GfxValue *args = *(const GfxValue **)(params + 0x18);
    unsigned count = *(unsigned *)(params + 0x1c);
    if (!args || count < 2 || (args[0].type & 0x8f) != 3 || (args[1].type & 0x8f) != 3 || args[1].v.number < 512)
        return card_tags_deck_select_original(params);
    double what = args[1].v.number, row = args[0].v.number;
    if (!card_tags_ready || !card_tags_alive) return 0;
    card_tags_deck_movie = *(void **)(params + 0x14);
    if (what == 516) card_tags_changed();
    else if (what == 514 && card_tags_kaban_movie && row >= 0 && row < CARD_TAGS_ROWS && row == (int)row) {
        card_tags_pick = (int)row;
        card_tags_pick_spell = card_tags_is_spell((unsigned)row);
        gfx_invoke(card_tags_kaban_movie, "_root.yo3OpenTag", NULL, 0);
    }
    return 0;
}

/* KabanSelect's destructor (its vtable 0x7A6074 slot 0, 0x463250, thiscall): the trunk is gone, and its movies with it. */
void *card_tags_gone_original;
__attribute__((naked)) static void card_tags_gone(void) {
    __asm__("cmpl _card_tags_alive,%ecx\n\tjne 1f\n\tmovl $0,_card_tags_alive\n1:\tjmp *_card_tags_gone_original");
}

/* The card text (card-profile.h's wrap of 0x537510): the info panel fetches it (0x455E00) just before it hands the card
 * to its movie (setCardText), which names no card id; the id is noted here for that call. The text is unchanged. */
static const wchar_t *card_tags_text(unsigned cid, const wchar_t *text) {
    card_tags_panel_cid = cid;
    return text;
}
static void card_tags_table_seen(const uint32_t *rows, unsigned n) {
    card_tags_table = rows;
    card_tags_table_rows = n;
    if (card_tags_ready) card_tags_changed();
}

/* Never a reason to refuse the game: without these the trunk keeps the game's own tags. */
static void card_tags_install(void) {
    static const BYTE load[] = { 0x55, 0x8b,0xec, 0x83,0xe4,0xf8 };
    static const BYTE mark_set[] = { 0x51, 0x8b,0x4c,0x24,0x08, 0x8b,0x41,0x10 };
    if (!yo3_detour(0x465210, load, sizeof load, (void *)card_tags_load, (void **)&card_tags_load_original)
        || !yo3_detour(0x465040, mark_set, sizeof mark_set, (void *)card_tags_mark_set, (void **)&card_tags_mark_set_original)) {
        starter_log("[YO3 MOD] card tags: Edit Deck's tag code is not the expected code; it keeps the game's own tags\r\n");
        return;
    }
    card_tags_invoke_next = yo3_invoke_after;
    yo3_invoke_after = card_tags_after_invoke;
    /* Filter by Tag: without its test a byte of ours would be read as an index past the game's six flags, so the
     * server's tags stay out of the trunk unless it is patched. */
    static const BYTE test[] = { 0x83,0x3c,0x87,0x01, 0x74,0x23 };
    static const BYTE search[] = { 0x55, 0x8b,0xec, 0x83,0xe4,0xf8 };
    static const BYTE cancel[] = { 0x8b,0x4c,0x24,0x04, 0x8b,0x41,0x10 };
    static const BYTE translate[] = { 0x55, 0x8b,0xec, 0x83,0xe4,0xf8 };
    card_tags_back[0] = game_address(0x417f03);
    card_tags_back[1] = game_address(0x417ee0);
    if (!yo3_detour(0x467900, search, sizeof search, (void *)card_tags_search, (void **)&card_tags_search_original)
        || !yo3_detour(0x4687d0, cancel, sizeof cancel, (void *)card_tags_cancel, (void **)&card_tags_cancel_original)
        || !yo3_detour(0x406740, translate, sizeof translate, (void *)card_tags_translate, (void **)&card_tags_translate_original)
        || !nt_patch(0x417eda, test, sizeof test, card_tags_filter_test)) {
        starter_log("[YO3 MOD] card tags: Filter by Tag is not the expected code; Edit Deck keeps the game's own tags\r\n");
        card_tags_disabled = 1;
        return;
    }
    nt_help_text_next = card_tags_help_text;
    /* The deck's cards (pills, right-click) and the card text's line need the deck editor's CardSelect and the trunk's
     * destructor; without them Edit Deck keeps the tags in the trunk alone. */
    static const BYTE select[] = { 0x8b,0x4c,0x24,0x04, 0x8b,0x41,0x10, 0x53, 0x56 };
    void **slot = (void **)game_address(0x7a6074);
    DWORD previous, ignored;
    if (*slot != game_address(0x463250) || !VirtualProtect(slot, sizeof *slot, PAGE_READWRITE, &previous)) {
        starter_log("[YO3 MOD] card tags: the trunk's destructor is not the expected one; the deck's cards show no tags\r\n");
        return;
    }
    card_tags_gone_original = *slot;
    *slot = (void *)card_tags_gone;
    VirtualProtect(slot, sizeof *slot, previous, &ignored);
    if (!yo3_detour(0x4414c0, select, sizeof select, (void *)card_tags_deck_select, (void **)&card_tags_deck_select_original))
        starter_log("[YO3 MOD] card tags: the deck editor's CardSelect is not the expected code; the deck's cards show no tags\r\n");
}
#endif
