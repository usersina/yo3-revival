/* Revival connection mod (32-bit). Verified runtime hooks; the original game executable and files stay unchanged.
 * Only loopback endpoints owned by this launch are allowed. Account credentials remain in the Rust TLS launcher.
 */
#include <winsock2.h>
#include <windows.h>
#include <wininet.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "metadata.h"
#include "game-image.h"
#include "survey.h"
#include <stdarg.h>

/* One line on the game's log (the helper keeps the DLL's standard error): what a player's report shows. */
static void mod_log(const char *format, ...) {
    char line[512]; va_list args; va_start(args, format);
    int n = vsnprintf(line, sizeof line - 2, format, args); va_end(args);
    if (n < 0) return;
    if ((size_t)n > sizeof line - 3) n = sizeof line - 3;
    memcpy(line + n, "\r\n", 3);
    DWORD written; WriteFile(GetStdHandle(STD_ERROR_HANDLE), line, (DWORD)strlen(line), &written, NULL);
}

__declspec(dllexport) const Yo3ModMetadata Yo3ModInfo __attribute__((section(".yo3"), used)) = {
    {'Y','O','3','M','O','D','0','2'}, YO3_MOD_ABI, YO3_BUILD_VERSION, YO3_BUILD_COMMIT
};
static int mod_ready;
static void diagnostics_ready(void); /* diagnostics.h */
static void crash_log_ready(void); /* crash-log.h */
static LONG reported_ready;
__declspec(dllexport) DWORD WINAPI Yo3ModReady(void *unused) {
    (void)unused;
    if (mod_ready && InterlockedCompareExchange(&reported_ready, 1, 0) == 0) {
        const char message[] = "[YO3 MOD] " YO3_BUILD_VERSION " interface ready; network hooks installed\r\n";
        DWORD written; WriteFile(GetStdHandle(STD_ERROR_HANDLE), message, sizeof message - 1, &written, NULL);
        /* The PC's language settings: a game from 2010 reads text and paths in the ANSI code page (a Chinese Windows is
         * 936), and its Flash screens draw with the system's fonts (#108). */
        mod_log("[YO3 MOD] system: ANSI code page %u, OEM code page %u, UI language 0x%04x, user locale 0x%04lx",
                GetACP(), GetOEMCP(), (unsigned)GetUserDefaultUILanguage(), (unsigned long)GetUserDefaultLCID());
        survey_run(); /* what else runs in the game (#68): outside DllMain, before the game does */
        diagnostics_ready(); /* the game's trace unbuffered, its default language and font (#108) */
        crash_log_ready(); /* where the game was when it dies (#152) */
    }
    return mod_ready ? YO3_MOD_ABI : 0;
}

static DWORD (WINAPI *profile_string)(LPCSTR,LPCSTR,LPCSTR,LPSTR,DWORD,LPCSTR);
static UINT (WINAPI *profile_int)(LPCSTR,LPCSTR,INT,LPCSTR);
static int (WSAAPI *socket_connect)(SOCKET,const struct sockaddr *,int);
static int (WSAAPI *socket_send)(SOCKET,const char *,int,int);
static int (WSAAPI *socket_close)(SOCKET);
static HINTERNET (WINAPI *open_url)(HINTERNET,LPCSTR,LPCSTR,DWORD,DWORD,DWORD_PTR);
static unsigned short gate_port, front_port, duel_port, http_port;
static unsigned char cookie[32];
static char cookie_hex[65];
static CRITICAL_SECTION guard;
static struct { SOCKET socket; unsigned sent; unsigned short port; } connections[64];

static unsigned short port_from(const char *name) {
    char text[16], *end;
    DWORD n = GetEnvironmentVariableA(name, text, sizeof text);
    if (!n || n >= sizeof text) return 0;
    unsigned long port = strtoul(text, &end, 10);
    return !*end && port > 0 && port <= 65535 ? (unsigned short)port : 0;
}

static int hex_digit(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    return -1;
}

static int override(const char *section, const char *key, char *out, size_t size) {
    if (!section || !key || _stricmp(section, "Yo3")) return 0;
    if (!_stricmp(key, "GateServerAddress")) snprintf(out, size, "127.0.0.1");
    else if (!_stricmp(key, "GateServerPort")) snprintf(out, size, "%u", gate_port);
    else {
        const char *path;
        if (!_stricmp(key, "PatchUpdateUrl")) path = "yo3/";
        else if (!_stricmp(key, "PatchDataUrl")) path = "ygoda/patch/";
        else if (!_stricmp(key, "InfoURL")) path = "app/";
        else return 0;
        snprintf(out, size, "http://127.0.0.1:%u/session/%s/%s", http_port, cookie_hex, path);
    }
    return 1;
}

