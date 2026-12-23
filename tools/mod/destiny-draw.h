#ifndef YO3_DESTINY_DRAW_H
#define YO3_DESTINY_DRAW_H
/* Destiny Draw's moment (#71): before a card drawn by it, the duel fades to black and the card comes up in a gold glow
 * (flash/destiny-draw, about two seconds), then the draw plays. The server's marker 0x5F8 {side, row} (crates/yo3-server/
 * src/translate/mod.rs, DESTINY) starts it: the CARD_Prop row only for the player who draws, 0 for the opponent's card,
 * of which the movie shows only the back. The movie goes into the duel's cockpit (duel_cockpit.swf, the whole screen);
 * the duel's commands wait until it says it is over (_root.yo3DestinyOver; a click skips it), YO3_DESTINY_MOST_MS at
 * most, whatever goes wrong. YO3_DESTINY_MOVIE=off (Desktop's Settings) leaves the marker alone: the plain draw. */
#define YO3_DESTINY_MOST_MS 4500u
static struct { void *scene,*movie; DWORD started; int active; } destiny_draw;

static const char *destiny_draw_file(void) {
    static char path[MAX_PATH * 2 + 64]; static int tried;
    return card_tags_file("destiny-draw", yo3_destiny_draw_swf, sizeof yo3_destiny_draw_swf, path, sizeof path, &tried);
}

static void destiny_draw_close(void) {
    if(destiny_draw.movie && destiny_draw.movie==tag_cockpit_movie) gfx_invoke(destiny_draw.movie,"_root.yo3Destiny.removeMovieClip",NULL,0);
    destiny_draw.active=0; destiny_draw.movie=NULL;
}

/* The marker {side (0 this client's, as the duel's commands say it), the card's row or 0}. */
void destiny_draw_command(const uint32_t *params, void *scene) {
    char off[8]="",picture[48]="";
    if(GetEnvironmentVariableA("YO3_DESTINY_MOVIE",off,sizeof off) && !strcmp(off,"off")) return;
    BYTE *engine=*(BYTE **)game_address(0x82d2c0);
    const char *file=destiny_draw_file();
    if(!engine || !file || !tag_cockpit_movie) return;
    if(destiny_draw.active) destiny_draw_close();
    unsigned cid=0,art=0;
    if(params[1] && card_tags_row_picture(params[1],&cid,&art)) snprintf(picture,sizeof picture,"../card/%u_%u.png",cid,art);
    gfx_set(tag_cockpit_movie,"_root.yo3DestinyCard",gfx_text(picture));
    gfx_set(tag_cockpit_movie,"_root.yo3DestinyMine",gfx_num((params[0]&1u)==(*(unsigned *)(engine+0x1b0)&1u)));
    gfx_set(tag_cockpit_movie,"_root.yo3DestinyOver",gfx_num(0));
    GfxValue make[2]={gfx_text("yo3Destiny"),gfx_num(16500)},load[1]={gfx_text(file)};
    gfx_invoke(tag_cockpit_movie,"_root.createEmptyMovieClip",make,2);
    double v;
    if(!gfx_number(tag_cockpit_movie,"_root.yo3Destiny._x",&v)) { tag_log("destiny draw: no clip in the cockpit; the plain draw\r\n"); return; }
    gfx_invoke(tag_cockpit_movie,"_root.yo3Destiny.loadMovie",load,1);
    destiny_draw.scene=scene; destiny_draw.movie=tag_cockpit_movie; destiny_draw.started=GetTickCount(); destiny_draw.active=1;
    char line[96]; snprintf(line,sizeof line,"destiny draw: side %u, %s\r\n",params[0],picture[0]?picture:"a card back"); tag_log(line);
}

/* Each frame of the duel scene. Returns whether the duel's commands wait. */
int destiny_draw_frame(void *scene) {
    if(!destiny_draw.active) return 0;
    DWORD gone=GetTickCount()-destiny_draw.started; double over=0;
    if(scene!=destiny_draw.scene || destiny_draw.movie!=tag_cockpit_movie) { destiny_draw.active=0; destiny_draw.movie=NULL; return 0; }
    gfx_number(destiny_draw.movie,"_root.yo3DestinyOver",&over);
    if(over!=1 && gone<YO3_DESTINY_MOST_MS) return 1;
    char line[96]; snprintf(line,sizeof line,"destiny draw: %s after %lu ms\r\n",over==1?"over":"stopped",(unsigned long)gone); tag_log(line);
    destiny_draw_close();
    return 0;
}
#endif
