/* crash-log-logic.h without the game: which exceptions count, which stack words are return addresses, the type names. */
#include <assert.h>
#include <stdio.h>
#include "crash-log-logic.h"

int main(void) {
    assert(yo3_crash_code(0xC0000005u) && yo3_crash_code(0x80000003u) && yo3_crash_code(0xC0000417u) && yo3_crash_code(0xC00000FDu));
    assert(!yo3_crash_code(0x40010006u) && !yo3_crash_code(0x406D1388u) && !yo3_crash_code(0x80000001u) && !yo3_crash_code(YO3_CXX_THROW));

    uint8_t code[128]; memset(code, 0x90, sizeof code);
    code[11] = 0xE8;                                              /* call rel32          returns to 16 */
    code[30] = 0xFF; code[31] = 0xD0;                             /* call eax            returns to 32 */
    code[45] = 0xFF; code[46] = 0x50; code[47] = 0x14;            /* call [eax+0x14]     returns to 48 */
    code[58] = 0xFF; code[59] = 0x15;                             /* call [0x........]   returns to 64 */
    code[76] = 0xFF; code[77] = 0x54; code[78] = 0x24; code[79] = 0x08; /* call [esp+8]  returns to 80 */
    code[94] = 0xFF; code[95] = 0xE0;                             /* jmp eax: not a call */
    assert(yo3_crash_after_call(code, sizeof code, 16) && yo3_crash_after_call(code, sizeof code, 32));
    assert(yo3_crash_after_call(code, sizeof code, 48) && yo3_crash_after_call(code, sizeof code, 64));
    assert(yo3_crash_after_call(code, sizeof code, 80));
    assert(!yo3_crash_after_call(code, sizeof code, 96) && !yo3_crash_after_call(code, sizeof code, 100));
    assert(!yo3_crash_after_call(code, sizeof code, 3) && !yo3_crash_after_call(code, sizeof code, sizeof code));

    /* The image moved (ASLR): the addresses come out as at the preferred base; other words are left out. */
    const uint32_t start = 0x00ce1000u, words[] = {7, start + 16, start + 17, 0xffffffffu, start + 64, start + 200, start + 32};
    uint32_t found[8]; char text[64];
    assert(yo3_crash_backtrace(words, 7, code, start, sizeof code, 0x401000u, found, 8) == 3);
    assert(found[0] == 0x401010u && found[1] == 0x401040u && found[2] == 0x401020u);
    assert(yo3_crash_backtrace(words, 7, code, start, sizeof code, 0x401000u, found, 2) == 2);
    yo3_crash_format(found, 2, text, sizeof text); assert(!strcmp(text, "0x401010 0x401040"));
    yo3_crash_format(found, 2, text, 12); assert(!strcmp(text, "0x401010"));
    yo3_crash_format(found, 0, text, sizeof text); assert(!*text);

    yo3_crash_type(".?AVbad_alloc@std@@", text, sizeof text); assert(!strcmp(text, "bad_alloc@std"));
    yo3_crash_type(".H", text, sizeof text); assert(!strcmp(text, ".H"));
    yo3_crash_type(".?AVout_of_range@std@@", text, 8); assert(!strcmp(text, "out_of_"));
    puts("PASS: a crash's code, backtrace and exception type");
    return 0;
}