static DWORD WINAPI hooked_string(LPCSTR section, LPCSTR key, LPCSTR fallback, LPSTR out, DWORD size, LPCSTR file) {
    char value[256];
    if (!out || !size || !override(section, key, value, sizeof value))
        return profile_string(section, key, fallback, out, size, file);
    size_t n = strlen(value); if (n >= size) n = size - 1;
    memcpy(out, value, n); out[n] = 0;
    return (DWORD)n;
}

static UINT WINAPI hooked_int(LPCSTR section, LPCSTR key, INT fallback, LPCSTR file) {
    char value[256];
    if (override(section, key, value, sizeof value)) return (UINT)strtoul(value, NULL, 10);
    return profile_int(section, key, fallback, file);
}

/* The game's web requests through the launcher, the first few logged before and after (#108): the update check, the first
 * of them, that never returns shows as an asked request without its answer. */
static HINTERNET open_logged(HINTERNET internet, const char *url, const char *shown, LPCSTR headers, DWORD count, DWORD flags,
                             DWORD_PTR context) {
    static LONG asked;
    int logged = InterlockedIncrement(&asked) <= 8;
    if (logged) mod_log("[YO3 MOD] web request: %s, asked of the launcher", shown);
    HINTERNET opened = open_url(internet, url, headers, count, flags, context);
    if (logged) {
        DWORD error = opened ? 0 : GetLastError();
        if (opened) mod_log("[YO3 MOD] web request: %s, answered", shown);
        else mod_log("[YO3 MOD] web request: %s, failed (WinINet error %lu)", shown, (unsigned long)error);
        SetLastError(error);
    }
    return opened;
}

static HINTERNET WINAPI hooked_url(HINTERNET internet, LPCSTR url, LPCSTR headers, DWORD count, DWORD flags, DWORD_PTR context) {
    char prefix[128], replacement[4096];
    snprintf(prefix, sizeof prefix, "http://127.0.0.1:%u/session/%s/", http_port, cookie_hex);
    /* Already the launcher's (the update check, from the INI's PatchUpdateUrl): logged without the launch's cookie. */
    if (url && !strncmp(url, prefix, strlen(prefix))) return open_logged(internet, url, url + strlen(prefix), headers, count, flags, context);
    const char *authority = url ? strstr(url, "://") : NULL;
    const char *path = authority ? strchr(authority + 3, '/') : NULL;
    if (!path || strlen(path) > 3000) { SetLastError(ERROR_ACCESS_DENIED); return NULL; }
    if (strstr(path, "/yo3.idx")) path = "/yo3/yo3.idx";
    snprintf(replacement, sizeof replacement, "%s%s", prefix, path + 1);
    return open_logged(internet, replacement, path + 1, headers, count, flags, context);
}

static void login_before_front(void);
static int WSAAPI hooked_connect(SOCKET socket, const struct sockaddr *to, int size) {
    if (!to || size < (int)sizeof(struct sockaddr_in) || to->sa_family != AF_INET) {
        WSASetLastError(WSAEACCES); return SOCKET_ERROR;
    }
    const struct sockaddr_in *address = (const struct sockaddr_in *)to;
    unsigned short port = ntohs(address->sin_port);
    if (address->sin_addr.s_addr != htonl(INADDR_LOOPBACK) || (port != gate_port && port != front_port && port != duel_port)) {
        WSASetLastError(WSAEACCES); return SOCKET_ERROR;
    }
    EnterCriticalSection(&guard);
    unsigned i;
    for (i = 0; i < 64; ++i) if (connections[i].socket == socket) break;
    if (i == 64) for (i = 0; i < 64; ++i) if (connections[i].socket == INVALID_SOCKET) break;
    if (i == 64) { LeaveCriticalSection(&guard); WSASetLastError(WSAENOBUFS); return SOCKET_ERROR; }
    if (connections[i].socket != socket) { connections[i].socket = socket; connections[i].sent = 0; }
    connections[i].port = port;
    LeaveCriticalSection(&guard);
    /* The game takes a frame only once a peek sees all of it (recv_nonblock 0x535190; Microsoft: peeking for a whole
     * message "might never succeed", KB 192599). Room for its largest (its 1 MiB packet buffer) before it connects. */
    if (port != gate_port) { int room = 2 << 20; setsockopt(socket, SOL_SOCKET, SO_RCVBUF, (const char *)&room, sizeof room); }
    if (port == front_port) login_before_front();
    return socket_connect(socket, to, size);
}

