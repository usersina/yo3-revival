/* The added cards' redirect (added-cards-logic.h), without the game. */
#include <assert.h>
#include <stdio.h>
#include "added-cards-logic.h"

int main(void) {
    char folder[64], out[96];
    assert(yo3_added_folder("C:\\Users\\a\\added-cards\\9f\r\n", 27, folder, sizeof folder) && !strcmp(folder, "C:/Users/a/added-cards/9f"));
    assert(!yo3_added_folder("", 0, folder, sizeof folder));                 /* the launcher's empty pointer: nothing added */
    assert(!yo3_added_folder(" \r\n", 3, folder, sizeof folder));
    assert(!yo3_added_folder("C:\\a-very-long-folder-name-that-does-not-fit-in-the-buffer-at-all\\x", 66, folder, sizeof folder));

    /* #133: the helper's answer to a game opened directly (yo3-launcher CONTENT_PATH), one `key=value` line each. */
    const char *content = "HTTP/1.1 200 OK\r\nContent-Length: 49\r\n\r\nadded=C:\\a\\added-cards\\9f\nart=C:\\a\\anime-art\n";
    assert(yo3_content_value(content, "added", folder, sizeof folder) && !strcmp(folder, "C:\\a\\added-cards\\9f"));
    assert(yo3_content_value(content, "art", folder, sizeof folder) && !strcmp(folder, "C:\\a\\anime-art"));
    assert(!yo3_content_value(content, "problem", folder, sizeof folder));             /* not said: none */
    assert(!yo3_content_value("HTTP/1.1 200 OK\r\n\r\nadded=\nart=\n", "added", folder, sizeof folder)); /* nothing added */
    assert(yo3_content_value("HTTP/1.1 200 OK\r\n\r\nadded=\nproblem=read-only\n", "problem", folder, sizeof folder) && !strcmp(folder, "read-only"));
    assert(!yo3_content_value("HTTP/1.1 200 OK\r\n\r\nmore=1\nadded=x\n", "dded", folder, sizeof folder)); /* whole keys only */
    assert(!yo3_content_value("HTTP/1.1 503 Busy\r\n\r\nadded=C:\\x\n", "added", folder, sizeof folder)); /* not an answer */
    assert(!yo3_content_value("", "added", folder, sizeof folder));
    assert(!yo3_content_value("HTTP/1.1 200 OK\r\n\r\nadded=C:\\a-very-long-folder-name-that-does-not-fit-in-the-buffer-at-all\n", "added", folder, sizeof folder));

    assert(yo3_added_path("C:/x", "data/bin#/CARD_PROP.bin", out, sizeof out) && !strcmp(out, "C:/x/CARD_PROP.bin"));
    assert(yo3_added_path("C:/x", "data/bin#/CARD_Sort2_E.bin", out, sizeof out) && !strcmp(out, "C:/x/CARD_Sort2_E.bin"));
    assert(!yo3_added_path("C:/x", "data/bin#/DLG_Text_E.bin", out, sizeof out));   /* not a card file */
    assert(!yo3_added_path("C:/x", "data/card/9709_1.png", out, sizeof out));
    assert(!yo3_added_path("C:/x", "data/bin#/CARD_/../server.crt", out, sizeof out));
    assert(!yo3_added_path("", "data/bin#/CARD_PROP.bin", out, sizeof out));        /* no folder: the game's own */
    assert(!yo3_added_path("C:/x", "data/bin#/CARD_PROP.bin", out, 8));               /* too long for the buffer */
    assert(yo3_added_art_path("C:/x", "data/card/9709_1.png", out, sizeof out) && !strcmp(out, "C:/x/card/9709.png"));
    assert(yo3_added_art_path("C:/x", "data/mini/9709_1.png", out, sizeof out) && !strcmp(out, "C:/x/mini/9709.png"));
    assert(yo3_added_art_path("C:/x", "data/field/10327_1.png", out, sizeof out) && !strcmp(out, "C:/x/field/10327.png"));
    assert(!yo3_added_art_path("C:/x", "data/field/duel_field_right.png", out, sizeof out)); /* the board itself */
    assert(!yo3_added_art_path("C:/x", "data/fieldx/10327_1.png", out, sizeof out));
    /* An id under 1000: zero-padded for a face, space-padded for Edit Deck's check; the launcher's file is 77.png. */
    assert(yo3_added_art_path("C:/x", "data/card/0077_1.png", out, sizeof out) && !strcmp(out, "C:/x/card/77.png"));
    assert(yo3_added_art_path("C:/x", "data/card/  77_1.png", out, sizeof out) && !strcmp(out, "C:/x/card/77.png"));
    assert(yo3_added_art_path("C:/x", "data/mini/0077_1.png", out, sizeof out) && !strcmp(out, "C:/x/mini/77.png"));
    assert(yo3_added_art_path("C:/x", "data/card/1234_1.png", out, sizeof out) && !strcmp(out, "C:/x/card/1234.png"));
    assert(!yo3_added_art_path("C:/x", "data/card/0000_1.png", out, sizeof out));    /* no card has id 0 */
    assert(!yo3_added_art_path("C:/x", "data/card/  _1.png", out, sizeof out));
    assert(!yo3_added_art_path("C:/x", "data/card/9709.png", out, sizeof out));       /* not the game's name of a face */
    assert(!yo3_added_art_path("C:/x", "data/card/9709_1.jpg", out, sizeof out));
    assert(!yo3_added_art_path("C:/x", "data/card/../9709_1.png", out, sizeof out));
    assert(!yo3_added_art_path("C:/x", "data/back/9709_1.png", out, sizeof out));
    assert(!yo3_added_art_path("", "data/card/9709_1.png", out, sizeof out));
    /* A custom NPC (slot 25 on): its body and skins, portrait and faces; the game's own 25 never. */
    assert(yo3_added_npc_path("C:/x", "data/model/np025.mdl", out, sizeof out) && !strcmp(out, "C:/x/model/np025.mdl"));
    assert(yo3_added_npc_path("C:/x", "data/model/np0250.png", out, sizeof out) && !strcmp(out, "C:/x/model/np0250.png"));
    assert(yo3_added_npc_path("C:/x", "data/npc/npcsel025.png", out, sizeof out) && !strcmp(out, "C:/x/npc/npcsel025.png"));
    assert(yo3_added_npc_path("C:/x", "data/face/np025f3.png", out, sizeof out) && !strcmp(out, "C:/x/face/np025f3.png"));
    assert(!yo3_added_npc_path("C:/x", "data/model/np005.mdl", out, sizeof out));
    /* A game NPC's portrait too (the caller redirects only when the launcher wrote one: the doll's for "coming soon"). */
    assert(yo3_added_npc_path("C:/x", "data/npc/npcsel003.png", out, sizeof out) && !strcmp(out, "C:/x/npc/npcsel003.png"));
    assert(!yo3_added_npc_path("C:/x", "data/face/np003f0.png", out, sizeof out));
    assert(yo3_added_npc_path("C:/x", "data/face/np003f0r.png", out, sizeof out) && !strcmp(out, "C:/x/face/np003f0r.png"));
    assert(!yo3_added_npc_path("C:/x", "data/face/np003f0x.png", out, sizeof out));
    assert(!yo3_added_npc_path("C:/x", "data/model/np02.mdl", out, sizeof out));
    assert(!yo3_added_npc_path("C:/x", "data/model/../np025.mdl", out, sizeof out));
    /* Our screens (#97) and the pictures they load; nothing else of data/gfx, nothing outside the folder. */
    assert(yo3_added_screen_path("C:/x", "data/gfx/yo3_tag_team.swf", out, sizeof out) && !strcmp(out, "C:/x/gfx/yo3_tag_team.swf"));
    assert(yo3_added_screen_path("C:/x", "data/gfx/yo3_tag_logo.png", out, sizeof out) && !strcmp(out, "C:/x/gfx/yo3_tag_logo.png"));
    assert(yo3_added_screen_path("C:/x", "data/gfx/kaiba_main.swf", out, sizeof out) && !strcmp(out, "C:/x/gfx/yo3_kaiba_main.swf"));
    assert(yo3_added_screen_path("C:/x", "data/gfx/deck_edit_regist.swf", out, sizeof out) && !strcmp(out, "C:/x/gfx/yo3_deck_edit_regist.swf"));
    assert(yo3_added_screen_path("C:/x", "data/gfx/duel_kind_menu.swf", out, sizeof out) && !strcmp(out, "C:/x/gfx/yo3_duel_kind_menu.swf"));
    assert(!yo3_added_screen_path("C:/x", "data/gfx/main.swf", out, sizeof out));
    assert(!yo3_added_screen_path("C:/x", "data/gfx/yo3_tag.txt", out, sizeof out));
    assert(!yo3_added_screen_path("C:/x", "data/gfx/yo3_../../x.png", out, sizeof out));
    /* The item catalogue: only the game's own file name, only with a folder. */
    assert(yo3_added_catalogue_path("C:/x", "data/extra/yo3pbininfo.bin", out, sizeof out) && !strcmp(out, "C:/x/extra/yo3pbininfo.bin"));
    assert(!yo3_added_catalogue_path("C:/x", "data/extra/other.bin", out, sizeof out));
    assert(!yo3_added_catalogue_path("", "data/extra/yo3pbininfo.bin", out, sizeof out));
    assert(!yo3_added_catalogue_path("C:/x", "data/extra/../yo3pbininfo.bin", out, sizeof out));
    /* A custom NPC's donor.txt: the donor's animations, then its cut-in background (else the donor's: 0). */
    int donor, bg;
    yo3_npc_donor("5", &donor, &bg); assert(donor == 5 && bg == 0);
    yo3_npc_donor("12\n7", &donor, &bg); assert(donor == 12 && bg == 7);
    yo3_npc_donor("3 10\r\n", &donor, &bg); assert(donor == 3 && bg == 10);
    yo3_npc_donor("25 11", &donor, &bg); assert(donor == 0 && bg == 0);     /* no such NPC or background */
    yo3_npc_donor("4 0", &donor, &bg); assert(donor == 4 && bg == 0);
    yo3_npc_donor("", &donor, &bg); assert(donor == 0 && bg == 0);
    /* The Anime Collection pack: its file, the text tables and its picture, however Flash names the folder. */
    assert(yo3_added_pack_path("C:/x", "data/pack/300.y3a", out, sizeof out) && !strcmp(out, "C:/x/pack/300.y3a"));
    assert(!yo3_added_pack_path("C:/x", "data/pack/300.y3d", out, sizeof out));
    assert(yo3_added_pack_path("C:/x", "data/recipe/900.y3d", out, sizeof out) && !strcmp(out, "C:/x/recipe/900.y3d"));
    assert(yo3_added_pack_path("C:/x", "data/recipe/232.y3a", out, sizeof out) && !strcmp(out, "C:/x/recipe/232.y3a"));
    assert(!yo3_added_pack_path("C:/x", "data/recipe/900.png", out, sizeof out));
    assert(!yo3_added_pack_path("C:/x", "data/recipe/../900.y3d", out, sizeof out));
    assert(!yo3_added_pack_path("C:/x", "data/recipe/x.y3d", out, sizeof out));
    assert(!yo3_added_pack_path("C:/x", "data/pack/../300.y3a", out, sizeof out));
    assert(yo3_added_pack_path("C:/x", "data/text/txttbl_E.bin", out, sizeof out) && !strcmp(out, "C:/x/text/txttbl_E.bin"));
    assert(!yo3_added_pack_path("C:/x", "data/text/countrytbl.bin", out, sizeof out));
    assert(yo3_added_pack_path("C:/x", "data/img/pack/YO3_ANIME_1.png", out, sizeof out) && !strcmp(out, "C:/x/img/pack/YO3_ANIME_1.png"));
    assert(yo3_added_pack_path("C:/x", "data/gfx/../img/pack/YO3_ANIME_1.png", out, sizeof out) && !strcmp(out, "C:/x/img/pack/YO3_ANIME_1.png"));
    assert(!yo3_added_pack_path("C:/x", "data/img/pack/../../x.png", out, sizeof out));
    assert(!yo3_added_pack_path("C:/x", "data/img/packs/YO3.png", out, sizeof out));
    assert(!yo3_added_pack_path("", "data/pack/300.y3a", out, sizeof out));
    assert(yo3_added_regulation_path("C:/x", "data/regulation/20.y3r", out, sizeof out) && !strcmp(out, "C:/x/regulation/20.y3r"));
    assert(yo3_added_regulation_path("C:/x", "data/regulation/3.y3r", out, sizeof out) && !strcmp(out, "C:/x/regulation/3.y3r"));
    assert(!yo3_added_regulation_path("C:/x", "data/regulation/../20.y3r", out, sizeof out));
    assert(!yo3_added_regulation_path("C:/x", "data/regulation/20.y3d", out, sizeof out));
    assert(!yo3_added_regulation_path("C:/x", "data/recipe/20.y3r", out, sizeof out));
    assert(!yo3_added_regulation_path("", "data/regulation/20.y3r", out, sizeof out));      /* no folder: the game's own */
    assert(!yo3_added_regulation_path("C:/x", "data/regulation/20.y3r", out, 16));          /* too long for the buffer */
    puts("added cards: ok");
    return 0;
}
