/* Kept game objects (kept-logic.h), without the game: whatever still holds an object forgets it before the game's
 * destructor runs, others keep theirs, and the destructor gets its object and flags with the stack as it was. */
#include <assert.h>
#include <stdio.h>
#include "kept-logic.h"

typedef struct { void **vtable; int alive; } Object;
static void *first, *second; static uint32_t number; static struct { int other; void *scene; } state;
static void *const places[]={&first,&second,&number,&state.scene};
static unsigned gone_flags; static int still_held, before_calls, held_before;

static void *__attribute__((thiscall)) game_gone(void *object, unsigned flags) {
    gone_flags=flags;
    still_held=first==object || second==object || number==(uint32_t)(uintptr_t)object || state.scene==object;
    ((Object *)object)->alive=0;
    return object;
}
static void before(void *object) { ++before_calls; held_before=first==object; }

int main(void) {
    void *movies[1]={(void *)kept_gone}, *stages[1]={(void *)kept_gone};
    Yo3KeptClass classes[]={{0,0,"movie",NULL,movies,game_gone},{0,0,"stage",before,stages,game_gone}};
    yo3_kept.classes=classes; yo3_kept.class_count=2; yo3_kept.places=places; yo3_kept.place_count=4;
    Object movie={movies,1}, stage={stages,1}, other={movies,1};
    first=&movie; second=&other; number=(uint32_t)(uintptr_t)&movie; state.scene=&stage; state.other=7;
    unsigned before_stack, after_stack;
    __asm__ volatile("movl %%esp,%0":"=r"(before_stack));
    void *r=((Yo3Gone)movie.vtable[0])(&movie,1);
    __asm__ volatile("movl %%esp,%0":"=r"(after_stack));
    assert(before_stack==after_stack && r==&movie && gone_flags==1 && !movie.alive && !still_held);
    assert(!first && !number && second==&other && state.scene==&stage && state.other==7 && !before_calls);
    /* The next object at that address is a new one: nothing takes it for the old. */
    first=&stage;
    ((Yo3Gone)stage.vtable[0])(&stage,0);
    assert(before_calls==1 && held_before && !still_held && gone_flags==0 && !first && !state.scene && second==&other);
    assert(yo3_forget(NULL)==0 && yo3_forget(&other)==1 && !second);
    puts("PASS: a game object is forgotten everywhere before the game destroys it");
    return 0;
}
