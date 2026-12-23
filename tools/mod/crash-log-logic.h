#ifndef YO3_CRASH_LOG_LOGIC_H
#define YO3_CRASH_LOG_LOGIC_H
/* The pure parts of crash-log.h: which exceptions end a game, which stack words are return addresses into the game's
 * code, and the C++ type name an MSVC throw carries. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define YO3_CXX_THROW 0xE06D7363u /* MSVC's C++ exception: parameters {magic, object, ThrowInfo} */

/* An exception that ends the game unless something catches it. Not the ones Windows and drivers use as messages
 * (OutputDebugString 0x40010006, a thread's name 0x406D1388, RPC's 0x6BA…), nor a guard page being touched. */
static int yo3_crash_code(uint32_t code) {
    if (code == 0x80000003u) return 1; /* a breakpoint: with no debugger, the end */
    return (code >> 28) == 0xC;        /* STATUS_…: access violation, illegal instruction, stack overflow, heap, CRT parameter */
}

/* Whether `at` in `code` (`size` bytes) follows a call instruction, so a stack word pointing there is a return address:
 * E8 rel32, or FF /2 in its 2, 3, 4, 6 and 7 byte forms. */
static int yo3_crash_after_call(const uint8_t *code, size_t size, size_t at) {
    if (at < 7 || at >= size) return 0;
    if (code[at - 5] == 0xE8) return 1;
    static const uint8_t forms[] = {2, 3, 4, 6, 7};
    for (size_t i = 0; i < sizeof forms; ++i) {
        const uint8_t *call = code + at - forms[i];
        if (call[0] != 0xFF || ((call[1] >> 3) & 7) != 2) continue;
        uint8_t mod = call[1] >> 6, rm = call[1] & 7; size_t length = 2;
        if (mod != 3 && rm == 4) ++length;                                /* a SIB byte */
        if (mod == 1) length += 1; else if (mod == 2) length += 4;
        else if (mod == 0 && (rm == 5 || (rm == 4 && (call[2] & 7) == 5))) length += 4;
        if (length == forms[i]) return 1;
    }
    return 0;
}

/* The return addresses among `words` (nearest first) that point into the code at `start` (`size` bytes), written into
 * `out` as addresses of the image at its preferred base (`preferred` is `start` there). How many were found. */
static size_t yo3_crash_backtrace(const uint32_t *words, size_t count, const uint8_t *code, uint32_t start, size_t size,
                                  uint32_t preferred, uint32_t *out, size_t room) {
    size_t n = 0;
    for (size_t i = 0; i < count && n < room; ++i) {
        uint32_t at = words[i] - start;
        if (words[i] < start || at >= size || !yo3_crash_after_call(code, size, at)) continue;
        out[n++] = preferred + at;
    }
    return n;
}

static void yo3_crash_format(const uint32_t *addresses, size_t count, char *out, size_t size) {
    size_t used = 0; if (size) out[0] = 0;
    for (size_t i = 0; i < count; ++i) {
        int n = snprintf(out + used, size - used, "%s0x%06x", i ? " " : "", (unsigned)addresses[i]);
        if (n < 0 || (size_t)n >= size - used) { out[used] = 0; return; }
        used += (size_t)n;
    }
}

/* An MSVC type descriptor's name (".?AVbad_alloc@std@@") made readable enough: "bad_alloc@std". Always ends. */
static void yo3_crash_type(const char *decorated, char *out, size_t size) {
    size_t n = 0;
    if (!strncmp(decorated, ".?A", 3) && decorated[3]) decorated += 4;
    while (n + 1 < size && decorated[n] >= 0x20 && decorated[n] < 0x7f) { out[n] = decorated[n]; ++n; }
    if (size) out[n] = 0;
    while (n && out[n - 1] == '@') out[--n] = 0;
}
#endif
