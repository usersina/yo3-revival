#ifndef YO3_DUEL_END_H
#define YO3_DUEL_END_H
#include "detour.h"
/* The duel scene goes (DuelScene 0x513E00, thiscall, its component's end: vtable slot 8), and its field, dialogs and movies
 * with it: what we kept of them is forgotten here, not at the next duel's first update. The mouse and the menu's hover reach
 * the next field before that update. The two movies are known again once the next duel sets its LP and counts. */
static void (__attribute__((thiscall)) *duel_scene_end_game)(void *);
static void __attribute__((thiscall,force_align_arg_pointer)) duel_scene_end(void *scene) {
    pile_look_forget();
    tag_cockpit_movie=tag_fieldinfo_movie=NULL;
    memset(damage_k_on,0,sizeof damage_k_on); memset(damage_k_hide_due,0,sizeof damage_k_hide_due);
    duel_scene_end_game(scene);
}
static int duel_scene_end_install(void) {
    static const BYTE end[7]={0x55,0x8b,0xec,0x83,0xe4,0xf8,0x51};
    return yo3_detour(0x513e00,end,sizeof end,(void *)duel_scene_end,(void **)&duel_scene_end_game);
}
#endif
