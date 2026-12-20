#ifndef YO3_CARD_PLACES_H
#define YO3_CARD_PLACES_H
/* Where each card of the duel's card list is, written over it: a choice from the hand and the Deck showed the cards with
 * nothing to tell which was which (Red-Eyes Fusion, 2026-12-16). Konami's server sent each card's place with the list
 * (command 0x3F1, kept in the engine at [0x82D2C0]+0x760, a word a card, the count at +0x2A8: the pop 0x522A50), but no
 * game code reads them. As the list's movie (dlg_cardlist.swf) gets its cards (DuelCardListDialog's getListInfo, whose
 * answer comes as `respond`), our movie (flash/card-places) goes into its dialog with the names to draw. The places are
 * cleared once read, so a list without any shows none. Never a reason to refuse the game. */
#include "card-places-logic.h"
#include "card-search-logic.h" /* the name search's placeholder words */

static const char *card_places_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("card-places", yo3_card_places_swf, sizeof yo3_card_places_swf, path, sizeof path, &tried);
}

static const char *chain_banner_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("chain-banner", yo3_chain_banner_swf, sizeof yo3_chain_banner_swf, path, sizeof path, &tried);
}
/* The banner of a chain answered on the field (chain_field.rs): the Ritual banner (dlg_ritual.swf, 0x4C6A50) told of no
 * stars at all, which no Ritual Summon does. Our movie cuts its empty star box away. */
static void chain_banner(void *movie, const char *name, const void *args, unsigned count) {
    double v;
    if (!name || strcmp(name, "call") || count < 2) return; /* FxDelegate's call: the method first */
    const char *method = yo3_gfx_string((const Yo3Gfx *)args);
    if (!method || strcmp(method, "setMaxStarNum")) return;
    const Yo3Gfx *stars = (const Yo3Gfx *)args + 1;
    if ((stars->type & 0x8f) != 3 || stars->v.number != 0 || gfx_number(movie, "_root.dialog.yo3Banner._x", &v)) return;
    const char *file = chain_banner_file();
    if (!file) return;
    GfxValue make[2] = { gfx_text("yo3Banner"), gfx_num(16100) }, load[1] = { gfx_text(file) };
    gfx_invoke(movie, "_root.dialog.createEmptyMovieClip", make, 2);
    gfx_invoke(movie, "_root.dialog.yo3Banner.loadMovie", load, 1);
}

static const char *card_order_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("card-order", yo3_card_order_swf, sizeof yo3_card_order_swf, path, sizeof path, &tried);
}
/* A list that needs every one of its cards picked is an order (the server's SORT_CARD and SORT_CHAIN: Card Advance,
 * Big Eye, chain links triggered together): our movie (flash/card-order) lets the cards be dragged into it, keeping
 * the dialog's picks equal to the row, so its own OK answers as clicks did. Five cards at most (one page). */
static void card_order(void *movie) {
    double picks, cards, v;
    if (!gfx_number(movie, "_root.dialog.selMax", &picks) || !gfx_number(movie, "_root.dialog.cardNum", &cards)
        || picks < 2 || picks != cards || cards > 5 || gfx_number(movie, "_root.dialog.yo3Order._x", &v)) return;
    const char *file = card_order_file();
    if (!file) return;
    GfxValue make[2] = { gfx_text("yo3Order"), gfx_num(16200) }, load[1] = { gfx_text(file) };
    gfx_invoke(movie, "_root.dialog.createEmptyMovieClip", make, 2);
    gfx_invoke(movie, "_root.dialog.yo3Order.loadMovie", load, 1);
}

static const char *controller_pad_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("controller-pad", yo3_controller_pad_swf, sizeof yo3_controller_pad_swf, path, sizeof path, &tried);
}
/* The anime Enemy Controller's pad: the server asks its commands as the number dialog (dlg_selnum.swf, its `numMax`)
 * titled "[pad]"; our movie (flash/controller-pad) goes into every number dialog as it opens and shows itself only
 * under that title, its buttons deciding the dialog. */
