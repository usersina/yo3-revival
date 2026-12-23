#ifndef YO3_CARD_ROWS_LOGIC_H
#define YO3_CARD_ROWS_LOGIC_H
/* The patches of card-rows.h as data: what each site holds and what replaces it. */
#include <stdint.h>
#include <string.h>

#define YO3_ROWS 0x10000u            /* a card row is 16 bits wide: no row is past these tables */
#define YO3_ROWS_COUNTS (0x18u + YO3_ROWS * 2u) /* the counting object with a word per row (0x4018 for 0x2000 rows) */

/* What the four bytes at `at` become. */
enum { YO3_ROWS_VALUE, YO3_ROWS_DECK_ZERO, YO3_ROWS_DECK_COUNT, YO3_ROWS_TRUNK_START, YO3_ROWS_TRUNK_COUNTS, YO3_ROWS_TRUNK_NEW };
typedef struct {
    uint32_t address;
    uint8_t n, was[11], now[11], at, what; /* DECK_ZERO, DECK_COUNT, TRUNK_START: a call's distance to that stub */
    uint32_t value;                        /* VALUE: the bytes themselves; TRUNK_*: added to the table's address */
} Yo3RowsSite;

#define YO3_ROWS_CALL 0xe8, 0, 0, 0, 0
static const Yo3RowsSite yo3_rows_sites[] = {
    /* A deck read into the editor's lists (0x415310): the copies counted, a word per row in its own stack frame. */
    { 0x41536f, 11, { 0xb9,0x00,0x10,0x00,0x00, 0x8d,0x7c,0x24,0x54, 0xf3,0xab },
      { YO3_ROWS_CALL, 0x90,0x90,0x90,0x90,0x90,0x90 }, 1, YO3_ROWS_DECK_ZERO, 0 },
#define DECK_COUNT(address) { address, 10, { 0x66,0xff,0x44,0x7c,0x54, 0x0f,0xb7,0x44,0x7c,0x54 }, \
      { YO3_ROWS_CALL, 0x90,0x90,0x90,0x90,0x90 }, 1, YO3_ROWS_DECK_COUNT, 0 }
    DECK_COUNT(0x4153c2), DECK_COUNT(0x41543e), DECK_COUNT(0x4154ba),
#undef DECK_COUNT
    /* The previews' object, the lent cards counted by row from +0x16: `push 0x4018` before each new, and its zeroing. */
#define COUNTS(address) { address, 5, { 0x68,0x18,0x40,0x00,0x00 }, { 0x68 }, 1, YO3_ROWS_VALUE, YO3_ROWS_COUNTS }
    COUNTS(0x4222cc), COUNTS(0x43ecda), COUNTS(0x43ed45), COUNTS(0x448f9e), COUNTS(0x44ace3),
#undef COUNTS
    { 0x445f22, 5, { 0xb9,0x00,0x10,0x00,0x00 }, { 0xb9 }, 1, YO3_ROWS_VALUE, YO3_ROWS / 2 },
    /* The trunk (KabanSelect): its lent cards' words from +0x57A, zeroed as it is made (edi: the object, then the table). */
    { 0x4632e4, 6, { 0x81,0xc7,0x7c,0x05,0x00,0x00 }, { YO3_ROWS_CALL, 0x90 }, 1, YO3_ROWS_TRUNK_START, 0 },
    { 0x4632ea, 5, { 0xb9,0x00,0x10,0x00,0x00 }, { 0xb9 }, 1, YO3_ROWS_VALUE, YO3_ROWS / 2 },
    { 0x463545, 8, { 0x66,0xff,0x84,0x41,0x7a,0x05,0x00,0x00 }, { 0x66,0xff,0x04,0x45 }, 4, YO3_ROWS_TRUNK_COUNTS, 0 },
    { 0x46493e, 8, { 0x0f,0xb7,0x84,0x73,0x7a,0x05,0x00,0x00 }, { 0x0f,0xb7,0x04,0x75 }, 4, YO3_ROWS_TRUNK_COUNTS, 0 },
    /* Its "new" bytes from +0x657E, written from row 1 at +0x657F (`add ecx` becomes `mov ecx`). Out of the object, they
     * leave their place to the tag bytes before them (+0x457E), which then reach row 0x3FFF. */
    { 0x4652e3, 6, { 0x81,0xc1,0x7f,0x65,0x00,0x00 }, { 0xb9,0,0,0,0, 0x90 }, 1, YO3_ROWS_TRUNK_NEW, 1 },
    { 0x464ca1, 7, { 0x8a,0x9c,0x18,0x7e,0x65,0x00,0x00 }, { 0x8a,0x9c,0x20 }, 3, YO3_ROWS_TRUNK_NEW, 0 },
    { 0x465191, 8, { 0x0f,0xb6,0xac,0x2b,0x7e,0x65,0x00,0x00 }, { 0x0f,0xb6,0xac,0x25 }, 4, YO3_ROWS_TRUNK_NEW, 0 },
};
#define YO3_ROWS_SITES (sizeof yo3_rows_sites / sizeof *yo3_rows_sites)

/* The bytes `s` gets where it is loaded at `where`, for a stub or table at `target`. */
static void yo3_rows_bytes(const Yo3RowsSite *s, uint32_t where, uint32_t target, uint8_t *out) {
    uint32_t value = s->what == YO3_ROWS_VALUE ? s->value
        : s->what <= YO3_ROWS_TRUNK_START ? target - (where + s->at + 4) : target + s->value;
    memcpy(out, s->now, s->n);
    memcpy(out + s->at, &value, 4);
}
#endif
