#ifndef YO3_CHAT_FILTER_H
#define YO3_CHAT_FILTER_H
/* The chat's word filter, off. The game stars out every word of four lists compiled into it (the counts at 0x792550,
 * the wide-string tables at 0x7FAC90) wherever it appears in a line, even inside other words: 0x434A10 (cdecl, the line
 * as a wide string) is called on what a player sends (ChatWindow's send, 0x439EA1) and on the lines it shows (0x437DF0,
 * and four more callers), and returns whether it starred anything. "Blue-Eyes White Dragon" went out as "Blue-Eyes White
 * ****on" ("DRAG" is listed). Its first instruction becomes `xor eax,eax; ret`: nothing starred. The host's moderators keep
 * the server's own tools (mute, report). Another build of the game keeps its filter: nothing is patched. */
#define YO3_CHAT_FILTER 0x434A10u

static void chat_filter_install(void) {
    /* sub esp,0x10; cmp byte ptr [abs32],0: the address after 80 3D moves with the image, so only the opcodes are checked */
    static const BYTE expected[5] = {0x83, 0xEC, 0x10, 0x80, 0x3D};
    static const BYTE off[3] = {0x31, 0xC0, 0xC3};
    BYTE *base = (BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS32 *nt = (IMAGE_NT_HEADERS32 *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if (nt->OptionalHeader.SizeOfImage < YO3_CHAT_FILTER - 0x400000u + 0x100u) return;
    BYTE *at = game_address(YO3_CHAT_FILTER);
    if (memcmp(at, expected, sizeof expected)) return;
    DWORD previous;
    if (!VirtualProtect(at, sizeof off, PAGE_EXECUTE_READWRITE, &previous)) return;
    memcpy(at, off, sizeof off);
    VirtualProtect(at, sizeof off, previous, &previous);
    FlushInstructionCache(GetCurrentProcess(), at, sizeof off);
    starter_log("[YO3 MOD] Chat: the word filter is off.\r\n");
}
#endif