static int WSAAPI hooked_send(SOCKET socket, const char *data, int length, int flags) {
    EnterCriticalSection(&guard);
    unsigned i;
    for (i = 0; i < 64; ++i) if (connections[i].socket == socket) break;
    if (i == 64) { LeaveCriticalSection(&guard); WSASetLastError(WSAEACCES); return SOCKET_ERROR; }
    while (connections[i].sent < sizeof cookie) {
        int n = socket_send(socket, (const char *)cookie + connections[i].sent, sizeof cookie - connections[i].sent, 0);
        if (n <= 0) {
            int error = n < 0 ? WSAGetLastError() : WSAECONNRESET;
            LeaveCriticalSection(&guard); WSASetLastError(error); return SOCKET_ERROR;
        }
        connections[i].sent += (unsigned)n;
    }
    LeaveCriticalSection(&guard);
    /* The client sees only its own bytes/count. A partial/would-block cookie send is retried before any game byte. */
    return socket_send(socket, data, length, flags);
}

static void close_report(SOCKET socket, unsigned short port);
static int WSAAPI hooked_close(SOCKET socket) {
    unsigned short port = 0;
    EnterCriticalSection(&guard);
    for (unsigned i = 0; i < 64; ++i) if (connections[i].socket == socket) { port = connections[i].port; connections[i].socket = INVALID_SOCKET; }
    LeaveCriticalSection(&guard);
    if (port && port != gate_port) close_report(socket, port);
    return socket_close(socket);
}

/* #65: who closed the game's front or duel connection. One line on standard error (the game's session log): the
 * connection, the bytes the game left unread (a reply it never took), the last socket error and the game code that
 * called closesocket, as addresses at the executable's preferred base (0x400000), so they match the docs. */
static void close_report(SOCKET socket, unsigned short port) {
    int error = WSAGetLastError();
    u_long unread = 0; ioctlsocket(socket, FIONREAD, &unread);
    char line[320]; int at = snprintf(line, sizeof line, "[YO3 MOD] The game closed its %s connection: %lu bytes unread, last socket error %d; called from",
        port == front_port ? "front" : "duel", (unsigned long)unread, error);
    /* The game is built without frame pointers, so its callers are found by scanning this thread's stack for return
     * addresses into its code: values just after a call instruction (E8 rel32, FF /2 through a register or memory). */
    IMAGE_NT_HEADERS32 *nt = (IMAGE_NT_HEADERS32 *)(yo3_game_image_base + ((IMAGE_DOS_HEADER *)yo3_game_image_base)->e_lfanew);
    uintptr_t code = yo3_game_image_base + nt->OptionalHeader.BaseOfCode, code_end = code + nt->OptionalHeader.SizeOfCode;
    NT_TIB *tib = (NT_TIB *)NtCurrentTeb();
    const uintptr_t *slot = (const uintptr_t *)__builtin_frame_address(0), *top = (const uintptr_t *)tib->StackBase;
    unsigned shown = 0;
    for (unsigned looked = 0; slot < top && looked < 1024 && shown < 6 && at < (int)sizeof line - 16; ++slot, ++looked) {
        uintptr_t a = *slot;
        if (a < code + 8 || a >= code_end) continue;
        const BYTE *b = (const BYTE *)a;
        int call = b[-5] == 0xE8 || (b[-2] == 0xFF && (b[-1] & 0x38) == 0x10) || (b[-3] == 0xFF && (b[-2] & 0x38) == 0x10)
            || (b[-6] == 0xFF && (b[-5] & 0x38) == 0x10);
        if (!call) continue;
        at += snprintf(line + at, sizeof line - at, " 0x%06lx", (unsigned long)(a - yo3_game_image_base + 0x400000u)); ++shown;
    }
    if (!shown) at += snprintf(line + at, sizeof line - at, " (no game frames)");
    at += snprintf(line + at, sizeof line - at, "\r\n");
    DWORD written; WriteFile(GetStdHandle(STD_ERROR_HANDLE), line, (DWORD)at, &written, NULL);
    WSASetLastError(error);
}

