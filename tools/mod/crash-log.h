#ifndef YO3_CRASH_LOG_H
#define YO3_CRASH_LOG_H
/* Where a game that dies was: the log gets the reason and the game's own return addresses on the stack, as the addresses
 * the docs and Ghidra use (preferred base 0x400000). A report said only "exit code 0x00000003" before (#151, #152).
 *   - an exception that ends the game (access violation, breakpoint, heap, stack...): a vectored handler, first chance. One
 *     something catches after all is logged too, so a line here is only a crash if the game ended after it; eight at most.
 *   - a C++ exception nobody catches, abort and a pure virtual call end in MSVCR90's abort: its SIGABRT handler. The last
 *     C++ exception thrown (its type and where) is remembered by the vectored handler and named there.
 *   - MSVCR90's invalid parameter (a std::vector or string index out of range: _invalid_parameter_noinfo) ends the process
 *     without any exception: its handler logs, then ends the game as Windows would.
 * It changes nothing else: every exception goes on to the game, and the process still ends. */
#include <windows.h>
#include "crash-log-logic.h"
#include "game-image.h"

static void mod_log(const char *format, ...);

#define CRASH_FRAMES 24
#define CRASH_WORDS 4096
static const BYTE *crash_code; static size_t crash_code_size; static DWORD crash_code_rva;
static volatile LONG crash_lines, crash_busy;
static struct { DWORD thread; char type[96]; uint32_t frames[CRASH_FRAMES]; size_t count; } crash_throw;
static void (__cdecl *crash_parameter_before)(const wchar_t *, const wchar_t *, const wchar_t *, unsigned, uintptr_t);

/* How many words from `from` upwards are readable (this thread's own stack), at most CRASH_WORDS. */
static size_t crash_words(const void *from) {
    MEMORY_BASIC_INFORMATION m;
    if (!VirtualQuery(from, &m, sizeof m) || m.State != MEM_COMMIT || (m.Protect & (PAGE_NOACCESS | PAGE_GUARD))) return 0;
    size_t n = (size_t)((const BYTE *)m.BaseAddress + m.RegionSize - (const BYTE *)from) / 4;
    return n < CRASH_WORDS ? n : CRASH_WORDS;
}
static size_t crash_stack(const void *from, uint32_t *out) {
    from = (const void *)((uintptr_t)from & ~(uintptr_t)3);
    return crash_code ? yo3_crash_backtrace(from, crash_words(from), crash_code, (uint32_t)(uintptr_t)crash_code, crash_code_size,
                                            0x400000u + crash_code_rva, out, CRASH_FRAMES) : 0;
}
/* `0x43fc60` in the game, `d3d9.dll+0x1234` elsewhere. */
static void crash_place(const void *address, char *out, size_t size) {
    MEMORY_BASIC_INFORMATION m; char path[MAX_PATH] = "";
    if (!VirtualQuery(address, &m, sizeof m) || m.Type != MEM_IMAGE || !GetModuleFileNameA(m.AllocationBase, path, sizeof path)) {
        snprintf(out, size, "0x%08lx (no module)", (unsigned long)(uintptr_t)address); return;
    }
    unsigned long at = (unsigned long)((uintptr_t)address - (uintptr_t)m.AllocationBase);
    const char *name = strrchr(path, '\\'); name = name ? name + 1 : path;
    if ((uintptr_t)m.AllocationBase == yo3_game_image_base) snprintf(out, size, "0x%06lx", 0x400000 + at);
    else snprintf(out, size, "%s+0x%lx", name, at);
}
static void crash_report(const char *reason, const uint32_t *frames, size_t count) {
    char list[CRASH_FRAMES * 9 + 1]; yo3_crash_format(frames, count, list, sizeof list);
    mod_log("[YO3 MOD] crash: %s; game calls, nearest first: %s", reason, count ? list : "(none found)");
}

