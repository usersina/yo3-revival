#ifndef YO3_CHAIN_FIELD_H
#define YO3_CHAIN_FIELD_H
/* A chain question answered on the field, not in a dialog (crates/yo3-server/src/translate/chain_field.rs). Whether the
 * player is asked at all is their Activation Message option (invoke_conf, with the mouse buttons held), which only the
 * game's Effect dialog reads (DuelEffectDialog's 0x4C5560, its level at +0x4C). The server marks a question the field can
 * ask with 1 in the dialog command's (0x36) fourth parameter, unused by the game. Here that command is looked at before
 * the scene makes the dialog: where the option hides the question, the game goes on as ever (its dialog answers No by
 * itself); where it shows it, no dialog is made and 2 is answered, by the game's own DLGResult sender (0x521A70,
 * cdecl (result, 0): it clears the input wait as a closing dialog does), and the server lights the cards. */
#include "detour.h"

#define YO3_DIALOG_COMMAND 0x36u
#define YO3_DIALOG_EFFECT 3u
#define YO3_DIALOG_ON_FIELD 1u
#define YO3_SHOWN_ON_FIELD 2u
#define YO3_DIALOG_BANNER 14u
#define YO3_BANNER_CLOSE 0x2bu

/* The game's duel option "auto_focus" moves the pointer onto the first lit card as a choice begins (0x50B3C0, through
 * the mouse's SetCursorPos 0x53A480). For a chain question that put a Set Trap under a click already on its way, and
 * activated it (seen live, 2026-12-17; the dialog's Yes stood between). So the option reads as off while a chain
 * question's banner is up (dialog kind 14 with the server's 1 in its fourth parameter, until the command closing it):
 * the option's read at 0x50B46F (call 0x409020, stdcall (settings, std::string by value), ret 0x20) goes through here.
 * The name is ten characters, held inside the std::string, so skipping the getter leaks nothing. */
static volatile LONG chain_field_up __asm__("yo3_chain_field_up") __attribute__((used));
static void *volatile chain_field_option __asm__("yo3_chain_field_option") __attribute__((used));
void chain_field_focus(void) __asm__("yo3_chain_field_focus");
__asm__(".text\n.globl yo3_chain_field_focus\nyo3_chain_field_focus:\n"
        "cmpl $0, yo3_chain_field_up\n"
        "jne 1f\n"
        "jmp *yo3_chain_field_option\n"
        "1: xorl %eax, %eax\n"
        "ret $0x20\n");
/* A click on the field counts as the button comes up (DuelFieldManager's mouse handler 0x50B700, thiscall (_, event),
 * ret 8; the event {0 a move, 1 a press, 2 a release; button: 0 left, 1 right; x, y}). Holding the left button is the
 * game's own way to be asked below the Activation Message level (0x4C5560), and three quick clicks are ours
 * (chain-stop.h), so a release right after the cards light up is usually the end of a press that began before: it
 * activated the card under the pointer (seen live, 2026-12-17). While a chain question is on the field, only a press
 * that began with it counts. */
static LONG chain_field_question;   /* counts the questions, so a press belongs to one */
static LONG chain_field_pressed[2]; /* the question each button was last pressed in; 0 none */
static int (__attribute__((thiscall)) *chain_field_mouse)(void *,void *,const int *);
static int __attribute__((thiscall)) chain_field_mouse_hook(void *field,void *sender,const int *event) {
    if(event && (unsigned)event[1]<2) {
        LONG now=chain_field_up?chain_field_question:0;
        if(event[0]==1) chain_field_pressed[event[1]]=now;
        else if(event[0]==2 && now && chain_field_pressed[event[1]]!=now) return 0;
    }
    return chain_field_mouse(field,sender,event);
}

/* 1 when both are in place; another build keeps the game's own ways. */
static int chain_field_install(void) {
    BYTE *site=(BYTE *)game_address(0x50b46f);
    static const BYTE call[5]={0xe8,0xac,0xdb,0xef,0xff};
    MEMORY_BASIC_INFORMATION info; DWORD previous, ignored;
    if(!VirtualQuery(site,&info,sizeof info) || info.State!=MEM_COMMIT || (info.Protect&(PAGE_NOACCESS|PAGE_GUARD))
       || (BYTE *)info.BaseAddress+info.RegionSize<site+5 || memcmp(site,call,5)) return 0;
    chain_field_option=(void *)game_address(0x409020);
    if(!VirtualProtect(site,5,PAGE_EXECUTE_READWRITE,&previous)) return 0;
    LONG to=(LONG)((BYTE *)chain_field_focus-(site+5)); memcpy(site+1,&to,4);
    FlushInstructionCache(GetCurrentProcess(),site,5);
    VirtualProtect(site,5,previous,&ignored);
    static const BYTE mouse[6]={0x55,0x8b,0xec,0x83,0xe4,0xc0};
    return yo3_detour(0x50b700,mouse,sizeof mouse,(void *)chain_field_mouse_hook,(void **)&chain_field_mouse);
}

/* 1 when the command was answered here, and the scene must not run it. */
static int chain_field_command(unsigned id, const uint32_t *params) {
    if(id==YO3_BANNER_CLOSE) chain_field_up=0;
    if(id==YO3_DIALOG_COMMAND && params[0]==YO3_DIALOG_BANNER) {
        chain_field_up=params[3]==YO3_DIALOG_ON_FIELD;
        if(chain_field_up && !++chain_field_question) ++chain_field_question;
    }
    if(id!=YO3_DIALOG_COMMAND || params[0]!=YO3_DIALOG_EFFECT || params[3]!=YO3_DIALOG_ON_FIELD) return 0;
    uint32_t dialog[0x50/4]={0}; /* 0x4C5560 reads its level alone */
    dialog[0x4c/4]=params[2];
    if(!((char (__attribute__((thiscall)) *)(void *))game_address(0x4c5560))(dialog)) return 0;
    return ((int (__cdecl *)(uint32_t,uint32_t))game_address(0x521a70))(YO3_SHOWN_ON_FIELD,0)!=0;
}
#endif