#include "hooks.h"
#include "starter.h"
#include "login-form.h"
#include "login.h"
#include "duel-observer.h"
#include "deck-upload.h"
#include "netlog.h"
#include "resolution.h"
#include "documents.h"
#include <stdarg.h>
#include "duel-numbers.h"
#include "ui-probe.h"
#include "deck-reasons.h"
#include "dialog-text.h"
#include "tag-duel.h"
#include "tag-slide.h"
#include "duel-thinking.h"
#include "hand-roulette.h"
#include "say.h"
#include "npc-chat.h"
#include "tag-hall.h"
#include "duel-end.h"
#include "card-tags.h"
#include "present-send.h"
#include "deck-desk.h"
#include "delete-name.h"
#include "card-places.h"
#include "destiny-draw.h"
#include "usable-lights.h"
#include "attack-swords.h"
#include "seen-cards.h"
#include "npc-duel-log.h"
#include "rental-return.h"
#include "web-links.h"
#include "card-search.h"
#include "card-profile.h"
#include "card-rows.h"
#include "signout.h"
#include "chat-filter.h"
#include "teardown.h"
#include "diagnostics.h"
#include "crash-log.h"
#include "player-select.h"
#include "language.h"
#include "kept.h"

/* The automatic loader delegates the API call that triggered initialization here once, outside DllMain. */
__declspec(dllexport) void *WINAPI Yo3ModApi(unsigned id) {
    if (!mod_ready) return NULL;
    switch (id) {
        case YO3_API_STRING: return (void *)hooked_string;
        case YO3_API_INT: return (void *)hooked_int;
        case YO3_API_URL: return (void *)hooked_url;
        case YO3_API_CONNECT: return (void *)hooked_connect;
        default: return NULL;
    }
}

static BOOL mod_failure(const char *message) {
    DWORD written; WriteFile(GetStdHandle(STD_ERROR_HANDLE), message, (DWORD)strlen(message), &written, NULL);
    return FALSE;
}

