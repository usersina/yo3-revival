#ifndef YO3_TAG_LOBBY_WIRE_H
#define YO3_TAG_LOBBY_WIRE_H
/* The tag duel lobby's words (#97): REVIVAL_TAG messages {tag} on the front connection, both ways
 * (crates/yo3-server/src/front/tag_lobby.rs says them all). The server tells whenever something changes, on the dispatch
 * thread and whatever screen is up, so what it told waits here until the map's movie asks for it (tag-lobby.h): the
 * newest of each kind, as each `room` or `list` is whole. Uses starter.h's helpers and banlist.h's request. */
#define YO3_REVIVAL_TAG 0x7a19u
enum { TAG_NEWS_ROOM, TAG_NEWS_INVITE, TAG_NEWS_LIST, TAG_NEWS_NOTE, TAG_NEWS_OUT, TAG_NEWS_KINDS };
static struct { char text[32768]; int fresh; } tag_news[TAG_NEWS_KINDS];
static unsigned tag_open_tables;      /* the Duel Menu's count (0x17FD tag_open) */

/* The kind of what was told, by its first word; -1 for one this version doesn't know. */
static int tag_news_kind(const char *text) {
    static const struct { const char *word; int kind; } words[]={{"room",TAG_NEWS_ROOM},{"none",TAG_NEWS_ROOM},{"invite",TAG_NEWS_INVITE},
        {"noinvite",TAG_NEWS_INVITE},{"list",TAG_NEWS_LIST},{"note",TAG_NEWS_NOTE},{"out",TAG_NEWS_OUT}};
    size_t n=strcspn(text,"|\n");
    for(unsigned i=0;i<sizeof words/sizeof *words;++i) if(strlen(words[i].word)==n && !memcmp(words[i].word,text,n)) return words[i].kind;
    return -1;
}
static void tag_lobby_reply(void *message) {
    static char text[sizeof tag_news[0].text];
    void *map=game_get(message,0x68);
    unsigned id=game_uint(game_field(map,"request"));
    if(id==0x17fd) tag_open_tables=game_uint(game_field(map,"tag_open"));
    if(id!=YO3_REVIVAL_TAG || !game_text(map,"tag",text,sizeof text)) return;
    int kind=tag_news_kind(text);
    if(kind<0) return;
    memcpy(tag_news[kind].text,text,strlen(text)+1);
    tag_news[kind].fresh=1;
}
static int tag_lobby_ask(const char *words) { return revival_request(YO3_REVIVAL_TAG,"tag",0,words); }
#endif