static void controller_pad(void *movie, const char *name, const void *args, unsigned count) {
    double v;
    if (!name || strcmp(name, "call") || count < 1) return;
    const char *method = yo3_gfx_string((const Yo3Gfx *)args);
    if (!method || strcmp(method, "showDialog") || !gfx_number(movie, "_root.dialog.numMax", &v)
        || gfx_number(movie, "_root.dialog.yo3Pad._x", &v)) return;
    const char *file = controller_pad_file();
    if (!file) return;
    GfxValue make[2] = { gfx_text("yo3Pad"), gfx_num(16300) }, load[1] = { gfx_text(file) };
    gfx_invoke(movie, "_root.dialog.createEmptyMovieClip", make, 2);
    gfx_invoke(movie, "_root.dialog.yo3Pad.loadMovie", load, 1);
}

static const char *name_search_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("name-search", yo3_name_search_swf, sizeof yo3_name_search_swf, path, sizeof path, &tried);
}
/* The duel's card name search (DuelCardListDialogEx, dlg_cardlistex.swf: The True Name): our movie (flash/name-search)
 * goes into it as it gets its list, so the list follows the text as it is typed, with a Fuzzy switch (card-search.h's
 * matcher), and the cards' ATK/DEF show in a font the window has (its own, an import it lacks, drew boxes). */
static void name_search(void *movie, const char *name) {
    double v;
    if (!name || strcmp(name, "respond") || !gfx_number(movie, "_root.dialog.mcSearchText._x", &v)
        || !gfx_number(movie, "_root.dialog.btnRevert._x", &v) || gfx_number(movie, "_root.dialog.yo3Name._x", &v)) return;
    const char *file = name_search_file();
    if (!file) return;
    GfxValue make[2] = { gfx_text("yo3Name"), gfx_num(16400) }, load[1] = { gfx_text(file) };
    gfx_set(movie, "_root.dialog.yo3HintFuzzy", gfx_text(yo3_name_search_hint(card_tags_language, 1)));
    gfx_set(movie, "_root.dialog.yo3HintExact", gfx_text(yo3_name_search_hint(card_tags_language, 0)));
    gfx_invoke(movie, "_root.dialog.createEmptyMovieClip", make, 2);
    gfx_invoke(movie, "_root.dialog.yo3Name.loadMovie", load, 1);
}

static void (*card_places_next)(void *, const char *, const void *, unsigned);
static void card_places_after_invoke(void *movie, const char *name, const void *args, unsigned count) {
    double v;
    if (name && !strcmp(name, "respond") && gfx_number(movie, "_root.dialog.mcCardListGuide._x", &v)
        && !gfx_number(movie, "_root.dialog.yo3Places._x", &v)) {
        static char names[YO3_LIST_CARDS * 32];
        BYTE *engine = *(BYTE **)game_address(0x82d2c0);
        if (engine) {
            uint16_t *places = (uint16_t *)(engine + 0x760);
            unsigned n = *(uint32_t *)(engine + 0x2a8);
            int any = yo3_place_names(names, sizeof names, places, n, card_tags_language);
            memset(places, 0, YO3_LIST_CARDS * sizeof *places);
            const char *file = any ? card_places_file() : NULL;
            if (file) {
                GfxValue make[2] = { gfx_text("yo3Places"), gfx_num(16100) }, load[1] = { gfx_text(file) };
                gfx_set(movie, "_root.dialog.yo3PlaceNames", gfx_text(names));
                gfx_invoke(movie, "_root.dialog.createEmptyMovieClip", make, 2);
                gfx_invoke(movie, "_root.dialog.yo3Places.loadMovie", load, 1);
            }
        }
    }
    if (name && !strcmp(name, "respond") && gfx_number(movie, "_root.dialog.mcCardListGuide._x", &v)) card_order(movie);
    chain_banner(movie, name, args, count);
    controller_pad(movie, name, args, count);
    name_search(movie, name);
    if (card_places_next) card_places_next(movie, name, args, count);
}

/* After card_tags_install, whose helpers it uses. */
static void card_places_install(void) {
    card_places_next = yo3_invoke_after;
    yo3_invoke_after = card_places_after_invoke;
}
#endif