BOOL WINAPI DllMain(HINSTANCE dll, DWORD reason, LPVOID reserved) {
    (void)reserved;
    if (reason != DLL_PROCESS_ATTACH) return TRUE;
    DisableThreadLibraryCalls(dll);
    yo3_game_image_base = (uintptr_t)GetModuleHandleA(NULL);
    gate_port = port_from("YO3_LOCAL_GATE"); front_port = port_from("YO3_LOCAL_FRONT");
    duel_port = port_from("YO3_LOCAL_DUEL"); http_port = port_from("YO3_LOCAL_HTTP");
    if (!gate_port || !front_port || !duel_port || !http_port ||
        GetEnvironmentVariableA("YO3_LOCAL_COOKIE", cookie_hex, sizeof cookie_hex) != 64)
        return mod_failure("stage=mod-environment: Private launch state is missing or invalid. Start through Revival.\r\n");
    for (unsigned i = 0; i < 32; ++i) {
        int a = hex_digit(cookie_hex[i * 2]), b = hex_digit(cookie_hex[i * 2 + 1]);
        if (a < 0 || b < 0) return mod_failure("stage=mod-environment: Private launch state is invalid. Start through Revival.\r\n");
        cookie[i] = (unsigned char)(a * 16 + b);
    }
    InitializeCriticalSection(&guard);
    for (unsigned i = 0; i < 64; ++i) connections[i].socket = INVALID_SOCKET;
    survey_self = dll; survey_scan_imports(); /* before our hooks: what is already redirected is not ours (#68) */
    /* Fail closed: the injector must terminate the suspended game if any import cannot be guarded. */
    if (!(hook("GetPrivateProfileStringA", (void *)hooked_string, (void **)&profile_string)
        && hook("GetPrivateProfileIntA", (void *)hooked_int, (void **)&profile_int)
        && hook("connect", (void *)hooked_connect, (void **)&socket_connect)
        && hook("send", (void *)hooked_send, (void **)&socket_send)
        && hook("closesocket", (void *)hooked_close, (void **)&socket_close)
        && hook("InternetOpenUrlA", (void *)hooked_url, (void **)&open_url)))
        return mod_failure("stage=mod-import-hooks: Game imports are unsupported. Validate the original v1.153 game and matching Revival files.\r\n");
    char image[96];
    int image_length = snprintf(image, sizeof image, "[YO3 MOD] Game image base=0x%08lx\r\n", (unsigned long)yo3_game_image_base);
    DWORD image_written; WriteFile(GetStdHandle(STD_ERROR_HANDLE), image, (DWORD)image_length, &image_written, NULL);
    if (!login_install()) return mod_failure("stage=mod-login-hook: Game login code is unsupported. Validate the original v1.153 executable.\r\n");
    if (!starter_install()) return mod_failure("stage=mod-starter-hook: Game deck code is unsupported. Validate the original v1.153 executable.\r\n");
    if (!duel_observer_install()) return mod_failure("stage=mod-duel-hook: Game duel code is unsupported. Validate the original v1.153 executable.\r\n");
    if (!deck_upload_install()) return mod_failure("stage=mod-deck-hook: Game deck editor code is unsupported. Validate the original v1.153 executable.\r\n");
    if (!card_search_install()) return mod_failure("stage=mod-card-search: Game card search code is unsupported. Validate the original v1.153 executable.\r\n");
    if (!card_profile_install()) return mod_failure("stage=mod-card-profile: Game card data code is unsupported. Validate the original v1.153 executable.\r\n");
    if (!card_rows_install()) return mod_failure("stage=mod-card-rows: Game card counting code is unsupported. Validate the original v1.153 executable.\r\n");
    if (!netlog_install()) return mod_failure("stage=mod-netlog: Game network code is unsupported. Validate the original v1.153 executable.\r\n");
    const char *resolution_error = resolution_install(); /* opt in (YO3_RESOLUTION): nothing installed when off */
    if (resolution_error) return mod_failure(resolution_error);
    if (!documents_install()) return mod_failure("stage=mod-documents: Game folder lookups are unsupported. Validate the original v1.153 executable.\r\n");
    if (!dialog_text_install()) return mod_failure("stage=mod-dialog-text: Game duel dialog code is unsupported. Validate the original v1.153 executable.\r\n");
    if (!npc_duel_log_install()) return mod_failure("stage=mod-duel-log: Game duel result code is unsupported. Validate the original v1.153 executable.\r\n");
    if (!rental_return_install()) return mod_failure("stage=mod-rental-return: Game rental record code is unsupported. Validate the original v1.153 executable.\r\n");
    if (!tag_hall_install()) return mod_failure("stage=mod-tag-hall: Game map code is unsupported. Validate the original v1.153 executable.\r\n");
    if (!teardown_install()) return mod_failure("stage=mod-teardown: Game exit code is unsupported. Validate the original v1.153 executable.\r\n");
    signout_install(); /* Delete Login Data signs direct start out; another build keeps its own */
    chat_lobby_install(); /* the chat joins the Lobby once per login; another build keeps its own chat */
    chat_filter_install(); /* the chat's word filter off; another build keeps its filter */
    web_links_install(); /* the old website links to the host's pages; a game without ShellExecuteA has none */
    duel_numbers_install(); /* an infinite ATK shows as "\u221e"; before the UI probe, which watches the Flash calls through it */
    language_install(); /* a language the game has no files for plays in English (#108); never a reason to refuse */
    delete_name_install(); /* Select Player's Delete asks for the name; in the same chain */
    present_install(); /* Send a Present in Player Information (#136); after tag_hall_install (the invoke chain) */
    card_tags_install(); /* Edit Deck's tags from the server, several a card; after tag_hall_install (the invoke chain) */
    desk_install(); /* Edit Deck's Import, Export and Problems, and one rule for deck names (#154); after card_tags_install */
    if (!usable_lights_install()) starter_log("[YO3 MOD] usable cards: the field code is not the expected one; piles light up only while a card is picked\r\n");
    if (!seen_cards_install()) starter_log("[YO3 MOD] seen cards: the card panel code is not the expected one; a Set card an effect shows stays a card back there\r\n");
    if (!pile_look_install()) starter_log("[YO3 MOD] pile look: the field code is not the expected one; piles open only while the game waits for the player\r\n");
    if (!duel_scene_end_install()) starter_log("[YO3 MOD] duel end: the scene code is not the expected one; a click as the next duel loads is not guarded\r\n");
    if (!chain_field_install()) starter_log("[YO3 MOD] chain on the field: the mouse code is not the expected one; the pointer moves to the first card\r\n");
    card_places_install(); /* the card list's cards labelled by where they are; after card_tags_install */
    card_text_more = card_tags_text;   /* the card text's line of the card's tags (card-profile.h's wrap) */
    card_table_seen = card_tags_table_seen;
    tag_slide_install(); /* tag duels' partner swap slides the cards (#97); another build swaps without it */
    player_select_install(); /* Select Player waits for a model before it closes, and logs its steps (#132); never a reason to refuse */
    diagnostics_install(); /* each Flash movie loaded and the game's error boxes in the log (#108); never a reason to refuse */
    kept_install(); /* what we remember of the game's objects goes when they do; never a reason to refuse */
    ui_probe_install(); /* debugging aid, off unless YO3_UI_PROBE is set; never a reason to refuse the game */
    /* After the probe, which watches the same text lookup. */
    if (!deck_reasons_install()) starter_log("[YO3 MOD] deck reasons: the text or banlist code is not the expected one; \"no valid Decks\" keeps its own words\r\n");
    mod_ready = 1;
    return mod_ready;
}