static LONG CALLBACK crash_exception(EXCEPTION_POINTERS *e) {
    const EXCEPTION_RECORD *r = e->ExceptionRecord;
    int thrown = r->ExceptionCode == YO3_CXX_THROW && r->NumberParameters >= 3;
    if (!thrown && !yo3_crash_code(r->ExceptionCode)) return EXCEPTION_CONTINUE_SEARCH;
    if (InterlockedCompareExchange(&crash_busy, 1, 0)) return EXCEPTION_CONTINUE_SEARCH; /* one at a time, never itself */
    if (thrown) {
        crash_throw.thread = GetCurrentThreadId(); strcpy(crash_throw.type, "unknown type");
        const DWORD *info = (const DWORD *)r->ExceptionInformation[2];     /* ThrowInfo: +0xC CatchableTypeArray */
        if (info && info[3]) {
            const DWORD *types = (const DWORD *)(uintptr_t)info[3];        /* {count, CatchableType *...}; +4 the TypeDescriptor */
            if (types[0]) yo3_crash_type((const char *)(uintptr_t)(((const DWORD *)(uintptr_t)types[1])[1] + 8), crash_throw.type, sizeof crash_throw.type);
        }
        crash_throw.count = crash_stack((const void *)(uintptr_t)e->ContextRecord->Esp, crash_throw.frames);
    } else if (InterlockedIncrement(&crash_lines) <= 8) {
        static char place[160], reason[256]; static uint32_t frames[CRASH_FRAMES]; /* a stack overflow leaves little stack */
        crash_place(r->ExceptionAddress, place, sizeof place);
        int n = snprintf(reason, sizeof reason, "exception 0x%08lx at %s", (unsigned long)r->ExceptionCode, place);
        if (r->ExceptionCode == EXCEPTION_ACCESS_VIOLATION && r->NumberParameters >= 2)
            snprintf(reason + n, sizeof reason - (size_t)n, " %s 0x%08lx", r->ExceptionInformation[0] == 1 ? "writing" : r->ExceptionInformation[0] ? "running" : "reading",
                     (unsigned long)r->ExceptionInformation[1]);
        crash_report(reason, frames, crash_stack((const void *)(uintptr_t)e->ContextRecord->Esp, frames));
    }
    InterlockedExchange(&crash_busy, 0);
    return EXCEPTION_CONTINUE_SEARCH;
}

static void __cdecl crash_abort(int signal) {
    (void)signal; uint32_t frames[CRASH_FRAMES];
    if (crash_throw.thread == GetCurrentThreadId()) {
        char reason[160]; snprintf(reason, sizeof reason, "the last C++ exception thrown was %s", crash_throw.type);
        crash_report(reason, crash_throw.frames, crash_throw.count);
    }
    crash_report("the game aborted (exit code 3)", frames, crash_stack(__builtin_frame_address(0), frames));
}

static void __cdecl crash_parameter(const wchar_t *expression, const wchar_t *function, const wchar_t *file, unsigned line, uintptr_t unused) {
    uint32_t frames[CRASH_FRAMES]; size_t count = crash_stack(__builtin_frame_address(0), frames);
    crash_report("a value out of range (MSVCR90's invalid parameter)", frames, count);
    if (crash_parameter_before) { crash_parameter_before(expression, function, file, line, unused); return; }
    RaiseException(0xC0000417u /* STATUS_INVALID_CRUNTIME_PARAMETER */, EXCEPTION_NONCONTINUABLE, 0, NULL);
}

/* From Yo3ModReady, outside the loader lock and before the game runs. Never a reason to refuse the game. */
static void crash_log_ready(void) {
    BYTE *base = (BYTE *)yo3_game_image_base;
    IMAGE_NT_HEADERS32 *nt = (IMAGE_NT_HEADERS32 *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    if (nt->OptionalHeader.SizeOfImage < 0x42e000) return; /* contract fixtures: no game to look at */
    IMAGE_SECTION_HEADER *text = IMAGE_FIRST_SECTION(nt);
    crash_code = base + text->VirtualAddress; crash_code_size = text->Misc.VirtualSize; crash_code_rva = text->VirtualAddress;
    AddVectoredExceptionHandler(1, crash_exception);
    HMODULE crt = GetModuleHandleA("msvcr90.dll"); /* the game's; the DLL's own CRT is another */
    void *(__cdecl *on_signal)(int, void (__cdecl *)(int)) = crt ? (void *)GetProcAddress(crt, "signal") : NULL;
    void *(__cdecl *on_parameter)(void *) = crt ? (void *)GetProcAddress(crt, "_set_invalid_parameter_handler") : NULL;
    if (on_signal) on_signal(22 /* SIGABRT */, crash_abort);
    if (on_parameter) crash_parameter_before = on_parameter((void *)crash_parameter);
    if (!on_signal || !on_parameter) mod_log("[YO3 MOD] crash: MSVCR90's handlers are missing; an abort goes unexplained");
}
#endif
