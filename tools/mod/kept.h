#ifndef YO3_KEPT_H
#define YO3_KEPT_H
/* Every game object we remember from one call to the next, cleared by the object's own destructor.
 *
 * The game frees its scenes, movies and models without telling us, and its allocator hands the same address to the next one:
 * a duel's scene is often where the last one's was. A pointer kept past its object crashes when it is used, and says "still
 * the same" when it is compared. Both were fixed one place at a time, five times (docs/client-internals.md, Crash history).
 * So: a new `static` that holds a game object goes in `kept_places`, and its class in `kept_classes`; test_kept.py fails on
 * one that is in neither this list nor its list of exceptions. */
#include "kept-logic.h"
static void *kept_places[]={
    /* Flash movies */
    &tag_info_movie, &tag_chat_movie, &tag_icon_movie, &tag_janken_movie, &tag_janken_waiting,
    &tag_cockpit_movie, &tag_fieldinfo_movie, &destiny_draw.movie, &card_tags_kaban_movie, &card_tags_deck_movie, &desk_movie,
    &rental.movie, &rental.failed, &rental.flag_movie,
    /* the duel's scene, its cards and its field */
    &npc_chat_scene, &npc_chat_two, &attack_swords.scene, &hand_roulette.scene, &destiny_draw.scene, &tag_slide_scene,
    &tag_faces_scene, &pile_look.scene, &duel_pending.scene, &duel_settle.scene, &duel_pause.scene,
    &tag_slide_manager, &usable_lights.fm,
    /* 3D characters and Kaiba Corporation's stage */
    &tag_partner_cutin, &tag_duel_partner[0], &tag_duel_partner[1], &tag_performing, &tag_partner_scene,
    /* Select Deck */
    &tag_deck_scene,
    /* windows, the trunk and the connection */
    &npc_chat_window, &chat_lobby.window, &login_window, &ps.window, &card_tags_object, &desk_editor, &desk.of, &banlist_connection,
    &starter_state.connection,
};
/* Vtable and deleting destructor of each class (tools/re/rtti.py). */
static Yo3KeptClass kept_classes[]={
    {0x760690,0x6202d0,"Flash movie",NULL,NULL,NULL},
    {0x7b338c,0x513a90,"DuelScene",NULL,NULL,NULL},
    {0x7b24e8,0x4fea10,"DuelCardManager",NULL,NULL,NULL},
    {0x7b309c,0x509790,"DuelFieldManager",NULL,NULL,NULL},
    {0x7af694,0x4e3c80,"CutinForNPC",NULL,NULL,NULL},
    {0x7af394,0x4e2a60,"CutinForAvatar",NULL,NULL,NULL},
    {0x7a9884,0x4bd330,"SelectNpcScene",tag_partner_stage_gone,NULL,NULL},
    {0x7a50bc,0x44ae30,"HolderSelect",NULL,NULL,NULL},
    {0x7a48dc,0x435580,"ChatWindow",NULL,NULL,NULL},
    {0x7a684c,0x469170,"LoginWindow",NULL,NULL,NULL},
    {0x7a6074,0x463250,"KabanSelect",NULL,NULL,NULL},
    {0x7a4ebc,0x43ef70,"DeckEditTest",NULL,NULL,NULL},
    {0x7b1cec,0x4f2340,"FrontServerConnection",NULL,NULL,NULL},
};
/* Never a reason to refuse the game: a class whose destructor is another one keeps its objects as before. */
static void kept_install(void) {
    IMAGE_NT_HEADERS32 *nt=(IMAGE_NT_HEADERS32 *)((BYTE *)GetModuleHandleA(NULL)+((IMAGE_DOS_HEADER *)GetModuleHandleA(NULL))->e_lfanew);
    if(nt->OptionalHeader.SizeOfImage<0x42e000) return; /* contract fixtures: no game to look at */
    yo3_kept.classes=kept_classes; yo3_kept.class_count=sizeof kept_classes/sizeof *kept_classes;
    yo3_kept.places=kept_places; yo3_kept.place_count=sizeof kept_places/sizeof *kept_places;
    for(unsigned i=0;i<yo3_kept.class_count;++i) {
        Yo3KeptClass *of=&kept_classes[i];
        void **slot=(void **)game_address(of->vtable);
        DWORD previous;
        if(*slot!=game_address(of->destructor) || !VirtualProtect(slot,sizeof *slot,PAGE_READWRITE,&previous)) {
            char line[128]; snprintf(line,sizeof line,"[YO3 MOD] kept objects: %s's destructor is not the expected one\r\n",of->name);
            starter_log(line);
            continue;
        }
        of->at=slot; of->game=(Yo3Gone)*slot;
        *slot=(void *)kept_gone;
        VirtualProtect(slot,sizeof *slot,previous,&previous);
    }
}
#endif
