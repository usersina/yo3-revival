#ifndef YO3_DELETE_NAME_H
#define YO3_DELETE_NAME_H
/* Select Player's Delete asks for the player's name, not the password. The password is compared in login.swf only (frame 60,
 * _root.passWord against _root.delpassword) and never sent; signed in through the launcher the game has none, so the
 * player's real one was refused. Our movie (flash/delete-name) is loaded into login.swf as the game shows Select Player
 * (FxDelegate's `call` "StartPSelect") and changes the label and what the comparison sees. Without it: the game's prompt. */
static void (*delete_name_next)(void *,const char *,const void *,unsigned);

static void delete_name_after_invoke(void *movie,const char *name,const void *args,unsigned count) {
    if(delete_name_next) delete_name_next(movie,name,args,count);
    if(!name || strcmp(name,"call") || count<1) return;
    const char *method=yo3_gfx_string((const Yo3Gfx *)args);
    double v;
    if(!method || strcmp(method,"StartPSelect") || gfx_number(movie,"_root.yo3DeleteName._x",&v)) return;
    static char path[MAX_PATH*2+64]; static int tried;
    const char *file=card_tags_file("delete-name",yo3_delete_name_swf,sizeof yo3_delete_name_swf,path,sizeof path,&tried);
    if(!file) return;
    GfxValue make[2]={gfx_text("yo3DeleteName"),gfx_num(16100)},load[1]={gfx_text(file)};
    gfx_invoke(movie,"_root.createEmptyMovieClip",make,2);
    yo3_say_in(movie);
    gfx_invoke(movie,"_root.yo3DeleteName.loadMovie",load,1);
}
static void delete_name_install(void) { delete_name_next=yo3_invoke_after; yo3_invoke_after=delete_name_after_invoke; }
#endif
